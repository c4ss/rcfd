//! ADR 1564 (F-1083): the family `bladed_rotor_blade` of `build_mesh` through the MCP server: the blades of the head of
//! `bladed_rotor_head` as a solid mesh. The checks A1, A2, W1 to W3, NW, V1 to V3, E1, E2, NE, F1, F2, R and S of the
//! registration. Every test prints its numbers and `met` or `MISSED` per row before its assertion.

mod common;

use common::*;
use rcfd_api::inertia_from::{parse, resolve};
use rcfd_fem::{FaceRef, SolidMesh};
use rcfd_fv::cosim::{InterfaceMap, MapSettings, Unmapped};
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::fmt::Write;
use std::path::{Path, PathBuf};

const HEAD: &str = "bladed_rotor_head";
const BLADE: &str = "bladed_rotor_blade";
const RHO: f64 = 7850.0;
type P = [f64; 3];

/// The rows of one check: printed as they come, asserted at the end.
struct Rows(bool);

impl Rows {
    fn row(&mut self, id: &str, ok: bool, text: impl std::fmt::Display) {
        println!("{id}: {text}: {}", if ok { "met" } else { "MISSED" });
        self.0 &= ok;
    }
    fn end(self) {
        assert!(self.0, "a row is missed");
    }
}

struct Bench {
    root: PathBuf,
    server: McpServer,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let dir = project(&format!("f1083{name}"));
        let root = Project::open(&dir).unwrap().root().to_path_buf();
        let server = server(&root, Policy::default());
        Bench { root, server }
    }

    fn build(&self, family: &str, name: &str, params: &Value) -> Value {
        ok(&call(
            &self.server,
            "build_mesh",
            json!({"family": family, "params": params, "name": name}),
        ))
    }

    fn file(&self, name: &str) -> NativeMesh {
        native_mesh::read_file(self.root.join(format!("meshes/{name}.rcfdmesh"))).unwrap()
    }

    fn solid(&self, name: &str, params: &Value) -> SolidMesh {
        self.build(BLADE, name, params);
        self.file(name).solid.unwrap()
    }

    fn flow(&self, name: &str, params: &Value) -> Mesh {
        self.build(HEAD, name, params);
        self.file(name).mesh.unwrap()
    }

    /// Run a solid case on `mesh` (a path from the case's folder) with `solid_run`: its report and its mass properties.
    fn run(&self, name: &str, mesh: &str, body: &str) -> (Value, Value) {
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"{mesh}\"\n{body}\n[mass_properties]\nsets = [\"blade_1\"]\naxis = [0.0, 0.0, 1.0]\n"
        );
        std::fs::write(self.root.join(format!("cases/{name}.toml")), text).unwrap();
        let out = format!("results/{name}");
        std::fs::create_dir_all(self.root.join(&out)).unwrap();
        ok(&call(
            &self.server,
            "solid_run",
            json!({"path": format!("cases/{name}.toml"), "out_dir": out}),
        ));
        let read = |f: &str| serde_json::from_slice(&std::fs::read(self.root.join(&out).join(f)).unwrap()).unwrap();
        (read("report.json"), read("mass_properties.json"))
    }
}

/// `a` with the keys of `b`.
fn with(mut a: Value, b: Value) -> Value {
    a.as_object_mut().unwrap().extend(b.as_object().unwrap().clone());
    a
}

/// The heads of the registration.
fn d() -> Value {
    json!({})
}
fn t() -> Value {
    json!({"station_radius": [0.2, 0.6, 1.0], "chord": [0.3, 0.3, 0.2], "twist": [40.0, 30.0, 20.0], "thickness": [0.03, 0.03, 0.02]})
}
fn tp() -> Value {
    with(t(), json!({"passage": true}))
}

