//! F-1117 (ADR 1276): the role of every region per physics in the replies of `validate_case` and `inspect_mesh`. R1 and R2
//! the cases r01 to r12 and s01 to s08 of ADR 1276's tables, written out here; R3 the error VC260 with both paths; P1 the
//! budget on a mesh of 400 zones; W1 nothing written; U2 a call with `path`; NC the comparison itself; U1 to U3's
//! recorder. Every case text is assembled from a template, so `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use rcfd_api::solid_case::SolidCase;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BUDGET: usize = 36_000;
/// The zones of mesh W.
const WIDE: usize = 400;
/// The flow cases on mesh Z.
const ON_Z: [&str; 10] = ["r01", "r02", "r03", "r04", "r05", "r06", "r07", "r08", "r09", "r11"];
const SOLID: [&str; 8] = ["s01", "s02", "s03", "s04", "s05", "s06", "s07", "s08"];

// ---- the cases (ADR 1276, "The cases") ----

/// A steady flow case on `mesh` with `tables`; with `heat` a prescribed flow and the energy equation.
fn flow(mesh: &str, heat: bool, tables: &str) -> String {
    let walls: String = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"]
        .iter()
        .map(|w| format!("\n[boundaries.{w}]\nvelocity = \"fixed\"\n"))
        .collect();
    let (frozen, energy) = if heat {
        ("frozen_flow = true\n", "\n[energy]\nenabled = true\n")
    } else {
        ("", "")
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/{mesh}\"\n\n[physics]\nnu = 0.1\n{walls}\n[solver]\nalgorithm = \"simple\"\n{frozen}{energy}{tables}"
    )
}

fn solid_zone(zone: &str) -> String {
    format!("\n[solids.s]\nzone = \"cell_zone\"\ncell_zone = \"{zone}\"\nconductivity = 1.0\ndensity = 1.0\nspecific_heat = 1.0\n")
}

/// The porous source `name` on the cell zone `zone`.
fn porous(name: &str, zone: &str) -> String {
    format!(
        "\n[sources.{name}]\ntype = \"porous\"\nzone = \"cell_zone\"\ncell_zone = \"{zone}\"\nparticle_diameter = 0.001\n"
    )
}

fn flow_texts() -> Vec<(&'static str, String)> {
    let z = |heat, tables: String| flow("z.rcfdmesh", heat, &tables);
    let others = "\n[sources.push]\ntype = \"acceleration\"\nzone = \"cell_zone\"\ncell_zone = \"a\"\nacceleration = [1.0, 0.0, 0.0]\n\n[sources.spin]\ntype = \"rotating_frame\"\nzone = \"cell_zone\"\ncell_zone = \"b\"\nangular_velocity = 1.0\n\n[zone_sources.heat]\nzone = \"cell_zone\"\ncell_zone = \"c\"\nvalue = 1.0\n";
    vec![
        ("r01", z(false, String::new())),
        ("r02", z(true, solid_zone("b"))),
        ("r03", z(false, porous("p", "c"))),
        ("r04", z(true, solid_zone("b") + &porous("p", "c"))),
        ("r05", z(true, solid_zone("b") + &porous("p", "b"))),
        ("r06", z(false, format!("\n[energy]\nenabled = true\n{others}"))),
        (
            "r07",
            z(
                false,
                porous("p", "b").replace("zone = \"cell_zone\"\n", "zone = \"all\"\n"),
            ),
        ),
        ("r08", z(false, porous("p", "bb"))),
        ("r09", z(false, porous("p", "c") + &porous("q", "c"))),
        ("r10", cavity(12, 30)),
        ("r11", z(true, solid_zone("b") + &porous("p", "b") + &porous("q", "b"))),
        (
            "wide",
            flow(
                "w.rcfdmesh",
                false,
                &(porous("p", &wide_name(0)) + &porous("q", &wide_name(WIDE - 1))),
            ),
        ),
    ]
}

