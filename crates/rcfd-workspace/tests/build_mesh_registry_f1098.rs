//! ADR 1020 (F-1098): the benchmark registry's mesh recipes (`cavity_2d`, `channel`, `box`, `backward_step` of
//! `rcfd_io::cases`) as the families `registry_<generator>` of the project tool `build_mesh`, and a registry `case.json`
//! that names a built mesh file. Checks R1 to R5 of the registration and the negative controls NC1 and NC2; R2 is E1 of
//! ADR 0942 on every (case, level) pair of the registry `cases/`. Every row prints its numbers and `met` or `MISSED`
//! before its assertion.

// 6.28 is the length the registry's `cases/channel/case.json` gives, not an approximation of tau.
#![allow(clippy::approx_constant)]

use rcfd_io::cases::{CaseDef, Registry};
use rcfd_io::native_mesh::{mesh_differences, read_file};
use rcfd_mesh::gen::{self, Grading, StepSpec};
use rcfd_mesh::Mesh;
use rcfd_workspace::project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// A fresh empty folder under the temporary area.
fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1098-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A fresh project; its canonical root and its workspace.
fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = scratch(tag).join("proj");
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// Every file under `root` with its bytes (relative paths with `/`).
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

fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).cloned().collect()
}

fn call(ws: &Workspace, args: Value) -> Result<Value, RpcError> {
    ws.build_mesh(&args)
}

/// A refused call: (code, the first diagnostic's path, its message, the error message).
fn refusal(ws: &Workspace, args: Value) -> (i64, Value, String, String) {
    match call(ws, args) {
        Ok(v) => (0, Value::Null, String::new(), format!("not refused: {v}")),
        Err(e) => {
            let d = e.data.clone().unwrap_or(Value::Null);
            (
                e.code,
                d["diagnostics"][0]["path"].clone(),
                d["diagnostics"][0]["message"].as_str().unwrap_or_default().to_string(),
                e.message,
            )
        }
    }
}

// ------------------------------------------------------------------------------------------------- the registry

fn registry() -> Registry {
    Registry::load(repo().join("cases")).unwrap()
}

/// The (case id, level) pairs the registry lists: every entry of `n` for `cavity_2d`, level 0 for the others.
fn pairs(r: &Registry) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for c in r.list() {
        match c.mesh.generator.as_deref() {
            None => {}
            Some("cavity_2d") => {
                let n = c.mesh.params["n"].as_array().map_or(0, Vec::len);
                out.extend((0..n).map(|l| (c.id.clone(), l)));
            }
            Some(_) => out.push((c.id.clone(), 0)),
        }
    }
    out
}

/// The call's parameters of a registry case at `level`: its `mesh.params`, with `level` for `cavity_2d`.
fn params_of(c: &CaseDef, level: usize) -> Map<String, Value> {
    let mut p = c.mesh.params.as_object().cloned().unwrap_or_default();
    if c.mesh.generator.as_deref() == Some("cavity_2d") {
        p.insert("level".into(), json!(level));
    }
    p
}

fn usizes(v: &Value) -> Vec<usize> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap() as usize)
        .collect()
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn grading(v: &Value) -> Grading {
    if let Some(r) = v["symmetric"].as_f64() {
        Grading::Symmetric(r)
    } else if let Some(r) = v["expansion"].as_f64() {
        Grading::Expansion(r)
    } else {
        Grading::Uniform
    }
}

/// L: the generator of `gen` called directly with `p` at `level`, written again from `cases.rs` (not through it).
fn library(generator: &str, p: &Value, level: usize) -> Mesh {
    let g3 = || {
        [
            grading(&p["x_grading"]),
            grading(&p["y_grading"]),
            grading(&p["z_grading"]),
        ]
    };
    match generator {
        "cavity_2d" => {
            let n = usizes(&p["n"]);
            gen::cavity_2d(n[level.min(n.len() - 1)], p["size"].as_f64().unwrap_or(1.0)).unwrap()
        }
        "channel" => {
            let (n, l) = (usizes(&p["n"]), f64s(&p["l"]));
            gen::channel(
                [n[0], n[1], n[2]],
                [l[0], l[1], l[2]],
                g3(),
                p["two_d"].as_bool().unwrap_or(false),
            )
            .unwrap()
        }
        "box" => {
            let (n, l) = (usizes(&p["n"]), f64s(&p["l"]));
            gen::box_mesh([n[0], n[1], n[2]], [l[0], l[1], l[2]], g3()).unwrap()
        }
        "backward_step" => {
            assert!(
                p["x_ratio"].is_null() && p["y_ratio"].is_null(),
                "the registry's step is uniform"
            );
            let n = usizes(&p["n"]);
            let f = |k: &str| p[k].as_f64().unwrap();
            gen::backward_step(StepSpec {
                l_in: f("l_in"),
                l_out: f("l_out"),
                h_in: f("h_in"),
                step: f("step"),
                depth: f("depth"),
                n: [n[0], n[1], n[2], n[3]],
            })
            .unwrap()
        }
        other => panic!("no generator {other}"),
    }
}

