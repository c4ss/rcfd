//! The set-up graph of `validate_case` (F-1076, ADR 1261; the data model of ADR 0941): nodes for the regions of the mesh,
//! the motions, DOFs, connectors, techniques, interface and periodic pairs, coupling surfaces and linked solid cases of a
//! case, and edges with the roles `moves`, `drives`, `loads`, `joins` and `couples`.
//!
//! It is read from the resolved settings and the mesh `validate_case` has built; no file is opened. A name that leads
//! nowhere gives a node of state or kind `missing`, so that a rule over the graph finds it.

use super::{strings, walk, Regions};
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

/// The generators that join two blocks, and whether the mesh they make has the cell zone `rotor`.
const JOINING_GENERATORS: [(&str, bool); 4] = [
    ("channel_2d_interface", false),
    ("annulus_3d_interface", false),
    ("annulus_3d_cylindrical_interface", true),
    ("annulus_3d_sector_cylindrical_interface", true),
];

/// The cell zone of a generator's rotor block.
const ROTOR: &str = "rotor";

/// The state of a cell zone that `mesh.exclude` has removed from the mesh.
pub(super) const EXCLUDED: &str = "excluded";

/// The graph without a node, for a case that does not read.
pub fn empty() -> Value {
    json!({"nodes": [], "edges": []})
}

/// The regions of a flow mesh, as `inspect_mesh` lists them (F-1023).
fn mesh_regions(m: &Mesh) -> Regions {
    let names = |z: &[rcfd_mesh::mesh::Zone]| z.iter().map(|z| z.name.clone()).collect();
    vec![
        ("cell_zone", names(m.cell_zones())),
        ("patch", m.patches().iter().map(|p| p.name.clone()).collect()),
        ("face_zone", names(m.face_zones())),
        ("node_set", names(m.node_sets())),
    ]
}

fn text<'v>(v: &'v Value, path: &str) -> &'v str {
    walk(v, path).and_then(Value::as_str).unwrap_or_default()
}

/// The entries of the named table at `path`, in name order.
fn entries<'v>(v: &'v Value, path: &str) -> Vec<(&'v String, &'v Value)> {
    let mut out: Vec<_> = walk(v, path).and_then(Value::as_object).into_iter().flatten().collect();
    out.sort_by_key(|(n, _)| *n);
    out
}

fn on(v: &Value, path: &str) -> bool {
    walk(v, path).and_then(Value::as_bool) == Some(true)
}

/// The graph while it is built: the nodes but the regions, the edges, and what is known of the regions.
struct Graph {
    nodes: Vec<Value>,
    edges: Vec<Value>,
    ids: BTreeSet<String>,
    /// The regions of the mesh; `None` when no mesh was built.
    regions: Option<Regions>,
    /// Region ids that are not in the built mesh for a reason of the set-up, with their state.
    apart: Vec<(String, &'static str)>,
}

impl Graph {
    fn new(regions: Option<Regions>) -> Graph {
        Graph {
            nodes: Vec::new(),
            edges: Vec::new(),
            ids: BTreeSet::new(),
            regions,
            apart: Vec::new(),
        }
    }

    /// Adds the node `<kind of node>:<name>` with `more` fields, once; its id.
    fn node(&mut self, of: &str, name: &str, more: Value) -> String {
        let id = format!("{of}:{name}");
        if self.ids.insert(id.clone()) {
            let mut v = json!({"id": id, "type": of, "name": name});
            if let (Some(o), Value::Object(m)) = (v.as_object_mut(), more) {
                o.extend(m);
            }
            self.nodes.push(v);
        }
        id
    }

    fn edge(&mut self, from: &str, role: &str, to: &str, path: &str) {
        let e = json!({"from": from, "to": to, "role": role, "path": path});
        if !self.edges.contains(&e) {
            self.edges.push(e);
        }
    }

    /// The state of the region `<kind>:<name>`.
    fn state(&self, kind: &str, name: &str) -> &'static str {
        let Some(regions) = &self.regions else {
            return "unknown";
        };
        if regions.iter().any(|(k, v)| *k == kind && v.iter().any(|n| n == name)) {
            return "mesh";
        }
        let id = format!("{kind}:{name}");
        self.apart.iter().find(|(i, _)| *i == id).map_or("missing", |(_, s)| s)
    }