/// The file of mesh T: two hexahedra along x on the unit square.
fn two_hexes() -> String {
    let mut nodes = String::new();
    for i in 0..3 {
        for (j, (y, z)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            nodes += &format!("{} {i} {y} {z}\n", 4 * i + j + 1);
        }
    }
    let quad =
        |id: usize, tag: usize, n: [usize; 4]| format!("{id} 3 2 {tag} {tag} {} {} {} {}\n", n[0], n[1], n[2], n[3]);
    let hex = |id: usize, tag: usize, at: usize| {
        let n: Vec<String> = (at..at + 8).map(|k| k.to_string()).collect();
        format!("{id} 5 2 {tag} {tag} {}\n", n.join(" "))
    };
    let mut elements = quad(1, 1, [1, 2, 3, 4]) + &quad(2, 2, [9, 10, 11, 12]);
    let mut id = 3;
    for at in [1, 5] {
        for k in 0..4 {
            let m = (k + 1) % 4;
            elements += &quad(id, 3, [at + k, at + m, at + m + 4, at + k + 4]);
            id += 1;
        }
    }
    elements += &(hex(id, 4, 1) + &hex(id + 1, 5, 5));
    format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n5\n2 1 \"root\"\n2 2 \"end\"\n2 3 \"sides\"\n3 4 \"core\"\n3 5 \"tip\"\n$EndPhysicalNames\n$Nodes\n12\n{nodes}$EndNodes\n$Elements\n{}\n{elements}$EndElements\n",
        id + 1
    )
}

/// A static solid case on `mesh` whose node set `held` is fixed, with `tables`.
fn solid(mesh: &str, held: &str, tables: &str) -> String {
    format!(
        "[mesh]\n{mesh}\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n[constraints.held]\nset = \"{held}\"\ncomponents = [\"x\", \"y\", \"z\"]\n{tables}"
    )
}

/// A node set of the nodes with x in `[lo, hi]`.
fn slab(name: &str, lo: f64, hi: f64) -> String {
    format!("\n[node_sets.{name}]\nbox_min = [{lo:?}, -1.0, -1.0]\nbox_max = [{hi:?}, 9.0, 9.0]\n")
}

fn rigid(name: &str, set: &str) -> String {
    format!("\n[rigid_sets.{name}]\nset = \"{set}\"\nreference = [2.0, 0.5, 0.5]\n")
}

fn solid_texts() -> Vec<(&'static str, String)> {
    let file = "source = \"file\"\nfile = \"../meshes/t.msh\"";
    let t = |tables: String| solid(file, "root", &tables);
    let ends = slab("left", -0.5, 0.1) + &slab("tipn", 0.9, 9.0);
    vec![
        (
            "s02",
            solid(
                "element = \"hex8\"\nlengths = [2.0, 1.0, 1.0]\ndivisions = [4, 1, 1]",
                "xmin",
                &rigid("end", "xmax"),
            ),
        ),
        ("s03", t(slab("tipn", 0.9, 9.0) + &rigid("r", "tipn"))),
        ("s04", t(slab("whole", -9.0, 9.0) + &rigid("r", "whole"))),
        ("s05", t(ends.clone() + &rigid("l", "left") + &rigid("r", "tipn"))),
        ("s06", t(ends + &rigid("l", "left") + &rigid("r", "end"))),
        ("s07", t(rigid("r", "nowhere"))),
        ("s08", t(slab("none", 5.0, 6.0) + &rigid("r", "end"))),
    ]
}

fn wide_name(i: usize) -> String {
    format!("zone_{i:03}_{}", "x".repeat(51))
}

fn mesh_z() -> Mesh {
    let mut m = box_mesh([12, 2, 2], [0.6, 0.2, 0.2], [Grading::Uniform; 3]).unwrap();
    let x: Vec<f64> = m.cell_centres().iter().map(|c| c[0]).collect();
    let cells = |lo: f64, hi: f64| (0..x.len()).filter(|&c| lo < x[c] && x[c] < hi).collect::<Vec<usize>>();
    for (n, lo, hi) in [("a", 0.0, 0.2), ("b", 0.2, 0.4), ("c", 0.4, 0.6), ("ab", 0.0, 0.4)] {
        m.add_cell_zone(n, cells(lo, hi)).unwrap();
    }
    let mid: Vec<usize> = (0..m.n_internal_faces())
        .filter(|&f| (m.face_centres()[f][0] - 0.3).abs() < 1e-9)
        .collect();
    assert_eq!(mid.len(), 4);
    m.add_face_zone("mid", mid).unwrap();
    m
}