/// Every file under `root` with its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let (mut out, mut open) = (BTreeMap::new(), vec![root.to_path_buf()]);
    while let Some(dir) = open.pop() {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                open.push(p);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

fn distance(a: P, b: P) -> f64 {
    (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt()
}

/// The largest distance of a point of `a` to its nearest point of `b`.
fn farthest(a: &[P], b: &[P]) -> f64 {
    a.iter()
        .map(|p| b.iter().map(|q| distance(*p, *q)).fold(f64::INFINITY, f64::min))
        .fold(0.0, f64::max)
}

/// The corners of every face of the patch `blade`, as indices of the mesh's points.
fn blade_patch(m: &Mesh) -> Vec<Vec<usize>> {
    let p = m.patches().iter().find(|p| p.name == "blade").unwrap();
    p.faces().map(|f| m.face_points(f).to_vec()).collect()
}

fn positions(faces: &[Vec<usize>], points: &[P]) -> Vec<P> {
    let ids: BTreeSet<usize> = faces.iter().flatten().copied().collect();
    ids.into_iter().map(|i| points[i]).collect()
}

fn wetted(m: &SolidMesh) -> Vec<Vec<usize>> {
    m.surface_set("wetted")
        .unwrap()
        .iter()
        .map(|f| m.face_nodes(*f))
        .collect()
}

/// A position as a key that is equal only for equal numbers (0 and -0 are equal).
fn key(p: P) -> [u64; 3] {
    p.map(|x| (x + 0.0).to_bits())
}

fn corners(faces: &[Vec<usize>], points: &[P]) -> BTreeSet<Vec<[u64; 3]>> {
    faces
        .iter()
        .map(|f| {
            let mut k: Vec<_> = f.iter().map(|&i| key(points[i])).collect();
            k.sort_unstable();
            k
        })
        .collect()
}

#[test]
fn a1_a2_the_files_the_sets_and_the_rebuild() {
    let mut rows = Rows(true);
    let b = Bench::new("a");
    let before = snapshot(&b.root);
    let reply = b.build(BLADE, "t", &t());
    let after = snapshot(&b.root);
    let changed: Vec<&str> = after
        .keys()
        .filter(|k| before.get(*k) != after.get(*k))
        .map(String::as_str)
        .collect();
    rows.row(
        "A1",
        changed == [".rcfd/edits.jsonl", "meshes/t.rcfdmesh", "meshes/t.recipe.json"]
            && before.keys().all(|k| after.contains_key(k)),
        format!("files written {changed:?}"),
    );
    let log = |s: &BTreeMap<String, Vec<u8>>| {
        String::from_utf8(s.get(".rcfd/edits.jsonl").cloned().unwrap_or_default()).unwrap()
    };
    let (old, new) = (log(&before), log(&after));
    let line: Value = serde_json::from_str(new[old.len()..].trim()).unwrap_or_default();
    rows.row(
        "A1",
        line["kind"] == "mesh_built" && line["family"] == BLADE && line["path"] == "meshes/t.rcfdmesh",
        format!("one journal line: {line}"),
    );
    rows.row(
        "A1",
        reply["params"].as_object().map(|p| p.len()) == Some(24),
        "the reply has the head's 24 parameters",
    );

    let m = b.file("t").solid.unwrap();
    let names = [
        m.element_set_names().collect::<Vec<_>>(),
        m.node_set_names().collect(),
        m.surface_set_names().collect(),
    ];
    let want: [&[&str]; 3] = [
        &["all", "blade_1", "blade_2", "blade_3"],
        &["all", "root", "tip", "wetted"],
        &["root", "wetted"],
    ];
    rows.row(
        "A1",
        names.iter().zip(want).all(|(a, b)| a == b),
        format!("sets {names:?}"),
    );
    let mut elements: Vec<usize> = (1..=3)
        .flat_map(|i| m.element_set(&format!("blade_{i}")).unwrap().to_vec())
        .collect();
    elements.sort_unstable();
    rows.row(
        "A1",
        elements == (0..m.n_elements()).collect::<Vec<_>>(),
        format!("the blades' sets hold each of the {} elements once", m.n_elements()),
    );
    let mut sets: Vec<FaceRef> = ["root", "wetted"]
        .iter()
        .flat_map(|s| m.surface_set(s).unwrap().to_vec())
        .collect();
    let mut outer: Vec<FaceRef> = m
        .face_incidence()
        .into_values()
        .filter(|f| f.len() == 1)
        .map(|f| f[0])
        .collect();
    for v in [&mut sets, &mut outer] {
        v.sort_unstable_by_key(|f| (f.element, f.face));
    }
    rows.row(
        "A1",
        sets == outer,
        format!(
            "root and wetted hold {} faces, {} are outer faces",
            sets.len(),
            outer.len()
        ),
    );
    let radii: Vec<f64> = m
        .node_set("root")
        .unwrap()
        .iter()
        .map(|&i| m.nodes()[i][0].hypot(m.nodes()[i][1]))
        .collect();
    rows.row(
        "A1",
        radii.iter().all(|r| (r - 0.2).abs() <= 1e-12),
        format!("{} root nodes on the hub", radii.len()),
    );

    let v = ok(&call(&b.server, "build_mesh", json!({"name": "t", "verify": true})));
    rows.row("A2", v["equal"] == true, format!("verify: equal {}", v["equal"]));
    let other = Bench::new("a2");
    other.build(BLADE, "t", &t());
    let same = std::fs::read(other.root.join("meshes/t.rcfdmesh")).unwrap() == after["meshes/t.rcfdmesh"];
    rows.row("A2", same, "the bytes in two projects");
    rows.end();
}

#[test]
fn w_the_wetted_set_lies_on_the_flow_patch() {
    let mut rows = Rows(true);
    let b = Bench::new("w");
    for (name, params) in [("d", d()), ("t", t()), ("tp", tp())] {
        let solid = b.solid(&format!("{name}s"), &params);
        let flow = b.flow(&format!("{name}f"), &params);
        let (wet, patch) = (wetted(&solid), blade_patch(&flow));
        let (a, c) = (positions(&wet, solid.nodes()), positions(&patch, flow.points()));
        let far = farthest(&a, &c).max(farthest(&c, &a));
        rows.row(
            "W1",
            far <= 1e-12 && a.len() == c.len(),
            format!("{name}: {} and {} nodes, distance {far:e}", a.len(), c.len()),
        );
        let (fa, fc) = (corners(&wet, solid.nodes()), corners(&patch, flow.points()));
        rows.row(
            "W2",
            fa == fc && fa.len() == patch.len(),
            format!(
                "{name}: {} and {} faces, {} common",
                fa.len(),
                fc.len(),
                fa.intersection(&fc).count()
            ),
        );
        // the wall points of a coupling are the points of the patch (amendment 1)
        let areas: Vec<f64> = flow
            .patches()
            .iter()
            .find(|p| p.name == "blade")
            .unwrap()
            .faces()
            .map(|f| flow.face_area(f))
            .collect();
        for (map, settings) in [
            ("projection", MapSettings::projection(1e-9)),
            ("bilinear", MapSettings::bilinear_projection(1e-9)),
        ] {
            let settings = MapSettings {
                unmapped: Unmapped::Nearest,
                ..settings
            };
            let points: Vec<P> = patch.iter().flatten().map(|&i| flow.points()[i]).collect();
            let mut next = 0;
            let of_face: Vec<Vec<usize>> = patch
                .iter()
                .map(|f| {
                    next += f.len();
                    (next - f.len()..next).collect()
                })
                .collect();
            let (_, report) = InterfaceMap::build(solid.nodes(), &wet, &points, of_face.clone(), &settings).unwrap();
            let outside: BTreeSet<usize> = report.outside.iter().copied().collect();
            let off: Vec<f64> = (0..patch.len())
                .filter(|&f| of_face[f].iter().any(|p| outside.contains(p)))
                .map(|f| areas[f])
                .collect();
            let share = off.iter().fold(0.0, |a, x| a + x) / areas.iter().sum::<f64>();
            let max = report.distances.iter().copied().fold(0.0, f64::max);
            rows.row(
                "W3",
                share == 0.0 && report.distances.len() == points.len(),
                format!("{name}, {map}: {share} of the area unmapped, largest distance {max:e}"),
            );
        }
        if name == "d" {
            let centres: Vec<P> = patch
                .iter()
                .map(|f| std::array::from_fn(|k| f.iter().map(|&i| flow.points()[i][k]).sum::<f64>() / f.len() as f64))
                .collect();
            let settings = MapSettings {
                unmapped: Unmapped::Nearest,
                ..MapSettings::projection(1e-9)
            };
            let (_, report) = InterfaceMap::build(solid.nodes(), &wet, &centres, Vec::new(), &settings).unwrap();
            println!(
                "W3: d, the centres of the faces by projection: {} of {} outside (no limit)",
                report.outside.len(),
                centres.len()
            );
        }
    }
    let turned = b.flow("turned", &with(t(), json!({"twist": [41.0, 31.0, 21.0]})));
    let solid = b.file("ts").solid.unwrap();
    let far = farthest(
        &positions(&wetted(&solid), solid.nodes()),
        &positions(&blade_patch(&turned), turned.points()),
    );
    rows.row("NW", far >= 1e-4, format!("one degree more twist: distance {far:e}"));
    rows.end();
}

/// Volume and `integral of r^2 dV` of one blade from its tables: chord and thickness / chord are linear between stations.
fn from_tables(stations: &[[f64; 3]]) -> (f64, f64) {
    let (mut v, mut i) = (0.0, 0.0);
    let x = 0.6f64.sqrt();
    for w in stations.windows(2) {
        let len = w[1][0] - w[0][0];
        // three Gauss points: exact to degree 5
        for (p, g) in [(-x, 5.0 / 18.0), (0.0, 8.0 / 18.0), (x, 5.0 / 18.0)] {
            let s = 0.5 * (1.0 + p);
            let at = |a: f64, b: f64| a + (b - a) * s;
            let (r, c) = (at(w[0][0], w[1][0]), at(w[0][1], w[1][1]));
            let t = c * at(w[0][2] / w[0][1], w[1][2] / w[1][1]);
            v += g * len * c * t;
            i += g * len * c * t * r * r;
        }
    }
    (v, i)
}

/// The largest angle about the axis between two nodes of one element.
fn largest_angle(m: &SolidMesh) -> f64 {
    let mut a = 0.0f64;
    for e in 0..m.n_elements() {
        let n = m.element_nodes(e);
        for &i in n {
            for &j in n {
                let (p, q) = (m.nodes()[i], m.nodes()[j]);
                a = a.max((p[0] * q[1] - p[1] * q[0]).atan2(p[0] * q[0] + p[1] * q[1]).abs());
            }
        }
    }
    a
}

/// The volume of each blade over that of the tables, less 1.
fn volume_errors(m: &SolidMesh, exact: f64) -> Vec<f64> {
    m.element_set_names()
        .filter(|n| n.starts_with("blade_"))
        .map(|n| {
            let v: f64 = m.element_set(n).unwrap().iter().map(|&e| m.element_volume(e)).sum();
            v / exact - 1.0
        })
        .collect()
}

const MATERIAL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n[properties.all]\nelement_set = \"all\"\nformulation = \"incompatible\"\n[constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
const SPIN: &str = "[loads.spin]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = 50.0\n";
const MODES: &str = "[analysis]\ntype = \"modal\"\nmodes = 5\nresidual_test = \"backward\"\n";

#[test]
fn v_volume_and_inertia_are_those_of_the_tables() {
    let mut rows = Rows(true);
    let b = Bench::new("v");
    let td = [[0.2, 0.3, 0.03], [1.0, 0.3, 0.03]];
    let tt = [[0.2, 0.3, 0.03], [0.6, 0.3, 0.03], [1.0, 0.2, 0.02]];
    let mut coarse = 0.0;
    for (name, params, stations) in [("d", d(), &td[..]), ("t", t(), &tt[..])] {
        let m = b.solid(name, &params);
        let (v, i) = from_tables(stations);
        let a = largest_angle(&m);
        let errors = volume_errors(&m, v);
        let limit = 1.0 - a.sin() / a;
        coarse = errors[0].abs();
        rows.row(
            "V1",
            errors.len() == 3 && errors.iter().all(|e| e.abs() <= limit),
            format!("{name}: {v} m^3 a blade, errors {errors:?}, angle {a}, limit {limit:e}"),
        );
        let case = format!(
            "[mesh]\nsource = \"file\"\nfile = \"../meshes/{name}.rcfdmesh\"\n{MATERIAL}{SPIN}[mass_properties]\nsets = [\"all\"]\naxis = [0.0, 0.0, 1.0]\n"
        );
        std::fs::write(b.root.join(format!("cases/{name}.toml")), case).unwrap();
        let spec = parse(
            &json!({"solid_case": format!("{name}.toml"), "set": "all"}),
            "motions.rotor.inertia_from",
        )
        .unwrap();
        let got = resolve(
            &b.root.join("cases"),
            &spec,
            [0.0, 0.0, 1.0],
            [0.0; 3],
            "motions.rotor.inertia_from",
        )
        .unwrap();
        let out = format!("results/{name}");
        std::fs::create_dir_all(b.root.join(&out)).unwrap();
        ok(&call(
            &b.server,
            "solid_run",
            json!({"path": format!("cases/{name}.toml"), "out_dir": out}),
        ));
        let file: Value =
            serde_json::from_slice(&std::fs::read(b.root.join(&out).join("mass_properties.json")).unwrap()).unwrap();
        let written = named(&file, "inertia_about_axis")[0];
        let exact = 3.0 * RHO * i;
        let limit = 1.0 - a.sin() * (2.0 + a.cos()) / (3.0 * a);
        let (e1, e2) = (got / exact - 1.0, written / exact - 1.0);
        rows.row(
            "V2",
            e1.abs() <= limit && e2.abs() <= limit,
            format!(
                "{name}: {exact} kg m^2, inertia_from {got} ({e1:e}), the file {written} ({e2:e}), limit {limit:e}"
            ),
        );
    }
    let fine = b.solid("fine", &with(t(), json!({"n_chord": 16, "n_mid": 4, "n_span": 24})));
    let e = volume_errors(&fine, from_tables(&tt).0)[0].abs();
    rows.row(
        "V3",
        e <= 0.5 * coarse,
        format!(
            "the error of T {coarse:e}, at doubled counts {e:e}, ratio {}",
            e / coarse
        ),
    );
    rows.end();
}

/// Every number of `v` with its place, in the order of the text.
fn numbers(v: &Value, at: &str, out: &mut Vec<(String, f64)>) {
    match v {
        Value::Number(n) => out.push((at.into(), n.as_f64().unwrap())),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .for_each(|(i, x)| numbers(x, &format!("{at}/{i}"), out)),
        Value::Object(o) => o.iter().for_each(|(k, x)| numbers(x, &format!("{at}/{k}"), out)),
        _ => {}
    }
}

/// The numbers of `v` below a key `name`.
fn named(v: &Value, name: &str) -> Vec<f64> {
    let mut all = Vec::new();
    numbers(v, "", &mut all);
    let part = format!("/{name}/");
    all.into_iter()
        .filter(|(at, _)| format!("{at}/").contains(&part))
        .map(|(_, x)| x)
        .collect()
}

/// The largest relative difference of two lists of numbers; infinite for lists of other lengths.
fn relative(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return f64::INFINITY;
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            if x == y {
                0.0
            } else {
                (x - y).abs() / x.abs().max(y.abs())
            }
        })
        .fold(0.0, f64::max)
}