/// The finite-volume mesh of a built file.
fn file_mesh(root: &Path, name: &str) -> Mesh {
    read_file(root.join(format!("meshes/{name}.rcfdmesh")))
        .unwrap()
        .mesh
        .expect("a finite-volume mesh")
}

/// The built name of a (case, level) pair.
fn built_name(id: &str, level: usize) -> String {
    format!("{id}_{level}")
}

/// Build every (case, level) pair of the registry into the project.
fn build_pairs(ws: &Workspace, r: &Registry) -> Vec<(String, usize)> {
    let ps = pairs(r);
    for (id, level) in &ps {
        let c = r.get(id).unwrap();
        let fam = format!("registry_{}", c.mesh.generator.as_deref().unwrap());
        call(
            ws,
            json!({"family": fam, "params": Value::Object(params_of(c, *level)), "name": built_name(id, *level)}),
        )
        .unwrap_or_else(|e| panic!("{id} level {level}: {}", e.message));
    }
    ps
}

// ------------------------------------------------------------------------------------------------- the inputs

fn p1() -> Value {
    json!({"family": "registry_cavity_2d", "params": {"n": [32, 64, 128], "level": 1}, "name": "p1"})
}

fn p2() -> Value {
    let c = registry();
    let p = c.get("channel").unwrap().mesh.params.clone();
    json!({"family": "registry_channel", "params": p, "name": "p2"})
}

fn p3() -> Value {
    json!({"family": "registry_box", "params": {"n": [4, 3, 2], "l": [1.0, 0.5, 0.25], "x_grading": {"expansion": 2.0}}, "name": "p3"})
}

fn p4() -> Value {
    let c = registry();
    let p = c.get("backward_step").unwrap().mesh.params.clone();
    json!({"family": "registry_backward_step", "params": p, "name": "p4"})
}