    /// The whole graph: the nodes, the regions an edge names, the other regions; the edges in the order of their `from`.
    fn finish(mut self) -> Value {
        let mut order: Vec<(String, String, &str)> = Vec::new();
        let mut known: BTreeSet<String> = self.ids.clone();
        for e in &self.edges {
            for end in ["from", "to"] {
                let id = text(e, end);
                if let Some((kind, name)) = id.split_once(':') {
                    if known.insert(id.to_string()) {
                        order.push((kind.to_string(), name.to_string(), self.state(kind, name)));
                    }
                }
            }
        }
        for (kind, names) in self.regions.iter().flatten() {
            for name in names {
                if known.insert(format!("{kind}:{name}")) {
                    order.push((kind.to_string(), name.clone(), "mesh"));
                }
            }
        }
        // the zones of `mesh.exclude` have no edge and are not in the mesh (ADR 1281 D8)
        for (id, state) in self.apart.iter().filter(|(_, s)| *s == EXCLUDED) {
            if let (true, Some((kind, name))) = (known.insert(id.clone()), id.split_once(':')) {
                order.push((kind.to_string(), name.to_string(), state));
            }
        }
        for (kind, name, state) in order {
            self.nodes.push(
                json!({"id": format!("{kind}:{name}"), "type": "region", "name": name, "kind": kind, "state": state}),
            );
        }
        let at = |e: &Value| self.nodes.iter().position(|n| n["id"] == e["from"]);
        self.edges.sort_by_key(at);
        json!({"nodes": self.nodes, "edges": self.edges})
    }
}

/// The motions, their DOFs and their regions, and the solid cases their inertia comes from.
fn motions(g: &mut Graph, settings: &Value) {
    let all = entries(settings, "motions");
    for (n, m) in &all {
        let path = format!("motions.{n}");
        g.node("motion", n, json!({"kind": text(m, "kind"), "path": path}));
    }
    for (n, m) in &all {
        let (path, kind) = (format!("motions.{n}"), text(m, "kind"));
        if kind == "fixed" {
            continue;
        }
        let mut dofs = m.get("dofs").map(strings).unwrap_or_default();
        if dofs.is_empty() {
            dofs.push("rotation".into());
        }
        for d in dofs {
            let at = format!("{path}.dofs");
            let id = g.node("dof", &format!("{n}.{d}"), json!({"kind": kind, "path": at}));
            g.edge(&id, "drives", &format!("motion:{n}"), &at);
        }
    }
    for (n, m) in &all {
        let region = text(m, "region");
        if !region.is_empty() {
            let to = format!("cell_zone:{region}");
            g.edge(&format!("motion:{n}"), "moves", &to, &format!("motions.{n}.region"));
        }
    }
}

/// The DOFs of the graph that the expression `source` reads, as `<motion>.<dof>.position` or `.speed`.
fn measured_in(g: &Graph, source: &str) -> Vec<String> {
    source
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
        .filter_map(|w| w.strip_suffix(".speed").or(w.strip_suffix(".position")))
        .map(|d| format!("dof:{d}"))
        .filter(|id| g.ids.contains(id))
        .collect()
}

fn connectors(g: &mut Graph, settings: &Value) {
    let all = entries(settings, "connectors");
    for (n, c) in &all {
        let more =
            json!({"kind": text(c, "type"), "ground": text(c, "b") == "ground", "path": format!("connectors.{n}")});
        g.node("connector", n, more);
    }
    for (n, c) in &all {
        let id = format!("connector:{n}");
        for end in ["a", "b"] {
            let (dof, path) = (text(c, end), format!("connectors.{n}.{end}"));
            if dof.is_empty() || (end == "b" && dof == "ground") {
                continue;
            }
            let to = g.node("dof", dof, json!({"kind": "missing", "path": path}));
            g.edge(&id, "loads", &to, &path);
        }
        if text(c, "type") != "controller" {
            continue;
        }
        let measured = text(c, "measured");
        if let Some((dof, _)) = measured.rsplit_once('.') {
            let path = format!("connectors.{n}.measured");
            let from = g.node("dof", dof, json!({"kind": "missing", "path": path}));
            g.edge(&from, "drives", &id, &path);
        }
        for from in measured_in(g, text(c, "expression")) {
            g.edge(&from, "drives", &id, &format!("connectors.{n}.expression"));
        }
    }
}