/// The static and the modal run on `mesh`.
fn both(b: &Bench, name: &str, mesh: &str) -> [(Value, Value); 2] {
    [("spin", SPIN), ("modes", MODES)].map(|(k, x)| b.run(&format!("{name}_{k}"), mesh, &format!("{MATERIAL}{x}")))
}

#[test]
fn e1_ne_the_file_and_its_copy_give_the_same_runs() {
    let mut rows = Rows(true);
    let b = Bench::new("e1");
    let solid = b.solid("tp", &tp());
    let copy = NativeMesh {
        solid: Some(solid),
        ..NativeMesh::default()
    };
    native_mesh::write_file(b.root.join("meshes/copy.rcfdmesh"), &copy).unwrap();
    b.solid("thicker", &with(tp(), json!({"thickness": [0.03, 0.03, 0.021]})));
    let all = |name: &str| {
        both(&b, name, &format!("../meshes/{name}.rcfdmesh")).map(|(r, m)| {
            let mut out = Vec::new();
            numbers(&r, "", &mut out);
            numbers(&m, "", &mut out);
            out.into_iter().map(|(_, x)| x).collect::<Vec<_>>()
        })
    };
    let (first, second, other) = (all("tp"), all("copy"), all("thicker"));
    for (k, what) in ["centrifugal", "modal"].iter().enumerate() {
        let r = relative(&first[k], &second[k]);
        rows.row(
            "E1",
            r <= 1e-12,
            format!("{what}: {} numbers, difference {r:e}", first[k].len()),
        );
        let r = relative(&first[k], &other[k]);
        rows.row(
            "NE",
            r >= 1e-3 && first[k].len() == other[k].len(),
            format!("{what}: a thicker tip, difference {r:e}"),
        );
    }
    rows.end();
}

