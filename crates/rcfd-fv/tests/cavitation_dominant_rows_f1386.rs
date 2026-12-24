//! ADR 1492 (F-1386): the pressure hierarchy leaves out the cells whose cavitation slope outweighs their connections, on the
//! wedge venturi of ADR 1192 as ADR 1482 (F-1227) runs it. The limits are those registered in ADR 1492 before any code.

use rcfd_fv::vof::{CavCost, VofSettings, VofSolver};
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

const THREADS: [usize; 5] = [1, 2, 3, 4, 16];

/// ADR 1482's run with the rows left out.
fn out(s: &mut VofSettings) {
    s.linear.amg_dominant_rows_out = true;
}

struct Run {
    digests: Vec<u64>,
    /// Wall time of each step, s.
    wall: Vec<f64>,
    /// Records of each step, with `cavitation_cost`.
    costs: Vec<Vec<CavCost>>,
    s: VofSolver,
}

fn two_steps(set: impl Fn(&mut VofSettings)) -> Run {
    let mut s = venturi::solver(0.40, set);
    let (mut digests, mut wall, mut costs) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..2 {
        let t = Instant::now();
        s.step(venturi::DT).unwrap();
        wall.push(t.elapsed().as_secs_f64());
        digests.push(digest(&s));
        costs.push(s.cav_costs.clone());
    }
    Run {
        digests,
        wall,
        costs,
        s,
    }
}

#[test]
fn v2_v3_the_levels_stay_sparse_and_the_pressure_is_that_without_amg() {
    let on = two_steps(|s| {
        out(s);
        s.cavitation_cost = true;
    });
    let mut most = 0.0f64;
    for (i, r) in on.costs.iter().enumerate() {
        let entries = |c: &CavCost| c.pressure.nonzeros.iter().sum::<usize>() as f64 / c.pressure.nonzeros[0] as f64;
        let worst = r.iter().max_by(|a, b| entries(a).total_cmp(&entries(b))).unwrap();
        let sum = |f: fn(&CavCost) -> f64| r.iter().map(f).sum::<f64>();
        println!(
            "V2 step {}: {} re-linearisations, most entries {:.3} times the first level, levels {:?}, entries {:?}; CG {}, assembly {:.3}, set-up {:.3}, iterations {:.3}, source {:.3} s of {:.3}",
            i + 1,
            r.len(),
            entries(worst),
            worst.pressure.levels,
            worst.pressure.nonzeros,
            sum(|c| c.pressure.iterations as f64),
            sum(|c| c.pressure.assembly),
            sum(|c| c.pressure.setup),
            sum(|c| c.pressure.iterate),
            sum(|c| c.source),
            sum(|c| c.total),
        );
        most = most.max(entries(worst));
    }
    let none = two_steps(|s| s.amg_pressure = false);
    let p_max = none.s.p.iter().fold(0.0f64, |m, p| m.max(p.abs()));
    let dp = (on.s.p.iter().zip(&none.s.p)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    println!(
        "V3: largest difference of p {dp:.3e} Pa, {:.3e} of the largest p",
        dp / p_max
    );
    println!(
        "step 2: {:.3} s with the option, {:.3} s without AMG",
        on.wall[1], none.wall[1]
    );
    assert!(most <= 3.0, "V2 {most}");
    assert!(dp <= 1e-8 * p_max, "V3 {}", dp / p_max);
}

#[test]
fn b1_the_run_has_the_same_bits_on_any_number_of_threads() {
    let all = THREADS.map(|n| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(n).build().unwrap();
        let d = pool.install(|| two_steps(out).digests);
        println!("B1: {n} threads {d:016x?}");
        d
    });
    assert!(all.iter().all(|d| *d == all[0]), "B1");
}

#[test]
#[ignore = "timing of ADR 1492 (V1), for a hosted runner with RAYON_NUM_THREADS=4"]
fn v1_step_2_takes_at_most_twice_the_time_without_amg() {
    let (mut on, mut none) = (Vec::new(), Vec::new());
    for k in 0..5 {
        for amg in if k % 2 == 0 { [true, false] } else { [false, true] } {
            let r = two_steps(|s| {
                out(s);
                s.amg_pressure = amg;
            });
            if amg { &mut on } else { &mut none }.push(r.wall[1]);
        }
    }
    println!("V1: with the option {on:.4?}, without AMG {none:.4?}");
    on.sort_by(f64::total_cmp);
    none.sort_by(f64::total_cmp);
    println!("V1 RESULT {:.4}", on[2] / none[2]);
    assert!(on[2] <= 2.0 * none[2], "V1 {}", on[2] / none[2]);
}
