//! F-1120 (ADR 1279): `mesh.excluded_sets` lists element sets that are not part of the model. Their elements and the nodes
//! only they use are dropped from the mesh before any property, material, constraint or load, what is kept keeps its order,
//! and the sets are restricted to it (D2). The key is read from the raw file by its own reader outside the schema (D1, as
//! `mesh.prisms`, ADR 1153). A case without it takes the path it took before.

use super::{diag, sorted_names, str_at, strings, SolidCase, SolidSetup};
use crate::case::Diagnostic;
use rcfd_core::settings::SettingsTree;
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::SolidMesh;
use serde_json::Value;
use std::collections::BTreeSet;

const KEY: &str = "mesh.excluded_sets";

/// The tables whose entries describe an element set; an entry on an excluded set is left out (D3).
const ON_ELEMENTS: [&str; 5] = [
    "materials",
    "orthotropic_materials",
    "viscoelastic_materials",
    "creep_materials",
    "properties",
];

/// The named tables with a key `set`, and whether an entry of this kind names a surface set (D4).
const NAMED: [(&str, &[&str]); 5] = [
    ("constraints", &[]),
    ("loads", &["traction", "pressure", "surface_force"]),
    ("linear_constraints", &[]),
    ("rigid_sets", &[]),
    ("supports", &["foundation"]),
];

/// The other keys that name a set, by table, key and kind (D4).
const SINGLE: [(&str, &str, Kind); 5] = [
    ("cyclic", "low", Kind::Surface),
    ("cyclic", "high", Kind::Surface),
    ("reduction", "interface", Kind::Node),
    ("radiated_sound", "set", Kind::Surface),
    ("random_vibration", "set", Kind::Node),
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Node,
    Element,
    Surface,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Node => "node set",
            Kind::Element => "element set",
            Kind::Surface => "surface set",
        }
    }

    fn holds(self, mesh: &SolidMesh, set: &str) -> bool {
        match self {
            Kind::Node => mesh.node_set(set).is_some(),
            Kind::Element => mesh.element_set(set).is_some(),
            Kind::Surface => mesh.surface_set(set).is_some(),
        }
    }
}

/// The parsed file without the key (D1); `None` without it.
pub(super) fn without_key(main: &Value) -> Option<Value> {
    main["mesh"].get("excluded_sets")?;
    let mut v = main.clone();
    v["mesh"].as_object_mut()?.remove("excluded_sets");
    Some(v)
}

/// The mesh without the elements of `excluded` (one flag per element) and without the nodes only they use; order kept, sets
/// restricted, emptied sets and blocks left out (D2).
fn reduced(mesh: &SolidMesh, excluded: &[bool]) -> rcfd_fem::Result<SolidMesh> {
    let n = mesh.nodes().len();
    let (mut by_excluded, mut by_kept) = (vec![false; n], vec![false; n]);
    for (e, &out) in excluded.iter().enumerate() {
        let used = if out { &mut by_excluded } else { &mut by_kept };
        for &a in mesh.element_nodes(e) {
            used[a] = true;
        }
    }
    // the new number of each kept item
    let numbers = |kept: &mut dyn Iterator<Item = bool>| -> Vec<Option<usize>> {
        let mut next = 0;
        kept.map(|k| {
            k.then(|| {
                next += 1;
                next - 1
            })
        })
        .collect()
    };
    let node = numbers(&mut (0..n).map(|a| by_kept[a] || !by_excluded[a]));
    let element = numbers(&mut excluded.iter().map(|out| !out));

    let kept_nodes = mesh.nodes().iter().zip(&node).filter(|(_, k)| k.is_some());
    let mut out = SolidMesh::new(kept_nodes.map(|(p, _)| *p).collect())?;
    let mut first = 0;
    for b in mesh.blocks() {
        let connectivity: Vec<usize> = b
            .connectivity()
            .chunks(b.kind().nodes_per_element())
            .enumerate()
            .filter(|(l, _)| !excluded[first + l])
            .flat_map(|(_, c)| c.iter().filter_map(|&a| node[a]))
            .collect();
        first += b.len();
        if connectivity.is_empty() {
            continue;
        }
        let i = out.add_block(b.kind(), connectivity)?;
        if let Some(p) = b.property() {
            out.set_block_property(i, p.clone())?;
        }
        if let Some(r) = b.shell_orientation() {
            out.set_shell_orientation(i, r)?;
        }
    }
    for name in mesh.node_set_names() {
        let set = mesh.node_set(name).unwrap_or_default();
        let kept: Vec<usize> = set.iter().filter_map(|&a| node[a]).collect();
        if !kept.is_empty() {
            out.add_node_set(name, kept)?;
        }
    }
    for name in mesh.element_set_names() {
        let set = mesh.element_set(name).unwrap_or_default();
        let kept: Vec<usize> = set.iter().filter_map(|&e| element[e]).collect();
        if !kept.is_empty() {
            out.add_element_set(name, kept)?;
        }
    }
    for name in mesh.surface_set_names() {
        let set = mesh.surface_set(name).unwrap_or_default();
        let face = |f: &FaceRef| element[f.element].map(|element| FaceRef { element, face: f.face });
        let kept: Vec<FaceRef> = set.iter().filter_map(face).collect();
        if !kept.is_empty() {
            out.add_surface_set(name, kept)?;
        }
    }
    Ok(out)
}

