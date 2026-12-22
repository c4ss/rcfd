//! The role of every region of a case's mesh in each physics (F-1117, ADR 1276; ADR 0942 A6), derived from the features
//! that attach to it and stored nowhere: a cell zone is `fluid`, `solid` or `porous` in the flow, a set of a solid mesh
//! `deformable`, `rigid`, `excluded` or `load_only` in the solid.
//!
//! One table, [`ROLE_FEATURES`], says which feature of the registry gives which role; the keys that name the regions are
//! the registry's attachments. A key of a later item (the exclusion key of F-1119, the load-only key of F-1122) is one more
//! row; a key read beside the schema has its row in `BESIDE_SCHEMA`. Two roles of one region in one physics are the error VC260, with every path.

use super::{diag, references, setup_graph, walk, Input};
use crate::case::locate_line;
use crate::features::FeatureRegistry;
use rcfd_fem::mesh::SolidMesh;
use rcfd_mesh::mesh::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// The features that give a region a role, by their names in the registry (ADR 1276 D1). Every other region has the
/// default of its physics.
pub const ROLE_FEATURES: [(&str, &str); 4] = [
    ("cht_solids", "solid"),
    ("excluded_zones", "excluded"),
    ("porous", "porous"),
    ("rigid_sets", "rigid"),
];

/// The keys that give a role and are read beside the schema, so that they cannot be features of the registry yet: physics,
/// role, path and region kind (ADR 1279 D5; the rigid element set of F-1121, ADR 1284 D7; the load-only one of F-1122, ADR 1285).
const BESIDE_SCHEMA: [(&str, &str, &str, &str); 3] = [
    ("solid", "rigid", "rigid_sets.{name}.element_set", "element_set"),
    ("solid", "excluded", "mesh.excluded_sets", "element_set"),
    ("solid", "load_only", "load_only.{name}.element_set", "element_set"),
];

/// The role of a region whose features give it more than one.
pub const CONFLICT: &str = "conflict";

