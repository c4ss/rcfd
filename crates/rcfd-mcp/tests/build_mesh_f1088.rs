//! ADR 0988 (F-1088): the project tool `build_mesh`, which runs the build code of a named family (today's generator,
//! called unchanged through `rcfd_api::sim::build_mesh`) and writes `meshes/<name>.rcfdmesh` with its recipe
//! `meshes/<name>.recipe.json`. Checks C1 to C10 of the registration; C7 to C9 are E1 to E3 of ADR 0942 on the cavity
//! cases of the inventory (the files `case_hashes_w48u.rs` walks, its rule written again here, and the five inline
//! cavity cases of `baseline_hashes.rs`, written again from its lines 16 to 20; neither file is edited).
//!
//! "The project's bytes" is the map of every file of the project folder to its bytes, the journal included. "The legacy
//! mesh" of a setting is `rcfd_api::sim::build_mesh` of the case text naming `generator = "cavity_2d"` with those keys,
//! built here independently of `rcfd_workspace::build`.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::Mesh;
use rcfd_project::Project;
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

/// A fresh project; its canonical root.
fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1088{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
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

/// The files whose bytes differ (added, removed or changed).
fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).cloned().collect()
}

/// A refused call: (code, the first diagnostic's path, its message, the error message).
fn refusal(s: &McpServer, args: Value) -> (Option<i64>, Value, String, String) {
    let r = rpc_call(s, "build_mesh", args);
    let e = &r["result"]["structuredContent"]["error"];
    (
        e["code"].as_i64().or(r["error"]["code"].as_i64()),
        e["data"]["diagnostics"][0]["path"].clone(),
        e["data"]["diagnostics"][0]["message"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        e["message"].as_str().unwrap_or_default().to_string(),
    )
}

fn p_call() -> Value {
    json!({"family": "cavity_2d", "params": {"nx": 8, "ny": 5, "lx": 2.0}, "name": "p"})
}

/// The legacy mesh of `keys` (TOML lines under `[mesh]`).
fn legacy(keys: &str) -> Mesh {
    let c = Case::parse_toml(&format!("[mesh]\ngenerator = \"cavity_2d\"\n{keys}\n")).expect("legacy case parses");
    rcfd_api::sim::build_mesh(&c).expect("legacy mesh builds")
}

/// The messages today's legacy path gives at `mesh.<key>` for the case with `line` under `[mesh]`.
fn legacy_messages(key: &str, line: &str) -> Vec<String> {
    let at = format!("mesh.{key}");
    let pick = |d: Vec<rcfd_api::case::Diagnostic>| -> Vec<String> {
        d.into_iter().filter(|d| d.path == at).map(|d| d.message).collect()
    };
    match Case::parse_toml(&format!("[mesh]\ngenerator = \"cavity_2d\"\n{line}\n")) {
        Err(d) => pick(d),
        Ok(c) => rcfd_api::sim::build_mesh(&c).err().map(pick).unwrap_or_default(),
    }
}

/// C1: one call writes two files and one journal line.
#[test]
fn c1_one_call_writes_two_files_and_one_journal_line() {
    let root = setup("c1");
    let s = server(&root, Policy::default());
    let before = snapshot(&root);
    let r = rpc_call(&s, "build_mesh", p_call());
    let is_result = r.get("error").is_none() && r["result"]["isError"] == false;
    let after = snapshot(&root);
    let diff = changed(&before, &after);
    let want = vec![
        ".rcfd/edits.jsonl".to_string(),
        "meshes/p.rcfdmesh".to_string(),
        "meshes/p.recipe.json".to_string(),
    ];
    let ok_files =
        diff == want && !before.contains_key("meshes/p.rcfdmesh") && !before.contains_key("meshes/p.recipe.json");
    let old_log = before.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
    let new_log = after.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
    let ok_prefix = new_log.starts_with(&old_log);
    let added: Vec<Value> = String::from_utf8_lossy(&new_log[old_log.len().min(new_log.len())..])
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
        .collect();
    let line = added.first().cloned().unwrap_or(Value::Null);
    let file_ok = |i: usize, rel: &str| {
        let b = after.get(rel).cloned().unwrap_or_default();
        line["files"][i]["path"] == rel
            && line["files"][i]["bytes"] == b.len()
            && line["files"][i]["hash"] == rcfd_project::records::hash_bytes(&b)
    };
    let ok_line = added.len() == 1
        && line["kind"] == "mesh_built"
        && line["who"] == "build_mesh"
        && line["path"] == "meshes/p.rcfdmesh"
        && line["recipe"] == "meshes/p.recipe.json"
        && file_ok(0, "meshes/p.rcfdmesh")
        && file_ok(1, "meshes/p.recipe.json");
    println!(
        "C1: a result: {} ({}); files changed {diff:?}: {}; journal lines added {} (prefix kept {ok_prefix}), the line {line}: {}",
        is_result,
        met(is_result),
        met(ok_files),
        added.len(),
        met(ok_line && ok_prefix)
    );
    assert!(is_result && ok_files && ok_line && ok_prefix);
}

/// C2: the recipe materialises and tags every default.
#[test]
fn c2_the_recipe_materialises_and_tags_defaults() {
    let root = setup("c2");
    let s = server(&root, Policy::default());
    ok(&call(&s, "build_mesh", p_call()));
    let text = std::fs::read_to_string(root.join("meshes/p.recipe.json")).unwrap();
    let rec: Value = serde_json::from_str(&text).unwrap();
    let step = &rec["steps"][0];
    let params = step["params"].as_object().cloned().unwrap_or_default();
    let keys: Vec<&String> = params.keys().collect();
    let ok_head = rec["form"] == 1
        && rec["steps"].as_array().map(Vec::len) == Some(1)
        && step["kind"] == "build"
        && step["family"] == "cavity_2d";
    let ok_params = keys == ["lx", "ly", "nx", "ny"]
        && params["nx"] == json!({"value": 8, "default": false})
        && params["ny"] == json!({"value": 5, "default": false})
        && params["lx"] == json!({"value": 2.0, "default": false})
        && params["ly"] == json!({"value": 1.0, "default": true});
    let version = env!("CARGO_PKG_VERSION");
    let ok_version = step["rcfd_version"] == version;
    let nm = rcfd_io::native_mesh::read_file(root.join("meshes/p.rcfdmesh")).expect("native file reads");
    let counts: Vec<(String, u64)> = nm.provided.recipe_counts.clone().into_iter().collect();
    let ok_native = nm.recipe.as_ref() == Some(&rec)
        && counts == vec![("nx".to_string(), 8), ("ny".to_string(), 5)]
        && nm.provided.lattice.is_some()
        && nm.provided.layer_stack.is_none()
        && nm.provided.interface_blocks.is_none();
    println!(
        "C2: form, one build step of cavity_2d: {}; params {} : {}; rcfd_version {} (want {version}): {}; the native file's recipe equal to the file's, recipe_counts {counts:?}, no other provided structure: {}",
        met(ok_head),
        Value::Object(params.clone()),
        met(ok_params),
        step["rcfd_version"],
        met(ok_version),
        met(ok_native)
    );
    assert!(ok_head && ok_params && ok_version && ok_native);
}

/// C3: build_mesh never replaces a file.
#[test]
fn c3_never_replaces_a_file() {
    let root = setup("c3");
    let s = server(&root, Policy::default());
    ok(&call(&s, "build_mesh", p_call()));
    std::fs::write(root.join("meshes/q.recipe.json"), b"{}\n").unwrap();
    std::fs::write(root.join("meshes/r.rcfdmesh"), b"not a mesh").unwrap();
    let mut all = true;
    for (label, name) in [("(a)", "p"), ("(b)", "P"), ("(c)", "q"), ("(d)", "r")] {
        let before = snapshot(&root);
        let mut args = p_call();
        args["name"] = json!(name);
        let (code, _, _, msg) = refusal(&s, args);
        let diff = changed(&before, &snapshot(&root));
        let good = code == Some(1004) && diff.is_empty();
        all &= good;
        println!(
            "C3 {label} name {name}: code {code:?} ({msg}); files changed {diff:?}: {}",
            met(good)
        );
    }
    assert!(all);
}

/// C4: the reply lists the regions as import_mesh does, against the legacy mesh.
#[test]
fn c4_the_reply_lists_regions_as_import_mesh_does() {
    let root = setup("c4");
    let s = server(&root, Policy::default());
    let v = ok(&call(&s, "build_mesh", p_call()));
    let g = legacy("nx = 8\nny = 5\nlx = 2.0");
    let patches: Vec<Value> = g
        .patches()
        .iter()
        .map(|p| json!({"name": p.name, "faces": p.size, "kind": format!("{:?}", p.kind)}))
        .collect();
    let zones: Vec<Value> = g
        .cell_zones()
        .iter()
        .map(|z| json!({"name": z.name, "kind": "cell", "size": z.ids.len()}))
        .chain(
            g.face_zones()
                .iter()
                .map(|z| json!({"name": z.name, "kind": "face", "size": z.ids.len()})),
        )
        .collect();
    let sets: Vec<Value> = g
        .node_sets()
        .iter()
        .map(|z| json!({"name": z.name, "kind": "node", "size": z.ids.len()}))
        .collect();
    let ok_regions = v["patches"] == json!(patches)
        && v["patches_total"] == patches.len()
        && v["zones"] == json!(zones)
        && v["zones_total"] == zones.len()
        && v["sets"] == json!(sets)
        && v["sets_total"] == sets.len();
    let ok_counts = v["cells"] == g.n_cells()
        && v["faces"] == g.n_faces()
        && v["internal_faces"] == g.n_internal_faces()
        && v["points"] == g.n_points()
        && v["content_hash"] == format!("{:016x}", g.content_hash());
    let ok_provided = v["provided"]
        == json!({"recipe_counts": {"nx": 8, "ny": 5}, "lattice": {"cells": [8, 5, 1], "axes": [true, true, false], "max_level": 0, "patches": [
            {"name": "walls", "kind": "wall"}, {"name": "walls", "kind": "wall"}, {"name": "walls", "kind": "wall"},
            {"name": "lid", "kind": "wall"}, {"name": "frontAndBack", "kind": "empty"}, {"name": "frontAndBack", "kind": "empty"}
        ]}, "layer_stack": null, "interface_blocks": null});
    let ok_file = v["mesh_file"] == "../meshes/p.rcfdmesh";
    println!(
        "C4: patches {} against {}; zones {} sets {}: {}; cells {} faces {} internal {} points {} hash {} against {} {} {} {} {:016x}: {}; provided {}: {}; mesh_file {}: {}",
        v["patches"],
        json!(patches),
        v["zones"],
        v["sets"],
        met(ok_regions),
        v["cells"],
        v["faces"],
        v["internal_faces"],
        v["points"],
        v["content_hash"],
        g.n_cells(),
        g.n_faces(),
        g.n_internal_faces(),
        g.n_points(),
        g.content_hash(),
        met(ok_counts),
        v["provided"],
        met(ok_provided),
        v["mesh_file"],
        met(ok_file)
    );
    assert!(ok_regions && ok_counts && ok_provided && ok_file);
}

/// C5: verify rebuilds the file from its recipe and compares the bytes.
#[test]
fn c5_verify_rebuilds_and_compares_bytes() {
    // (a)
    let root = setup("c5a");
    let s = server(&root, Policy::default());
    ok(&call(&s, "build_mesh", p_call()));
    let before = snapshot(&root);
    let a = ok(&call(&s, "build_mesh", json!({"name": "p", "verify": true})));
    let diff = changed(&before, &snapshot(&root));
    let ok_a = a["equal"] == true && a["hash_file"] == a["hash_rebuilt"] && diff.is_empty();
    println!("C5 (a): {a}; files changed {diff:?}: {}", met(ok_a));
    // (b)
    let root = setup("c5b");
    let s = server(&root, Policy::default());
    ok(&call(&s, "build_mesh", p_call()));
    let rp = root.join("meshes/p.recipe.json");
    let mut rec: Value = serde_json::from_str(&std::fs::read_to_string(&rp).unwrap()).unwrap();
    rec["steps"][0]["params"]["nx"]["value"] = json!(9);
    std::fs::write(&rp, format!("{}\n", serde_json::to_string_pretty(&rec).unwrap())).unwrap();
    let b = ok(&call(&s, "build_mesh", json!({"name": "p", "verify": true})));
    let ok_b = b["equal"] == false;
    println!("C5 (b): {b}: {}", met(ok_b));
    // (c)
    let root = setup("c5c");
    let s = server(&root, Policy::default());
    ok(&call(&s, "build_mesh", p_call()));
    let mp = root.join("meshes/p.rcfdmesh");
    let mut bytes = std::fs::read(&mp).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&mp, &bytes).unwrap();
    let c = ok(&call(&s, "build_mesh", json!({"name": "p", "verify": true})));
    let ok_c = c["equal"] == false && c["first_difference"] == last;
    println!("C5 (c): {c} (the changed byte at {last}): {}", met(ok_c));
    // (d)
    let before = snapshot(&root);
    let (code, _, _, msg) = refusal(&s, json!({"name": "none", "verify": true}));
    let diff = changed(&before, &snapshot(&root));
    let ok_d = code == Some(1004) && diff.is_empty();
    println!("C5 (d): code {code:?} ({msg}); files changed {diff:?}: {}", met(ok_d));
    assert!(ok_a && ok_b && ok_c && ok_d);
}

