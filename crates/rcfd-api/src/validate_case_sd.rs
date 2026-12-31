//! F-1080 (ADRs 1084 and 1252): diagnostic SD of `validate_case`, the free rigid-body motions of a solid model found before
//! the solve. SD001 (error) a static, transient or harmonic model with a free rigid-body motion of a connected part; SD101
//! (warning) a modal analysis with free rigid modes that the case does not declare free-free (`analysis.free_free`); SD102
//! (warning) a part touched by no constraint and no load; SD103 (warning, any analysis; F-1460, ADR 1597) a material stiffer for
//! its density than any solid. The check is the solver's own
//! ([`rcfd_fem::constraint::check_rigid_body_motions`]) and so is its message. Nothing is solved.
//!
//! Scope (ADR 1084 D3): static and modal analyses, `[harmonic]` and `[transient]`, with displacement constraints only; any
//! other case gets no SD code.

use crate::case::locate_line;
use crate::solid_case::{DynamicAnalysis, SolidAnalysis, SolidCase, SolidSetup};
use rcfd_fem::constraint::{check_rigid_body_motions, parts, prescribed_equations};
use rcfd_fem::model::Material;
use rcfd_fem::{FemError, Load, SolidModel};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The SD diagnostics of a solid case and its text, in the form of ADR 1007 D9. A case that does not build gives none
/// (VS110 reports it).
pub fn diagnostics(case: &SolidCase, text: &str) -> Vec<Value> {
    let Ok(Ok(setup)) = catch_unwind(AssertUnwindSafe(|| case.build())) else {
        return Vec::new();
    };
    let mut out = too_stiff(case, &setup.model, text);
    let Some(modal) = modal_in_scope(&setup) else {
        return out;
    };
    let free_free = modal && case.tree.to_json()["analysis"]["free_free"] == true;
    if free_free {
        return out;
    }
    out.extend(free_motions(&setup.model, modal, text));
    if setup.speed_history.is_none() {
        out.extend(untouched_parts(&setup.model, text));
    }
    out
}

/// Speed of sound in a bar, `sqrt(E / density)` [m/s], that no solid reaches: diamond, the stiffest for its weight, has about
/// 1.8e4 (E 1.1e12 Pa, 3500 kg/m^3; ADR 1597).
const FASTEST_SOLID: f64 = 3.0e4;

/// SD103 (F-1460, ADR 1597): the modulus and the density of a material cannot both be in SI units.
fn too_stiff(case: &SolidCase, model: &SolidModel, text: &str) -> Vec<Value> {
    let tables = case.tree.to_json();
    let mut out = Vec::new();
    for (set, material) in model.materials() {
        let Material::IsotropicElastic { e, density, .. } = material else {
            continue;
        };
        let speed = (e / density).sqrt();
        if *density <= 0.0 || speed <= FASTEST_SOLID {
            continue;
        }
        let of_set = |t: &&Value| t["element_set"] == json!(set);
        let table =
            (tables["materials"].as_object()).and_then(|m| m.iter().find(|(_, t)| of_set(t)).map(|(n, _)| n.clone()));
        let path = format!("materials.{}.density", table.unwrap_or_else(|| set.clone()));
        let mut v = json!({"code": "SD103", "severity": "warning", "check": "material_units", "path": path, "region": null,
            "message": format!(
                "density {density:e} kg/m^3 with a Young's modulus of {e:e} Pa: sound would run through a bar of this material at \
                 {speed:.1e} m/s, faster than in any solid (diamond: about 1.8e4 m/s). One of the two is not in SI units; 7.85 g/cm^3 \
                 is 7850 kg/m^3 (ADR 1597)"
            ),
            "suggestion": "give the density in kg/m^3 and the modulus in Pa, or write the unit: \"7.85 g/cm^3\""});
        if let Some(l) = locate_line(text, &path) {
            v["line"] = json!(l);
        }
        out.push(v);
    }
    out
}

/// Whether the analysis is modal, `None` outside the scope of ADR 1084 D3.
fn modal_in_scope(s: &SolidSetup) -> Option<bool> {
    let other = !s.superelements.is_empty()
        || s.reduction.is_some()
        || s.intermediate.is_some()
        || s.nonlinear.is_some()
        || s.nl_transient.is_some()
        || s.advanced.is_some()
        || s.time_random.is_some()
        // F-1576: its build judges every body with the ties and contacts
        || s.bodies.is_some()
        || rcfd_fem::mpc::uses_transformation(&s.model);
    if other {
        return None;
    }
    match &s.dynamic {
        Some(DynamicAnalysis::Harmonic { .. } | DynamicAnalysis::Transient { .. }) => Some(false),
        Some(_) => None,
        None => Some(matches!(s.analysis, SolidAnalysis::Modal(_))),
    }
}