/// The technique at `path`, driven by the motion its key `key` names; its id.
fn technique(g: &mut Graph, settings: &Value, path: &str, more: Value, key: &str) -> String {
    let mut fields = Map::new();
    fields.insert("path".into(), json!(path));
    if let Value::Object(m) = more {
        fields.extend(m);
    }
    let id = g.node("technique", path, Value::Object(fields));
    let at = format!("{path}.{key}");
    let motion = text(settings, &at);
    if !motion.is_empty() {
        let from = g.node("motion", motion, json!({"kind": "missing", "path": at}));
        g.edge(&from, "drives", &id, &at);
    }
    id
}

/// The rotor walls of the sliding pair whose rotor block is the cell zone `zone` (`new_sliding`: ADR 0637 D4, ADR 1155
/// D2): the patches, not cyclic, with a face of the zone and a fixed velocity of 0, less the radial inlet and the resting
/// walls (ADR 1571).
fn rotor_walls(settings: &Value, mesh: &Mesh, zone: &str) -> Vec<String> {
    let Some(z) = mesh.cell_zone(zone) else {
        return Vec::new();
    };
    let mut rotor = vec![false; mesh.n_cells()];
    for &c in &z.ids {
        rotor[c] = true;
    }
    let inlet = walk(settings, "mesh.sliding.radial_inlet").is_some();
    let boundaries = walk(settings, "boundaries");
    let resting = walk(settings, "mesh.sliding.resting_walls")
        .map(strings)
        .unwrap_or_default();
    mesh.patches()
        .iter()
        .filter(|p| p.kind != PatchKind::Cyclic && !(inlet && p.name == "inner"))
        .filter(|p| !resting.contains(&p.name))
        .filter(|p| p.faces().any(|f| rotor[mesh.owner()[f]]))
        .filter(|p| {
            boundaries.and_then(|b| b.get(&p.name)).is_some_and(|b| {
                let zero = |v: &Value| v.as_array().is_some_and(|a| a.iter().all(|x| x.as_f64() == Some(0.0)));
                text(b, "velocity") == "fixed" && b.get("velocity_value").is_none_or(zero)
            })
        })
        .map(|p| p.name.clone())
        .collect()
}