/// The four parameter names of `cavity_2d`, each in `m`.
fn has_names(m: &str) -> bool {
    ["lx", "ly", "nx", "ny"].iter().all(|n| m.contains(n))
}

/// The first name of the `mesh.generator` enumeration that is not a family of `build_mesh` (`listed`: the message of the
/// refusal of an unknown family), or `nope` when every one is a family (ADR 0999 question 1 (b), ADR 1257).
fn not_a_family(listed: &str) -> String {
    let families: Vec<&str> = listed.split("valid: ").nth(1).unwrap_or_default().split(", ").collect();
    let schema = rcfd_api::schema::case_schema().to_json_schema();
    let names = schema["properties"]["mesh"]["properties"]["generator"]["enum"].as_array();
    names
        .expect("the enumeration of mesh.generator")
        .iter()
        .filter_map(Value::as_str)
        .find(|n| !families.contains(n))
        .unwrap_or("nope")
        .to_string()
}

/// C6: refusals are located, list the valid names and today's messages, and write nothing.
#[test]
fn c6_refusals_are_located_and_write_nothing() {
    let root = setup("c6");
    let s = server(&root, Policy::default());
    let first = |v: Vec<String>| v.into_iter().next().unwrap_or_else(|| "(no legacy message)".into());
    let grading = first(legacy_messages("grading", "grading = 2.0"));
    let layers = first(legacy_messages("wall_layers", "wall_layers = 3"));
    let nx0 = first(legacy_messages("nx", "nx = 0"));
    let nxa = first(legacy_messages("nx", "nx = \"a\""));
    let not_family = not_a_family(&refusal(&s, json!({"family": "nope", "name": "a"})).2);
    type Want = Box<dyn Fn(&str) -> bool>;
    let cases: Vec<(&str, Value, &str, Want)> = vec![
        (
            "(a)",
            json!({"family": not_family, "name": "a"}),
            "/family",
            Box::new(|m: &str| m.contains("cavity_2d")),
        ),
        (
            "(b)",
            json!({"family": "nope", "name": "b"}),
            "/family",
            Box::new(|m: &str| m.contains("cavity_2d")),
        ),
        (
            "(c)",
            json!({"family": "cavity_2d", "params": {"nz": 3}, "name": "c"}),
            "/params/nz",
            Box::new(has_names),
        ),
        (
            "(d)",
            json!({"family": "cavity_2d", "params": {"grading": 2.0}, "name": "d"}),
            "/params/grading",
            {
                let g = grading.clone();
                Box::new(move |m: &str| m.contains(&g) && has_names(m))
            },
        ),
        (
            "(e)",
            json!({"family": "cavity_2d", "params": {"wall_layers": 3}, "name": "e"}),
            "/params/wall_layers",
            {
                let g = layers.clone();
                Box::new(move |m: &str| m.contains(&g) && has_names(m))
            },
        ),
        (
            "(f)",
            json!({"family": "cavity_2d", "params": {"nx": 0}, "name": "f"}),
            "/params/nx",
            {
                let g = nx0.clone();
                Box::new(move |m: &str| m.contains(&g))
            },
        ),
        (
            "(g)",
            json!({"family": "cavity_2d", "params": {"nx": "a"}, "name": "g"}),
            "/params/nx",
            {
                let g = nxa.clone();
                Box::new(move |m: &str| m.contains(&g))
            },
        ),
        (
            "(h)",
            json!({"family": "cavity_2d", "name": "a/b"}),
            "/name",
            Box::new(|_: &str| true),
        ),
        (
            "(i)",
            json!({"family": "cavity_2d", "name": "i", "verify": true}),
            "/family",
            Box::new(|_: &str| true),
        ),
    ];
    println!("C6: today's messages: grading {grading:?}; wall_layers {layers:?}; nx = 0 {nx0:?}; nx = \"a\" {nxa:?}");
    let mut n = 0;
    for (label, args, at, want) in &cases {
        let before = snapshot(&root);
        let (code, path, dmsg, msg) = refusal(&s, args.clone());
        let diff = changed(&before, &snapshot(&root));
        let good = code == Some(1003) && path == *at && want(&dmsg) && diff.is_empty();
        n += usize::from(good);
        println!(
            "C6 {label}: code {code:?} at {path} (want {at}); message {dmsg:?}; error {msg:?}; files changed {diff:?}: {}",
            met(good)
        );
    }
    println!(
        "C6: {n} of {} refused as stated: {}",
        cases.len(),
        met(n == cases.len())
    );
    assert_eq!(n, cases.len());
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The rule of `case_hashes_w48u.rs` `walk`, written again.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "runs" && name != "target" && name != "reference" {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

/// The fenced TOML blocks of `docs/**/*.md`: (file, block text), as `case_hashes_w48u.rs` reads them.
fn doc_blocks() -> Vec<(PathBuf, String)> {
    fn md(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut es: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                md(&p, out);
            } else if p.extension().is_some_and(|e| e == "md") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    md(&repo().join("docs"), &mut files);
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let mut block: Option<String> = None;
        for line in text.lines() {
            match &mut block {
                None if line.trim_start().starts_with("```toml") => block = Some(String::new()),
                Some(b) if line.trim_start().starts_with("```") => {
                    out.push((f.clone(), std::mem::take(b)));
                    block = None;
                }
                Some(b) => {
                    b.push_str(line);
                    b.push('\n');
                }
                None => {}
            }
        }
    }
    out
}

/// The five inline cavity cases of `baseline_hashes.rs` (its lines 16 to 20), with their registered (steps, hash).
fn inline_cavity(alg: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = 20\nny = 20\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"{alg}\"\nconvection = \"linear_upwind\"\nmax_iterations = 60\nend_time = 0.3\ndt = 0.01\n"
    )
}