/// One diagnostic of part `node` of `nodes` nodes.
#[allow(clippy::too_many_arguments)]
fn sd(
    code: &str,
    severity: &str,
    check: &str,
    path: &str,
    message: String,
    suggestion: &str,
    part: (usize, usize),
    text: &str,
) -> Value {
    let mut v = json!({"code": code, "severity": severity, "check": check, "path": path, "region": null,
        "message": message, "suggestion": suggestion, "part_node": part.0, "part_nodes": part.1});
    if let Some(l) = locate_line(text, path) {
        v["line"] = json!(l);
    }
    v
}

/// SD001 or SD101 for each part with a free rigid-body motion (ADR 1084 D4): the solver's check, and again with the part it
/// names held, until it finds none.
fn free_motions(model: &SolidModel, modal: bool, text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let Ok(mut fixed) = prescribed_equations(model, &[]) else {
        return out;
    };
    let dofs = model.dof_map();
    let part_of = parts(model);
    let hold = |node: usize, fixed: &mut Vec<(usize, f64)>| {
        fixed.extend(
            (0..dofs.components(node))
                .filter_map(|c| dofs.equation(node, c))
                .map(|e| (e, 0.0)),
        );
    };
    loop {
        match check_rigid_body_motions(model, &fixed) {
            Err(e) => match &e {
                FemError::RigidBodyMotionFree {
                    part_node,
                    part_nodes,
                    count,
                    motion,
                } => {
                    // A part held whole and still free (all its nodes on one line) is reported once.
                    if out.last().is_some_and(|v| v["part_node"] == json!(part_node)) {
                        return out;
                    }
                    let (code, severity, path, suggestion) = if modal {
                        (
                            "SD101",
                            "warning",
                            "analysis.type",
                            "set analysis.free_free = true if the free-free modes are meant, or add constraints that hold the part",
                        )
                    } else {
                        (
                            "SD001",
                            "error",
                            "constraints",
                            "add displacement constraints that hold the part",
                        )
                    };
                    let part = (*part_node, *part_nodes);
                    let mut v = sd(
                        code,
                        severity,
                        "rigid_modes",
                        path,
                        e.to_string(),
                        suggestion,
                        part,
                        text,
                    );
                    v["free_motions"] = json!(count);
                    v["motion"] = json!(motion);
                    out.push(v);
                    for node in (0..part_of.len()).filter(|&a| part_of[a] == Some(*part_node)) {
                        hold(node, &mut fixed);
                    }
                }
                FemError::FreeNode { node, .. } => hold(*node, &mut fixed),
                _ => return out,
            },
            Ok(()) => return out,
        }
    }
}

/// SD102 for each part no constraint and no load touches (ADR 1084 D5).
fn untouched_parts(model: &SolidModel, text: &str) -> Vec<Value> {
    let mesh = model.mesh();
    let part_of = parts(model);
    let mut touched: BTreeSet<usize> = BTreeSet::new();
    let mut touch = |nodes: &[usize]| touched.extend(nodes.iter().filter_map(|&n| part_of[n]));
    for c in model.constraints() {
        if let rcfd_fem::Constraint::Displacement { set, .. } = c {
            touch(mesh.node_set(set).unwrap_or_default());
        }
    }
    for l in model.loads() {
        match l {
            Load::NodalForce { set, .. } => touch(mesh.node_set(set).unwrap_or_default()),
            Load::Traction { set, .. } | Load::Pressure { set, .. } => {
                touch(&mesh.surface_set_nodes(set).unwrap_or_default())
            }
            // F-1122 (ADR 1282 D6): the mapped load of a load-only element set.
            Load::NodalForces { values, .. } => touch(&values.iter().map(|v| v.0).collect::<Vec<_>>()),
            // A load of the whole model.
            _ => return Vec::new(),
        }
    }
    let roots: BTreeSet<usize> = part_of.iter().flatten().copied().collect();
    roots
        .difference(&touched)
        .map(|&root| {
            let nodes = part_of.iter().filter(|p| **p == Some(root)).count();
            sd(
                "SD102",
                "warning",
                "untouched_part",
                "mesh",
                format!(
                    "the part containing node {root} ({nodes} nodes) is touched by no support, constraint, load or \
                     coupling surface"
                ),
                "constrain, load or couple the part, or leave it out of the mesh",
                (root, nodes),
                text,
            )
        })
        .collect()
}