fn mesh_w() -> Mesh {
    let mut m = box_mesh([WIDE, 1, 1], [4.0, 0.1, 0.1], [Grading::Uniform; 3]).unwrap();
    for c in 0..WIDE {
        m.add_cell_zone(&wide_name(c), vec![c]).unwrap();
    }
    m
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        if e.path().is_dir() {
            copy_dir(&e.path(), &to.join(e.file_name()));
        } else {
            std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
}

/// Every file under `dir` with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// The meshes a call with `path` names.
const PATHS: [&str; 7] = [
    "meshes/z.rcfdmesh",
    "meshes/w.rcfdmesh",
    "meshes/t.msh",
    "meshes/solid_blade.msh",
    "meshes/cad_export.msh",
    "meshes/rotor_sector",
    "meshes/rotor_stator_360",
];

/// The project of the cases, and the names of its cases.
fn build_project(tag: &str) -> (PathBuf, Vec<String>) {
    let dir = scratch(tag).join("proj");
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    let meshes = dir.join("meshes");
    std::fs::create_dir_all(&meshes).unwrap();
    let eval = here().join("../rcfd-io/tests/data/region_roles");
    for m in ["rotor_sector", "rotor_stator_360"] {
        copy_dir(&eval.join(m), &meshes.join(m));
    }
    for m in ["solid_blade.msh", "cad_export.msh"] {
        std::fs::copy(eval.join(m), meshes.join(m)).unwrap();
    }
    for (name, mesh) in [("z", mesh_z()), ("w", mesh_w())] {
        let native = NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        write_file(&meshes.join(format!("{name}.rcfdmesh")), &native).unwrap();
    }
    std::fs::write(meshes.join("t.msh"), two_hexes()).unwrap();
    let seed = |p: &str| std::fs::read_to_string(here().join("tests").join(p)).unwrap();
    let mut texts = flow_texts();
    texts.push(("r12", seed("validate_case_feature_rules_f1116/f05.toml")));
    texts.push(("s01", seed("validate_case_corrected_f1032/s00.toml")));
    texts.extend(solid_texts());
    let mut names = Vec::new();
    for (n, text) in texts {
        std::fs::write(dir.join(format!("cases/{n}.toml")), text).unwrap();
        names.push(n.to_string());
    }
    (dir, names)
}

/// Every page of `tool` with `args` at `limit`, each with its text's bytes; the refusal instead when there is one.
fn pages(s: &McpServer, tool: &str, args: &Value, limit: Option<u64>) -> Result<Vec<(Value, usize)>, Value> {
    let (mut out, mut offset) = (Vec::new(), 0);
    loop {
        let mut a = args.clone();
        a["offset"] = json!(offset);
        if let Some(l) = limit {
            a["limit"] = json!(l);
        }
        let r = rpc_call(s, tool, a);
        if r.get("error").is_some() || r["result"]["isError"] == true {
            return Err(r);
        }
        let v = ok(&r["result"]);
        let next = v["next_offset"].as_u64();
        out.push((v, result_bytes(&r["result"])));
        match next {
            Some(n) => offset = n,
            None => return Ok(out),
        }
        assert!(out.len() < 1000, "{tool} {args}: too many pages");
    }
}

// ---- the recorder ----

/// U1 to U3's recorder: every page of both tools on every case and mesh path, at the default limit and at 500, one JSON
/// file per case and path in the folder `RCFD_F1117_RECORD`, the project's path replaced. The cases are this file's, those
/// of the example projects, and those of the project folder `RCFD_F1117_PROJECT` when it is given (F-1076's).
#[test]
#[ignore = "ADR 1276 U1 to U3: records the replies to the folder RCFD_F1117_RECORD, run once on the base and once on the head"]
fn u_record_the_replies() {
    let out = PathBuf::from(std::env::var("RCFD_F1117_RECORD").expect("RCFD_F1117_RECORD"));
    std::fs::create_dir_all(&out).unwrap();
    let mut projects = vec![("roles".to_string(), build_project("f1117-u").0)];
    if let Ok(p) = std::env::var("RCFD_F1117_PROJECT") {
        let copy = scratch("f1117-u-given").join("proj");
        copy_dir(Path::new(&p), &copy);
        projects.push(("given".into(), copy));
    }
    for p in ["axial-fan", "quick-start", "wind-tunnel"] {
        let copy = scratch(&format!("f1117-u-{p}")).join("proj");
        let from = here().join("../../example-projects").join(p);
        for e in std::fs::read_dir(&from).unwrap().flatten() {
            let to = copy.join(e.file_name());
            if e.file_name() == "runs" {
                std::fs::create_dir_all(&to).unwrap();
            } else if e.path().is_dir() {
                copy_dir(&e.path(), &to);
            } else {
                std::fs::create_dir_all(&copy).unwrap();
                std::fs::copy(e.path(), to).unwrap();
            }
        }
        projects.push((p.into(), copy));
    }
    let mut n = 0;
    for (project, dir) in projects {
        let s = server(&dir, Policy::default());
        let mut calls: Vec<(String, &str, Value)> = Vec::new();
        let mut names: Vec<String> = std::fs::read_dir(dir.join("cases"))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "toml"))
            .map(|e| e.path().file_stem().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        for c in names {
            let a = json!({"case": format!("cases/{c}.toml")});
            calls.push((format!("{project}-validate-{c}"), "validate_case", a.clone()));
            calls.push((format!("{project}-inspect-{c}"), "inspect_mesh", a));
        }
        if project == "roles" {
            for p in PATHS {
                let name = p.replace(['/', '.'], "_");
                calls.push((format!("{project}-path-{name}"), "inspect_mesh", json!({ "path": p })));
            }
        }
        for (file, tool, args) in calls {
            let all: Vec<Value> = [None, Some(500)]
                .into_iter()
                .map(|limit| match pages(&s, tool, &args, limit) {
                    Ok(p) => p.into_iter().map(|(v, b)| json!({"page": v, "bytes": b})).collect(),
                    Err(e) => e,
                })
                .collect();
            n += all.iter().filter_map(Value::as_array).map(Vec::len).sum::<usize>();
            let mut text = serde_json::to_string(&all).unwrap();
            for d in [
                dir.to_string_lossy().replace('\\', "\\\\"),
                dir.to_string_lossy().replace('\\', "\\\\\\\\"),
                dir.to_string_lossy().replace('\\', "/"),
            ] {
                text = text.replace(&d, "<project>");
            }
            std::fs::write(out.join(format!("{file}.json")), text).unwrap();
        }
    }
    println!("U: {n} pages recorded in {}", out.display());
}