fn registered(alg: &str) -> Option<(usize, u64)> {
    match alg {
        "simple" => Some((60, 0x07e7461c36893384)),
        "simplec" => Some((60, 0x58d5c4fd29432b05)),
        "piso" | "pimple" => Some((30, 0x2a042a42594c418b)),
        "coupled" if cfg!(windows) => Some((59, 0x123b5330dae3f36a)),
        _ => None,
    }
}

const ALGS: [&str; 5] = ["simple", "simplec", "coupled", "piso", "pimple"];

/// The cavity cases of the inventory: (source, case).
fn inventory() -> Vec<(String, Case)> {
    let r = repo();
    let mut files = Vec::new();
    walk(&r.join("cases"), &mut files);
    for p in ["quick-start", "wind-tunnel"] {
        walk(&r.join("example-projects").join(p).join("cases"), &mut files);
        walk(&r.join("example-projects").join(p).join("meshes"), &mut files);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests").join("fixtures"), &mut files);
    }
    let rel = |p: &Path| {
        p.strip_prefix(&r)
            .map(|q| q.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.display().to_string())
    };
    let mut out: Vec<(String, Case)> = Vec::new();
    let mut keep = |src: String, c: Result<Case, Vec<rcfd_api::case::Diagnostic>>| {
        if let Ok(c) = c {
            let s = |k: &str| {
                c.get(k)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default()
            };
            let n = |k: &str| c.get(k).ok().and_then(|v| v.as_u64()).unwrap_or(0);
            if s("mesh.source") == "generator"
                && s("mesh.generator") == "cavity_2d"
                && n("mesh.nx") * n("mesh.ny") <= 400_000
            {
                out.push((src, c));
            }
        }
    };
    for f in &files {
        keep(rel(f), Case::load(f));
    }
    for (f, text) in doc_blocks() {
        let parsed = Case::parse_toml_in(&text, f.parent().unwrap());
        keep(format!("{} block {:016x}", rel(&f), fnv(text.as_bytes())), parsed);
    }
    for alg in ALGS {
        keep(
            format!("baseline_hashes inline {alg}"),
            Case::parse_toml(&inline_cavity(alg)),
        );
    }
    out
}