/// R1: each family builds, writes its two files and one journal line, and records its parameters.
#[test]
fn r1_each_family_builds_and_records_its_parameters() {
    let (root, ws) = setup("r1");
    let keys: [(&str, &[&str]); 4] = [
        ("p1", &["level", "n", "size"]),
        ("p2", &["l", "n", "two_d", "x_grading", "y_grading", "z_grading"]),
        ("p3", &["l", "n", "x_grading", "y_grading", "z_grading"]),
        (
            "p4",
            &["depth", "h_in", "l_in", "l_out", "n", "step", "x_ratio", "y_ratio"],
        ),
    ];
    let pv = |v: Value, d: bool| json!({"value": v, "default": d});
    let mut all = true;
    for (args, (name, want_keys)) in [p1(), p2(), p3(), p4()].into_iter().zip(keys) {
        let before = snapshot(&root);
        let r = call(&ws, args.clone());
        let after = snapshot(&root);
        let diff = changed(&before, &after);
        let ok_files = diff
            == [
                ".rcfd/edits.jsonl".to_string(),
                format!("meshes/{name}.rcfdmesh"),
                format!("meshes/{name}.recipe.json"),
            ];
        let old = before.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
        let new = after.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
        let added: Vec<Value> = String::from_utf8_lossy(&new[old.len().min(new.len())..])
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
            .collect();
        let ok_line = added.len() == 1 && added[0]["kind"] == "mesh_built";
        let rec: Value = serde_json::from_str(
            &std::fs::read_to_string(root.join(format!("meshes/{name}.recipe.json"))).unwrap_or_default(),
        )
        .unwrap_or(Value::Null);
        let p = rec["steps"][0]["params"].clone();
        let got_keys: Vec<String> = p.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        let ok_keys = got_keys == want_keys.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let given = args["params"].as_object().cloned().unwrap_or_default();
        let ok_values = match name {
            "p1" => {
                p["level"] == pv(json!(1), false)
                    && p["n"] == pv(json!([32, 64, 128]), false)
                    && p["size"] == pv(json!(1.0), true)
            }
            "p2" => {
                p["two_d"] == pv(json!(true), false)
                    && p["x_grading"] == pv(Value::Null, true)
                    && p["z_grading"] == pv(Value::Null, true)
                    && p["y_grading"] == pv(json!({"symmetric": 10.0}), false)
            }
            "p3" => p["y_grading"] == pv(Value::Null, true) && p["z_grading"] == pv(Value::Null, true),
            _ => {
                p["x_ratio"] == pv(Value::Null, true)
                    && p["y_ratio"] == pv(Value::Null, true)
                    && ["depth", "h_in", "l_in", "l_out", "n", "step"]
                        .iter()
                        .all(|k| p[*k] == pv(given[*k].clone(), false))
            }
        };
        let nm = read_file(root.join(format!("meshes/{name}.rcfdmesh")));
        let ok_file = nm
            .as_ref()
            .is_ok_and(|nm| nm.mesh.is_some() && nm.solid.is_none() && nm.recipe.as_ref() == Some(&rec));
        let ok_reply = r.as_ref().is_ok_and(|v| v["family"] == args["family"]);
        let ok = ok_files && ok_line && ok_keys && ok_values && ok_file && ok_reply;
        all &= ok;
        println!(
            "R1 {name} ({}): files changed {diff:?}; journal lines added {}; params {p}; file read {}; reply {}: {}",
            args["family"],
            added.len(),
            nm.is_ok(),
            r.is_ok(),
            met(ok)
        );
    }
    // P1 again: 1004, nothing written
    let before = snapshot(&root);
    let again = call(&ws, p1());
    let diff = changed(&before, &snapshot(&root));
    let ok_again = matches!(&again, Err(e) if e.code == 1004) && diff.is_empty();
    println!(
        "R1 P1 again: {:?}; files changed {diff:?}: {}",
        again.as_ref().err().map(|e| (e.code, e.message.clone())),
        met(ok_again)
    );
    assert!(all && ok_again);
}

/// R2 (E1): the built file equals the registry's mesh and the generator's at every (case, level) pair; NC1.
#[test]
fn r2_e1_built_file_equals_the_registry_mesh() {
    let (root, ws) = setup("r2");
    let r = registry();
    let ps = build_pairs(&ws, &r);
    let mut comparisons = 0;
    let mut differing = 0;
    for (id, level) in &ps {
        let c = r.get(id).unwrap();
        let f = file_mesh(&root, &built_name(id, *level));
        let reg = c.generate_mesh(*level).unwrap();
        let lib = library(c.mesh.generator.as_deref().unwrap(), &c.mesh.params, *level);
        let (d_r, d_l) = (mesh_differences(&f, &reg), mesh_differences(&f, &lib));
        comparisons += 2;
        differing += usize::from(!d_r.is_empty()) + usize::from(!d_l.is_empty());
        println!(
            "R2 {id} level {level}: {} cells, content_hash {:016x}; against the registry {d_r:?}; against the generator {d_l:?}",
            f.n_cells(),
            f.content_hash()
        );
    }
    call(&ws, p3()).unwrap();
    let f3 = file_mesh(&root, "p3");
    let d3 = mesh_differences(&f3, &library("box", &p3()["params"], 0));
    comparisons += 1;
    differing += usize::from(!d3.is_empty());
    println!(
        "R2 P3 (registry_box): {} cells; against the generator {d3:?}",
        f3.n_cells()
    );
    let want: Vec<(String, usize)> = [
        ("backward_step", 0),
        ("cavity", 0),
        ("cavity", 1),
        ("cavity", 2),
        ("channel", 0),
        ("flat_plate", 0),
        ("heated_cavity", 0),
        ("heated_cavity", 1),
    ]
    .iter()
    .map(|(i, l)| (i.to_string(), *l))
    .collect();
    let ok_pairs = ps == want;
    let ok = differing == 0 && comparisons == 17 && ok_pairs;
    println!(
        "R2: {} pairs ({ps:?}), {comparisons} comparisons, {differing} with differences: {}",
        ps.len(),
        met(ok)
    );
    // NC1: one coordinate moved by one unit in the last place
    let f = file_mesh(&root, &built_name("cavity", 0));
    let mut topo = f.topology().clone();
    topo.points[5][1] = f64::from_bits(topo.points[5][1].to_bits() + 1);
    let moved = Mesh::from_topology(topo).unwrap();
    let nc1 = mesh_differences(&f, &moved);
    let ok_nc1 = !nc1.is_empty();
    println!("R2 NC1: {nc1:?}: {}", met(ok_nc1));
    assert!(ok && ok_nc1);
}