// ---- the expected roles (ADR 1276, "The cases") ----

type Roles = BTreeMap<String, Value>;

/// The regions of case `name` (`<kind>:<name>`) with the `roles` the tables give; `None` for s08, which has none.
fn expected(dir: &Path, name: &str) -> Option<Roles> {
    let zones = |list: &[(&str, &str)]| -> Vec<(String, Value)> {
        list.iter()
            .map(|(z, r)| (format!("cell_zone:{z}"), json!({ "flow": r })))
            .collect()
    };
    let none = |ids: &[&str]| -> Vec<(String, Value)> {
        ids.iter().map(|i| (i.to_string(), json!({ "flow": null }))).collect()
    };
    if ON_Z.contains(&name) {
        let (b, c) = match name {
            "r02" => ("solid", "fluid"),
            "r03" | "r09" => ("fluid", "porous"),
            "r04" => ("solid", "porous"),
            "r05" | "r11" => ("conflict", "fluid"),
            _ => ("fluid", "fluid"),
        };
        let mut v = zones(&[("a", "fluid"), ("b", b), ("c", c), ("ab", "fluid")]);
        v.extend(none(&[
            "patch:xmin",
            "patch:xmax",
            "patch:ymin",
            "patch:ymax",
            "patch:zmin",
            "patch:zmax",
            "face_zone:mid",
        ]));
        return Some(v.into_iter().collect());
    }
    match name {
        "r10" => Some(
            none(&["patch:lid", "patch:walls", "patch:frontAndBack"])
                .into_iter()
                .collect(),
        ),
        "r12" => {
            let mut v = zones(&[("rotor", "solid"), ("stator", "fluid")]);
            v.extend(none(&[
                "patch:hub",
                "patch:rotor_interface",
                "patch:stator_interface",
                "patch:casing",
                "patch:inlet",
                "patch:outlet",
            ]));
            Some(v.into_iter().collect())
        }
        "s08" => None,
        _ => {
            let is_rigid: &[&str] = match name {
                "s02" => &["node_set:xmax", "surface_set:xmax"],
                "s03" => &["node_set:tipn", "node_set:end", "element_set:tip", "surface_set:end"],
                "s05" => &[
                    "node_set:left",
                    "node_set:root",
                    "node_set:tipn",
                    "node_set:end",
                    "element_set:tip",
                    "surface_set:root",
                    "surface_set:end",
                ],
                "s06" => &[
                    "node_set:left",
                    "node_set:root",
                    "node_set:end",
                    "surface_set:root",
                    "surface_set:end",
                ],
                _ => &[],
            };
            let text = std::fs::read_to_string(dir.join(format!("cases/{name}.toml"))).unwrap();
            let case = SolidCase::parse_toml_in(&text, &dir.join("cases")).unwrap();
            let mut out = Roles::new();
            for (kind, names) in ["node_set", "element_set", "surface_set"]
                .iter()
                .zip(case.set_names().unwrap())
            {
                for n in names {
                    let id = format!("{kind}:{n}");
                    let r = name == "s04" || is_rigid.contains(&id.as_str());
                    out.insert(id, json!({"solid": if r { "rigid" } else { "deformable" }}));
                }
            }
            for id in is_rigid {
                assert!(out.contains_key(*id), "{name}: the mesh has no {id}");
            }
            Some(out)
        }
    }
}