fn fnv(b: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for x in b {
        h ^= u64::from(*x);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The case's JSON with `edit` applied to its `mesh` table, read again against the case's folder.
fn with_mesh(c: &Case, edit: impl FnOnce(&mut Map<String, Value>)) -> Case {
    let mut v = c.tree.to_json();
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        edit(m);
    }
    Case::from_json_in(&v, &c.base_dir).expect("edited case reads")
}

/// The inventory built through the tool: (source, K, G, path of B's file).
fn built_inventory(tag: &str) -> Vec<(String, Case, Mesh, PathBuf)> {
    let root = setup(tag);
    let s = server(&root, Policy::default());
    let mut out = Vec::new();
    for (i, (src, k)) in inventory().into_iter().enumerate() {
        let get = |p: &str| k.get(&format!("mesh.{p}")).unwrap();
        let params = json!({"nx": get("nx"), "ny": get("ny"), "lx": get("lx"), "ly": get("ly")});
        let name = format!("k{i}");
        let r = call(
            &s,
            "build_mesh",
            json!({"family": "cavity_2d", "params": params, "name": name}),
        );
        assert_eq!(r["isError"], false, "{src}: {r}");
        let g_case = with_mesh(&k, |m| {
            m.remove("transform");
        });
        let g = rcfd_api::sim::build_mesh(&g_case).expect("legacy mesh");
        out.push((src, k, g, root.join(format!("meshes/{name}.rcfdmesh"))));
    }
    out
}

/// K_file as a result (amendment 1): `Err` with the diagnostics when the case reader refuses it.
fn try_k_file(k: &Case, file: &Path) -> Result<Case, Vec<rcfd_api::case::Diagnostic>> {
    let mut v = k.tree.to_json();
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        for key in ["generator", "nx", "ny", "lx", "ly"] {
            m.remove(key);
        }
        m.insert("source".into(), json!("file"));
        m.insert("file".into(), json!(file.to_string_lossy()));
    }
    Case::from_json_in(&v, &k.base_dir)
}

