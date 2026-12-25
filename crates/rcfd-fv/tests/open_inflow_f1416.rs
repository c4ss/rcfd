//! ADR 1525 (F-1416): what flows in through an open boundary, `VofSettings::open_inflow_alpha`, in a duct and on the venturi of ADR
//! 0056 whose cavity reaches the outlet. The limits are those registered in ADR 1525 before the code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

/// A duct of 20 cells full of phase 2, velocity `u` fixed at its left end, open at the right one. Returns the volume of phase 1
/// after 20 steps over the volume that flowed in.
fn duct(u: f64, inflow: Option<f64>, fixed_alpha: Option<f64>) -> f64 {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(20, 1, 1.0, 0.05, false, false).unwrap())).unwrap());
    let mut vel = VectorField::uniform("U", &geom, [u, 0.0, 0.0]);
    vel.set_bc(&geom, "xmin", Box::new(FixedValue::vector([u, 0.0, 0.0])))
        .unwrap();
    vel.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    for p in ["ymin", "ymax"] {
        vel.set_bc(&geom, p, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p_rgh", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut alpha = ScalarField::uniform("alpha", &geom, 0.0);
    if let Some(a) = fixed_alpha {
        alpha.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(a))).unwrap();
    }
    let mut set = VofSettings::new([1000.0, 1.0], [1e-3, 1e-5]);
    set.open_inflow_alpha = inflow;
    // the duct is 1 m long: its volume is its cross-section times 1 m
    let area = geom.mesh.total_volume();
    let mut s = VofSolver::new(geom, vel, p, alpha, set).unwrap();
    let dt = 0.25 * 0.05;
    for _ in 0..20 {
        s.step(dt).unwrap();
    }
    s.transport.phase_volume() / (area * u.abs() * 20.0 * dt)
}

#[test]
fn k3_what_flows_in_through_an_open_boundary() {
    for (what, u, inflow, fixed, want) in [
        ("backflow, default", -1.0, None, None, 0.0),
        ("backflow, switch at 1", -1.0, Some(1.0), None, 1.0),
        ("backflow, fixed fraction 0.3", -1.0, Some(1.0), Some(0.3), 0.3),
        ("in through the inlet", 1.0, Some(1.0), None, 0.0),
    ] {
        let got = duct(u, inflow, fixed);
        println!("K3 {what}: {got:.12}, exact {want}");
        assert!((got - want).abs() <= 1e-9, "K3 {what}: {got}");
    }
}

#[test]
#[should_panic(expected = "open_inflow_alpha")]
fn k3_a_fraction_above_one_is_an_error() {
    duct(-1.0, Some(1.5), None);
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

/// ADR 0056's venturi, 6000 steps of 5e-5 s, liquid flowing in at the outlet. Returns whether it finished at or below 50 m/s.
fn k1(chord: bool, change: f64) -> bool {
    let cv = Cavitation {
        liquid_phase: 1,
        p_sat: plane::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    };
    let mut s = plane::solver(Some(cv), 1.0 + change, |s| {
        s.cavitation_band_law = true;
        s.cavitation_collapse_chord = chord;
        s.open_inflow_alpha = Some(1.0);
    });
    let what = format!("K1 chord {chord}, inlet {change:+.0e}");
    let g = s.geom.clone();
    let mut worst = (0.0f64, 0, 0.0);
    let (mut fastest, mut courant, mut vapour) = ((0.0f64, 0), 0.0f64, (0.0f64, 0));
    let (mut above, mut signs) = (0, 0);
    for k in 1..=6000 {
        let info = match s.step(5e-5) {
            Ok(i) => i,
            Err(e) => {
                println!(
                    "{what}: LOST at step {k}: {e:?}; fastest {:.1} m/s at {}",
                    fastest.0, fastest.1
                );
                return false;
            }
        };
        let speed =
            s.u.values
                .iter()
                .map(|v| v[0].hypot(v[1]))
                .fold(0.0f64, |m, v| if v <= m { m } else { v });
        if speed > fastest.0 || speed.is_nan() {
            fastest = (speed, k);
        }
        courant = courant.max(info.courant);
        above += usize::from(s.cav_disc > 1e-9);
        let v = g.mesh.total_volume() - s.transport.phase_volume();
        if v > vapour.0 {
            vapour = (v, k);
        }
        let wrong = |(&m, &p): &(&f64, &f64)| (m > 0.0 && p >= plane::P_SAT) || (m < 0.0 && p <= plane::P_SAT);
        signs += s.mdot.iter().zip(&s.p).filter(wrong).count();
        let net: f64 = (g.n_internal..g.mesh.n_faces())
            .filter(|&f| !g.empty[f])
            .map(|f| s.phi[f])
            .sum();
        let inflow = g
            .mesh
            .patch("xmin")
            .unwrap()
            .faces()
            .map(|f| s.phi[f])
            .sum::<f64>()
            .abs();
        let b = (net - info.volume_source).abs() / inflow;
        if k > 10 && b > worst.0 {
            worst = (b, k, s.cav_disc);
        }
    }
    println!(
        "{what}: finished; fastest {:.2} m/s at step {}, Courant {courant:.3}; worst balance {:.3e} at step {} (coupling {:.1e}); {above} steps above 1e-9, {signs} wrong signs; most vapour {:.4e} m^3 at step {}, at the end {:.4e}",
        fastest.0, fastest.1, worst.0, worst.1, worst.2, vapour.0, vapour.1, g.mesh.total_volume() - s.transport.phase_volume()
    );
    fastest.0 <= 50.0
}

#[test]
#[ignore = "K1 of ADR 1525: eight runs of the venturi of ADR 0056, many minutes"]
fn k1_the_runs_finish_with_liquid_at_the_outlet() {
    let mut lost = Vec::new();
    for chord in [false, true] {
        for change in [0.0, 1e-9, 1e-7, 1e-5] {
            if !k1(chord, change) {
                lost.push((chord, change));
            }
        }
    }
    assert!(lost.is_empty(), "K1 {lost:?}");
}
