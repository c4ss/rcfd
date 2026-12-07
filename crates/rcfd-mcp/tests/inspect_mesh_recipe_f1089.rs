//! ADR 1003 (F-1089): `inspect_mesh` and `list_meshes` report a native mesh file's recipe, provided structures and
//! origin (`mesh_origin` in `inspect_mesh`, amendment 1; `origin` in `list_meshes`). Checks C1 to C7, D0 and D1 of the
//! registration. "The file's own" is what `rcfd_io::native_mesh::read_file`
//! returns, taken here and never through the workspace code. D1 is an ignored record: it compares the replies of the
//! set D with the replies the same test made at the base commit (`F1089_REPLIES`, `F1089_BASE`).

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_io::native_mesh::{self, InterfaceBlocks, Lattice, LayerStackRecord, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::gen::{self, Grading};
use rcfd_mesh::layering::{ExtrudedStack, LayerStack, Section};
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_workspace::project::Project;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const BUDGET: usize = 36_000;
/// The keys ADR 1003 (amendment 1) adds to `inspect_mesh`.
const NEW_KEYS: [&str; 3] = ["mesh_origin", "recipe", "provided"];

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/region_roles")
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &dst.join(e.file_name()));
        } else {
            std::fs::copy(&p, dst.join(e.file_name())).unwrap();
        }
    }
}

/// Every file under `root` with its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn go(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                go(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    let mut out = BTreeMap::new();
    go(root, root, &mut out);
    out
}

fn file_case(f: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{f}\"\n")
}

/// P0 of the registration in the project folder `root` (which holds `cases/cavity.toml`).
fn make_p0(root: &Path, s: &McpServer) {
    let m = root.join("meshes");
    std::fs::create_dir_all(&m).unwrap();
    std::fs::copy(data().join("cad_export.msh"), m.join("a.msh")).unwrap();
    std::fs::copy(data().join("solid_blade.msh"), m.join("solid_blade.msh")).unwrap();
    copy_dir(&data().join("rotor_sector"), &m.join("rotor_sector"));
    copy_dir(&data().join("rotor_stator_360"), &m.join("rotor_stator_360"));
    let r = call(
        s,
        "define_region",
        json!({"recipe": "meshes/r.recipe.json", "source": "meshes/a.msh",
            "step": {"kind": "cell_zone", "name": "all", "select": {"by": "box", "min": [-1e9, -1e9, -1e9], "max": [1e9, 1e9, 1e9]}}}),
    );
    assert_eq!(r["isError"], false, "set-up: define_region {r}");
    std::fs::write(root.join("cases/a.toml"), file_case("../meshes/a.msh")).unwrap();
    std::fs::write(root.join("cases/r.toml"), file_case("../meshes/r.recipe.json")).unwrap();
}

/// The build calls B0 to B3: (name, params).
fn builds() -> Vec<(&'static str, Value)> {
    vec![
        ("b0", json!({})),
        ("b1", json!({"nx": 8, "ny": 5, "lx": 2.0})),
        ("b2", json!({"nx": 1, "ny": 1})),
        ("b3", json!({"nx": 40, "ny": 3, "ly": 0.5})),
    ]
}

fn sector_mesh() -> Mesh {
    let text = "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = 8\nny = 6\nnz = 8\nr_in = 0.5\nr_out = 1.0\nlz = 0.5\nsector_angle = 40.0\n";
    rcfd_api::sim::build_mesh(&Case::parse_toml(text).unwrap()).unwrap()
}

fn cavity_mesh() -> Mesh {
    rcfd_api::sim::build_mesh(&Case::parse_toml("[mesh]\n").unwrap()).unwrap()
}

