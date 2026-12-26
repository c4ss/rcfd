//! Set-ups that run and give numbers but cannot be meant (F-1460, ADR 1597). SV315: more flows in than out through a boundary that
//! prescribes every velocity. SV317: fan blades that turn with their trailing edge first. Both are warnings from the start state;
//! nothing is solved. SV316, an oblique symmetry plane, waits for the maintainer (ADR 1597, amendment 2).

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_f, get_s, get_v};
use rcfd_core::vec3;
use rcfd_fv::pressure::pressure_bc_with;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::mesh::PatchKind;

/// The net flow through the boundary, over the boundary's area times its mean speed, from which on SV315 warns.
const SV315_LEVEL: f64 = 0.01;
/// Blades flatter than this to the axis [degrees] have no direction of rotation (SV317).
const LEAST_STAGGER: f64 = 5.0;

pub(crate) fn of(case: &Case, geom: &FvGeometry, u: &VectorField, p: &ScalarField) -> Vec<RuleDiagnostic> {
    let mut out = Vec::new();
    out.extend(unbalanced(case, geom, u, p));
    out.extend(trailing_edge_first(case));
    out
}

fn warning(id: &str, category: &str, path: String, message: String) -> RuleDiagnostic {
    RuleDiagnostic {
        id: id.into(),
        severity: Severity::Warning,
        category: category.into(),
        path,
        message,
        fix: None,
    }
}

/// SV315: every face has a prescribed velocity, so no outlet can take up the difference, and an incompressible flow has no answer.
fn unbalanced(case: &Case, geom: &FvGeometry, u: &VectorField, p: &ScalarField) -> Option<RuleDiagnostic> {
    // where volume can come from inside, or the boundary moves
    let other = crate::vof::enabled(case)
        || crate::dynmesh::enabled(case)
        || crate::cosim_case::present(case)
        || crate::lumped::enabled(case)
        || crate::mixing_run::enabled(case)
        || crate::sim::has_mesh_overset(case)
        || (case.tree.to_json()["zone_sources"].as_object()).is_some_and(|z| !z.is_empty());
    if other {
        return None;
    }
    let (mesh, n_int) = (&geom.mesh, geom.n_internal);
    let bc = pressure_bc_with(geom, u, p, true);
    let ub = u.boundary_values(geom);
    let (mut net, mut size, mut most) = (0.0, 0.0, (0.0, String::new()));
    for patch in mesh.patches() {
        if matches!(patch.kind, PatchKind::Empty | PatchKind::Cyclic) {
            continue;
        }
        let mut through = 0.0;
        for f in patch.faces().filter(|&f| !geom.empty[f]) {
            let i = f - n_int;
            if !bc.fixed_u[i] {
                return None;
            }
            through += vec3::dot(ub[i], geom.normal(f)) * mesh.face_area(f);
            size += vec3::norm(ub[i]) * mesh.face_area(f);
        }
        net += through;
        if f64::abs(through) > f64::abs(most.0) {
            most = (through, patch.name.clone());
        }
    }
    // also false for NaN
    let unbalanced = net.abs() > SV315_LEVEL * size;
    unbalanced.then(|| {
        let (way, missing) = if net < 0.0 { ("in", "out") } else { ("out", "in") };
        warning(
            "SV315",
            "boundary",
            format!("boundaries.{}", most.1),
            format!(
                "{:.3e} m^3/s more flow {way} than {missing}, most of it through '{}', and no patch is an outlet: every patch \
                 prescribes its velocity, a wall included. An incompressible flow cannot do that; the run may still end as \
                 converged, with false speeds where the balance is broken (ADR 1597). Give the patch where the flow should go \
                 {missing} velocity = \"zero_gradient\" and pressure = \"fixed\"",
                net.abs(),
                most.1
            ),
        )
    })
}

/// SV317: the generator sets the blades' trailing edge toward `-theta` for a positive stagger (`rcfd_mesh::fan`), so they turn
/// toward `+theta`, about `+z`, leading edge first.
fn trailing_edge_first(case: &Case) -> Option<RuleDiagnostic> {
    if get_s(case, "mesh.source") == "file"
        || get_s(case, "mesh.generator") != "axial_fan_sector"
        || !get_b(case, "mesh.fan.include_blade")
    {
        return None;
    }
    let list = case.tree.get("mesh.fan.station_stagger").ok();
    let list: Vec<f64> = (list.as_ref().and_then(|v| v.as_array()))
        .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
        .unwrap_or_default();
    let stagger = if list.is_empty() {
        vec![get_f(case, "mesh.fan.hub_stagger"), get_f(case, "mesh.fan.tip_stagger")]
    } else {
        list
    };
    let turn = stagger[0].signum();
    if stagger.iter().any(|s| s * turn < LEAST_STAGGER) {
        return None;
    }
    crate::sources::names(case).into_iter().find_map(|name| {
        let at = |k: &str| format!("sources.{name}.{k}");
        if get_s(case, &at("type")) != "rotating_frame" || !get_s(case, &at("motion")).is_empty() {
            return None;
        }
        let axis = get_v(case, &at("rotation_axis"), [0.0, 0.0, 1.0]);
        let speed = get_f(case, &at("angular_velocity")) * axis[2] / vec3::norm(axis);
        (speed * turn < 0.0).then(|| {
            warning(
                "SV317",
                "rotor",
                at("angular_velocity"),
                format!(
                    "the blades turn backwards: with a stagger of {:.1} degrees at the hub their leading edge goes first when the \
                     frame turns at a {} speed about +z, and here it turns at {speed:.4} rad/s about +z, trailing edge first \
                     (ADR 1597). Change the sign of {} and of the wall velocities that go with it, or of the stagger",
                    stagger[0],
                    if turn > 0.0 { "positive" } else { "negative" },
                    at("angular_velocity"),
                ),
            )
        })
    })
}