/// The mesh as Gmsh text (2.2) with the named groups `root`, `wetted` and `blade_1`.
fn msh(m: &SolidMesh) -> String {
    let mut s = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n3\n2 1 \"root\"\n2 2 \"wetted\"\n3 3 \"blade_1\"\n$EndPhysicalNames\n",
    );
    writeln!(s, "$Nodes\n{}", m.nodes().len()).unwrap();
    for (i, p) in m.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]).unwrap();
    }
    let mut lines = Vec::new();
    for (group, name) in [(1, "root"), (2, "wetted")] {
        lines.extend(
            m.surface_set(name)
                .unwrap()
                .iter()
                .map(|f| (3, group, m.face_nodes(*f))),
        );
    }
    lines.extend((0..m.n_elements()).map(|e| (5, 3, m.element_nodes(e).to_vec())));
    writeln!(s, "$EndNodes\n$Elements\n{}", lines.len()).unwrap();
    for (i, (kind, group, nodes)) in lines.iter().enumerate() {
        write!(s, "{} {kind} 2 {group} {group}", i + 1).unwrap();
        for n in nodes {
            write!(s, " {}", n + 1).unwrap();
        }
        s.push('\n');
    }
    s + "$EndElements\n"
}

#[test]
fn e2_the_mesh_as_a_gmsh_file_gives_the_same_sets_and_runs() {
    let mut rows = Rows(true);
    let b = Bench::new("e2");
    let m = b.solid("tp", &tp());
    std::fs::write(b.root.join("meshes/tp.msh"), msh(&m)).unwrap();
    let back = rcfd_fem::convert::from_mesh(&rcfd_io::gmsh::read_file(b.root.join("meshes/tp.msh")).unwrap()).unwrap();
    let at = |m: &SolidMesh, nodes: &[usize]| nodes.iter().map(|&i| key(m.nodes()[i])).collect::<BTreeSet<_>>();
    for name in ["root", "wetted"] {
        let faces = |m: &SolidMesh| {
            let f: Vec<_> = m.surface_set(name).unwrap().iter().map(|f| m.face_nodes(*f)).collect();
            corners(&f, m.nodes())
        };
        rows.row(
            "E2",
            faces(&m) == faces(&back) && at(&m, m.node_set(name).unwrap()) == at(&back, back.node_set(name).unwrap()),
            format!("the set {name}: {} faces", faces(&back).len()),
        );
    }
    let blade = |m: &SolidMesh| -> BTreeSet<Vec<[u64; 3]>> {
        let cells = m.element_set("blade_1").unwrap().iter();
        cells
            .map(|&e| at(m, m.element_nodes(e)).into_iter().collect())
            .collect()
    };
    rows.row(
        "E2",
        blade(&m) == blade(&back),
        format!("the set blade_1: {} elements", blade(&back).len()),
    );
    let (built, read) = (
        both(&b, "tp", "../meshes/tp.rcfdmesh"),
        both(&b, "msh", "../meshes/tp.msh"),
    );
    let pick = |r: &[(Value, Value); 2]| {
        let (spin, modes) = (&r[0].0, &r[1].0);
        BTreeMap::from([
            ("largest displacement", named(spin, "max_magnitude")),
            ("largest stress", named(spin, "von_mises_max")),
            ("reaction along the blade", vec![named(&spin["reactions"], "total")[0]]),
            ("frequencies", named(modes, "frequencies")),
            ("mass", named(&r[0].1, "mass")),
            ("inertia", named(&r[0].1, "inertia_about_axis")),
        ])
    };
    let (built, read) = (pick(&built), pick(&read));
    for (what, a) in &built {
        let r = relative(a, &read[what]);
        rows.row("E2", r <= 1e-8, format!("{what}: {a:?}, difference {r:e}"));
    }
    rows.end();
}

