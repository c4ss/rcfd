//! ADR 1493 (F-1387): why each corrector of the cavitation coupling ends at its cap of 60 on the wedge venturi of ADR 1192 (the
//! case of ADR 1482, without AMG). The limits are those registered in ADR 1493 before any code.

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
const BAND: f64 = 1e-3;
const N0: f64 = 1e11;
const R0: f64 = 1e-5;

/// The case with the records and without AMG, `steps` steps taken.
fn run(steps: usize, set: impl Fn(&mut VofSettings)) -> VofSolver {
    let mut s = venturi::solver(0.40, |s| {
        s.amg_pressure = false;
        s.cavitation_cost = true;
        set(s);
    });
    for _ in 0..steps {
        s.step(venturi::DT).unwrap();
    }
    s
}

/// The records of each corrector.
fn correctors(s: &VofSolver) -> Vec<&[CavCost]> {
    s.cav_costs.chunk_by(|a, b| a.corrector == b.corrector).collect()
}

/// Re-linearisations and last difference of each corrector.
fn ends(s: &VofSolver) -> Vec<(usize, f64)> {
    correctors(s).iter().map(|r| (r.len(), r[r.len() - 1].disc)).collect()
}

fn largest(s: &VofSolver) -> f64 {
    ends(s).iter().fold(0.0, |m, e| m.max(e.1))
}

fn alpha_of(r: f64) -> f64 {
    let x = N0 * 4.0 / 3.0 * std::f64::consts::PI * r.powi(3);
    x / (1.0 + x)
}

/// Vapour-fraction change of the volume source in one step at the distance `d` from saturation, by the radius update alone.
fn change(alpha_v: f64, d: f64) -> f64 {
    let r = (3.0 * alpha_v / (4.0 * std::f64::consts::PI * N0 * (1.0 - alpha_v))).cbrt();
    let dr = (2.0 * d.abs() / (3.0 * venturi::RHO_L)).sqrt() * venturi::DT;
    let new = if d < 0.0 { r + dr } else { (r - dr).max(R0.min(r)) };
    let rho_m = alpha_v * venturi::RHO_V + (1.0 - alpha_v) * venturi::RHO_L;
    (venturi::RHO_L - venturi::RHO_V) / rho_m * (alpha_of(new) - alpha_of(r))
}

/// Largest difference between the square root and the line in a band, at the nuclei: a quarter of the change at its edge.
fn quarter(band: f64) -> f64 {
    change(alpha_of(R0), -band) / 4.0
}

#[test]
fn c1_c2_c3_the_cells_at_rest_in_the_band_keep_the_difference() {
    let s = run(2, |_| {});
    println!(
        "C1: re-linearisations and last difference {:?}; A/4 {:.4e}",
        ends(&s),
        quarter(BAND)
    );
    for (k, r) in correctors(&s).iter().enumerate() {
        let last = &r[r.len() - 1];
        assert_eq!(r.len(), 60, "C1");
        assert!(last.disc > TOL, "C1");
        let inside = |c: &&rcfd_fv::vof::CavCell| !c.held && (c.pressure - venturi::P_SAT).abs() < BAND;
        let n = last.above.iter().filter(inside).count();
        println!(
            "C1 corrector {k}: {} cells above the tolerance, {n} of them in the band and free",
            last.above.len()
        );
        let mut worst = last.above.clone();
        worst.sort_by(|a, b| (b.source - b.exact).abs().total_cmp(&(a.source - a.exact).abs()));
        for c in worst.iter().take(5) {
            println!(
                "  cell {} (column {}, row {}): alpha_v {:.6e}, p - p_sat {:.6e} Pa, linearised {:.6e}, exact {:.6e}, bounds {:.3e} to {:.3e}",
                c.cell, c.cell % 345, c.cell / 345, c.alpha_v, c.pressure - venturi::P_SAT, c.source, c.exact, c.bounds.0, c.bounds.1
            );
        }
        let off = last.above.iter().fold(0.0f64, |m, c| {
            let d = c.pressure - venturi::P_SAT;
            let line = change(c.alpha_v, BAND.copysign(d)) * d.abs() / BAND;
            let form = (line - change(c.alpha_v, d)).abs();
            m.max(((c.source - c.exact).abs() - form).abs() / form)
        });
        let tail = &r[r.len() - 10..];
        let (lo, hi) = tail
            .iter()
            .fold((f64::INFINITY, 0.0f64), |(a, b), c| (a.min(c.disc), b.max(c.disc)));
        println!("C2 corrector {k}: largest relative difference to the closed form {off:.3e}");
        println!("C3 corrector {k}: spread over the last 10 {:.3e}", (hi - lo) / hi);
        assert!(!last.above.is_empty() && n == last.above.len(), "C1");
        assert!(off <= 1e-6, "C2 {off}");
        assert!((hi - lo) / hi <= 1e-6, "C3");
    }
}

