//! F-1121 (ADR 1280): `rigid_sets.<name>.element_set` makes an element set rigid. The key stands in the place of `set`: the
//! nodes of its elements become the node set of the entry's rigid set (ADR 0866), whose reference is `reference` when given,
//! else the centre of mass of the element set (`rcfd_fem::mass::set_mass_properties`). The key is read from the raw file by
//! its own reader outside the schema (D2, as `fatigue.fields`, ADR 1271 D2). A case without it takes the path it took before.

use super::{diag, floats, vec3_of, Diagnostic, SolidCase};
use rcfd_fem::mass::set_mass_properties;
use rcfd_fem::{Constraint, SolidMesh, SolidModel};
use serde_json::Value;
use std::collections::BTreeSet;

/// The path of the entry `name`, which is also the name of its node set in the model (D3).
fn entry(name: &str) -> String {
    format!("rigid_sets.{name}")
}

/// The tables taken out without the key (D2); a file without it is returned as it is.
pub(super) fn without_element_sets(mut ext: Value) -> Value {
    let table = ext.get_mut("rigid_sets").and_then(Value::as_object_mut);
    for v in table.into_iter().flat_map(|t| t.values_mut()) {
        if let Some(o) = v.as_object_mut() {
            o.remove("element_set");
        }
    }
    ext
}

impl SolidCase {
    /// `rigid_sets.<name>.element_set` as written; `None` for an entry by node set.
    pub(super) fn rigid_region(&self, name: &str) -> Option<&Value> {
        self.raw.get("rigid_sets")?.get(name)?.get("element_set")
    }

    /// The refusals of an entry by element set that need no mesh (D4).
    pub(super) fn rigid_region_errors(&self, name: &str, region: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let p = entry(name);
        let key = format!("{p}.element_set");
        let mut out = Vec::new();
        match region.as_str() {
            None => out.push(diag(t, &key, format!("expected string, got {region}"))),
            Some("") => out.push(diag(t, &key, "required: an element set")),
            Some(_) => {}
        }
        if self.given(&format!("{p}.set")) {
            out.push(diag(t, &key, "does not apply with set: a node set or an element set"));
        }
        let point = format!("{p}.reference");
        if self.given(&point) && floats(&self.ext()["rigid_sets"][name], "reference").len() != 3 {
            out.push(diag(t, &point, "expected 3 values"));
        }
        out
    }

    /// Adds the nodes of every rigid element set to the mesh, each once and ascending, under the path of its entry (D1, D3).
    pub(super) fn rigid_region_sets(&self, mesh: &mut SolidMesh) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for name in super::sorted_names(&self.raw["rigid_sets"]) {
            let Some(set) = self.rigid_region(&name).and_then(Value::as_str) else {
                continue;
            };
            let p = entry(&name);
            let Some(elements) = mesh.element_set(set) else {
                let known: Vec<&str> = mesh.element_set_names().collect();
                let known = known.join(", ");
                out.push(diag(
                    &self.text,
                    &format!("{p}.element_set"),
                    format!("element set '{set}' does not exist (element sets: {known})"),
                ));
                continue;
            };
            let nodes: BTreeSet<usize> = elements
                .iter()
                .flat_map(|&e| mesh.element_nodes(e).iter().copied())
                .collect();
            if let Err(e) = mesh.add_node_set(&p, nodes.into_iter().collect()) {
                out.push(diag(&self.text, &p, e.to_string()));
            }
        }
        out
    }

    /// Adds the rigid set of an entry by element set (D1); nothing where [`SolidCase::rigid_region_sets`] refused it.
    pub(super) fn add_rigid_region(&self, model: &mut SolidModel, name: &str, region: &Value) -> Option<Diagnostic> {
        let p = entry(name);
        let set = region.as_str()?;
        model.mesh().element_set(set)?;
        model.mesh().node_set(&p)?;
        let given = floats(&self.ext()["rigid_sets"][name], "reference");
        let reference = if given.len() == 3 {
            vec3_of(&given)
        } else {
            match set_mass_properties(model, set) {
                Ok(m) => m.centre,
                Err(e) => {
                    return Some(diag(
                        &self.text,
                        &format!("{p}.reference"),
                        format!("required: the centre of mass of element set '{set}' is not available ({e})"),
                    ))
                }
            }
        };
        let e = model.add_constraint(Constraint::rigid_set(&p, reference)).err()?;
        Some(diag(&self.text, &p, e.to_string()))
    }
}