#[test]
fn f_the_first_frequencies_are_those_of_a_beam() {
    let mut rows = Rows(true);
    let b = Bench::new("f");
    b.solid("dp", &json!({"passage": true}));
    let body = format!("{MATERIAL}{MODES}").replace("poisson_ratio = 0.3", "poisson_ratio = 0.0");
    let (report, _) = b.run("dp", "../meshes/dp.rcfdmesh", &body);
    let f = named(&report, "frequencies");
    let beam = |k: f64| k * k / (2.0 * PI) * 0.03 * (2.0e11 / (12.0 * RHO)).sqrt() / (0.8 * 0.8);
    let (b1, b2) = (beam(1.875104), beam(4.694091));
    let e = f[0] / b1 - 1.0;
    rows.row(
        "F1",
        e.abs() <= 0.02,
        format!("frequencies {f:?}, first {b1} by beam theory: {e:e}"),
    );
    let e = [f[1], f[2]]
        .map(|x| x / b2 - 1.0)
        .into_iter()
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
        .unwrap();
    rows.row("F2", e.abs() <= 0.04, format!("second flap {b2} by beam theory: {e:e}"));
    rows.end();
}

#[test]
fn r_what_is_refused_and_where() {
    let mut rows = Rows(true);
    let b = Bench::new("r");
    b.build(BLADE, "there", &tp());
    let before = snapshot(&b.root);
    for (params, at, text) in [
        (json!({"thickness": 0.0}), "thickness", "MG005"),
        (json!({"n_blades": 0}), "n_blades", "at least 1"),
        (json!({"r_tip": 1.4}), "r_tip", "r_interface"),
        (json!({"chord": [0.3, 0.2, 0.1]}), "chord", "stations"),
        (json!({"blades": 3}), "blades", "of family bladed_rotor_blade"),
    ] {
        let r = call(
            &b.server,
            "build_mesh",
            json!({"family": BLADE, "params": params, "name": "x"}),
        );
        let e = &r["structuredContent"]["error"];
        let first = &e["data"]["diagnostics"][0];
        let message = first["message"].as_str().unwrap_or_default();
        rows.row(
            "R",
            e["code"] == 1003 && first["path"] == format!("/params/{at}") && message.contains(text),
            format!("{params}: {} at {}: {message}", e["code"], first["path"]),
        );
    }
    let r = call(
        &b.server,
        "build_mesh",
        json!({"family": BLADE, "params": {}, "name": "there"}),
    );
    rows.row("R", err_code(&r) == 1004, format!("an existing name: {}", err_code(&r)));
    rows.row("R", snapshot(&b.root) == before, "nothing is written");
    let schema = serde_json::to_string(&rcfd_api::schema::case_schema().to_json_schema()).unwrap();
    rows.row(
        "S",
        schema.contains("mesh") && !schema.contains("rotor_blade"),
        format!("the case schema, {} bytes, does not name the family", schema.len()),
    );
    rows.end();
}
