//! ADR 1542 (F-1425): the mass imbalance that the momentum equation of a cavitating cell carries, `rhobar div phi` with `rhobar` the
//! mean density at the starts of the sub-steps of the phase fraction. The limits are those registered in ADR 1542 before any code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{AlphaTransport, VofSolver};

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

fn cavitation() -> Cavitation {
    Cavitation {
        liquid_phase: 1,
        p_sat: plane::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    }
}

/// The four runs of ADR 1525 that were lost: name, chord, relative change of the inlet speed, last step before the change.
const STARTS: [(&str, bool, f64, usize); 4] = [
    ("R1", true, 0.0, 1480),
    ("R2", false, 1e-9, 1485),
    ("R3", true, 1e-9, 1480),
    ("R4", true, 1e-5, 1470),
];

fn start(chord: bool, change: f64, steps: usize) -> VofSolver {
    let mut s = plane::solver(Some(cavitation()), 1.0 + change, |s| {
        s.cavitation_band_law = true;
        s.cavitation_collapse_chord = chord;
    });
    for _ in 0..steps {
        s.step(5e-5).unwrap();
    }
    s
}

/// The net flux of `flux` out of each cell.
fn net(s: &VofSolver, flux: &[f64]) -> Vec<f64> {
    let (g, mut out) = (&s.geom, vec![0.0; s.geom.n_cells()]);
    for f in (0..g.mesh.n_faces()).filter(|&f| !g.empty[f]) {
        out[g.mesh.owner()[f]] += flux[f];
        if f < g.n_internal {
            out[g.mesh.neighbour()[f]] -= flux[f];
        }
    }
    out
}

/// The transport of the next step of `s`, repeated from outside: the number of sub-steps, and of each cell the imbalance from its
/// parts, `rho_0 D` and `rhobar D`, kg/s.
fn imbalance(s: &VofSolver, dt: f64) -> (usize, Vec<[f64; 3]>) {
    let new = || {
        let tr = &s.transport;
        let mut t = AlphaTransport::new(s.geom.clone(), tr.alpha.clone(), tr.c_alpha, tr.courant_max);
        t.advective = true;
        t
    };
    let (mut whole, mut parts) = (new(), new());
    let info = whole.advance(&s.phi, dt).unwrap();
    let mut mean = vec![0.0; s.geom.n_cells()];
    // one call per sub-step; the large Courant limit keeps each call at one
    parts.courant_max = 1e9;
    for _ in 0..info.n_sub {
        for (m, a) in mean.iter_mut().zip(&parts.alpha.values) {
            *m += a / info.n_sub as f64;
        }
        assert_eq!(parts.advance(&s.phi, dt / info.n_sub as f64).unwrap().n_sub, 1);
    }
    let [r1, r2] = s.settings.rho;
    let rho = |a: f64| r2 + (r1 - r2) * a;
    let rho_phi: Vec<f64> = (s.phi.iter().zip(&info.alpha_phi))
        .map(|(p, a)| r2 * p + (r1 - r2) * a)
        .collect();
    let (mass, volume) = (net(s, &rho_phi), net(s, &s.phi));
    let vol = s.geom.mesh.cell_volumes();
    let rows = (0..mean.len()).map(|c| {
        let (a0, a1) = (s.transport.alpha.values[c], whole.alpha.values[c]);
        [
            (rho(a1) - rho(a0)) * vol[c] / dt + mass[c],
            rho(a0) * volume[c],
            rho(mean[c]) * volume[c],
        ]
    });
    (info.n_sub, rows.collect())
}

/// The largest difference of column 0 and column `k` over the largest value of column `k`.
fn off(rows: &[[f64; 3]], k: usize) -> f64 {
    let top = rows.iter().fold(0.0f64, |m, r| m.max(r[k].abs()));
    rows.iter().fold(0.0f64, |m, r| m.max((r[0] - r[k]).abs())) / top
}

#[test]
#[ignore = "E1 and E2 of ADR 1542: four starting states of ADR 1525, minutes"]
fn e1_e2_the_imbalance_is_the_mean_density_times_the_divergence() {
    let mut missed = Vec::new();
    for ((run, chord, change, steps), d2b) in STARTS.into_iter().zip([1.567e-2, 6.086e-2, 1.765e-2, 1.756e-2]) {
        let s = start(chord, change, steps - 1);
        let (n_sub, rows) = imbalance(&s, 5e-5);
        let (first, mean) = (off(&rows, 1), off(&rows, 2));
        println!("{run}: {n_sub} sub-steps; E1 with the mean density {mean:.3e}; E2 with the first density {first:.4e}, ADR 1525 had {d2b:.3e}");
        if mean > 1e-9 {
            missed.push(format!("E1 {run}"));
        }
        if n_sub != 2 || (first / d2b - 1.0).abs() > 1e-2 {
            missed.push(format!("E2 {run}"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}