/// The mesh whose regions get their roles; a solid mesh with the node sets of its case
/// ([`crate::solid_case::SolidCase::mesh_with_sets`]).
#[derive(Clone, Copy)]
pub enum RegionMesh<'a> {
    /// The mesh of a flow case.
    Flow(&'a Mesh),
    /// The mesh of a solid case.
    Solid(&'a SolidMesh),
}

/// One key that gives a role: an attachment of the registry and the variant its entry must have.
struct Rule {
    role: &'static str,
    path: String,
    kinds: Vec<String>,
    variant: Option<(String, Value)>,
}

/// One region: its kind and name as `setup_graph` and `inspect_mesh` give them, and the features' claims on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    /// `cell_zone`, `patch`, `face_zone`, `node_set`, `element_set` or `surface_set`.
    pub kind: &'static str,
    /// The region's name.
    pub name: String,
    /// The role without a claim; `None` for a region that holds nothing the physics solves on.
    pub default: Option<&'static str>,
    /// The role and the settings key of every feature that attaches to the region.
    pub claims: Vec<(&'static str, String)>,
}

/// The roles of a case's regions in one physics.
#[derive(Debug, Clone, PartialEq)]
pub struct Participation {
    /// `flow` or `solid`.
    pub physics: &'static str,
    /// The regions of the mesh.
    pub regions: Vec<Region>,
}

/// The rules of the registry's features of the case kind `physics`.
fn rules(physics: &str) -> Vec<Rule> {
    let registry = FeatureRegistry::builtin();
    let mut out = Vec::new();
    for (name, role) in ROLE_FEATURES {
        if let Some(f) = registry.feature(name).filter(|f| f.case == physics) {
            out.extend(f.attachments.iter().map(|a| Rule {
                role,
                path: a.path.clone(),
                kinds: a.kinds.clone(),
                variant: f.switch.variant.clone(),
            }));
        }
    }
    out
}

/// The entries of `rule` in the settings, as (key, region name) in the order of the keys.
fn entries(rule: &Rule, settings: &Value) -> Vec<(String, String)> {
    let (prefix, suffix) = rule.path.split_once("{name}").unwrap_or((&rule.path, ""));
    let is_variant = |path: &str| {
        let Some((key, value)) = &rule.variant else {
            return true;
        };
        let entry = path.strip_prefix(prefix).and_then(|p| p.strip_suffix(suffix));
        let table = walk(settings, prefix.trim_end_matches('.'));
        entry.and_then(|n| table?.get(n)?.get(key)) == Some(value)
    };
    let mut out: Vec<(String, String)> = references(&[(rule.path.clone(), rule.kinds.clone(), true)], settings)
        .into_iter()
        .filter(|r| is_variant(&r.path))
        .map(|r| (r.path, r.name))
        .collect();
    out.sort();
    out
}

/// The regions of a mesh without claims, each with its nodes when the mesh is a solid one.
fn regions(mesh: RegionMesh) -> Vec<(Region, BTreeSet<usize>)> {
    let region = |kind, name: &str, default| Region {
        kind,
        name: name.to_string(),
        default,
        claims: Vec::new(),
    };
    match mesh {
        RegionMesh::Flow(m) => {
            let zones = m
                .cell_zones()
                .iter()
                .map(|z| region("cell_zone", &z.name, Some("fluid")));
            let patches = m.patches().iter().map(|p| region("patch", &p.name, None));
            let faces = m.face_zones().iter().map(|z| region("face_zone", &z.name, None));
            let nodes = m.node_sets().iter().map(|z| region("node_set", &z.name, None));
            zones
                .chain(patches)
                .chain(faces)
                .chain(nodes)
                .map(|r| (r, BTreeSet::new()))
                .collect()
        }
        RegionMesh::Solid(m) => {
            let set = |kind, name: &str, nodes| (region(kind, name, Some("deformable")), nodes);
            let nodes = m.node_set_names().map(|n| {
                let ids = m.node_set(n).unwrap_or_default().iter().copied();
                set("node_set", n, ids.collect())
            });
            let elements = m.element_set_names().map(|n| {
                let ids = m.element_set(n).unwrap_or_default().iter();
                set(
                    "element_set",
                    n,
                    ids.flat_map(|&e| m.element_nodes(e).iter().copied()).collect(),
                )
            });
            let surfaces = m.surface_set_names().map(|n| {
                let ids = m.surface_set_nodes(n).unwrap_or_default();
                set("surface_set", n, ids.into_iter().collect())
            });
            nodes.chain(elements).chain(surfaces).collect()
        }
    }
}

/// The roles of the regions of `mesh` in its physics (ADR 1276 D2). `settings` are a flow case's resolved settings, a
/// solid case's file as parsed ([`crate::features::solid_settings`]).
pub fn derive(settings: &Value, mesh: RegionMesh) -> Participation {
    let physics = match mesh {
        RegionMesh::Flow(_) => "flow",
        RegionMesh::Solid(_) => "solid",
    };
    let mut rules = rules(physics);
    let beside = BESIDE_SCHEMA.iter().filter(|(p, ..)| *p == physics);
    rules.extend(beside.map(|&(_, role, path, kind)| Rule {
        role,
        path: path.into(),
        kinds: vec![kind.into()],
        variant: None,
    }));
    derive_by(&rules, physics, settings, mesh)
}

fn derive_by(rules: &[Rule], physics: &'static str, settings: &Value, mesh: RegionMesh) -> Participation {
    let mut regions = regions(mesh);
    // an excluded zone is no longer in the flow mesh (ADR 1281 D9)
    for rule in rules.iter().filter(|r| r.role == "excluded" && physics == "flow") {
        for (_, name) in entries(rule, settings) {
            if !regions.iter().any(|(r, _)| r.kind == "cell_zone" && r.name == name) {
                let region = Region {
                    kind: "cell_zone",
                    name,
                    default: Some("fluid"),
                    claims: Vec::new(),
                };
                regions.push((region, BTreeSet::new()));
            }
        }
    }
    for rule in rules {
        let takes = |kind: &str| rule.kinds.iter().any(|k| k == kind);
        for (path, name) in entries(rule, settings) {
            // a node set attaches to every set of a solid mesh whose nodes it holds
            let cover: Option<BTreeSet<usize>> = match mesh {
                RegionMesh::Solid(m) if takes("node_set") => m.node_set(&name).map(|n| n.iter().copied().collect()),
                _ => None,
            };
            for (r, nodes) in &mut regions {
                let covered = !nodes.is_empty() && cover.as_ref().is_some_and(|c| nodes.is_subset(c));
                if covered || (takes(r.kind) && r.name == name) {
                    r.claims.push((rule.role, path.clone()));
                }
            }
        }
    }
    Participation {
        physics,
        regions: regions.into_iter().map(|(r, _)| r).collect(),
    }
}

impl Region {
    /// The distinct roles the features give, in the order of the claims.
    fn claimed(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        for (role, _) in &self.claims {
            if !out.contains(role) {
                out.push(*role);
            }
        }
        out
    }

    /// The region's role: the default without a claim, [`CONFLICT`] with two different ones.
    pub fn role(&self) -> Option<&'static str> {
        match self.claimed()[..] {
            [] => self.default,
            [one] => Some(one),
            _ => Some(CONFLICT),
        }
    }

    /// The roles, the paths and the message of a region with more than one role.
    fn error(&self, physics: &str) -> Option<(Vec<&'static str>, Vec<&str>, String)> {
        let roles = self.claimed();
        if roles.len() < 2 {
            return None;
        }
        let by_role: Vec<String> = roles
            .iter()
            .map(|r| {
                let paths = self.claims.iter().filter(|(x, _)| x == r).map(|(_, p)| p.as_str());
                format!("{r} by {}", paths.collect::<Vec<_>>().join(" and "))
            })
            .collect();
        let message = format!(
            "the {} '{}' has {} roles in the {physics}: {}",
            self.kind.replace('_', " "),
            self.name,
            roles.len(),
            by_role.join(", ")
        );
        Some((roles, self.claims.iter().map(|(_, p)| p.as_str()).collect(), message))
    }
}