impl SolidCase {
    /// The names of `mesh.excluded_sets`; empty without the key (D1).
    fn excluded_sets(&self) -> Vec<String> {
        strings(&self.raw["mesh"], "excluded_sets")
    }

    /// The refusals of the key that need no mesh (D4).
    pub(super) fn excluded_sets_errors(&self) -> Option<Diagnostic> {
        let v = self.raw["mesh"].get("excluded_sets")?;
        let refuse = |m: String| Some(diag(&self.text, KEY, m));
        let names = self.excluded_sets();
        if v.as_array().is_none_or(|a| a.len() != names.len()) || names.iter().any(String::is_empty) {
            return refuse(format!("expected a list of names of element sets, got {v}"));
        }
        let mut seen = BTreeSet::new();
        let twice = names.iter().find(|n| !seen.insert(*n))?;
        refuse(format!("element set '{twice}' is listed twice"))
    }

    /// [`SolidCase::build`] of a case with `mesh.excluded_sets` on its full mesh; `None` without a name in the key.
    pub(super) fn build_excluding(&self, mesh: &SolidMesh) -> Option<Result<SolidSetup, Vec<Diagnostic>>> {
        let names = self.excluded_sets();
        if names.is_empty() {
            return None;
        }
        let refuse = |m: String| Some(Err(vec![diag(&self.text, KEY, m)]));
        let mut excluded = vec![false; mesh.n_elements()];
        for name in &names {
            let Some(set) = mesh.element_set(name) else {
                let known: Vec<&str> = mesh.element_set_names().collect();
                return refuse(format!(
                    "element set '{name}' does not exist (element sets: {})",
                    known.join(", ")
                ));
            };
            set.iter().for_each(|&e| excluded[e] = true);
        }
        if excluded.iter().all(|&x| x) {
            return refuse("every element of the mesh is excluded: no model is left".into());
        }
        let small = match reduced(mesh, &excluded) {
            Ok(m) => m,
            Err(e) => return refuse(e.to_string()),
        };
        let mut errs = self.emptied(mesh, &small);
        let built = self.without_entries(mesh, &small).build_on(small);
        if errs.is_empty() {
            return Some(built);
        }
        // the other problems of the build beside these, one per key
        let more = built.err().unwrap_or_default();
        let new = |d: &Diagnostic| errs.iter().all(|e| e.path != d.path);
        let more: Vec<Diagnostic> = more.into_iter().filter(new).collect();
        errs.extend(more);
        Some(Err(errs))
    }