fn lattice() -> Lattice {
    let w = |n: &str| (n.to_string(), PatchKind::Wall);
    Lattice {
        coords: [
            (0..=7).map(|i| i as f64 / 7.0).collect(),
            (0..=3).map(|i| i as f64 / 3.0).collect(),
            vec![0.0, 0.1],
        ],
        axes: [true, true, false],
        max_level: 2,
        patches: [
            w("walls"),
            w("walls"),
            w("walls"),
            w("lid"),
            ("frontAndBack".to_string(), PatchKind::Empty),
            ("frontAndBack".to_string(), PatchKind::Empty),
        ],
    }
}

fn planar_stack() -> LayerStack {
    LayerStack::uniform(5, 0.3, [3, 2], [0.1, 0.2], 0.2, 1.5).unwrap()
}

fn extruded_stack() -> ExtrudedStack {
    ExtrudedStack::uniform(Section::rect([2, 2], [0.1, 0.2]).unwrap(), 4, 0.3, 0.2, 1.5).unwrap()
}

fn interface_blocks() -> InterfaceBlocks {
    InterfaceBlocks {
        a: gen::annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap(),
        a_patch: "outer".into(),
        b: gen::annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap(),
        b_patch: "inner".into(),
    }
}

fn s1() -> NativeMesh {
    let mut nm = NativeMesh {
        mesh: Some(sector_mesh()),
        recipe: Some(json!({"form": 1, "steps": [{"kind": "cell_zone", "name": "z"}]})),
        ..NativeMesh::default()
    };
    nm.provided.lattice = Some(lattice());
    nm.provided.layer_stack = Some(LayerStackRecord::Planar(planar_stack()));
    nm.provided.interface_blocks = Some(interface_blocks());
    nm.provided.recipe_counts = [("nx", 8u64), ("ny", 6), ("nz", 8)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    nm
}

fn s2() -> NativeMesh {
    let mut nm = NativeMesh {
        mesh: Some(cavity_mesh()),
        ..NativeMesh::default()
    };
    nm.provided.layer_stack = Some(LayerStackRecord::Extruded(extruded_stack()));
    nm
}

/// P1 less P0: the built meshes, S1, S2, T, G and `cases/b1.toml`.
fn add_p1(root: &Path, s: &McpServer) {
    for (name, params) in builds() {
        let r = call(
            s,
            "build_mesh",
            json!({"family": "cavity_2d", "params": params, "name": name}),
        );
        assert_eq!(r["isError"], false, "set-up: build_mesh {name}: {r}");
    }
    let m = root.join("meshes");
    std::fs::write(m.join("s1.rcfdmesh"), native_mesh::to_bytes(&s1()).unwrap()).unwrap();
    std::fs::write(m.join("s2.rcfdmesh"), native_mesh::to_bytes(&s2()).unwrap()).unwrap();
    let b0 = std::fs::read(m.join("b0.rcfdmesh")).unwrap();
    std::fs::write(m.join("t.rcfdmesh"), &b0[..64]).unwrap();
    std::fs::copy(m.join("a.msh"), m.join("g.rcfdmesh")).unwrap();
    std::fs::write(root.join("cases/b1.toml"), file_case("../meshes/b1.rcfdmesh")).unwrap();
}

/// A fresh P1 project: (root, server).
fn p1(tag: &str) -> (PathBuf, McpServer) {
    let dir = project(&format!("f1089{tag}"));
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let s = server(&root, Policy::default());
    make_p0(&root, &s);
    add_p1(&root, &s);
    (root, s)
}

fn inspect_path(s: &McpServer, p: &str) -> Value {
    ok(&call(s, "inspect_mesh", json!({ "path": p })))
}

/// The periodic pairs of a mesh's patches, each pair once at its first patch.
fn pairs_of(m: &Mesh) -> Vec<(String, String, bool)> {
    let mut out: Vec<(String, String, bool)> = Vec::new();
    for p in m.patches() {
        if let Some(q) = &p.periodic_with {
            if !out.iter().any(|(a, b, _)| a == q && b == &p.name) {
                out.push((p.name.clone(), q.clone(), p.rotation.is_some()));
            }
        }
    }
    out
}

fn reply_pairs(v: &Value) -> Vec<(String, String, bool)> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|x| {
                    (
                        x["patch"].as_str().unwrap_or_default().to_string(),
                        x["partner"].as_str().unwrap_or_default().to_string(),
                        x["rotation"].as_bool().unwrap_or(false),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// C1: the built meshes report their recipe file's recipe and the file's own counts.
#[test]
fn c1_built_meshes_report_the_recipe_and_counts_of_the_file() {
    let (root, s) = p1("c1");
    let mut bad = 0;
    for (name, params) in builds() {
        let rel = format!("meshes/{name}.rcfdmesh");
        let r = inspect_path(&s, &rel);
        let nm = native_mesh::read_file(root.join(&rel)).unwrap();
        let file_recipe: Value =
            serde_json::from_slice(&std::fs::read(root.join(format!("meshes/{name}.recipe.json"))).unwrap()).unwrap();
        let m = nm.mesh.clone().unwrap();
        let i = r["recipe"] == file_recipe && nm.recipe.as_ref() == Some(&r["recipe"]);
        let ii = r["mesh_origin"] == "built";
        let rc = r["provided"]["recipe_counts"].as_object().cloned().unwrap_or_default();
        let iii = !nm.provided.recipe_counts.is_empty()
            && rc.len() == nm.provided.recipe_counts.len()
            && nm
                .provided
                .recipe_counts
                .iter()
                .all(|(k, v)| rc.get(k).and_then(Value::as_u64) == Some(*v));
        let n = |k: &str| r[k].as_u64();
        let iv = n("cells") == Some(m.n_cells() as u64)
            && n("faces") == Some(m.n_faces() as u64)
            && n("internal_faces") == Some(m.n_internal_faces() as u64)
            && n("boundary_faces") == Some(m.n_boundary_faces() as u64)
            && n("points") == Some(m.n_points() as u64);
        let pv = &r["provided"];
        let v = pv["lattice"].is_null()
            && pv["layer_stack"].is_null()
            && pv["interface_blocks"].is_null()
            && nm.provided.lattice.is_none()
            && nm.provided.layer_stack.is_none()
            && nm.provided.interface_blocks.is_none()
            && pv["periodic_pairs"] == json!([])
            && m.patches().iter().all(|p| p.periodic_with.is_none());
        let vi = r["source"] == json!({"path": rel, "format": "rcfdmesh"});
        let given = params.as_object().cloned().unwrap_or_default();
        let vii = ["lx", "ly", "nx", "ny"]
            .iter()
            .all(|p| r["recipe"]["steps"][0]["params"][*p]["default"] == json!(!given.contains_key(*p)));
        let items = [i, ii, iii, iv, v, vi, vii];
        let miss = items.iter().filter(|x| !**x).count();
        bad += miss;
        println!(
            "C1 {name}: recipe equal {i}, origin {} ({ii}), recipe_counts {:?} = file {:?} ({iii}), cells {} faces {} internal {} boundary {} points {} = file {} {} {} {} {} ({iv}), no other structure ({v}), source ({vi}), tags ({vii}): {miss} differing",
            r["mesh_origin"],
            rc,
            nm.provided.recipe_counts,
            r["cells"],
            r["faces"],
            r["internal_faces"],
            r["boundary_faces"],
            r["points"],
            m.n_cells(),
            m.n_faces(),
            m.n_internal_faces(),
            m.n_boundary_faces(),
            m.n_points()
        );
    }
    println!("C1: 4 meshes, {bad} differing items: {}", met(bad == 0));
    assert_eq!(bad, 0, "C1 missed");
}

/// C2: the case form on a built mesh reports what the path form reports.
#[test]
fn c2_a_case_on_a_built_mesh_reports_the_same() {
    let (_root, s) = p1("c2");
    let c = ok(&call(&s, "inspect_mesh", json!({"case": "cases/b1.toml"})));
    let p = inspect_path(&s, "meshes/b1.rcfdmesh");
    let same: Vec<bool> = NEW_KEYS.iter().map(|k| !c[*k].is_null() && c[*k] == p[*k]).collect();
    let ok_all = same.iter().all(|x| *x);
    println!(
        "C2: origin {} / {}, recipe equal {}, provided equal {}: {}",
        c["mesh_origin"],
        p["mesh_origin"],
        same[1],
        same[2],
        met(ok_all)
    );
    assert!(ok_all, "C2 missed");
}

/// C3: the provided structures of S1 and S2 report their own counts and names.
#[test]
fn c3_provided_structures_report_their_own_counts() {
    let (_root, s) = p1("c3");
    let mut bad = Vec::new();
    let mut check = |what: &str, ok: bool| {
        if !ok {
            bad.push(what.to_string());
        }
    };
    let r = inspect_path(&s, "meshes/s1.rcfdmesh");
    let w = s1();
    let pv = &r["provided"];
    check("s1 origin", r["mesh_origin"] == "recipe");
    check("s1 recipe", Some(&r["recipe"]) == w.recipe.as_ref());
    let l = lattice();
    let cells: Vec<usize> = l.coords.iter().map(|c| c.len() - 1).collect();
    check(
        "lattice cells",
        pv["lattice"]["cells"] == json!(cells) && cells == vec![7, 3, 1],
    );
    check("lattice axes", pv["lattice"]["axes"] == json!(l.axes));
    check("lattice max_level", pv["lattice"]["max_level"] == json!(2));
    let lp: Vec<Value> = l
        .patches
        .iter()
        .map(|(n, k)| json!({"name": n, "kind": format!("{k:?}").to_lowercase()}))
        .collect();
    check("lattice patches", pv["lattice"]["patches"] == json!(lp));
    let ps = planar_stack();
    let nl = ps.xs.len() - 1;
    check(
        "planar stack",
        pv["layer_stack"]
            == json!({"form": "planar", "layers": nl, "cross": ps.cross, "cells": nl * ps.cross[0] * ps.cross[1]})
            && nl == 5
            && nl * 6 == 30,
    );
    let ib = interface_blocks();
    let blk =
        |p: &str, m: &Mesh| json!({"patch": p, "cells": m.n_cells(), "faces": m.n_faces(), "points": m.n_points()});
    check(
        "interface blocks",
        pv["interface_blocks"] == json!({"a": blk(&ib.a_patch, &ib.a), "b": blk(&ib.b_patch, &ib.b)}),
    );
    let want_pairs = pairs_of(w.mesh.as_ref().unwrap());
    check(
        "periodic pairs",
        !want_pairs.is_empty() && reply_pairs(&pv["periodic_pairs"]) == want_pairs,
    );
    check(
        "recipe_counts",
        pv["recipe_counts"] == json!({"nx": 8, "ny": 6, "nz": 8}),
    );
    println!(
        "C3 S1: origin {}, lattice {}, stack {}, blocks {}, pairs {} (want {:?}), counts {}",
        r["mesh_origin"],
        pv["lattice"]["cells"],
        pv["layer_stack"],
        pv["interface_blocks"],
        pv["periodic_pairs"],
        want_pairs,
        pv["recipe_counts"]
    );
    let r2 = inspect_path(&s, "meshes/s2.rcfdmesh");
    let p2 = &r2["provided"];
    check("s2 origin", r2["mesh_origin"] == "imported");
    check("s2 recipe", r2["recipe"].is_null());
    let es = extruded_stack();
    let n2 = es.xs.len() - 1;
    let names: Vec<String> = es.section.patches.iter().map(|(n, _)| n.clone()).collect();
    check(
        "extruded stack",
        p2["layer_stack"]
            == json!({"form": "extruded", "layers": n2, "section_points": es.section.points.len(),
                "section_cells": es.section.cells.len(), "section_patches": names,
                "cells": n2 * es.section.cells.len()}),
    );
    check(
        "s2 others",
        p2["lattice"].is_null()
            && p2["interface_blocks"].is_null()
            && p2["periodic_pairs"] == json!([])
            && p2["recipe_counts"] == json!({}),
    );
    println!(
        "C3 S2: origin {}, recipe {}, stack {} (written: {} layers, {} section points, {} section cells, {:?})",
        r2["mesh_origin"],
        r2["recipe"],
        p2["layer_stack"],
        n2,
        es.section.points.len(),
        es.section.cells.len(),
        names
    );
    println!("C3: differing items {:?}: {}", bad, met(bad.is_empty()));
    assert!(bad.is_empty(), "C3 missed");
}

/// C4: `list_meshes` gives the origin of the `.rcfdmesh` rows and nothing new on the others.
#[test]
fn c4_list_meshes_gives_the_origin_of_native_files() {
    let (_root, s) = p1("c4");
    let l = ok(&call(&s, "list_meshes", json!({})));
    let rows = l["meshes"].as_array().cloned().unwrap_or_default();
    let want: BTreeMap<&str, Value> = [
        ("meshes/b0.rcfdmesh", json!("built")),
        ("meshes/b1.rcfdmesh", json!("built")),
        ("meshes/b2.rcfdmesh", json!("built")),
        ("meshes/b3.rcfdmesh", json!("built")),
        ("meshes/s1.rcfdmesh", json!("recipe")),
        ("meshes/s2.rcfdmesh", json!("imported")),
        ("meshes/t.rcfdmesh", Value::Null),
        ("meshes/g.rcfdmesh", Value::Null),
    ]
    .into_iter()
    .collect();
    let five: BTreeSet<&str> = ["path", "kind", "bytes", "files", "used_by"].into_iter().collect();
    let (mut origins_ok, mut others_bad) = (0, Vec::new());
    for r in &rows {
        let p = r["path"].as_str().unwrap_or_default();
        let keys: BTreeSet<&str> = r.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        match want.get(p) {
            Some(o) => {
                let mut k6 = five.clone();
                k6.insert("origin");
                if keys == k6 && &r["origin"] == o {
                    origins_ok += 1;
                } else {
                    println!("C4 row {p}: {r}");
                }
            }
            None if keys != five => others_bad.push(p.to_string()),
            None => {}
        }
    }
    let b1 = rows.iter().find(|r| r["path"] == "meshes/b1.rcfdmesh");
    let used = b1.is_some_and(|r| r["used_by"] == json!(["cases/b1.toml"]));
    let all = origins_ok == 8 && others_bad.is_empty() && used && l["total"] == json!(rows.len());
    println!(
        "C4: {} rows, {origins_ok} of 8 origins as stated, other rows with another key {:?}, b1 used_by {}: {}",
        rows.len(),
        others_bad,
        b1.map(|r| r["used_by"].clone()).unwrap_or(Value::Null),
        met(all)
    );
    assert!(all, "C4 missed");
}

/// The calls of C1 to C4 with their `structuredContent` texts.
fn c_calls(s: &McpServer) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut take = |label: String, v: Value| out.push((label, serde_json::to_string(&ok(&v)).unwrap().len()));
    for (name, _) in builds() {
        let p = format!("meshes/{name}.rcfdmesh");
        take(p.clone(), call(s, "inspect_mesh", json!({ "path": p })));
    }
    take(
        "cases/b1.toml".into(),
        call(s, "inspect_mesh", json!({"case": "cases/b1.toml"})),
    );
    for n in ["s1", "s2"] {
        let p = format!("meshes/{n}.rcfdmesh");
        take(p.clone(), call(s, "inspect_mesh", json!({ "path": p })));
    }
    take("list_meshes".into(), call(s, "list_meshes", json!({})));
    out
}

/// C5: every reply of C1 to C4 stays under the budget.
#[test]
fn c5_replies_stay_under_the_budget() {
    let (_root, s) = p1("c5");
    let sizes = c_calls(&s);
    let worst = sizes.iter().map(|(_, n)| *n).max().unwrap_or(0);
    let all = sizes.iter().all(|(_, n)| *n <= BUDGET);
    println!("C5: {sizes:?}; largest {worst} bytes, limit {BUDGET}: {}", met(all));
    assert!(all, "C5 missed");
}

/// C6: a truncated native file is refused with its place.
#[test]
fn c6_a_truncated_native_file_is_refused_with_its_place() {
    let (_root, s) = p1("c6");
    let r = call(&s, "inspect_mesh", json!({"path": "meshes/t.rcfdmesh"}));
    let e = &r["structuredContent"]["error"];
    let msg = e["message"].as_str().unwrap_or_default();
    let all = r["isError"] == true && e["code"] == 1003 && msg.contains("meshes/t.rcfdmesh");
    println!(
        "C6: isError {}, code {}, message {msg:?}: {}",
        r["isError"],
        e["code"],
        met(all)
    );
    assert!(all, "C6 missed");
}

/// C7: the inspect and list calls write nothing.
#[test]
fn c7_inspect_and_list_write_nothing() {
    let (root, s) = p1("c7");
    let before = snapshot(&root);
    let _ = c_calls(&s);
    let _ = call(&s, "inspect_mesh", json!({"path": "meshes/t.rcfdmesh"}));
    let after = snapshot(&root);
    let changed: Vec<&String> = before
        .keys()
        .chain(after.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    println!(
        "C7: {} files, changed {changed:?}: {}",
        after.len(),
        met(changed.is_empty())
    );
    assert!(changed.is_empty(), "C7 missed");
}

/// The calls of the set D on P1 that name no native file: (label, tool, args).
fn d_other_calls() -> Vec<(String, &'static str, Value)> {
    let mut v = Vec::new();
    for p in [
        "meshes/a.msh",
        "meshes/solid_blade.msh",
        "meshes/rotor_sector",
        "meshes/rotor_stator_360",
        "meshes/g.rcfdmesh",
        "meshes/r.recipe.json",
        "meshes/b1.recipe.json",
        "meshes/none.msh",
    ] {
        v.push((format!("inspect_mesh path {p}"), "inspect_mesh", json!({ "path": p })));
    }
    for c in ["cases/cavity.toml", "cases/a.toml", "cases/r.toml"] {
        v.push((format!("inspect_mesh case {c}"), "inspect_mesh", json!({ "case": c })));
    }
    v
}

/// D0: no call on another mesh gains a key; no row of another mesh gains `origin`.
#[test]
fn d0_other_meshes_gain_no_new_key() {
    let (_root, s) = p1("d0");
    let mut bad = Vec::new();
    for (label, tool, args) in d_other_calls() {
        let r = rpc_call(&s, tool, args);
        let sc = &r["result"]["structuredContent"];
        if NEW_KEYS.iter().any(|k| sc.get(*k).is_some()) {
            bad.push(label);
        }
    }
    let l = ok(&call(&s, "list_meshes", json!({})));
    for r in l["meshes"].as_array().cloned().unwrap_or_default() {
        let p = r["path"].as_str().unwrap_or_default().to_string();
        if !p.ends_with(".rcfdmesh") && r.get("origin").is_some() {
            bad.push(format!("list_meshes row {p}"));
        }
    }
    println!(
        "D0: {} calls and the list rows; with a new key: {bad:?}: {}",
        d_other_calls().len(),
        met(bad.is_empty())
    );
    assert!(bad.is_empty(), "D0 missed");
}

/// `structuredContent` of a response with the keys of ADR 1003 taken out (top level, and `origin` of the rows).
fn strip(resp: &Value) -> Value {
    let mut sc = resp["result"]["structuredContent"].clone();
    if let Some(o) = sc.as_object_mut() {
        for k in NEW_KEYS {
            o.remove(k);
        }
    }
    if let Some(rows) = sc.get_mut("meshes").and_then(Value::as_array_mut) {
        for r in rows {
            if let Some(o) = r.as_object_mut() {
                o.remove("origin");
            }
        }
    }
    sc
}

/// D1 (record): the replies of the set D equal those of the base commit, made by this test in the same fixed folder.
#[test]
#[ignore = "a record against the base commit's replies: run with F1089_REPLIES (and F1089_BASE to compare)"]
fn d1_other_meshes_keep_their_bytes_against_the_base() {
    let out = std::env::var("F1089_REPLIES").expect("F1089_REPLIES names the file the replies are written to");
    let top = std::env::temp_dir().join("rcfd-f1089-d1");
    let _ = std::fs::remove_dir_all(&top);
    let dir = top.join("proj");
    Project::create(&dir, "f1089d1", "test").unwrap();
    std::fs::write(dir.join("cases/cavity.toml"), cavity(12, 30)).unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let s = server(&root, Policy::default());
    make_p0(&root, &s);
    // (label, whole response text, the response's structuredContent less the new keys)
    let mut replies: Vec<(String, String, Value)> = Vec::new();
    let mut take = |label: &str, resp: Value| {
        replies.push((label.to_string(), serde_json::to_string(&resp).unwrap(), strip(&resp)))
    };
    take("P0 list_meshes {}", rpc_call(&s, "list_meshes", json!({})));
    take(
        "P0 list_meshes {limit: 1}",
        rpc_call(&s, "list_meshes", json!({"limit": 1})),
    );
    add_p1(&root, &s);
    for (label, tool, args) in d_other_calls() {
        take(&label, rpc_call(&s, tool, args));
    }
    take(
        "P1 list_meshes {} (native rows)",
        rpc_call(&s, "list_meshes", json!({})),
    );
    take(
        "inspect_mesh case cases/b1.toml (native)",
        rpc_call(&s, "inspect_mesh", json!({"case": "cases/b1.toml"})),
    );
    let _ = std::fs::remove_dir_all(&top);
    let record: Value = replies
        .iter()
        .map(|(l, t, st)| json!({"label": l, "text": t, "stripped": st}))
        .collect();
    std::fs::write(&out, serde_json::to_string_pretty(&record).unwrap()).unwrap();
    let Ok(base_file) = std::env::var("F1089_BASE") else {
        println!("D1: {} replies recorded in {out}; nothing compared", replies.len());
        return;
    };
    let base: Vec<Value> = serde_json::from_slice(&std::fs::read(&base_file).unwrap()).unwrap();
    let n = replies.len();
    let mut bad = Vec::new();
    for (i, (label, text, stripped)) in replies.iter().enumerate() {
        let Some(b) = base.get(i).filter(|b| b["label"] == json!(label)) else {
            bad.push(format!("{label}: not in the base record"));
            continue;
        };
        let native = label.ends_with("(native)") || label.ends_with("(native rows)");
        let equal = if native {
            serde_json::to_string(stripped).unwrap() == serde_json::to_string(&b["stripped"]).unwrap()
        } else {
            b["text"] == json!(text)
        };
        println!(
            "D1 {label}: {} bytes here, {} at the base, {}: {}",
            text.len(),
            b["text"].as_str().map_or(0, str::len),
            if native { "stripped compared" } else { "bytes compared" },
            met(equal)
        );
        if !equal {
            bad.push(label.clone());
        }
    }
    let all = bad.is_empty() && base.len() == n;
    println!(
        "D1: {n} replies, {} in the base record, differing {bad:?}: {}",
        base.len(),
        met(all)
    );
    assert!(all, "D1 missed");
}