impl Participation {
    fn region(&self, kind: &str, name: &str) -> Option<&Region> {
        self.regions.iter().find(|r| r.kind == kind && r.name == name)
    }

    /// Adds `roles` to the region nodes of a set-up graph that are in the mesh, or excluded from it (ADR 1276 D4).
    pub(super) fn mark_graph(&self, graph: &mut Value) {
        for n in graph["nodes"].as_array_mut().into_iter().flatten() {
            if n["type"] != "region" || (n["state"] != "mesh" && n["state"] != setup_graph::EXCLUDED) {
                continue;
            }
            let of = |k: &str| n[k].as_str().unwrap_or_default();
            if let Some(r) = self.region(of("kind"), of("name")) {
                n["roles"] = json!({ self.physics: r.role() });
            }
        }
    }

    /// Adds `roles`, and `role_error` on two roles, to a region of `inspect_mesh` (ADR 1276 D6).
    pub fn mark_entry(&self, entry: &mut Value) {
        let of = |k: &str| entry[k].as_str().unwrap_or_default();
        let Some(r) = self.region(of("entity"), of("name")) else {
            return;
        };
        entry["roles"] = json!({ self.physics: r.role() });
        if let Some((roles, paths, message)) = r.error(self.physics) {
            entry["role_error"] = json!({"roles": roles, "paths": paths, "message": message});
        }
    }

