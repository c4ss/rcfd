//! ADR 1482 (F-1227): where the wall time of the cavitation pressure re-linearisations goes on the wedge venturi of ADR 1192
//! (6900 cells, sigma 0.40; the set-up of ADR 1193 C3c). The limits are those registered in ADR 1482 before any code.

use rcfd_fv::pressure::{pressure_bc, solve_pressure_src_k_cost, PressureControls, PressureCost};
use rcfd_fv::vof::{CavCost, VofSolver};
use rcfd_linalg::{Amg, AmgSettings, CsrMatrix};
use std::time::Instant;

mod venturi {
    use rcfd_fv::cavitation::Cavitation;
    use rcfd_fv::vof::{VofSettings, VofSolver};
    use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
    use rcfd_mesh::gen::{box_mesh, warp, Grading};
    use std::f64::consts::PI;
    use std::sync::Arc;

    const D_PIPE: f64 = 0.05;
    const D_THROAT: f64 = 0.0166;
    const X_IN: f64 = -0.075;
    const LX: f64 = 0.345;
    const NX: usize = 345;
    const NR: usize = 20;
    const THETA: f64 = 2.0 * PI / 180.0;
    const F_AXIS: f64 = 0.01;
    const U0: f64 = 14.0;
    const RHO_L: f64 = 1000.0;
    const RHO_V: f64 = 0.02;
    const P_SAT: f64 = 2339.0;
    pub const DT: f64 = 1e-5;

    fn radius(x: f64) -> f64 {
        let (rp, rt) = (D_PIPE / 2.0, D_THROAT / 2.0);
        let lc = (rp - rt) / (18.0f64.to_radians()).tan();
        let ld = (rp - rt) / (8.0f64.to_radians()).tan();
        if x <= -lc || x >= ld {
            rp
        } else if x <= 0.0 {
            rt + (rp - rt) * (-x / lc)
        } else {
            rt + (rp - rt) * (x / ld)
        }
    }