/// Write a copy of the registry under `dir` with each generator case's `mesh` replaced by the built files.
fn registry_copy(dir: &Path, r: &Registry, reverse: bool) {
    for c in r.list() {
        let text = std::fs::read_to_string(c.dir.join("case.json")).unwrap();
        let mut v: Value = serde_json::from_str(&text).unwrap();
        match c.mesh.generator.as_deref() {
            None => {}
            Some("cavity_2d") => {
                let n = c.mesh.params["n"].as_array().unwrap().len();
                let mut files: Vec<String> = (0..n)
                    .map(|l| format!("../../meshes/{}.rcfdmesh", built_name(&c.id, l)))
                    .collect();
                if reverse {
                    files.reverse();
                }
                v["mesh"] = json!({"generator": null, "file": files});
            }
            Some(_) => {
                v["mesh"] =
                    json!({"generator": null, "file": format!("../../meshes/{}.rcfdmesh", built_name(&c.id, 0))});
            }
        }
        let d = dir.join(&c.id);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("case.json"), serde_json::to_string_pretty(&v).unwrap()).unwrap();
    }
}

/// R3: a registry case.json names the built file; its mesh is the registry's at every level; refusals; NC2.
#[test]
fn r3_case_json_names_the_built_file() {
    let (root, ws) = setup("r3");
    let r = registry();
    let ps = build_pairs(&ws, &r);
    let copy_dir = root.join("registry");
    registry_copy(&copy_dir, &r, false);
    let copy = Registry::load(&copy_dir);
    let ok_load = copy.is_ok();
    println!("R3 load of the copy: {}", met(ok_load));
    let copy = copy.unwrap();
    let mut differing = 0;
    let mut comparisons = 0;
    let mut levels: Vec<(String, usize)> = ps.clone();
    levels.push(("cavity".into(), 99));
    for (id, level) in &levels {
        let a = copy.get(id).unwrap().generate_mesh(*level);
        let b = r.get(id).unwrap().generate_mesh(*level).unwrap();
        let d = match &a {
            Ok(m) => mesh_differences(m, &b),
            Err(e) => vec![format!("refused: {e}")],
        };
        comparisons += 1;
        differing += usize::from(!d.is_empty());
        println!("R3 {id} level {level}: {d:?}");
    }
    let na = copy
        .get("naca0012")
        .unwrap()
        .generate_mesh(0)
        .err()
        .map(|e| e.to_string());
    let nb = r.get("naca0012").unwrap().generate_mesh(0).err().map(|e| e.to_string());
    let ok_naca = na.is_some() && na == nb;
    println!("R3 naca0012: copy {na:?}, original {nb:?}: {}", met(ok_naca));
    let ok_cmp = differing == 0 && comparisons == 9;
    println!(
        "R3: {comparisons} comparisons, {differing} with differences: {}",
        met(ok_cmp)
    );
    // refusals
    let one = |mesh: Value| -> Result<Mesh, String> {
        let d = scratch("r3-one").join("reg");
        let c = d.join("cavity");
        std::fs::create_dir_all(&c).unwrap();
        std::fs::write(
            c.join("case.json"),
            json!({"id": "cavity", "title": "t", "description": "d", "mesh": mesh, "reference": {"citation": "c"}})
                .to_string(),
        )
        .unwrap();
        let reg = Registry::load(&d).map_err(|e| e.to_string())?;
        reg.get("cavity").unwrap().generate_mesh(0).map_err(|e| e.to_string())
    };
    let built = root
        .join("meshes/cavity_0.rcfdmesh")
        .display()
        .to_string()
        .replace('\\', "/");
    let a = one(json!({"generator": "cavity_2d", "params": {"n": [4]}, "file": built.clone()}));
    let missing = root
        .join("meshes/none.rcfdmesh")
        .display()
        .to_string()
        .replace('\\', "/");
    let b = one(json!({"generator": null, "file": missing.clone()}));
    call(
        &ws,
        json!({"family": "box", "params": {"lengths": [1.0, 1.0, 1.0], "divisions": [2, 2, 2]}, "name": "solid"}),
    )
    .unwrap();
    let solid = root
        .join("meshes/solid.rcfdmesh")
        .display()
        .to_string()
        .replace('\\', "/");
    let c = one(json!({"generator": null, "file": solid}));
    let ok_a = a.is_err();
    let ok_b = b.as_ref().is_err_and(|e| e.contains("none.rcfdmesh"));
    let ok_c = c.is_err();
    println!(
        "R3 refusals: (a) {:?}: {}; (b) {:?}: {}; (c) {:?}: {}",
        a.as_ref().err(),
        met(ok_a),
        b.as_ref().err(),
        met(ok_b),
        c.as_ref().err(),
        met(ok_c)
    );
    // NC2: the file list reversed
    let rev_dir = root.join("registry_reversed");
    registry_copy(&rev_dir, &r, true);
    let rev = Registry::load(&rev_dir).unwrap();
    let nc2 = mesh_differences(
        &rev.get("cavity").unwrap().generate_mesh(0).unwrap(),
        &r.get("cavity").unwrap().generate_mesh(0).unwrap(),
    );
    let ok_nc2 = !nc2.is_empty();
    println!("R3 NC2: {nc2:?}: {}", met(ok_nc2));
    assert!(ok_load && ok_cmp && ok_naca && ok_a && ok_b && ok_c && ok_nc2);
}

