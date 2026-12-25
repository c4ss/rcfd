//! ADR 1526 (F-1417): the volume balance of a cavitating run whose coupling is closed, on the venturi of ADR 0056. The limits are
//! those registered in ADR 1526 before any code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{VofSettings, VofSolver};
use std::time::Instant;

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

    pub fn solver(cav: Option<Cavitation>, inlet_factor: f64, set: impl Fn(&mut VofSettings)) -> VofSolver {
        let mesh = box_2d(NX, NY, L, H, false, false).unwrap();
        let mesh = Arc::new(warp(&mesh, |p| [p[0], p[1] * height(p[0]) / H, p[2]]).unwrap());
        let geom = Arc::new(FvGeometry::new(mesh).unwrap());
        let mut u = VectorField::uniform("U", &geom, [U_IN * inlet_factor, 0.0, 0.0]);
        u.set_bc(
            &geom,
            "xmin",
            Box::new(FixedValue::vector([U_IN * inlet_factor, 0.0, 0.0])),
        )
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

fn case(inlet_factor: f64, set: impl Fn(&mut VofSettings)) -> VofSolver {
    let cv = Cavitation {
        liquid_phase: 1,
        p_sat: plane::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    };
    plane::solver(Some(cv), inlet_factor, set)
}

/// One step: the global volume balance over the inflow as check N5 of ADR 0056 has it, and the excess in the flux over the same.
fn balance(s: &mut VofSolver, dt: f64) -> (f64, f64) {
    let info = s.step(dt).unwrap();
    let g = s.geom.clone();
    let faces = (g.n_internal..g.mesh.n_faces()).filter(|&f| !g.empty[f]);
    let net: f64 = faces.map(|f| s.phi[f]).sum();
    let inlet = g.mesh.patch("xmin").unwrap().faces();
    let inflow = inlet.map(|f| s.phi[f]).sum::<f64>().abs();
    ((net - info.volume_source).abs() / inflow, s.cav_excess.abs() / inflow)
}

/// K3: a duct of liquid with one cavity cell that a high outlet pressure closes in one step, one corrector a step (ADR 1526,
/// amendment 3). Returns the worst balance of 5 steps, over the steps whose coupling is closed and over all.
fn closing_duct(flux_law: bool) -> (f64, f64) {
    use rcfd_fv::{FixedValue, FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
    let geom = std::sync::Arc::new(rcfd_mesh::gen::box_2d(20, 1, 1.0, 0.05, false, false).unwrap());
    let geom = std::sync::Arc::new(FvGeometry::new(geom).unwrap());
    let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    for p in ["ymin", "ymax"] {
        u.set_bc(&geom, p, Box::new(Symmetry)).unwrap();
    }
    let cavity = 18;
    let mut p = ScalarField::uniform("p_rgh", &geom, plane::P_SAT + 1e4);
    p.values[cavity] = plane::P_SAT - 100.0;
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(plane::P_SAT + 2e4)))
        .unwrap();
    let mut alpha = ScalarField::uniform("alpha", &geom, 1.0);
    alpha.values[cavity] = 0.999;
    let mut set = VofSettings::new([1000.0, 0.02], [1e-3, 1e-5]);
    set.n_correctors = 1;
    set.cavitation = Some(Cavitation {
        liquid_phase: 1,
        p_sat: plane::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    });
    set.cavitation_band_law = true;
    set.cavitation_collapse_chord = true;
    set.cavitation_flux_law = flux_law;
    let mut s = VofSolver::new(geom, u, p, alpha, set).unwrap();
    let (mut closed, mut all) = (0.0f64, 0.0f64);
    for k in 1..=5 {
        let (b, e) = balance(&mut s, 1e-3);
        println!(
            "K3 flux law {flux_law}, step {k}: balance {b:.3e}, from the excess {e:.3e}, coupling {:.3e}, {} re-linearisations",
            s.cav_disc, s.cav_iters
        );
        all = all.max(b);
        if s.cav_disc <= 1e-9 {
            closed = closed.max(b);
        }
    }
    (closed, all)
}

#[test]
fn k3_a_closed_coupling_has_a_closed_balance() {
    let (closed, _) = closing_duct(false);
    let (_, all) = closing_duct(true);
    println!("K3: without the switch {closed:.3e}, with it {all:.3e}");
    assert!(closed > 1e-5, "the case does not land beyond the bound: {closed:e}");
    assert!(all <= 1e-6, "{all:e}");
}

