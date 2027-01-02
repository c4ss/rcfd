//! Set-ups that run and give numbers but cannot be meant (F-1460, ADR 1597). SV315: more flows in than out through a boundary that
//! prescribes every velocity. SV316: a transient run with an oblique symmetry plane without `solver.symmetry_coupling`. SV317: fan
//! blades that turn with their trailing edge first. SV333 (F-1815, ADR 1871): an inflow whose temperature nobody gives. All are
//! warnings from the start state; nothing is solved.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_f, get_s, get_v};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::pressure::pressure_bc_with;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::mesh::PatchKind;
use serde_json::json;

/// The net flow through the boundary, over the boundary's area times its mean speed, from which on SV315 warns; of a patch, from
/// which on SV333 takes it for an inflow.
const SV315_LEVEL: f64 = 0.01;
/// A plane whose normal has two components above this is oblique (SV316).
const OBLIQUE: f64 = 1e-3;
/// Blades flatter than this to the axis [degrees] have no direction of rotation (SV317).
const LEAST_STAGGER: f64 = 5.0;

pub(crate) fn of(case: &Case, geom: &FvGeometry, u: &VectorField, p: &ScalarField) -> Vec<RuleDiagnostic> {
    let mut out = Vec::new();
    out.extend(unbalanced(case, geom, u, p));
    out.extend(oblique_plane(case, geom, u));
    out.extend(trailing_edge_first(case));
    out.extend(crate::tetra_wall::rule(case, geom, u));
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

/// SV333: the patches that let fluid in for certain while the temperature `t` has no value there.
pub(crate) fn inflow_without_temperature(
    case: &Case,
    geom: &FvGeometry,
    u: &VectorField,
    t: &ScalarField,
) -> Vec<RuleDiagnostic> {
    let (mesh, n_int) = (&geom.mesh, geom.n_internal);
    let ub = u.boundary_values(geom);
    let moving = crate::dynmesh::moving_patches(case);
    // the net flow in, over the area times the speed
    let flows_in = |i: usize| {
        let (mut net, mut size) = (0.0, 0.0);
        for f in mesh.patches()[i].faces().filter(|&f| !geom.empty[f]) {
            let (v, area) = (ub[f - n_int], mesh.face_area(f));
            let through = vec3::dot(v, geom.normal(f));
            match u.bc(i).type_name() {
                // both ways through one patch: only the faces with a prescribed inflow count
                "freestream" => net += through.min(0.0) * area,
                "fixedValue" | "directed" => net += through * area,
                _ => return false,
            }
            size += vec3::norm(v) * area;
        }
        // also false for NaN
        -net > SV315_LEVEL * size
    };
    let inflow = |i: usize, name: &str| match crate::bc_cat::kind(case, name).as_str() {
        "none" => !moving.iter().any(|m| m == name) && flows_in(i),
        // its fluid comes from another patch
        "mass_flow" if !get_s(case, &format!("boundaries.{name}.mass_flow_source_patch")).is_empty() => false,
        _ => crate::bc_cat::role(case, name) == Some(crate::turb::Role::Inlet),
    };
    (mesh.patches().iter().enumerate())
        .filter(|(i, p)| {
            !matches!(p.kind, PatchKind::Empty | PatchKind::Cyclic)
                && t.bc(*i).type_name() == "zeroGradient"
                && inflow(*i, &p.name)
        })
        .map(|(_, p)| {
            let key = format!("boundaries.{}.temperature", p.name);
            warning(
                "SV333",
                "boundary",
                key.clone(),
                format!(
                    "fluid flows in through '{}' and nothing gives its temperature: with {key} = \"zero_gradient\" (the default) it \
                     comes in with the temperature of the cells beside the patch, whatever that is, and drifts with them \
                     (ADR 1871). Set {key} = \"fixed\" and {key}_value",
                    p.name
                ),
            )
        })
        .collect()
}

/// SV316: the default coupling of a symmetry plane that lies along no axis is one iterate behind (ADR 1573).
fn oblique_plane(case: &Case, geom: &FvGeometry, u: &VectorField) -> Option<RuleDiagnostic> {
    const KEY: &str = "solver.symmetry_coupling";
    let patches = geom.mesh.patches();
    let names: Vec<String> = lagging_planes(case, geom, u)
        .into_iter()
        .map(|i| format!("'{}'", patches[i].name))
        .collect();
    // ADR 1406: the pressure equation leaves the plane open as well; the same remedy closes it
    let open = if u.oblique_closed {
        ""
    } else {
        ", and fluid can pass it"
    };
    (!names.is_empty()).then(|| RuleDiagnostic {
        fix: Some(json!({"path": KEY, "value": "implicit"})),
        ..warning(
            "SV316",
            "solver",
            KEY.into(),
            format!(
                "the symmetry plane or slip wall {} lies along no axis, and with {KEY} = \"lagged\" a part of its force on the \
                 flow is one iterate behind{open}: the same case gives other results than on a mesh along the axes, 0.7 % to 4 % of the \
                 velocity in the cases measured (ADR 1573, ADR 1597). Set {KEY} = \"implicit\"",
                names.join(", ")
            ),
        )
    })
}

/// The patches that SV316 names: oblique symmetry planes and slip walls of a case that could take `symmetry_coupling = "implicit"`
/// and does not.
pub(crate) fn lagging_planes(case: &Case, geom: &FvGeometry, u: &VectorField) -> Vec<usize> {
    if crate::symmetry_opt::implicit(case) || crate::symmetry_opt::refused_by(case).is_some() {
        return Vec::new();
    }
    let oblique = |f: usize| {
        let n: Vec3 = geom.normal(f);
        n.iter().filter(|c| c.abs() > OBLIQUE).count() > 1
    };
    let patches = geom.mesh.patches();
    (0..patches.len())
        .filter(|&i| {
            !matches!(patches[i].kind, PatchKind::Empty | PatchKind::Cyclic)
                && matches!(u.bc(i).type_name(), "symmetry" | "shear" | "partialSlip")
                && patches[i].faces().any(|f| !geom.empty[f] && oblique(f))
        })
        .collect()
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