    pub fn solver(sigma: f64, set: impl Fn(&mut VofSettings)) -> VofSolver {
        let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
        let m = box_mesh([NX, NR, 1], [LX, 1.0, 1.0], g).unwrap();
        let m = warp(&m, |p| {
            let x = X_IN + p[0];
            let r = radius(x) * (F_AXIS + (1.0 - F_AXIS) * p[1]);
            let phi = (p[2] - 0.5) * THETA;
            [x, r * phi.cos(), r * phi.sin()]
        })
        .unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
        let p_out = P_SAT + sigma * 0.5 * RHO_L * U0 * U0;
        let u_in = U0 * (D_THROAT / D_PIPE).powi(2);
        let mut u = VectorField::from_fn("U", &geom, |_| [u_in, 0.0, 0.0]);
        u.set_bc(&geom, "xmin", Box::new(FixedValue(Profile::Uniform([u_in, 0.0, 0.0]))))
            .unwrap();
        u.set_bc(&geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        for p in ["ymin", "zmin", "zmax"] {
            u.set_bc(&geom, p, Box::new(Symmetry)).unwrap();
        }
        let mut p_rgh = ScalarField::uniform("p_rgh", &geom, p_out);
        p_rgh
            .set_bc(&geom, "xmax", Box::new(FixedValue::scalar(p_out)))
            .unwrap();
        let alpha = ScalarField::uniform("alpha", &geom, 1.0);
        let mut s = VofSettings::new([RHO_L, RHO_V], [1e-3, 1e-5]);
        s.n_correctors = 3;
        s.amg_pressure = true;
        s.cavitation = Some(Cavitation {
            liquid_phase: 1,
            p_sat: P_SAT,
            n0: 1e11,
            r_nucleus: 1e-5,
            f_vap: 1.0,
            f_cond: 1.0,
        });
        set(&mut s);
        VofSolver::new(geom, u, p_rgh, alpha, s).unwrap()
    }
}

fn digest(s: &VofSolver) -> u64 {
    let v = s.u.values.iter().flatten().chain(&s.p).chain(&s.p_rgh.values);
    let all = v.chain(&s.phi).chain(&s.transport.alpha.values).chain(&s.mdot);
    all.fold(0xcbf2_9ce4_8422_2325, |h, x| {
        (h ^ x.to_bits()).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn sum(r: &[CavCost], f: impl Fn(&CavCost) -> f64) -> f64 {
    r.iter().map(f).sum()
}

/// Assembly, set-up, iterations, source and the outer clock, summed over the records, s.
fn split(r: &[CavCost]) -> [f64; 5] {
    [
        sum(r, |c| c.pressure.assembly),
        sum(r, |c| c.pressure.setup),
        sum(r, |c| c.pressure.iterate),
        sum(r, |c| c.source),
        sum(r, |c| c.total),
    ]
}

fn closure(r: &[CavCost]) -> f64 {
    let p = split(r);
    p[..4].iter().sum::<f64>() / p[4]
}

#[test]
fn n1_s1_every_re_linearisation_of_step_1_has_a_record_that_closes() {
    let mut s = venturi::solver(0.40, |s| s.cavitation_cost = true);
    let i = s.step(venturi::DT).unwrap();
    let r = &s.cav_costs;
    println!(
        "N1: {} records, cav_iters {}, p_iters {}",
        r.len(),
        s.cav_iters,
        i.p_iters
    );
    assert_eq!(r.len(), s.cav_iters);
    assert_eq!(r.iter().map(|c| c.pressure.iterations).sum::<usize>(), i.p_iters);
    assert!(r.iter().all(|c| c.pressure.levels[0] == s.geom.n_cells()));
    let c = closure(r);
    println!("S1 step 1: parts over total {c:.4}");
    assert!((0.95..=1.0).contains(&c), "S1 {c}");
}

#[test]
fn k1_the_set_up_clock_holds_the_build_of_the_hierarchy() {
    let s = venturi::solver(0.40, |_| {});
    let g = &s.geom;
    let bc = pressure_bc(g, &s.u, &s.p_rgh);
    let gamma = vec![1e-5; g.mesh.n_faces()];
    let slope: Vec<f64> = (0..g.n_cells()).map(|c| -1e-9 * (c % 7) as f64).collect();
    let ctl = PressureControls {
        p_ref: (0, 0.0),
        non_orth_correctors: 0,
        solver: s.settings.pressure_solver,
        amg: true,
        linear: s.settings.linear,
    };
    let solve = || {
        let mut p = vec![0.0; g.n_cells()];
        let mut c = PressureCost::default();
        solve_pressure_src_k_cost(g, &gamma, &bc, &s.phi, &mut p, &ctl, None, Some(&slope), Some(&mut c));
        (p, c)
    };
    let ((p1, c1), (p2, c2)) = (solve(), solve());
    println!(
        "K1: set-up {:.6} s, then {:.6} s; built {} and {}",
        c1.setup, c2.setup, c1.built, c2.built
    );
    // ADR 1482 amendment 5: the second solve saves only the build of the hierarchy, which the set-up clock holds
    let saved = (c1.setup + c1.iterate) - (c2.setup + c2.iterate);
    let share = (c1.setup - c2.setup) / saved;
    println!(
        "K1b: iterations {:.6} s, then {:.6} s; saved {saved:.6} s, of it in the set-up {share:.4}",
        c1.iterate, c2.iterate
    );
    assert_eq!((c1.built, c2.built), (1, 0));
    assert!(p1.iter().zip(&p2).all(|(a, b)| a.to_bits() == b.to_bits()));
    assert!(
        saved > 0.0 && share >= 0.5,
        "K1b: {share} of the {saved} s saved is in the set-up"
    );
    assert!(c2.setup > 0.0, "K1: a set-up without time");
    assert!(c2.setup <= 0.5 * c1.setup, "K1 {} against {}", c2.setup, c1.setup);
}

#[test]
fn d1_the_opt_in_changes_no_bit() {
    let run = |on: bool| {
        let mut s = venturi::solver(0.40, |s| s.cavitation_cost = on);
        let i = s.step(venturi::DT).unwrap();
        (
            digest(&s),
            format!("{i:?}"),
            s.cav_iters,
            s.cav_disc.to_bits(),
            s.cav_costs.len(),
        )
    };
    let (off, on) = (run(false), run(true));
    println!(
        "D1: digests {:016x} and {:016x}, records {} and {}",
        off.0, on.0, off.4, on.4
    );
    assert_eq!((off.0, &off.1, off.2, off.3), (on.0, &on.1, on.2, on.3));
    assert_eq!(off.4, 0);
    assert!(on.4 > 0);
}

const PARTS: [&str; 4] = ["assembly", "set-up", "iterations", "source"];

fn coarsest(c: &CavCost) -> usize {
    c.pressure.levels.last().copied().unwrap_or(0)
}

/// Two steps with the opt-in; prints the split of both and gives the records.
fn two_steps(name: &str, mut s: VofSolver) -> (Vec<Vec<CavCost>>, VofSolver) {
    let mut all = Vec::new();
    for _ in 0..2 {
        let t = Instant::now();
        let i = s.step(venturi::DT).unwrap();
        let wall = t.elapsed().as_secs_f64();
        let r = s.cav_costs.clone();
        let p = split(&r);
        println!(
            "{name} step {}: wall {wall:.3} s, re-linearisations {} taking {:.3} s, p_iters {}, assembly {:.3}, set-up {:.3}, iterations {:.3}, source {:.3} s, digest {:016x}",
            i.step, r.len(), p[4], i.p_iters, p[0], p[1], p[2], p[3], digest(&s)
        );
        let mut n: Vec<usize> = r.iter().map(coarsest).collect();
        n.sort_unstable();
        let last: Vec<String> = (r.iter().enumerate())
            .filter(|(k, c)| !r.get(k + 1).is_some_and(|d| d.corrector == c.corrector))
            .map(|(_, c)| format!("{} at {:.3e}", c.iteration + 1, c.disc))
            .collect();
        println!(
            "{name} step {}: coarsest level {} / {} / {} (min, median, max); each corrector ends after {last:?}",
            i.step,
            n[0],
            n[n.len() / 2],
            n[n.len() - 1]
        );
        all.push(r);
    }
    (all, s)
}

/// `Amg::new` with nothing but its dense factorisation, on a tridiagonal matrix of `n` unknowns; median of 3, s.
fn dense_factorisation(n: usize) -> f64 {
    let mut t = Vec::new();
    for i in 0..n {
        t.push((i, i, 2.5));
        if i > 0 {
            t.push((i, i - 1, -1.0));
            t.push((i - 1, i, -1.0));
        }
    }
    let a = CsrMatrix::from_triplets(n, t);
    let set = AmgSettings {
        max_coarse: n,
        ..AmgSettings::default()
    };
    let mut w: Vec<f64> = (0..3)
        .map(|_| {
            let t = Instant::now();
            assert_eq!(std::hint::black_box(Amg::new(&a, set)).n_levels(), 1);
            t.elapsed().as_secs_f64()
        })
        .collect();
    w.sort_by(f64::total_cmp);
    w[1]
}

#[test]
#[ignore = "heavy record of ADR 1482 (V1, H1 to H3): two steps of ADR 1192's venturi in four settings, minutes, RAYON_NUM_THREADS=4"]
fn v1_the_part_that_makes_step_2_slow() {
    let (r, s) = two_steps("V1", venturi::solver(0.40, |s| s.cavitation_cost = true));
    let (a, b) = (split(&r[0]), split(&r[1]));
    let (na, nb) = (r[0].len() as f64, r[1].len() as f64);
    let growth = b[4] / nb - a[4] / na;
    let k = (0..4).max_by(|&i, &j| b[i].total_cmp(&b[j])).unwrap();
    let (share, of_growth) = (b[k] / b[4], (b[k] / nb - a[k] / na) / growth);
    println!(
        "V1: {} has {share:.4} of step 2 and {of_growth:.4} of the growth per re-linearisation ({:.6} to {:.6} s)",
        PARTS[k],
        a[4] / na,
        b[4] / nb
    );

    let big = sum(&r[1], |c| if coarsest(c) > 150 { c.total } else { 0.0 }) / b[4];
    println!(
        "H1: step 1 coarsest at most 150: {}; records above 150 carry {big:.4} of step 2",
        r[0].iter().all(|c| coarsest(c) <= 150)
    );
    let mut n: Vec<usize> = r[1].iter().map(coarsest).collect();
    n.sort_unstable();
    let median = n[n.len() / 2];
    let t = dense_factorisation(median);
    let dense: f64 = n.iter().map(|&m| t * (m as f64 / median as f64).powi(3)).sum();
    println!(
        "H2: dense factorisation of {median} unknowns {t:.4} s; over step 2 {dense:.3} s, {:.4} of the set-up",
        dense / b[1]
    );
    let stiff = |r: &[CavCost]| sum(r, |c| c.pressure.stiff_cells as f64) / r.len() as f64;
    println!(
        "H3: stiff cells, mean: step 1 {:.1}, step 2 {:.1}; median coarsest {median}",
        stiff(&r[0]),
        stiff(&r[1])
    );
    println!(
        "levels of the last re-linearisation: {:?}",
        r[1].last().unwrap().pressure.levels
    );

    let mut ic = venturi::solver(0.40, |s| s.amg_pressure = false);
    for _ in 0..2 {
        let t = Instant::now();
        let i = ic.step(venturi::DT).unwrap();
        println!(
            "R1 without AMG step {}: wall {:.3} s, re-linearisations {}, p_iters {}",
            i.step,
            t.elapsed().as_secs_f64(),
            ic.cav_iters,
            i.p_iters
        );
    }
    let pmax = s.p.iter().fold(0.0f64, |m, p| m.max(p.abs()));
    let dp = s.p.iter().zip(&ic.p).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    println!(
        "R1: largest difference of p {dp:.3e} Pa, {:.3e} of the largest p",
        dp / pmax
    );
    two_steps(
        "R2 per_component_rau",
        venturi::solver(0.40, |s| {
            s.cavitation_cost = true;
            s.per_component_rau = true;
        }),
    );

    for (i, r) in r.iter().enumerate() {
        let c = closure(r);
        println!("S1 step {}: parts over total {c:.4}", i + 1);
        assert!((0.95..=1.0).contains(&c), "S1 {c}");
    }
    assert!(share >= 0.5 && of_growth >= 0.5, "V1 {share} {of_growth}");
}

#[test]
#[ignore = "heavy record of ADR 1482 amendment 3 (H4, H5): two steps of ADR 1192's venturi, about 2 min"]
fn h4_h5_filling_and_cycle_work_of_the_levels() {
    let (r, s) = two_steps("H", venturi::solver(0.40, |s| s.cavitation_cost = true));
    println!("pressure solver {:?}", s.settings.pressure_solver);
    let mut per_iteration = Vec::new();
    for (i, r) in r.iter().enumerate() {
        let c = &r.iter().rev().find(|c| c.pressure.built > 0).unwrap().pressure;
        let fill: Vec<f64> = (c.levels.iter().zip(&c.nonzeros))
            .map(|(&n, &z)| z as f64 / (n * n) as f64)
            .collect();
        let most = (c.levels.iter().zip(&fill))
            .filter(|(n, _)| **n > 150)
            .fold(0.0f64, |m, (_, f)| m.max(*f));
        println!(
            "H4 step {}: levels {:?}, entries {:?}, filling {fill:.3?}, largest above 150 unknowns {most:.4}",
            i + 1,
            c.levels,
            c.nonzeros
        );
        let its = sum(r, |c| c.pressure.iterations as f64);
        let work = sum(r, |c| {
            let w: f64 = (c.pressure.nonzeros.iter().enumerate())
                .map(|(l, &z)| (z << l) as f64)
                .sum();
            w * c.pressure.iterations as f64
        });
        per_iteration.push((work / its, split(r)[2] / its));
        let idle: Vec<&CavCost> = r.iter().filter(|c| c.pressure.iterations == 0).collect();
        println!(
            "step {}: {} re-linearisations without a CG iteration, {:.3} s, {} of them built a hierarchy",
            i + 1,
            idle.len(),
            idle.iter().map(|c| c.total).sum::<f64>(),
            idle.iter().filter(|c| c.pressure.built > 0).count()
        );
    }
    let (a, b) = (per_iteration[0], per_iteration[1]);
    println!(
        "H5: per CG iteration, work {:.4e} to {:.4e}, ratio {:.1}; time {:.3e} to {:.3e} s, ratio {:.1}",
        a.0,
        b.0,
        b.0 / a.0,
        a.1,
        b.1,
        b.1 / a.1
    );
}
