//! F-1743 (ADR 1799 D1): `body` in `[node_sets.<name>]` keeps the nodes of the selector that belong to the bodies it names.

use super::*;
use std::collections::BTreeSet;

pub(super) const KEY: &str = "body";

/// One name in the place of a list with one, at every `[node_sets.<name>]` of the parsed file.
pub(super) fn as_lists(raw: &mut Value) {
    let sets = raw.get_mut("node_sets").and_then(Value::as_object_mut);
    for v in sets.into_iter().flat_map(|s| s.values_mut()) {
        if let Some(b) = v.get_mut(KEY).filter(|b| b.is_string()) {
            *b = json!([b.take()]);
        }
    }
}

impl SolidCase {
    /// Of `nodes`, which the selector of the node set `name` takes, those of its bodies; all of them without the key.
    pub(super) fn of_bodies(
        &self,
        mesh: &SolidMesh,
        name: &str,
        v: &Value,
        nodes: Vec<usize>,
    ) -> Result<Vec<usize>, Diagnostic> {
        let path = format!("node_sets.{name}.{KEY}");
        if !self.given(&path) {
            return Ok(nodes);
        }
        let refused = |m: String| Err(diag(&self.text, &path, m));
        let bodies = self.body_names();
        let wanted = strings(v, KEY);
        if wanted.is_empty() {
            return refused("required: the name of a body, or a list of names".into());
        }
        let mut own: BTreeSet<usize> = BTreeSet::new();
        for body in &wanted {
            let whole = format!("{body}.all");
            let set = if bodies.contains(body) { &whole } else { body };
            let Some(elements) = mesh.element_set(set) else {
                let sets = mesh.element_set_names().collect::<Vec<_>>().join(", ");
                let known = if bodies.is_empty() {
                    format!("element sets of the mesh: {sets}")
                } else {
                    format!("[bodies]: {}; element sets: {sets}", bodies.join(", "))
                };
                return refused(format!("there is no body '{body}' ({known})"));
            };
            own.extend(elements.iter().flat_map(|&e| mesh.element_nodes(e)));
        }
        let kept: Vec<usize> = nodes.into_iter().filter(|n| own.contains(n)).collect();
        if kept.is_empty() {
            let what = match str_at(v, "by") {
                "box" => "lies in the box",
                "cylinder" => "lies in the cylinder",
                "radius_band" => "lies in the radius band",
                _ => "lies on the surface",
            };
            let of = if wanted.len() == 1 {
                "of the body"
            } else {
                "of the bodies"
            };
            return refused(format!(
                "no node {of} {} {what} of node set '{name}'",
                wanted.join(", ")
            ));
        }
        Ok(kept)
    }
}