/// R4: refusals are located, carry the registry's messages and write nothing.
#[test]
fn r4_refusals_are_located_and_write_nothing() {
    let (root, ws) = setup("r4");
    let registry_says = |gen: &str, params: Value| -> String {
        let mut c = registry().get("cavity").unwrap().clone();
        c.mesh.generator = Some(gen.into());
        c.mesh.params = params;
        c.generate_mesh(0).err().map(|e| e.to_string()).unwrap_or_default()
    };
    let n_missing = registry_says("channel", json!({"l": [1.0, 1.0, 1.0]}));
    let n_short = registry_says("channel", json!({"n": [40, 60], "l": [6.28, 2.0, 0.1]}));
    let n_zero = registry_says("cavity_2d", json!({"n": [0]}));
    println!("R4: the registry says: no n {n_missing:?}; n [40, 60] {n_short:?}; n [0] {n_zero:?}");
    let has = |words: &'static [&'static str]| move |m: &str| words.iter().all(|w| m.contains(w));
    type Want = Box<dyn Fn(&str) -> bool>;
    let contains = |s: String| -> Want { Box::new(move |m: &str| !s.is_empty() && m.contains(&s)) };
    let cases: Vec<(&str, Value, &str, Want)> = vec![
        (
            "(a)",
            json!({"family": "registry_channel", "params": {"n": [40, 60, 1], "l": [6.28, 2.0, 0.1], "level": 1}, "name": "a"}),
            "/params/level",
            Box::new(has(&["l", "n", "two_d", "x_grading", "y_grading", "z_grading"])),
        ),
        (
            "(b)",
            json!({"family": "registry_channel", "params": {"l": [1.0, 1.0, 1.0]}, "name": "b"}),
            "/params/n",
            Box::new(has(&["param 'n' missing"])),
        ),
        (
            "(c)",
            json!({"family": "registry_box", "params": {"n": [4, 3], "l": [1.0, 1.0, 1.0]}, "name": "c"}),
            "/params/n",
            Box::new(|_: &str| true),
        ),
        (
            "(d)",
            json!({"family": "registry_backward_step", "params": {"n": [40, 160, 32], "l_in": 10.0, "l_out": 40.0, "h_in": 8.0, "step": 1.0, "depth": 0.1}, "name": "d"}),
            "/params/n",
            Box::new(|_: &str| true),
        ),
        (
            "(e)",
            json!({"family": "registry_cavity_2d", "params": {"n": [8], "level": "a"}, "name": "e"}),
            "/params/level",
            Box::new(|_: &str| true),
        ),
        (
            "(f)",
            json!({"family": "registry_cavity_2d", "params": {"n": [8], "size": "a"}, "name": "f"}),
            "/params/size",
            Box::new(|_: &str| true),
        ),
        (
            "(g)",
            json!({"family": "registry_channel", "params": {"n": [4, 4, 1], "l": [1.0, 1.0, 0.1], "y_grading": {"ratio": 2.0}}, "name": "g"}),
            "/params/y_grading",
            Box::new(|_: &str| true),
        ),
        (
            "(h)",
            json!({"family": "registry_channel", "params": {"n": [40, 60], "l": [6.28, 2.0, 0.1]}, "name": "h"}),
            "/params",
            Box::new(has(&["channel needs n and l of length 3"])),
        ),
        (
            "(i)",
            json!({"family": "backward_step", "name": "i"}),
            "/family",
            Box::new(has(&[
                "registry_cavity_2d",
                "registry_channel",
                "registry_box",
                "registry_backward_step",
            ])),
        ),
        (
            "(j)",
            json!({"family": "registry_cavity_2d", "params": {"n": [0]}, "name": "j"}),
            "/params",
            contains(n_zero.clone()),
        ),
    ];
    let mut n = 0;
    for (label, args, at, want) in &cases {
        let before = snapshot(&root);
        let (code, path, dmsg, emsg) = refusal(&ws, args.clone());
        let diff = changed(&before, &snapshot(&root));
        let good = code == 1003 && path == *at && want(&dmsg) && diff.is_empty();
        n += usize::from(good);
        println!(
            "R4 {label}: code {code} at {path} (want {at}); message {dmsg:?}; error {emsg:?}; files changed {diff:?}: {}",
            met(good)
        );
    }
    let _ = (n_missing, n_short);
    println!(
        "R4: {n} of {} refused as stated: {}",
        cases.len(),
        met(n == cases.len())
    );
    assert_eq!(n, cases.len());
}