/// The differences of the roles a reply gives (`Null` for a region without the field) from the expected ones.
fn differences(got: &Roles, want: &Roles) -> Vec<String> {
    let mut out: Vec<String> = want
        .iter()
        .filter(|(id, r)| got.get(*id) != Some(r))
        .map(|(id, r)| {
            format!(
                "{id}: {} and not {r}",
                got.get(id).map_or("absent".into(), Value::to_string)
            )
        })
        .collect();
    out.extend(
        got.keys()
            .filter(|id| !want.contains_key(*id))
            .map(|id| format!("{id}: not expected")),
    );
    out
}

/// The regions of the mesh in the graph of a `validate_case` page, each with its `roles`.
fn graph_roles(page: &Value) -> Roles {
    let g = &page["setup_graph"];
    assert!(g.get("omitted").is_none() && g["nodes"].is_array(), "the graph is cut");
    g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["type"] == "region" && n["state"] == "mesh")
        .map(|n| (n["id"].as_str().unwrap().to_string(), n["roles"].clone()))
        .collect()
}

fn regions(pages: &[(Value, usize)]) -> Vec<Value> {
    pages
        .iter()
        .flat_map(|(p, _)| p["regions"].as_array().unwrap().iter().cloned())
        .collect()
}

fn inventory_roles(pages: &[(Value, usize)]) -> Roles {
    let id = |r: &Value| format!("{}:{}", r["entity"].as_str().unwrap(), r["name"].as_str().unwrap());
    regions(pages).iter().map(|r| (id(r), r["roles"].clone())).collect()
}

// ---- the calls, made once ----

struct Run {
    dir: PathBuf,
    names: Vec<String>,
    validate: BTreeMap<String, Vec<(Value, usize)>>,
    inspect: BTreeMap<String, Result<Vec<(Value, usize)>, Value>>,
    paths: Vec<Vec<(Value, usize)>>,
    /// The replies on mesh W at the limits of P1.
    wide_inspect: Vec<Vec<(Value, usize)>>,
    wide_validate: Vec<Vec<(Value, usize)>>,
    /// Files changed, added and removed by the calls.
    written: [usize; 3],
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let (dir, names) = build_project("f1117");
        let before = snapshot(&dir);
        let s = server(&dir, Policy::default());
        let (mut validate, mut inspect) = (BTreeMap::new(), BTreeMap::new());
        for n in names.iter().filter(|n| *n != "wide") {
            let a = json!({"case": format!("cases/{n}.toml")});
            validate.insert(n.clone(), pages(&s, "validate_case", &a, None).unwrap());
            inspect.insert(n.clone(), pages(&s, "inspect_mesh", &a, None));
        }
        let paths = PATHS
            .iter()
            .map(|p| pages(&s, "inspect_mesh", &json!({ "path": p }), None).unwrap())
            .collect();
        let wide = json!({"case": "cases/wide.toml"});
        let at = |tool: &str, limits: [u64; 2]| limits.map(|l| pages(&s, tool, &wide, Some(l)).unwrap()).to_vec();
        let wide_inspect = at("inspect_mesh", [100, 500]);
        let wide_validate = at("validate_case", [200, 500]);
        drop(s);
        let after = snapshot(&dir);
        let changed = before
            .iter()
            .filter(|(p, b)| after.get(*p).is_some_and(|a| a != *b))
            .count();
        let added = after.keys().filter(|p| !before.contains_key(*p)).count();
        let removed = before.keys().filter(|p| !after.contains_key(*p)).count();
        Run {
            dir,
            names,
            validate,
            inspect,
            paths,
            wide_inspect,
            wide_validate,
            written: [changed, added, removed],
        }
    })
}