/// The techniques and what they move, the pairs, and the loads of the fluid on the DOFs.
fn techniques_and_pairs(g: &mut Graph, settings: &Value, mesh: Option<&Mesh>) {
    let file = text(settings, "mesh.source") == "file";
    let generator = if file { "" } else { text(settings, "mesh.generator") };
    let sliding = walk(settings, "mesh.sliding").is_some();
    let planar = sliding && generator == "box_2d";
    // the pair that slides and its rotor zone (ADR 1114 D2)
    let mut slides = None;
    if sliding {
        let id = technique(g, settings, "mesh.sliding", json!({"kind": "sliding"}), "motion");
        let name = text(settings, "mesh.sliding.interface");
        let (pair, zone, at) = if file {
            let entry = format!("mesh.interfaces.{name}");
            let zone = text(settings, &format!("{entry}.rotor_zone"));
            (entry, zone, "mesh.sliding.interface")
        } else {
            ("mesh.generator".to_string(), ROTOR, "mesh.generator")
        };
        if !zone.is_empty() {
            g.edge(&id, "moves", &format!("cell_zone:{zone}"), at);
        }
        if !(file && name.is_empty()) {
            slides = Some((id, pair, zone, at));
        }
    }
    if walk(settings, "mesh.overset").is_some() {
        technique(g, settings, "mesh.overset", json!({"kind": "overset"}), "motion");
    }
    if on(settings, "dynamic_mesh.enabled") {
        let id = technique(
            g,
            settings,
            "dynamic_mesh",
            json!({"kind": "dynamic_mesh"}),
            "region_motion",
        );
        let list = |k: &str| walk(settings, k).map(strings).unwrap_or_default();
        let (at, body) = ("dynamic_mesh.moving_patches", "dynamic_mesh.six_dof.force_patches");
        let moving = list(at);
        for p in &moving {
            g.edge(&id, "moves", &format!("patch:{p}"), at);
        }
        // F-1554, ADR 1662: the walls with motions of their own
        for (n, m) in entries(settings, "dynamic_mesh.wall_motions") {
            for p in walk(m, "patches").map(strings).unwrap_or_default() {
                let at = format!("dynamic_mesh.wall_motions.{n}.patches");
                g.edge(&id, "moves", &format!("patch:{p}"), &at);
            }
        }
        if text(settings, "dynamic_mesh.motion") == "six_dof" {
            let given = list(body);
            let (force, at) = if given.is_empty() { (moving, at) } else { (given, body) };
            for p in force {
                g.edge(&format!("patch:{p}"), "loads", &id, at);
            }
        }
    }
    for (n, s) in entries(settings, "sources") {
        let kind = text(s, "type");
        if kind != "mrf" && kind != "rotating_frame" {
            continue;
        }
        let (path, zone) = (format!("sources.{n}"), text(s, "zone"));
        let id = technique(g, settings, &path, json!({"kind": kind, "zone": zone}), "motion");
        let cells = text(s, "cell_zone");
        if zone == "cell_zone" && !cells.is_empty() {
            g.edge(
                &id,
                "moves",
                &format!("cell_zone:{cells}"),
                &format!("{path}.cell_zone"),
            );
        }
    }

    // the pairs: the case's own, then the cyclic patches of the mesh that no entry names
    let pair = |g: &mut Graph, path: &str, kind: &str, regions: &[(&str, &str, String)]| {
        let id = g.node("pair", path, json!({"kind": kind, "path": path}));
        for (of, name, at) in regions {
            if !name.is_empty() {
                g.edge(&id, "joins", &format!("{of}:{name}"), at);
            }
        }
    };
    for (n, e) in entries(settings, "mesh.interfaces") {
        let path = format!("mesh.interfaces.{n}");
        let at = |k: &str| format!("{path}.{k}");
        let ends = [
            ("cell_zone", text(e, "rotor_zone"), at("rotor_zone")),
            ("patch", text(e, "rotor_patch"), at("rotor_patch")),
            ("patch", text(e, "stator_patch"), at("stator_patch")),
        ];
        pair(g, &path, "interface", &ends);
        // the mesh was built, so the join has consumed both patches
        for (_, p, _) in &ends[1..] {
            g.apart.push((format!("patch:{p}"), "joined"));
        }
    }
    let joining = JOINING_GENERATORS
        .iter()
        .find(|(n, _)| *n == generator)
        .map(|(_, z)| *z);
    if joining.is_some() || planar {
        let zone = if joining == Some(true) || planar { ROTOR } else { "" };
        pair(
            g,
            "mesh.generator",
            "interface",
            &[("cell_zone", zone, "mesh.generator".into())],
        );
        if planar {
            g.apart.push((format!("cell_zone:{ROTOR}"), "run"));
        }
    }
    let mut named: BTreeSet<[String; 2]> = BTreeSet::new();
    for (n, e) in entries(settings, "mesh.periodic_pairs") {
        let path = format!("mesh.periodic_pairs.{n}");
        let (a, b) = (text(e, "a"), text(e, "b"));
        let ends = [("patch", a, format!("{path}.a")), ("patch", b, format!("{path}.b"))];
        pair(g, &path, "periodic", &ends);
        named.insert(ordered(a, b));
    }
    if on(settings, "mixing_plane.enabled") {
        let ends = ["upstream_patch", "downstream_patch"].map(|k| {
            let at = format!("mixing_plane.{k}");
            ("patch", text(settings, &at), at)
        });
        pair(g, "mixing_plane", "mixing_plane", &ends);
    }
    for p in mesh.map(Mesh::patches).unwrap_or_default() {
        let (PatchKind::Cyclic, Some(q)) = (&p.kind, &p.periodic_with) else {
            continue;
        };
        let ends = ordered(&p.name, q);
        if named.insert(ends.clone()) {
            let id = g.node("pair", &ends.join("+"), json!({"kind": "periodic", "path": "mesh"}));
            for e in &ends {
                g.edge(&id, "joins", &format!("patch:{e}"), "mesh");
            }
        }
    }
    if let Some((id, pair, _, at)) = &slides {
        let to = g.node("pair", pair, json!({"kind": "missing", "path": at}));
        g.edge(id, "joins", &to, at);
    }

    // the fluid's load on a solved motion
    for (n, m) in entries(settings, "motions") {
        if text(m, "kind") != "solved" {
            continue;
        }
        let (mut from, mut at) = (
            m.get("force_patches").map(strings).unwrap_or_default(),
            format!("motions.{n}.force_patches"),
        );
        if let (true, Some((_, _, zone, _)), Some(mesh)) = (from.is_empty(), &slides, mesh) {
            if text(settings, "mesh.sliding.motion") == n {
                from = rotor_walls(settings, mesh, zone);
                at = "mesh.sliding.motion".into();
            }
        }
        let mut dofs = m.get("dofs").map(strings).unwrap_or_default();
        if dofs.is_empty() {
            dofs.push("rotation".into());
        }
        for p in from {
            for d in &dofs {
                g.edge(&format!("patch:{p}"), "loads", &format!("dof:{n}.{d}"), &at);
            }
        }
    }
}