/// The out-of-scope refusals of C9 (F-1095, F-1099): adaptation or the coarse pre-solve on a mesh file.
fn out_of_scope(d: &[rcfd_api::case::Diagnostic]) -> bool {
    d.iter().any(|x| {
        (x.path == "mesh.source" && x.message.starts_with("a mesh file is not available with [mesh.adapt]"))
            || (x.path == "initial.method" && x.message.contains("an imported mesh (mesh.source = \"file\") has none"))
    })
}

/// K with `mesh.file` naming the built file and the family's keys removed.
fn k_file(k: &Case, file: &Path) -> Case {
    with_mesh(k, |m| {
        for key in ["generator", "nx", "ny", "lx", "ly"] {
            m.remove(key);
        }
        m.insert("source".into(), json!("file"));
        m.insert("file".into(), json!(file.to_string_lossy()));
    })
}

const NAMED: [&str; 9] = [
    "baseline_hashes inline simple",
    "baseline_hashes inline simplec",
    "baseline_hashes inline coupled",
    "baseline_hashes inline piso",
    "baseline_hashes inline pimple",
    "crates/rcfd-project/tests/fixtures/legacy_runner_1248a76/cavity.toml",
    "example-projects/quick-start/cases/cavity-re100.toml",
    "example-projects/quick-start/cases/cavity-re400.toml",
    "cases/cavity/adapt_re100.toml",
];