#[test]
fn c4_the_difference_follows_the_width_of_the_band() {
    for band in [1e-4, 1e-5, 1e-6] {
        let s = run(2, |s| s.cavitation_band = band);
        let q = largest(&s) / quarter(band);
        println!("C4 band {band:.0e} Pa: {:?}, largest over A/4 {q:.4}", ends(&s));
        assert!((0.5..=1.01).contains(&q), "C4 {band} {q}");
    }
}

#[test]
fn c5_with_the_law_of_the_band_each_corrector_ends() {
    let s = run(2, |s| s.cavitation_band_law = true);
    println!("C5: re-linearisations and last difference {:?}", ends(&s));
    assert_eq!(ends(&s).len(), 3);
    assert!(ends(&s).iter().all(|e| e.0 < 60 && e.1 <= TOL), "C5");
}

#[test]
fn far_from_the_band_the_comparison_is_the_exact_law() {
    let (a, b) = (run(1, |_| {}), run(1, |s| s.cavitation_band_law = true));
    println!(
        "first difference {:.6e} and {:.6e}",
        a.cav_costs[0].disc, b.cav_costs[0].disc
    );
    assert!(a.cav_costs[0].disc > TOL);
    assert_eq!(a.cav_costs[0].disc.to_bits(), b.cav_costs[0].disc.to_bits());
}

fn spread(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}

#[test]
#[ignore = "record of ADR 1493: the switches that should change nothing, the smallest bands and 20 steps"]
fn recorded_switches_and_twenty_steps() {
    let s = run(2, |_| {});
    println!("default: {:?}", ends(&s));
    println!(
        "tol_rel 1e-14: {:?}",
        ends(&run(2, |s| s.pressure_solver.tol_rel = 1e-14))
    );
    for band in [1e-7, 1e-8] {
        println!(
            "band {band:.0e}: {:?}, A/4 {:.3e}",
            ends(&run(2, |s| s.cavitation_band = band)),
            quarter(band)
        );
    }
    let b = run(2, |s| s.cavitation_band_law = true);
    println!(
        "switch B against the default after step 2: p {:.3e} Pa, alpha {:.3e}",
        spread(&s.p, &b.p),
        spread(&s.transport.alpha.values, &b.transport.alpha.values)
    );
    let steps = |law: bool| {
        let mut s = run(0, |s| s.cavitation_band_law = law);
        for _ in 0..20 {
            let t = Instant::now();
            let i = s.step(venturi::DT);
            println!(
                "switch B {law}, step: {:?}, {:.3} s, {:?}",
                i.map(|i| i.step),
                t.elapsed().as_secs_f64(),
                ends(&s)
            );
        }
        s
    };
    let (a, b) = (steps(false), steps(true));
    println!(
        "after 20 steps: alpha {:.3e}, p {:.3e} Pa",
        spread(&a.transport.alpha.values, &b.transport.alpha.values),
        spread(&a.p, &b.p)
    );
}

#[test]
#[ignore = "record of ADR 1493 amendment 1 (G1): the cells of the stall at steps 5 and 15, and 20 steps with a band of 1e-7 Pa"]
fn g1_the_second_stall_and_the_narrow_band() {
    let mut s = run(0, |s| s.cavitation_band_law = true);
    for step in 1..=15 {
        s.step(venturi::DT).unwrap();
        if step != 5 && step != 15 {
            continue;
        }
        let r = *correctors(&s).last().unwrap();
        for c in &r[r.len() - 4..] {
            println!(
                "G1 step {step}, re-linearisation {}: difference {:.3e}, {} cells",
                c.iteration,
                c.disc,
                c.above.len()
            );
            let mut worst = c.above.clone();
            worst.sort_by(|a, b| (b.source - b.exact).abs().total_cmp(&(a.source - a.exact).abs()));
            println!("  held among them {}", worst.iter().filter(|x| x.held).count());
            for x in worst.iter().take(4) {
                println!(
                    "  cell {} (column {}, row {}): alpha_v {:.6e}, p - p_sat {:.6e} Pa, linearised {:.6e}, exact {:.6e}, bounds {:.6e} to {:.3e}, held {}",
                    x.cell, x.cell % 345, x.cell / 345, x.alpha_v, x.pressure - venturi::P_SAT, x.source, x.exact, x.bounds.0, x.bounds.1, x.held
                );
            }
        }
    }
    let mut s = run(0, |s| s.cavitation_band = 1e-7);
    for step in 1..=20 {
        s.step(venturi::DT).unwrap();
        println!("band 1e-7, step {step}: {:?}", ends(&s));
    }
}
