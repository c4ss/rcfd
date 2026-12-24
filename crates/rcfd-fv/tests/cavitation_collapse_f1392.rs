//! ADR 1498 (F-1392): a collapsing cell that alternates between its lower bound and evaporation in the cavitation coupling, on the
//! wedge venturi of ADR 1493 without AMG. The limits are those registered in ADR 1498 before any code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{VofSettings, VofSolver};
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
    pub const RHO_L: f64 = 1000.0;
    pub const RHO_V: f64 = 0.02;
    pub const P_SAT: f64 = 2339.0;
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

const TOL: f64 = 1e-9;

fn case(collapse: bool, law: bool) -> VofSolver {
    venturi::solver(0.40, |s: &mut VofSettings| {
        s.amg_pressure = false;
        s.cavitation_cost = true;
        s.cavitation_band_law = law;
        s.cavitation_collapse_chord = collapse;
    })
}

/// Re-linearisations and last difference of each corrector.
fn ends(s: &VofSolver) -> Vec<(usize, f64)> {
    let r = s.cav_costs.chunk_by(|a, b| a.corrector == b.corrector);
    r.map(|r| (r.len(), r[r.len() - 1].disc)).collect()
}

/// One step; prints its ends and the worst cells of a corrector that misses, returns whether all correctors ended.
fn step(s: &mut VofSolver, what: &str, k: usize) -> bool {
    let t = Instant::now();
    s.step(venturi::DT).unwrap();
    println!("{what}, step {k}: {:.3} s, {:?}", t.elapsed().as_secs_f64(), ends(s));
    let mut ok = true;
    for r in s.cav_costs.chunk_by(|a, b| a.corrector == b.corrector) {
        if r.len() < 60 && r[r.len() - 1].disc <= TOL {
            continue;
        }
        ok = false;
        for c in &r[r.len().saturating_sub(3)..] {
            let mut worst = c.above.clone();
            worst.sort_by(|a, b| (b.source - b.exact).abs().total_cmp(&(a.source - a.exact).abs()));
            for x in worst.iter().take(3) {
                println!(
                    "  it {} of {} cells: cell {} alpha_v {:.6e}, p - p_sat {:.6e}, linearised {:.6e}, exact {:.6e}, lower bound {:.6e}, held {}",
                    c.iteration, c.above.len(), x.cell, x.alpha_v, x.pressure - venturi::P_SAT, x.source, x.exact, x.bounds.0, x.held
                );
            }
        }
    }
    ok
}

fn spread(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}

#[test]
fn k1_each_corrector_of_twenty_steps_ends() {
    let mut s = case(true, true);
    let missed: Vec<usize> = (1..=20).filter(|&k| !step(&mut s, "K1", k)).collect();
    assert!(missed.is_empty(), "K1: steps {missed:?}");
}

#[test]
fn k2_k3_without_the_chord_step_5_stalls_and_the_solution_is_the_same_before() {
    let (mut a, mut b) = (case(false, true), case(true, true));
    for k in 1..=4 {
        assert!(step(&mut a, "K2", k) && step(&mut b, "K3", k), "K3 step {k}");
    }
    let dp = spread(&a.p, &b.p) / a.p.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let da = spread(&a.transport.alpha.values, &b.transport.alpha.values);
    println!("K3 after step 4: p {dp:.3e} of the largest, alpha {da:.3e}");
    assert!(dp <= 1e-6 && da <= 1e-6, "K3 {dp} {da}");
    step(&mut a, "K2", 5);
    assert!(ends(&a).iter().any(|e| e.0 == 60 && e.1 > TOL), "K2");
}

#[test]
fn k4_the_pressure_of_the_collapse() {
    let cv = Cavitation {
        liquid_phase: 1,
        p_sat: venturi::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    };
    let floor = cv.alpha_floor();
    for av in [0.001, 0.01, 0.5] {
        let d = cv.collapse_pressure(av, venturi::RHO_L, venturi::DT);
        let at = |f: f64| cv.advance(av, venturi::RHO_L, venturi::P_SAT + f * d, venturi::DT);
        let (beyond, before) = (at(1.0001), at(0.99));
        println!("K4 alpha_v {av}: d_lo {d:.6e} Pa, beyond {beyond:.6e}, before {before:.6e}, nuclei {floor:.6e}");
        assert!((beyond - floor).abs() <= 1e-12 * floor, "K4 {av}");
        assert!(before - floor >= 1e-6 * (av - floor), "K4 {av}");
    }
    assert_eq!(cv.collapse_pressure(floor * 0.999, venturi::RHO_L, venturi::DT), 0.0);
}

#[test]
#[ignore = "record of ADR 1498: 20 steps with the chord alone"]
fn recorded_the_chord_alone() {
    let mut s = case(true, false);
    for k in 1..=20 {
        step(&mut s, "chord alone", k);
    }
}

