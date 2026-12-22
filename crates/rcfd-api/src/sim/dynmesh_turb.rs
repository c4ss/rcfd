//! k-omega SST on a dynamic mesh without a case key (F-1048, ADR 1295 D6): which pairs of cases
//! [`Simulation::set_dynamic_mesh_of`] takes, and what the run becomes. The step is `step_ale_with_walls` with the turbulence
//! state lent as in `super::sliding_turb`.

use super::{diag, get_i, get_s, Engine, Simulation};
use crate::case::{Case, Diagnostic};
use crate::dynmesh::{self, DynMesh};
use crate::schema::case_schema;
use crate::turb;
use rcfd_core::settings::SettingsTree;
use serde_json::Value;

const ENABLED: &str = "dynamic_mesh.enabled";
/// The turbulence settings of a patch whose names do not start with `turbulence`.
const INLET_VALUES: [&str; 4] = ["k_value", "epsilon_value", "omega_value", "nutilde_value"];

/// The case and the dynamic mesh of the run `sim` once it moves its mesh as the laminar case `moving` does.
pub(super) fn moved(sim: &Simulation, moving: &Case) -> Result<(Case, DynMesh), Vec<Diagnostic>> {
    let Engine::Transient(s) = &sim.engine else {
        return Err(diag(
            "solver.algorithm",
            "a dynamic mesh with k_omega_sst needs an incompressible pimple run",
        ));
    };
    if sim.turb.is_none() || !turb::is_sst(&sim.case) {
        return Err(diag(
            "turbulence.model",
            "this call moves the mesh of a k_omega_sst run; write the [dynamic_mesh] table of a laminar run in its case (other models are not available with a dynamic mesh)",
        ));
    }
    if !s.history.is_empty() {
        return Err(diag(
            ENABLED,
            "the run has started: set its dynamic mesh before the first step",
        ));
    }
    if !dynmesh::enabled(moving) {
        return Err(diag(ENABLED, "the second case has no dynamic mesh"));
    }
    if turb::enabled(moving) {
        return Err(diag("turbulence.model", "the second case must be the laminar one"));
    }
    let piso = get_s(moving, "solver.algorithm") == "piso";
    if piso && get_i(&sim.case, "solver.n_outer") != 1 {
        return Err(diag(
            "solver.n_outer",
            "the second case runs piso, which is pimple with n_outer = 1: set n_outer = 1 in the k_omega_sst case",
        ));
    }
    let own = sim.case.tree.to_json();
    if let Some(key) = difference(&stripped(&own, piso), &stripped(&moving.tree.to_json(), piso)) {
        return Err(diag(
            &key,
            "the two cases differ here; only [dynamic_mesh] and the turbulence settings may differ",
        ));
    }
    // every other check of a dynamic mesh is that of the laminar case
    let Some(mesh) = Simulation::new(moving)?.dynmesh else {
        return Err(diag(ENABLED, "the second case has no dynamic mesh"));
    };
    if let Some(what) = mesh.refuses_turbulence() {
        return Err(diag(
            ENABLED,
            format!("k_omega_sst is not available with {what} (ADR 1295 D5)"),
        ));
    }
    let mut data = own;
    data["dynamic_mesh"] = moving.tree.to_json()["dynamic_mesh"].clone();
    let tree = SettingsTree::from_json(case_schema(), &data).map_err(|e| diag("dynamic_mesh", e.to_string()))?;
    let case = Case {
        tree,
        ..sim.case.clone()
    };
    Ok((case, mesh))
}

/// The settings that must be equal; `piso`: the algorithm has been compared.
fn stripped(data: &Value, piso: bool) -> Value {
    let mut v = data.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("dynamic_mesh");
        o.remove("turbulence");
        if let (true, Some(s)) = (piso, o.get_mut("solver").and_then(Value::as_object_mut)) {
            s.remove("algorithm");
            s.remove("n_outer");
        }
        let patches = o.get_mut("boundaries").and_then(Value::as_object_mut);
        for p in patches.into_iter().flat_map(|b| b.values_mut()) {
            if let Some(p) = p.as_object_mut() {
                p.retain(|k, _| !k.starts_with("turbulence") && !INLET_VALUES.contains(&k.as_str()));
            }
        }
    }
    v
}

/// The first key at which `a` and `b` differ.
fn difference(a: &Value, b: &Value) -> Option<String> {
    if a == b {
        return None;
    }
    let (Some(x), Some(y)) = (a.as_object(), b.as_object()) else {
        return Some(String::new());
    };
    let key = (x.keys().chain(y.keys())).find(|k| x.get(*k) != y.get(*k))?;
    let null = Value::Null;
    let inner = difference(x.get(key).unwrap_or(&null), y.get(key).unwrap_or(&null))?;
    Some(if inner.is_empty() {
        key.clone()
    } else {
        format!("{key}.{inner}")
    })
}