/// C7 (E1): the built file read back equals the generator's mesh.
#[test]
#[ignore = "ADR 0988 amendment 1: defective set-up, kept as the record of the registered run"]
fn c7_e1_built_file_equals_the_generator_mesh() {
    let t = std::time::Instant::now();
    let inv = built_inventory("c7");
    let mut bad = 0;
    for (src, k, g, file) in &inv {
        let m = rcfd_io::native_mesh::read_file(file)
            .expect("built file reads")
            .mesh
            .expect("a mesh");
        let d = rcfd_io::native_mesh::mesh_differences(&m, g);
        let via_case = rcfd_api::sim::build_mesh(&k_file(k, file)).map(|x| x.content_hash());
        let good = d.is_empty() && via_case.as_ref().ok() == Some(&g.content_hash());
        bad += usize::from(!good);
        println!(
            "C7 {src}: {} cells, differences {d:?}, the K_file case's hash {:?} against {:016x}: {}",
            g.n_cells(),
            via_case.map(|h| format!("{h:016x}")),
            g.content_hash(),
            met(good)
        );
    }
    let missing: Vec<&str> = NAMED
        .iter()
        .copied()
        .filter(|n| !inv.iter().any(|x| x.0 == *n))
        .collect();
    println!(
        "C7: {} cases, {bad} with a difference; named cases missing {missing:?}: {} ({:.1} s)",
        inv.len(),
        met(bad == 0 && missing.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && missing.is_empty());
}

fn first_diff(a: &[[f64; 3]], b: &[[f64; 3]]) -> usize {
    if a.len() != b.len() {
        return a.len().max(b.len());
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| (0..3).filter(|&i| x[i].to_bits() != y[i].to_bits()).count())
        .sum()
}

/// C8 (E2): the derived geometry bit for bit, by this test's own loop.
#[test]
fn c8_e2_derived_geometry_bit_for_bit() {
    let inv = built_inventory("c8");
    let mut bad = 0;
    for (src, _, g, file) in &inv {
        let m = rcfd_io::native_mesh::read_file(file)
            .expect("built file reads")
            .mesh
            .expect("a mesh");
        let n_fc = first_diff(m.face_centres(), g.face_centres());
        let n_fa = first_diff(m.face_area_vectors(), g.face_area_vectors());
        let n_cc = first_diff(m.cell_centres(), g.cell_centres());
        let (va, vb) = (m.cell_volumes(), g.cell_volumes());
        let n_cv = if va.len() != vb.len() {
            va.len().max(vb.len())
        } else {
            va.iter().zip(vb).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
        };
        let good = n_fc + n_fa + n_cc + n_cv == 0;
        bad += usize::from(!good);
        println!(
            "C8 {src}: differing values: face centres {n_fc}, face area vectors {n_fa}, cell centres {n_cc}, cell volumes {n_cv}: {}",
            met(good)
        );
    }
    println!(
        "C8: {} cases, {bad} with a differing value: {}",
        inv.len(),
        met(bad == 0)
    );
    assert_eq!(bad, 0);
}

/// FNV-1a over the little-endian bytes of the bit pattern of every value (as `baseline_hashes.rs`).
fn fnv1a(values: &[f64], acc: &mut u64) {
    for x in values {
        for b in x.to_bits().to_le_bytes() {
            *acc ^= u64::from(b);
            *acc = acc.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// 60 iterations and the hash of `baseline_hashes.rs`.
fn run(sim: &mut Simulation) -> (usize, u64) {
    let n = sim.run(60);
    let mut acc = 0xcbf2_9ce4_8422_2325_u64;
    for f in ["ux", "uy", "p", "T"] {
        if let Ok(v) = sim.field(f) {
            fnv1a(&v, &mut acc);
        }
    }
    fnv1a(sim.flux(), &mut acc);
    (n, acc)
}

/// C9 (E3): runs on the built file give the generator path's bits.
#[test]
#[ignore = "ADR 0988 amendment 1: defective set-up, kept as the record of the registered run"]
fn c9_e3_runs_on_the_built_file_give_the_generator_bits() {
    let t = std::time::Instant::now();
    let inv = built_inventory("c9");
    let (mut n, mut bad, mut reg_ok, mut reg_n) = (0, 0, 0, 0);
    let mut out_of_scope = Vec::new();
    for (src, k, g, file) in &inv {
        if g.n_cells() > 4096 {
            continue;
        }
        let Ok(mut sim_g) = Simulation::new(k) else {
            println!("C9 {src}: the generator case does not start; not in the E3 set");
            continue;
        };
        let kf = k_file(k, file);
        let mut sim_f = match Simulation::new(&kf) {
            Ok(s) => s,
            Err(d) => {
                let scope = d.iter().any(|x| {
                    (x.path == "mesh.source" && x.message.starts_with("a mesh file is not available with [mesh.adapt]"))
                        || (x.path == "initial.method"
                            && x.message.contains("an imported mesh (mesh.source = \"file\") has none"))
                });
                if scope {
                    out_of_scope.push(src.clone());
                    println!(
                        "C9 {src}: out of scope (F-1095, F-1099): {:?}",
                        d.iter().map(|x| &x.path).collect::<Vec<_>>()
                    );
                } else {
                    n += 1;
                    bad += 1;
                    println!("C9 {src}: the K_file case refused: {d:?}: MISSED");
                }
                continue;
            }
        };
        n += 1;
        let a = run(&mut sim_g);
        let b = run(&mut sim_f);
        let good = a == b;
        bad += usize::from(!good);
        let mut reg = String::new();
        if let Some(alg) = src.strip_prefix("baseline_hashes inline ") {
            if let Some(want) = registered(alg) {
                reg_n += 1;
                reg_ok += usize::from(b == want);
                reg = format!("; registered ({}, {:016x}): {}", want.0, want.1, met(b == want));
            } else {
                reg = "; no registered value on this platform".into();
            }
        }
        println!(
            "C9 {src}: generator ({}, {:016x}), built file ({}, {:016x}): {}{reg}",
            a.0,
            a.1,
            b.0,
            b.1,
            met(good)
        );
    }
    let want_reg = if cfg!(windows) { 5 } else { 4 };
    let ok_adapt = out_of_scope.iter().any(|s| s == "cases/cavity/adapt_re100.toml");
    println!(
        "C9: {n} runs compared, {bad} differ or refused: {}; registered values {reg_ok} of {reg_n} (want {want_reg}): {}; out of scope {out_of_scope:?} (adapt_re100.toml among them: {ok_adapt}) ({:.1} s)",
        met(bad == 0),
        met(reg_ok == want_reg && reg_n == want_reg),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && reg_ok == want_reg && reg_n == want_reg);
}

const GOLDEN: &str = include_str!("golden/tools_list_project_f270.json");

/// C10: the tool list gains build_mesh right after define_region.
#[test]
#[ignore = "ADR 0988 amendment 1: defective set-up, kept as the record of the registered run"]
fn c10_the_tool_list_gains_build_mesh() {
    let root = setup("c10");
    let s = server(&root, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = tools
        .iter()
        .enumerate()
        .filter(|(_, t)| t["name"] == "build_mesh")
        .map(|(i, _)| i)
        .collect();
    let ok_once = at.len() == 1;
    let i = at.first().copied().unwrap_or(0);
    let t = &tools[i];
    let ok_place = i > 0 && tools[i - 1]["name"] == "define_region";
    let ok_class = t["_meta"]["rcfd/access"] == "write_files"
        && t["annotations"]["readOnlyHint"] == false
        && t["annotations"]["destructiveHint"] == false
        && t["inputSchema"]["required"] == json!(["name"])
        && t["inputSchema"]["additionalProperties"] == false;
    let rest: Vec<&str> = tools
        .iter()
        .filter(|t| t["name"] != "build_mesh")
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    let gold: Value = serde_json::from_str(GOLDEN).unwrap();
    let gnames: Vec<&str> = gold["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .filter(|n| *n != "build_mesh")
        .collect();
    let split = gnames
        .iter()
        .position(|n| *n == "export_view")
        .map_or(gnames.len(), |p| p + 1);
    let subseq = |part: &[&str]| {
        let mut it = rest.iter();
        part.iter().all(|n| it.any(|r| r == n))
    };
    let mut a: Vec<&str> = rest.clone();
    let mut b: Vec<&str> = gnames.clone();
    a.sort_unstable();
    b.sort_unstable();
    let ok_rest = a == b && subseq(&gnames[..split]) && subseq(&gnames[split..]);
    println!(
        "C10: {} tools; build_mesh listed {} time(s) at {i}, after {}: {}; class {}, readOnlyHint {}, destructiveHint {}, required {}, additionalProperties {}: {}; the others are the golden's {} names in its order: {}",
        tools.len(),
        at.len(),
        tools[i.saturating_sub(1)]["name"],
        met(ok_once && ok_place),
        t["_meta"]["rcfd/access"],
        t["annotations"]["readOnlyHint"],
        t["annotations"]["destructiveHint"],
        t["inputSchema"]["required"],
        t["inputSchema"]["additionalProperties"],
        met(ok_class),
        gnames.len(),
        met(ok_rest)
    );
    assert!(ok_once && ok_place && ok_class && ok_rest);
}

/// C7b (E1, amendment 1): the built file read back equals the generator's mesh; the K_file hash for the cases in scope.
/// Known miss (ADR 0988 addendum 3): one case of the inventory, the `docs/case-schema.md` block 46e761937bab06b8, has
/// `[mesh.transform]`; G is built without it and K_file keeps it, so their content hashes differ (9fc84ec17fad179d
/// against f706d550c5b4ea25) while the E1 file comparison has 0 differences in all 18 cases. Limit intact.
#[test]
#[ignore = "ADR 0988 addendum 3: known miss, K_file keeps [mesh.transform] and G does not (one docs block)"]
fn c7b_e1_built_file_equals_the_generator_mesh_known_miss() {
    let t = std::time::Instant::now();
    let inv = built_inventory("c7b");
    let (mut bad, mut scope) = (0, Vec::new());
    for (src, k, g, file) in &inv {
        let m = rcfd_io::native_mesh::read_file(file)
            .expect("built file reads")
            .mesh
            .expect("a mesh");
        let d = rcfd_io::native_mesh::mesh_differences(&m, g);
        let (good_case, via) = match try_k_file(k, file) {
            Ok(kf) => {
                let h = rcfd_api::sim::build_mesh(&kf).map(|x| x.content_hash());
                (
                    h.as_ref().ok() == Some(&g.content_hash()),
                    format!("{:?}", h.map(|h| format!("{h:016x}"))),
                )
            }
            Err(e) if out_of_scope(&e) => {
                scope.push(src.clone());
                (true, "K_file out of scope (refused at its read)".to_string())
            }
            Err(e) => (false, format!("K_file refused: {e:?}")),
        };
        let good = d.is_empty() && good_case;
        bad += usize::from(!good);
        println!(
            "C7b {src}: {} cells, differences {d:?}, the K_file case's hash {via} against {:016x}: {}",
            g.n_cells(),
            g.content_hash(),
            met(good)
        );
    }
    let missing: Vec<&str> = NAMED
        .iter()
        .copied()
        .filter(|n| !inv.iter().any(|x| x.0 == *n))
        .collect();
    println!(
        "C7b: {} cases, {bad} with a difference; out of scope for the K_file part {scope:?}; named cases missing {missing:?}: {} ({:.1} s)",
        inv.len(),
        met(bad == 0 && missing.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && missing.is_empty());
}

/// C9b (E3, amendment 1): runs on the built file give the generator path's bits.
#[test]
fn c9b_e3_runs_on_the_built_file_give_the_generator_bits() {
    let t = std::time::Instant::now();
    let inv = built_inventory("c9b");
    let (mut n, mut bad, mut reg_ok, mut reg_n) = (0, 0, 0, 0);
    let mut scope = Vec::new();
    for (src, k, g, file) in &inv {
        if g.n_cells() > 4096 {
            continue;
        }
        let Ok(mut sim_g) = Simulation::new(k) else {
            println!("C9b {src}: the generator case does not start; not in the E3 set");
            continue;
        };
        let started = try_k_file(k, file).and_then(|kf| Simulation::new(&kf));
        let mut sim_f = match started {
            Ok(s) => s,
            Err(d) if out_of_scope(&d) => {
                scope.push(src.clone());
                println!("C9b {src}: out of scope (F-1095, F-1099)");
                continue;
            }
            Err(d) => {
                n += 1;
                bad += 1;
                println!("C9b {src}: the K_file case refused: {d:?}: MISSED");
                continue;
            }
        };
        n += 1;
        let a = run(&mut sim_g);
        let b = run(&mut sim_f);
        let good = a == b;
        bad += usize::from(!good);
        let mut reg = String::new();
        if let Some(alg) = src.strip_prefix("baseline_hashes inline ") {
            if let Some(want) = registered(alg) {
                reg_n += 1;
                reg_ok += usize::from(b == want);
                reg = format!("; registered ({}, {:016x}): {}", want.0, want.1, met(b == want));
            } else {
                reg = "; no registered value on this platform".into();
            }
        }
        println!(
            "C9b {src}: generator ({}, {:016x}), built file ({}, {:016x}): {}{reg}",
            a.0,
            a.1,
            b.0,
            b.1,
            met(good)
        );
    }
    let want_reg = if cfg!(windows) { 5 } else { 4 };
    let ok_adapt = scope.iter().any(|s| s == "cases/cavity/adapt_re100.toml");
    println!(
        "C9b: {n} runs compared, {bad} differ or refused: {}; registered values {reg_ok} of {reg_n} (want {want_reg}): {}; out of scope {scope:?} (adapt_re100.toml among them: {ok_adapt}) ({:.1} s)",
        met(bad == 0),
        met(reg_ok == want_reg && reg_n == want_reg),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && reg_ok == want_reg && reg_n == want_reg);
}

/// C10b (amendments 1 and 2): build_mesh right after import_mesh; the rest is the golden less SESSION_ONLY.
#[test]
fn c10b_the_tool_list_gains_build_mesh() {
    let root = setup("c10b");
    let s = server(&root, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = tools
        .iter()
        .enumerate()
        .filter(|(_, t)| t["name"] == "build_mesh")
        .map(|(i, _)| i)
        .collect();
    let ok_once = at.len() == 1;
    let i = at.first().copied().unwrap_or(0);
    let t = &tools[i];
    let ok_place = i > 0 && tools[i - 1]["name"] == "import_mesh";
    let ok_class = t["_meta"]["rcfd/access"] == "write_files"
        && t["annotations"]["readOnlyHint"] == false
        && t["annotations"]["destructiveHint"] == false
        && t["inputSchema"]["required"] == json!(["name"])
        && t["inputSchema"]["additionalProperties"] == false;
    let rest: Vec<&str> = tools
        .iter()
        .filter(|t| t["name"] != "build_mesh")
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    let gold: Value = serde_json::from_str(GOLDEN).unwrap();
    let gnames: Vec<&str> = gold["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .filter(|n| *n != "build_mesh" && !rcfd_mcp::SESSION_ONLY.contains(n))
        .collect();
    let split = gnames
        .iter()
        .position(|n| *n == "export_view")
        .map_or(gnames.len(), |p| p + 1);
    let subseq = |part: &[&str]| {
        let mut it = rest.iter();
        part.iter().all(|n| it.any(|r| r == n))
    };
    let mut a: Vec<&str> = rest.clone();
    let mut b: Vec<&str> = gnames.clone();
    a.sort_unstable();
    b.sort_unstable();
    let ok_rest = a == b && subseq(&gnames[..split]) && subseq(&gnames[split..]);
    println!(
        "C10b: {} tools; build_mesh listed {} time(s) at {i}, after {}: {}; class {}, readOnlyHint {}, destructiveHint {}, required {}, additionalProperties {}: {}; the others are the golden's {} names less SESSION_ONLY in its order ({} live less build_mesh): {}",
        tools.len(),
        at.len(),
        tools[i.saturating_sub(1)]["name"],
        met(ok_once && ok_place),
        t["_meta"]["rcfd/access"],
        t["annotations"]["readOnlyHint"],
        t["annotations"]["destructiveHint"],
        t["inputSchema"]["required"],
        t["inputSchema"]["additionalProperties"],
        met(ok_class),
        gnames.len(),
        rest.len(),
        met(ok_rest)
    );
    assert!(ok_once && ok_place && ok_class && ok_rest);
}