    /// VC260 of every region with more than one role (ADR 1276 D5).
    pub(super) fn diagnostics(&self, input: &Input) -> Vec<Value> {
        let mut out = Vec::new();
        for r in &self.regions {
            let Some((roles, paths, message)) = r.error(self.physics) else {
                continue;
            };
            let mut d = diag(
                "VC260",
                "error",
                "roles",
                paths[0],
                Some(r.name.clone()),
                message,
                "give the region one role: point all but one of these keys at another region, or remove them".into(),
            );
            d["roles"] = json!(roles);
            d["paths"] = json!(paths);
            if let Some(l) = (!input.is_json).then(|| locate_line(input.text, paths[0])).flatten() {
                d["line"] = json!(l);
            }
            out.push(d);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rule for a key that does not exist yet.
    fn row(role: &'static str, table: &str, kind: &str) -> Rule {
        Rule {
            role,
            path: format!("{table}.{{name}}.{kind}"),
            kinds: vec![kind.into()],
            variant: None,
        }
    }

    fn role_of(p: &Participation, kind: &str, name: &str) -> Option<&'static str> {
        p.region(kind, name).unwrap().role()
    }

    /// ADR 1276 E1, the flow: an exclusion key would be one row (F-1119).
    #[test]
    fn e1_an_exclusion_key_of_the_flow_is_one_more_row() {
        use rcfd_mesh::gen::{box_mesh, Grading};
        let mut m = box_mesh([3, 1, 1], [3.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
        for (c, n) in ["a", "b", "c"].into_iter().enumerate() {
            m.add_cell_zone(n, vec![c]).unwrap();
        }
        let mut with = rules("flow");
        with.push(row("excluded", "excluded_for_the_test", "cell_zone"));
        let settings = json!({
            "solids": {"s": {"zone": "cell_zone", "cell_zone": "b"}},
            "excluded_for_the_test": {"void": {"cell_zone": "a"}, "both": {"cell_zone": "b"}},
        });
        let p = derive_by(&with, "flow", &settings, RegionMesh::Flow(&m));
        assert_eq!(role_of(&p, "cell_zone", "a"), Some("excluded"));
        assert_eq!(role_of(&p, "cell_zone", "b"), Some(CONFLICT));
        assert_eq!(role_of(&p, "cell_zone", "c"), Some("fluid"));
        assert_eq!(role_of(&p, "patch", "xmin"), None);
        let (roles, paths, message) = p.region("cell_zone", "b").unwrap().error("flow").unwrap();
        println!("E1 flow: {message}");
        assert_eq!(roles, ["solid", "excluded"]);
        assert_eq!(paths, ["solids.s.cell_zone", "excluded_for_the_test.both.cell_zone"]);
    }

    /// ADR 1276 E1, the solid: exclusion and load-only keys would be one row each (F-1120, F-1122); rigid and excluded
    /// are a conflict.
    #[test]
    fn e1_the_keys_of_the_solid_are_one_more_row_each() {
        let mut m = rcfd_fem::builders::hex_box([0.0; 3], [4.0, 1.0, 1.0], [4, 1, 1]).unwrap();
        for (e, n) in ["a", "b", "c", "d"].into_iter().enumerate() {
            m.add_element_set(n, vec![e]).unwrap();
        }
        let high: Vec<usize> = (0..m.nodes().len()).filter(|&i| m.nodes()[i][0] > 1.5).collect();
        m.add_node_set("high", high).unwrap();
        let mut with = rules("solid");
        with.push(row("excluded", "excluded_for_the_test", "element_set"));
        with.push(row("load_only", "load_only_for_the_test", "element_set"));
        let settings = json!({
            "rigid_sets": {"r": {"set": "high"}},
            "excluded_for_the_test": {"x": {"element_set": "a"}, "y": {"element_set": "c"}},
            "load_only_for_the_test": {"z": {"element_set": "b"}},
        });
        let p = derive_by(&with, "solid", &settings, RegionMesh::Solid(&m));
        assert_eq!(role_of(&p, "element_set", "a"), Some("excluded"));
        assert_eq!(role_of(&p, "element_set", "b"), Some("load_only"));
        assert_eq!(role_of(&p, "element_set", "c"), Some(CONFLICT));
        assert_eq!(role_of(&p, "element_set", "d"), Some("rigid"));
        assert_eq!(role_of(&p, "element_set", "all"), Some("deformable"));
        let (roles, paths, message) = p.region("element_set", "c").unwrap().error("solid").unwrap();
        println!("E1 solid: {message}");
        assert_eq!(roles, ["rigid", "excluded"]);
        assert_eq!(paths, ["rigid_sets.r.set", "excluded_for_the_test.y.element_set"]);
    }

    /// ADR 1281 D9: the zones of `mesh.exclude`, which the mesh no longer has, through the registry's attachment and the
    /// role row that is held.
    #[test]
    fn an_excluded_zone_that_the_mesh_lost_has_its_role() {
        use rcfd_mesh::gen::{box_mesh, Grading};
        let mut m = box_mesh([2, 1, 1], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
        m.add_cell_zone("kept", vec![0]).unwrap();
        let mut with = rules("flow");
        let registry = FeatureRegistry::builtin();
        let at = &registry.feature("excluded_zones").unwrap().attachments[0];
        with.push(Rule {
            role: "excluded",
            path: at.path.clone(),
            kinds: at.kinds.clone(),
            variant: None,
        });
        let settings = json!({
            "mesh": {"exclude": {"zones": ["void", "core"]}},
            "solids": {"s": {"zone": "cell_zone", "cell_zone": "core"}},
        });
        let p = derive_by(&with, "flow", &settings, RegionMesh::Flow(&m));
        assert_eq!(role_of(&p, "cell_zone", "void"), Some("excluded"));
        assert_eq!(role_of(&p, "cell_zone", "core"), Some(CONFLICT));
        assert_eq!(role_of(&p, "cell_zone", "kept"), Some("fluid"));
        let (_, paths, _) = p.region("cell_zone", "core").unwrap().error("flow").unwrap();
        assert_eq!(paths, ["solids.s.cell_zone", "mesh.exclude.zones"]);
    }

    /// ADR 1276 E2: every row of the table is a feature of the registry with an attachment.
    #[test]
    fn e2_every_role_feature_is_in_the_registry() {
        let registry = FeatureRegistry::builtin();
        for (name, role) in ROLE_FEATURES {
            let f = registry
                .feature(name)
                .unwrap_or_else(|| panic!("no feature {name} in the registry"));
            println!("E2 {role}: {name} ({}), {:?}", f.case, f.attachments);
            assert!(!f.attachments.is_empty(), "{name} names no region");
        }
        assert_eq!((rules("flow").len(), rules("solid").len()), (3, 1));
    }
}