#[test]
fn r1_validate_case_gives_every_region_the_expected_role() {
    let r = run();
    let (mut bad, mut n) = (Vec::new(), 0);
    for name in r.validate.keys() {
        let got = graph_roles(&r.validate[name][0].0);
        let d = match expected(&r.dir, name) {
            Some(want) => differences(&got, &want),
            None => got
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(id, v)| format!("{id}: {v} and not none"))
                .collect(),
        };
        println!("R1 {name}: {} regions, {} differences", got.len(), d.len());
        n += got.len();
        assert!(!got.is_empty(), "R1 {name}: no region");
        bad.extend(d.into_iter().map(|x| format!("{name}: {x}")));
        // a region that is not in the mesh has no role
        for node in r.validate[name][0].0["setup_graph"]["nodes"].as_array().unwrap() {
            if node["state"] != "mesh" && node.get("roles").is_some() {
                bad.push(format!("{name}: roles on {node}"));
            }
        }
    }
    println!("R1: {} cases, {n} regions, {} differences", r.validate.len(), bad.len());
    assert_eq!(r.validate.len(), 20);
    assert!(bad.is_empty(), "R1: {bad:#?}");
}

#[test]
fn r2_inspect_mesh_gives_the_same_roles() {
    let r = run();
    let (mut bad, mut taken) = (Vec::new(), Vec::new());
    for (name, reply) in &r.inspect {
        let p = match reply {
            Ok(p) => p,
            Err(e) => {
                println!(
                    "R2 {name}: refused: {}",
                    e["result"]["structuredContent"]["error"]["message"]
                );
                if name == "s08" {
                    let text = e.to_string();
                    assert!(text.contains("node_sets.none"), "R2 s08: {text}");
                }
                assert!(
                    ["r08", "r12", "s08"].contains(&name.as_str()),
                    "R2: inspect_mesh refuses {name}: {e}"
                );
                continue;
            }
        };
        let got = inventory_roles(p);
        let want = expected(&r.dir, name).unwrap();
        let d = differences(&got, &want);
        println!("R2 {name}: {} regions, {} differences", got.len(), d.len());
        bad.extend(d.into_iter().map(|x| format!("{name}: {x}")));
        if got != graph_roles(&r.validate[name][0].0) {
            bad.push(format!("{name}: not the roles of validate_case"));
        }
        taken.push(name.as_str());
    }
    println!("R2: {} cases: {taken:?}, {} differences", taken.len(), bad.len());
    assert!(taken.iter().filter(|n| SOLID.contains(n)).count() == 7);
    assert!(bad.is_empty(), "R2: {bad:#?}");
}