#[test]
#[ignore = "E1 and E2 of ADR 1526: three steps far into runs of ADR 1498, many minutes"]
fn e1_e2_the_excess_in_the_flux_is_the_balance() {
    let mut missed = Vec::new();
    for (what, chord, dt, change, step, known) in [
        ("P1", true, 2.5e-5, 0.0, 3604, 8.907e-4),
        ("P2", true, 5e-5, 1e-7, 1693, 9.240e-4),
        ("P3", false, 5e-5, 1e-5, 1934, 1.530e-3),
    ] {
        for arm in ["B0", "B1", "B2"] {
            let mut s = case(1.0 + change, |s| {
                s.cavitation_band_law = true;
                s.cavitation_collapse_chord = chord;
            });
            for _ in 1..step {
                s.step(dt).unwrap();
            }
            match arm {
                "B1" => s.settings.pressure_solver.tol_rel = 1e-14,
                "B2" => s.settings.cavitation_flux_law = true,
                _ => {}
            }
            let (b, e) = balance(&mut s, dt);
            println!("{arm} {what}, step {step}: balance {b:.6e}, from the excess {e:.6e}, relative difference {:.3e}; coupling {:.3e}, {} re-linearisations", (b - e).abs() / b, s.cav_disc, s.cav_iters);
            let met = match arm {
                "B0" => (b / known - 1.0).abs() <= 1e-3 && (b - e).abs() <= 1e-3 * b,
                "B1" => (b / known - 1.0).abs() <= 1e-2,
                _ => b <= 1e-6,
            };
            if !met {
                missed.push(format!("{arm} {what}"));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// ADR 0056's venturi to 0.30 s with steps of `dt`: the worst balance after step 10. `open_inflow` as in ADR 1525.
fn n5(chord: bool, dt: f64, open_inflow: Option<f64>) -> f64 {
    let mut s = case(1.0, |s| {
        s.cavitation_band_law = true;
        s.cavitation_collapse_chord = chord;
        s.cavitation_flux_law = true;
        s.open_inflow_alpha = open_inflow;
    });
    let steps = (0.30 / dt).round() as usize;
    let (mut worst, mut above, mut signs, mut solves) = ((0.0f64, 0, 0.0, 0.0), 0, 0, 0);
    let t = Instant::now();
    for k in 1..=steps {
        let (b, e) = balance(&mut s, dt);
        solves += s.cav_iters;
        above += usize::from(s.cav_disc > 1e-9);
        let wrong = |(&m, &p): &(&f64, &f64)| (m > 0.0 && p >= plane::P_SAT) || (m < 0.0 && p <= plane::P_SAT);
        signs += s.mdot.iter().zip(&s.p).filter(wrong).count();
        if b > 1e-6 {
            println!(
                "  step {k}: balance {b:.3e}, from the excess {e:.3e}, coupling {:.3e}, {} re-linearisations",
                s.cav_disc, s.cav_iters
            );
        }
        if k > 10 && b > worst.0 {
            worst = (b, k, e, s.cav_disc);
        }
    }
    println!(
        "N5 with the flux law, chord {chord}, dt {dt:.1e}, inflow {open_inflow:?}: worst balance {:.3e} at step {} (from the excess {:.3e}, coupling {:.3e}), limit 1e-6; {above} of {steps} steps above 1e-9; {signs} wrong signs; {solves} re-linearisations, {:.1} s",
        worst.0, worst.1, worst.2, worst.3, t.elapsed().as_secs_f64()
    );
    worst.0
}

#[test]
#[ignore = "K1 of ADR 1526: check N5 of ADR 0056 at half its time step, minutes"]
fn k1_n5_with_the_flux_law() {
    let worst = n5(true, 2.5e-5, None);
    assert!(worst <= 1e-6, "K1 {worst}");
}

#[test]
#[ignore = "K1b of ADR 1526: check N5 of ADR 0056 at its own time step, minutes"]
fn k1b_n5_at_its_own_time_step() {
    let worst = n5(true, 5e-5, Some(1.0));
    assert!(worst <= 1e-6, "K1b {worst}");
}

#[test]
#[ignore = "record of ADR 1526: the same without the chord, minutes"]
fn recorded_n5_without_the_chord() {
    n5(false, 2.5e-5, None);
}

/// Where a short run first closes its coupling with a balance above 1e-5: candidates for K3.
#[test]
#[ignore = "record of ADR 1526: the first steps with an open balance, for the case of K3"]
fn recorded_first_steps_with_an_open_balance() {
    for (chord, law, dt) in [(false, false, 5e-5), (true, true, 5e-5), (true, true, 2.5e-5)] {
        let mut s = case(1.0, |s| {
            s.cavitation_band_law = law;
            s.cavitation_collapse_chord = chord;
        });
        let mut found = 0;
        for k in 1..=(0.07 / dt) as usize {
            let (b, e) = balance(&mut s, dt);
            if b > 1e-6 && found < 12 {
                found += 1;
                println!("first: chord {chord}, law {law}, dt {dt:.1e}, step {k}: balance {b:.3e}, from the excess {e:.3e}, coupling {:.3e}", s.cav_disc);
            }
        }
    }
}