/// R5: verify rebuilds a registry file from its recipe and compares the bytes.
#[test]
fn r5_verify_rebuilds_the_registry_file() {
    let (root, ws) = setup("r5");
    call(&ws, p1()).unwrap();
    call(&ws, p2()).unwrap();
    call(&ws, p4()).unwrap();
    // (a)
    let before = snapshot(&root);
    let a = call(&ws, json!({"name": "p1", "verify": true})).unwrap_or(Value::Null);
    let diff = changed(&before, &snapshot(&root));
    let ok_a = a["equal"] == true && diff.is_empty();
    println!("R5 (a): {a}; files changed {diff:?}: {}", met(ok_a));
    // (b)
    let b = call(&ws, json!({"name": "p4", "verify": true})).unwrap_or(Value::Null);
    let ok_b = b["equal"] == true;
    println!("R5 (b): {b}: {}", met(ok_b));
    // (c)
    let mp = root.join("meshes/p1.rcfdmesh");
    let mut bytes = std::fs::read(&mp).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&mp, &bytes).unwrap();
    let c = call(&ws, json!({"name": "p1", "verify": true})).unwrap_or(Value::Null);
    let ok_c = c["equal"] == false && c["first_difference"] == last;
    println!("R5 (c): {c} (the changed byte at {last}): {}", met(ok_c));
    // (d)
    let rp = root.join("meshes/p2.recipe.json");
    let mut rec: Value = serde_json::from_str(&std::fs::read_to_string(&rp).unwrap()).unwrap();
    rec["steps"][0]["params"]["two_d"]["value"] = json!(false);
    std::fs::write(&rp, format!("{}\n", serde_json::to_string_pretty(&rec).unwrap())).unwrap();
    let d = call(&ws, json!({"name": "p2", "verify": true})).unwrap_or(Value::Null);
    let ok_d = d["equal"] == false;
    println!("R5 (d): {d}: {}", met(ok_d));
    assert!(ok_a && ok_b && ok_c && ok_d);
}
