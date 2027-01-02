//! `solver.periodic_body_force` (F-1852, ADR 1908): the coefficient of a body force on the faces of a periodic pair in the steady
//! solvers, and what a run says whose joined ends carry different flows.

use crate::case::{Case, Diagnostic};
use crate::held_back::TimeNotice;
use crate::sim::{get_b, get_s};
use rcfd_fv::simple::SimpleSolver;
use rcfd_fv::FvGeometry;
use serde_json::json;

pub(crate) const KEY: &str = "solver.periodic_body_force";

/// Said above this part of the largest flow through a pair (D1).
const LIMIT: f64 = 1e-3;
/// A flow through a pair below this part of the largest face flux is rounding (D1).
const ROUNDING: f64 = 1e-9;

/// Whether the case asks for the mean of the two cells.
pub(crate) fn pair_mean(case: &Case) -> bool {
    get_s(case, KEY) == "pair_mean"
}

fn refused(why: &str) -> Vec<Diagnostic> {
    vec![Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!("pair_mean {why} (ADR 1908)"),
    }]
}

/// D2: the key on a mesh without a periodic pair.
pub(crate) fn needs_pair(case: &Case, geom: &FvGeometry) -> Result<(), Vec<Diagnostic>> {
    if pair_mean(case) && geom.periodic_partner.iter().all(Option::is_none) {
        return Err(refused("needs a periodic pair, and the mesh has none"));
    }
    Ok(())
}

/// D2: the key where nothing reads it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !pair_mean(case) {
        return Vec::new();
    }
    [
        (
            !matches!(get_s(case, "solver.algorithm").as_str(), "simple" | "simplec"),
            "needs solver.algorithm = \"simple\" or \"simplec\"; in time solver.periodic_ddt_correction = true does the same",
        ),
        (
            crate::vd::enabled(case),
            "is not available with variable density (fluid.density)",
        ),
        (
            crate::vof::enabled(case),
            "is not available with VOF (multiphase.enabled)",
        ),
        (
            get_b(case, "solver.frozen_flow"),
            "is not available with solver.frozen_flow = true, which solves no flow",
        ),
        (
            case.tree.get("mesh").is_ok_and(|m| m.get("overset").is_some()),
            "is not available with mesh.overset, which takes no periodic patches",
        ),
    ]
    .into_iter()
    .find(|x| x.0)
    .map_or_else(Vec::new, |x| refused(x.1))
}

/// D1: what an ended steady run says if the two patches of a pair carry different flows.
pub(crate) fn notice(s: &SimpleSolver, iteration: usize) -> Option<TimeNotice> {
    let g = &s.geom;
    let flows = g.joined_flows(&s.phi);
    let flow = flows.iter().fold(0.0, |m: f64, j| m.max(j.through));
    let worst = flows.iter().max_by(|a, b| a.net.abs().total_cmp(&b.net.abs()))?;
    let largest = s.phi.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
    let gap = worst.net.abs() / flow;
    if flow <= ROUNDING * largest || gap.is_nan() || gap <= LIMIT {
        return None;
    }
    let name = |i: usize| g.mesh.patches()[worst.patches[i]].name.as_str();
    let (a, b) = (name(0), name(1));
    let pbc = rcfd_fv::pressure::pressure_bc(g, &s.u, &s.p);
    let open = (0..pbc.coeffs.len())
        .any(|i| !g.empty[g.n_internal + i] && !pbc.fixed_u[i] && pbc.coupled[i].is_none() && pbc.coeffs[i].c != 0.0);
    let cell = (!open).then_some(s.settings.p_ref.0);
    let mut message = format!(
        "the joined (periodic) ends {a} and {b} carry flows that differ by {:.2} percent of the flow, and more iterations do not change that",
        100.0 * gap
    );
    if let Some(c) = cell {
        message += &format!(
            ": the surplus ends in cell {c}, which holds the pressure (solver.p_ref_cell), so the flow and the heat depend on the place of that cell"
        );
    }
    if !s.coupled_body_pair_mean {
        message += "; with a force or buoyancy and ends that differ in their cells or in their resistance (a porous zone at one end), set solver.periodic_body_force = \"pair_mean\" (ADR 1908)";
    }
    Some(TimeNotice {
        key: "joined_flow",
        first_step: iteration,
        fields: json!({
            "patches": [a, b], "net": worst.net, "flow": flow, "gap": gap, "p_ref_cell": cell, "message": message,
        }),
        message,
    })
}
