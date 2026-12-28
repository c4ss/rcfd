//! `solver.flow_abs_tol` (F-1647, ADR 1728): the absolute tolerances of the pressure and the momentum solves as a part of the flow.

use crate::case::{Case, Diagnostic};
use crate::pressure_floor::REST;
use crate::sim::{get_f, get_s};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;

pub(crate) const KEY: &str = "solver.flow_abs_tol";

/// The value the notices name (ADR 1728 D4).
pub(crate) const ENOUGH: f64 = 1e-10;

/// The part of the flow and the user's own `solver.pressure_abs_tol`, which holds where it is smaller; `None` without the key.
pub(crate) fn settings(case: &Case) -> Option<(f64, f64)> {
    let own = get_f(case, "solver.pressure_abs_tol");
    let part = get_f(case, KEY);
    (part > 0.0).then_some((part, if own > 0.0 { own } else { f64::INFINITY }))
}

/// ADR 1728 D3: the key where nothing reads it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if get_f(case, KEY) == 0.0 {
        return Vec::new();
    }
    let algorithm = get_s(case, "solver.algorithm");
    let refused = if algorithm == "coupled" {
        "is not available with solver.algorithm = \"coupled\", which solves momentum and mass in one system"
    } else if crate::comp::enabled(case) {
        "is not available with the compressible solver, which solves no pressure equation"
    } else if case.tree.get("mesh").is_ok_and(|m| m.get("overset").is_some()) {
        "is not available with mesh.overset"
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("{refused} (ADR 1728)"),
    }]
}

/// `part` of the flow through the cells and of the momentum it carries, as L2 norms over the cells like the residuals of the two
/// equations. Flux and speed count at least as [`REST`]: from rest the relative tolerances end the solves.
pub(crate) fn floors(geom: &FvGeometry, phi: &[f64], u: &[Vec3], part: f64) -> (f64, f64) {
    let least = |f: usize| REST * vec3::norm(geom.mesh.face_area_vectors()[f]);
    let through = crate::pressure_floor::through_cells(geom, |f| phi[f].abs().max(least(f)));
    let (mut mass, mut momentum) = (0.0, 0.0);
    for (q, v) in through.iter().zip(u) {
        mass += q * q;
        momentum += (q * vec3::norm(*v).max(REST)).powi(2);
    }
    (part * mass.sqrt(), part * momentum.sqrt())
}