    /// The references of the case to a set that the exclusion emptied (D4).
    fn emptied(&self, full: &SolidMesh, small: &SolidMesh) -> Vec<Diagnostic> {
        let (d, x) = (self.data(), self.ext());
        let mut refs: Vec<(String, Kind, String)> = Vec::new();
        for (table, on_surfaces) in NAMED {
            let entries = if d.get(table).is_some() { &d[table] } else { &x[table] };
            for name in sorted_names(entries) {
                let v = &entries[&name];
                let kind = if on_surfaces.contains(&str_at(v, "kind")) {
                    Kind::Surface
                } else {
                    Kind::Node
                };
                refs.push((format!("{table}.{name}.set"), kind, str_at(v, "set").into()));
            }
        }
        for name in sorted_names(&d["superelements"]) {
            let set = str_at(&d["superelements"][&name], "set");
            refs.push((format!("superelements.{name}.set"), Kind::Node, set.into()));
        }
        // F-1121 (ADR 1284 D8): the key of a rigid element set
        for name in sorted_names(&self.raw["rigid_sets"]) {
            if let Some(set) = self.rigid_region(&name).and_then(Value::as_str) {
                refs.push((format!("rigid_sets.{name}.element_set"), Kind::Element, set.into()));
            }
        }
        for (table, key, kind) in SINGLE {
            if self.given(table) {
                let v = if d.get(table).is_some() { &d[table] } else { &x[table] };
                refs.push((format!("{table}.{key}"), kind, str_at(v, key).into()));
            }
        }
        for set in self.mass_properties.iter().flat_map(|m| strings(m, "sets")) {
            refs.push(("mass_properties.sets".into(), Kind::Element, set));
        }
        refs.iter()
            .filter(|(_, kind, set)| kind.holds(full, set) && !kind.holds(small, set))
            .map(|(path, kind, set)| {
                let what = kind.name();
                diag(
                    &self.text,
                    path,
                    format!("nothing of the {what} '{set}' is left in the model: {KEY} takes all of it out"),
                )
            })
            .collect()
    }

    /// The case without the materials and properties of element sets that the exclusion emptied (D3).
    fn without_entries(&self, full: &SolidMesh, small: &SolidMesh) -> SolidCase {
        let mut case = self.clone();
        for table in ON_ELEMENTS {
            for tree in [Some(&mut case.tree), case.intermediate.as_mut()].into_iter().flatten() {
                drop_entries(tree, &mut case.raw, table, |set| {
                    Kind::Element.holds(full, set) && !Kind::Element.holds(small, set)
                });
            }
        }
        // F-1040 (ADR 1288 D6)
        case.exclude_shell_sections(|set| Kind::Element.holds(full, set) && !Kind::Element.holds(small, set));
        case
    }
}

fn drop_entries(tree: &mut SettingsTree, raw: &mut Value, table: &str, gone: impl Fn(&str) -> bool) {
    let entries = tree.to_json()[table].clone();
    for name in sorted_names(&entries) {
        if gone(str_at(&entries[&name], "element_set")) && tree.remove_named(table, &name).is_ok() {
            if let Some(t) = raw.get_mut(table).and_then(Value::as_object_mut) {
                t.remove(&name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1279 M2: a node no element uses stays, overlapping sets give their union, emptied sets are gone.
    #[test]
    fn m2_free_nodes_stay_and_only_orphans_go() {
        let bar = rcfd_fem::builders::hex_box([0.0; 3], [4.0, 1.0, 1.0], [4, 1, 1]).unwrap();
        // the bar with a node of no element in front of its nodes
        let mut points = vec![[9.0, 9.0, 9.0]];
        points.extend_from_slice(bar.nodes());
        let mut m = SolidMesh::new(points).unwrap();
        let block = &bar.blocks()[0];
        m.add_block(block.kind(), block.connectivity().iter().map(|a| a + 1).collect())
            .unwrap();
        m.add_node_set("free", vec![0]).unwrap();
        m.add_node_set("end", vec![5, 10, 15, 20]).unwrap();
        m.add_node_set("back", vec![20, 3, 1, 0]).unwrap();
        m.add_element_set("last", vec![3]).unwrap();
        m.add_element_set("some", vec![3, 1, 0]).unwrap();
        let flags = [false, false, true, true];
        let r = reduced(&m, &flags).unwrap();
        // x = 0, 1, 2 of the four rows of nodes, after the free node
        assert_eq!((r.nodes().len(), r.n_elements()), (13, 2));
        assert_eq!(r.nodes()[0], [9.0, 9.0, 9.0]);
        assert_eq!(r.node_set("free"), Some(&[0][..]));
        assert_eq!(r.node_set("back"), Some(&[3, 1, 0][..]));
        assert_eq!(r.element_set("some"), Some(&[1, 0][..]));
        assert!(r.node_set("end").is_none() && r.element_set("last").is_none());
        let x: Vec<f64> = r.element_nodes(1).iter().map(|&a| r.nodes()[a][0]).collect();
        assert_eq!(x, [1.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0, 1.0]);
    }
}
