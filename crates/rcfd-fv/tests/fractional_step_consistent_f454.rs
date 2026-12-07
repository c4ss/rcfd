//! F-454 (ADR 0356): the fractional step's steady lid-driven cavity (ADR 0245 C3 with the fractional step, ADR 0352 F0) traced
//! to its face term (T1) and made independent of the step by the opt-in `PimpleSettings::fractional_step_consistent` (A1, A2,
//! X1); the defaults (D0 to D2). The limits were registered in ADR 0356 before this file existed. Helpers are copied from
//! `step_consistent_paths_f443.rs` (not edited).

use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::fractional::FractionalSettings;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::cavity_2d;
use std::sync::Arc;

/// Solver controls of every set-up (ADR 0219 PS).
const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 3000,
};

/// ADR 0219 PS (as `bdf2_remainder_f344.rs`).
fn settings(nu: f64) -> PimpleSettings {
    let mut s = PimpleSettings::piso(nu);
    s.convection = ConvScheme::Central;
    s.momentum_solver = SOLVE;
    s.pressure_solver = SOLVE;
    s
}

/// CAV of ADR 0352 (ADR 0245 C3): the PISO settings with `n_outer = 3` and the time scheme named.
fn cavity_solver(scheme: TimeScheme) -> PimpleSolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(cavity_2d(20, 1.0).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    u.set_bc(&geom, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
        .unwrap();
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut set = settings(0.1);
    set.time_scheme = scheme;
    set.n_outer = 3;
    PimpleSolver::new(geom, u, p, set)
}

fn state_bits(s: &PimpleSolver) -> Vec<u64> {
    let mut v: Vec<u64> = s.u.values.iter().flatten().map(|x| x.to_bits()).collect();
    v.extend(s.p.values.iter().chain(&s.phi).map(|x| x.to_bits()));
    v
}

// ---- D0: fingerprints of the defaults (this part compiles on main ce0db7d1 too) ---------------------------------------

fn fnv(bits: &[u64]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bits {
        for byte in b.to_le_bytes() {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// ADR 0356 D0: printed fingerprints of FR (default) after 100 steps and of CAV with BDF2 (PISO) after 50 steps of 0.04;
/// compared by hand against the same test on main.
#[test]
fn d0_default_fingerprints() {
    let mut fr = cavity_solver(TimeScheme::ImplicitEuler);
    fr.settings.fractional = Some(FractionalSettings::default());
    for _ in 0..100 {
        fr.step(0.04);
    }
    let mut cav = cavity_solver(TimeScheme::Bdf2);
    for _ in 0..50 {
        cav.step(0.04);
    }
    println!(
        "D0 fingerprints: fractional {:016x}, piso {:016x}",
        fnv(&state_bits(&fr)),
        fnv(&state_bits(&cav))
    );
}