/// The venturi of ADR 0056 (its check N5), as in `cavitating_venturi.rs`.
mod plane {
    use rcfd_fv::cavitation::Cavitation;
    use rcfd_fv::vof::{VofSettings, VofSolver};
    use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField, ZeroGradient};
    use rcfd_mesh::gen::{box_2d, warp};
    use std::sync::Arc;

    const NX: usize = 80;
    const NY: usize = 20;
    const L: f64 = 0.2;
    const H: f64 = 0.02;
    pub const RHO_L: f64 = 1000.0;
    pub const RHO_V: f64 = 0.02;
    pub const P_SAT: f64 = 2339.0;
    const P_OUT: f64 = 9000.0;
    const U_IN: f64 = 2.5;

    fn height(x: f64) -> f64 {
        let blend = |a: f64, b: f64| 0.5 * (1.0 - (std::f64::consts::PI * ((x - a) / (b - a)).clamp(0.0, 1.0)).cos());
        // 0.02 at the inlet, 0.01 in the throat, 0.02 at the outlet
        H - 0.01 * blend(0.05, 0.09) + 0.01 * blend(0.11, 0.19)
    }

    pub fn solver(cav: Option<Cavitation>, set: impl Fn(&mut VofSettings)) -> VofSolver {
        let mesh = box_2d(NX, NY, L, H, false, false).unwrap();
        let mesh = Arc::new(warp(&mesh, |p| [p[0], p[1] * height(p[0]) / H, p[2]]).unwrap());
        let geom = Arc::new(FvGeometry::new(mesh).unwrap());
        let mut u = VectorField::uniform("U", &geom, [U_IN, 0.0, 0.0]);
        u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([U_IN, 0.0, 0.0])))
            .unwrap();
        for p in ["ymin", "ymax"] {
            u.set_bc(&geom, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        }
        u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
        let mut p_rgh = ScalarField::uniform("p_rgh", &geom, P_OUT);
        p_rgh
            .set_bc(&geom, "xmax", Box::new(FixedValue::scalar(P_OUT)))
            .unwrap();
        let alpha = ScalarField::uniform("alpha", &geom, 1.0);
        let mut s = VofSettings::new([RHO_L, RHO_V], [1e-3, 1e-5]);
        s.n_correctors = 3;
        s.cavitation = cav;
        set(&mut s);
        VofSolver::new(geom, u, p_rgh, alpha, s).unwrap()
    }
}

/// 6000 steps of 5e-5 s of ADR 0056's venturi: the worst global volume balance after step 10 as its check N5 has it.
fn n5(collapse: bool, law: bool) {
    let cv = Cavitation {
        liquid_phase: 1,
        p_sat: plane::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    };
    let mut s = plane::solver(Some(cv), |s| {
        s.cavitation_collapse_chord = collapse;
        s.cavitation_band_law = law;
    });
    let g = s.geom.clone();
    let inlet: Vec<usize> = g.mesh.patch("xmin").unwrap().faces().collect();
    let (mut worst, mut above, mut signs, mut relinearised) = ((0.0f64, 0, 0.0), 0, 0, 0);
    let mut most = (0.0f64, 0);
    let t = Instant::now();
    for k in 1..=6000 {
        let info = s.step(5e-5).unwrap();
        relinearised += s.cav_iters;
        above += usize::from(s.cav_disc > TOL);
        if s.cav_disc > most.0 {
            most = (s.cav_disc, k);
        }
        let wrong = |(&m, &p): &(&f64, &f64)| (m > 0.0 && p >= plane::P_SAT) || (m < 0.0 && p <= plane::P_SAT);
        signs += s.mdot.iter().zip(&s.p).filter(wrong).count();
        if k > 10 {
            let faces = (g.n_internal..g.mesh.n_faces()).filter(|&f| !g.empty[f]);
            let net: f64 = faces.map(|f| s.phi[f]).sum();
            let inflow = inlet.iter().map(|&f| s.phi[f]).sum::<f64>().abs();
            let e = (net - info.volume_source).abs() / inflow;
            if e > worst.0 {
                worst = (e, k, s.cav_disc);
            }
        }
    }
    println!(
        "N5 chord {collapse}, law {law}: worst balance {:.3e} at step {} (difference {:.3e}), limit 1e-6; {above} of 6000 steps above 1e-9, largest {:.3e} at step {}; {signs} wrong signs; {relinearised} re-linearisations, {:.1} s",
        worst.0, worst.1, worst.2, most.0, most.1, t.elapsed().as_secs_f64()
    );
    assert!(s.p.iter().all(|p| p.is_finite()));
}

#[test]
#[ignore = "record of ADR 1498 K5: N5 of ADR 0056 with both switches, minutes"]
fn k5_n5_with_both() {
    n5(true, true);
}

#[test]
#[ignore = "record of ADR 1498: N5 of ADR 0056 with neither switch and with each alone, minutes each"]
fn recorded_n5_with_the_other_switches() {
    n5(false, false);
    n5(false, true);
    n5(true, false);
}