/// Two names in order.
fn ordered(a: &str, b: &str) -> [String; 2] {
    let mut x = [a.to_string(), b.to_string()];
    x.sort();
    x
}

/// The graph of a flow case: its resolved settings and its mesh, when it was built.
pub fn flow(settings: &Value, mesh: Option<&Mesh>) -> Value {
    let mut g = Graph::new(mesh.map(mesh_regions));
    if mesh.is_some() {
        let zones = walk(settings, crate::mesh_exclude::ZONES)
            .map(strings)
            .unwrap_or_default();
        g.apart
            .extend(zones.iter().map(|z| (format!("cell_zone:{z}"), EXCLUDED)));
    }
    motions(&mut g, settings);
    connectors(&mut g, settings);
    techniques_and_pairs(&mut g, settings, mesh);
    let wall = text(settings, "cosim.patch");
    if !wall.is_empty() {
        let id = g.node("coupling_surface", "cosim", json!({"path": "cosim"}));
        g.edge(&id, "couples", &format!("patch:{wall}"), "cosim.patch");
    }
    for (n, m) in entries(settings, "motions") {
        let file = text(m, "inertia_from.solid_case");
        if !file.is_empty() {
            let at = format!("motions.{n}.inertia_from");
            let id = g.node("solid_case", file, json!({"path": at}));
            g.edge(&id, "couples", &format!("motion:{n}"), &at);
        }
    }
    g.finish()
}

/// The graph of a solid case: its sets, when the mesh was built, and its cyclic pair. `raw` is the file as parsed: the
/// table `[cyclic]` is in a settings tree of its own, and given only when the file has it (ADR 1261, addendum 1).
pub(super) fn solid(raw: Option<&Value>, sets: Option<Regions>) -> Value {
    let mut g = Graph::new(sets);
    if let Some(raw) = raw.filter(|r| walk(r, "cyclic").is_some()) {
        let id = g.node("pair", "cyclic", json!({"kind": "periodic", "path": "cyclic"}));
        for k in ["low", "high"] {
            let at = format!("cyclic.{k}");
            let set = text(raw, &at);
            if !set.is_empty() {
                g.edge(&id, "joins", &format!("surface_set:{set}"), &at);
            }
        }
    }
    g.finish()
}

/// The first `keep` nodes of `graph` and the edges between them, with the count of what is left out.
fn cut(graph: &Value, keep: usize) -> Value {
    let list = |k: &str| graph[k].as_array().map(Vec::as_slice).unwrap_or_default();
    let nodes = &list("nodes")[..keep];
    let ids: BTreeSet<&str> = nodes.iter().map(|n| text(n, "id")).collect();
    let edges: Vec<&Value> = list("edges")
        .iter()
        .filter(|e| ids.contains(text(e, "from")) && ids.contains(text(e, "to")))
        .collect();
    json!({"nodes": nodes, "edges": edges, "omitted": {
        "nodes": list("nodes").len() - keep, "edges": list("edges").len() - edges.len()}})
}

/// Adds `setup_graph` to the finished `reply` (ADR 1261, "The page"): whole when it fits in what `budget` has left, else
/// cut from the end, else `null`.
pub(super) fn attach(reply: &mut Value, graph: &Value, budget: usize) {
    let room = budget.saturating_sub(reply.to_string().len() + ",\"setup_graph\":".len());
    let fits = |v: &Value| v.to_string().len() < room;
    let total = graph["nodes"].as_array().map_or(0, Vec::len);
    reply["setup_graph"] = if fits(graph) {
        graph.clone()
    } else if !fits(&cut(graph, 0)) {
        Value::Null
    } else {
        // the largest cut that fits: its size grows with the nodes kept
        let (mut lo, mut hi) = (0, total);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if fits(&cut(graph, mid)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        cut(graph, lo)
    };
}
