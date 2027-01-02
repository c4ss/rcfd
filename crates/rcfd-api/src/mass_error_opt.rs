//! `solver.transport_mass_error` (F-1803, ADR 1859): whether the mass error of the flow acts as a source of what it carries.

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_s};
use rcfd_fv::geometry::FvGeometry;

pub(crate) const KEY: &str = "solver.transport_mass_error";

/// Whether the case asks for the form without it.
pub(crate) fn removed(case: &Case) -> bool {
    get_s(case, KEY) == "removed"
}

/// ADR 1859 D6.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !removed(case) {
        return Vec::new();
    }
    let what = if crate::vd::enabled(case) {
        "is not available with variable density (fluid.density)"
    } else if crate::vof::enabled(case) {
        "is not available with VOF (multiphase.enabled)"
    } else if get_s(case, "solver.algorithm") == "compressible" {
        "is not available with solver.algorithm = \"compressible\""
    } else if get_b(case, "phase_change.enabled") {
        "is not available with phase_change.enabled = true"
    } else if !get_b(case, "energy.enabled") && !crate::scalars::enabled(case) {
        "needs a temperature (energy.enabled), a scalar or a species"
    } else {
        return Vec::new();
    };
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("removed {what} (ADR 1859)"),
    }]
}

/// SV339 warns above this part of what a cell holds and passes on in the first step (ADR 1859 D8).
const LEVEL: f64 = 1e-3;

/// SV339: the flux `phi` of the start velocity, which carries the temperature of a run in time through its first step `dt`, does not
/// close in some cell.
pub(crate) fn open_start(case: &Case, geom: &FvGeometry, phi: &[f64], dt: f64) -> Option<RuleDiagnostic> {
    if !get_b(case, "energy.enabled")
        || removed(case)
        || get_b(case, "phase_change.enabled")
        || crate::restart::requested(case)
    {
        return None;
    }
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    let mut sums = vec![[0.0; 2]; geom.n_cells()]; // net and total outflow
    let mut add = |c: usize, q: f64| {
        sums[c][0] += q;
        sums[c][1] += q.max(0.0);
    };
    for (f, q) in phi.iter().enumerate() {
        add(own[f], *q);
        if f < geom.n_internal {
            add(nei[f], -q);
        }
    }
    let parts = sums.iter().zip(geom.mesh.cell_volumes());
    let (cell, part) = parts
        .map(|([net, out], v)| net.abs() / (v / dt + out))
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    (part > LEVEL).then(|| {
        let x = geom.mesh.cell_centres()[cell];
        RuleDiagnostic {
            id: "SV339".into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path: KEY.into(),
            message: format!(
                "the start velocity does not conserve mass: in cell {cell} at ({:.4e}, {:.4e}, {:.4e}) inflow and outflow differ by \
                 {:.2} % of what the cell holds and passes on in the first step. The temperature is carried by this flow in that step, \
                 so even a uniform temperature changes there, and wall heat is wrong until the error has left the domain. The monitor \
                 continuity does not show it. Set solver.transport_mass_error = \"removed\" (ADR 1859)",
                x[0],
                x[1],
                x[2],
                100.0 * part
            ),
            fix: None,
        }
    })
}