#[test]
fn r3_two_roles_are_an_error_with_every_path() {
    let r = run();
    for (name, pages) in &r.validate {
        let paths: &[&str] = match name.as_str() {
            "r05" => &["solids.s.cell_zone", "sources.p.cell_zone"],
            "r11" => &["solids.s.cell_zone", "sources.p.cell_zone", "sources.q.cell_zone"],
            _ => &[],
        };
        let v = &pages[0].0;
        assert!(v.get("diagnostics_omitted").is_none(), "R3 {name}");
        let found: Vec<&Value> = v["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["code"] == "VC260")
            .collect();
        assert_eq!(found.len(), usize::from(!paths.is_empty()), "R3 {name}: {found:#?}");
        let inspected = r.inspect[name].as_ref().map(|p| regions(p)).unwrap_or_default();
        let errors: Vec<&Value> = inspected.iter().filter(|x| x.get("role_error").is_some()).collect();
        let Some(d) = found.first() else {
            assert!(errors.is_empty(), "R3 {name}: {errors:#?}");
            continue;
        };
        println!("R3 {name}: {d}");
        assert_eq!(d["severity"], "error");
        assert_eq!(v["ok"], false);
        assert_eq!(d["region"], "b");
        assert_eq!(d["path"], paths[0]);
        assert_eq!(d["roles"], json!(["solid", "porous"]));
        assert_eq!(d["paths"], json!(paths));
        let message = d["message"].as_str().unwrap();
        assert!(paths.iter().all(|p| message.contains(p)), "R3 {name}: {message}");
        assert_eq!(errors.len(), 1, "R3 {name}");
        assert_eq!(errors[0]["name"], "b");
        let e = &errors[0]["role_error"];
        assert_eq!((&e["roles"], &e["paths"]), (&d["roles"], &d["paths"]), "R3 {name}");
        assert_eq!(e["message"], d["message"], "R3 {name}");
    }
}

/// U2's part that stays as a test: a call with `path` has no case and so no role.
#[test]
fn u2_a_mesh_by_path_has_no_roles() {
    let mut n = 0;
    for (path, p) in PATHS.iter().zip(&run().paths) {
        for x in regions(p) {
            assert!(
                x.get("roles").is_none() && x.get("role_error").is_none(),
                "U2 {path}: {x}"
            );
            n += 1;
        }
    }
    println!("U2: {n} regions of {} meshes, none with a role", PATHS.len());
}

#[test]
fn p1_the_roles_stay_in_the_budget() {
    let r = run();
    for (limit, p) in [100, 500].into_iter().zip(&r.wide_inspect) {
        let largest = p.iter().map(|(_, b)| *b).max().unwrap();
        let all = regions(p);
        let zones: Vec<&Value> = all.iter().filter(|x| x["entity"] == "cell_zone").collect();
        let count = |role: &str| zones.iter().filter(|z| z["roles"] == json!({ "flow": role })).count();
        println!(
            "P1 inspect_mesh at {limit}: {} pages, the largest {largest} bytes (limit {BUDGET}); {} zones, {} porous, {} fluid",
            p.len(),
            zones.len(),
            count("porous"),
            count("fluid")
        );
        assert!(largest <= BUDGET);
        assert_eq!(
            (zones.len(), count("porous"), count("fluid")),
            (WIDE, 2, WIDE - 2),
            "P1 at {limit}"
        );
    }
    for (limit, p) in [200, 500].into_iter().zip(&r.wide_validate) {
        let largest = p.iter().map(|(_, b)| *b).max().unwrap();
        let mut given = 0;
        for (v, _) in p {
            for n in v["setup_graph"]["nodes"].as_array().into_iter().flatten() {
                assert!(n["type"] != "region" || n.get("roles").is_some(), "P1: {n}");
                given += 1;
            }
        }
        println!(
            "P1 validate_case at {limit}: {} pages, the largest {largest} bytes (limit under {BUDGET}), {given} nodes",
            p.len()
        );
        assert!(largest < BUDGET);
    }
}

#[test]
fn w1_nothing_is_written() {
    println!("W1: files changed, added, removed: {:?}", run().written);
    assert_eq!(run().names.len(), 21);
    assert_eq!(run().written, [0, 0, 0]);
}

/// NC: the comparison sees a role changed, a role removed and a region removed.
#[test]
fn nc_the_comparison_sees_a_difference() {
    let r = run();
    let want = expected(&r.dir, "r04").unwrap();
    let got = graph_roles(&r.validate["r04"][0].0);
    assert!(differences(&got, &want).is_empty());
    let (mut a, mut b, mut c) = (got.clone(), got.clone(), got);
    a.insert("cell_zone:b".into(), json!({"flow": "fluid"}));
    b.insert("cell_zone:c".into(), Value::Null);
    c.remove("cell_zone:a");
    let counts = [a, b, c].map(|x| differences(&x, &want).len());
    println!("NC: a role changed, a role removed, a region removed: {counts:?} differences");
    assert_eq!(counts, [1, 1, 1]);
}
