//! ADR 1029 (F-1096): the axial fan passage (`mesh.generator = "axial_fan_sector"`, h_slit and c_grid) as the family
//! `axial_fan_sector` of the project tool `build_mesh`, with every key of `mesh.fan` as a build parameter and the blade
//! count, the sector angle and the rotor zone recorded in the file. Checks F1 to F4, E1 to E3 (E1 to E3 of ADR 0942 on
//! the cases of the inventory that use the generator and the registered cases R1 to R9) and NC1 of the registration.
//! The inventory walk and the run hash are those of `build_mesh_f1088.rs` and `build_mesh_annulus_pipe_f1091.rs`,
//! written again here (existing tests, not edited). ADR 1253 lands it on the main of 2026-12-21: E3 on all twelve cases
//! is a heavy record (`--ignored`) beside a fast E3 on the three files of the inventory. Every row prints its numbers and `met` or `MISSED` before its
//! assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{mesh_differences, read_file};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const FAMILY: &str = "axial_fan_sector";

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
    let d = std::env::temp_dir().join(format!("rcfd-f1096-{}-{tag}", std::process::id()));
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

// ------------------------------------------------------------------------------------------------- the cases

/// The mesh controls of the shipped h_slit example (`cases/axial_fan_sector`).
const H: &str = "n_up = 8\nn_chord = 12\nn_down = 8\nn_side = 10\nn_mid = 1\nn_span = 16\nn_gap = 7\nn_bl = 2\ngrowth = 1.2\nfirst_cell_height = 1e-3\n";

/// The mesh controls of the shipped c_grid example (`cases/axial_fan_cgrid`).
const C: &str = "topology = \"c_grid\"\nn_up = 8\nn_chord = 16\nn_down = 8\nn_side = 10\nn_nose = 4\nn_core = 1\nn_span = 14\nn_gap = 7\nn_bl = 2\ngrowth = 1.2\nfirst_cell_height = 1e-3\n";

/// The `[mesh.fan]` body of the registered case R`i` (the registration's table of cases).
fn reg_fan(i: usize) -> String {
    match i {
        1 => format!(
            "{}family = \"circular_arc\"\nn_blades = 7\nr_hub = 0.12\nr_tip = 0.32\ntip_clearance = 0.008\naxial_extent = 0.75\nz_le_root = 0.32\nhub_chord = 0.11\ntip_chord = 0.08\nhub_stagger = 30.0\ntip_stagger = 15.0\nhub_camber = 0.05\ntip_camber = 0.03\ncamber_pos = 0.45\nhub_thickness = 0.09\ntip_thickness = 0.05\nhub_sweep = 0.005\ntip_sweep = 0.015\nhub_lean = 0.002\ntip_lean = 0.008\ntrunc_le = 0.03\ntrunc_te = 0.02\n",
            H.replace("n_mid = 1", "n_mid = 2").replace("growth = 1.2", "growth = 1.15")
        ),
        2 => format!(
            "{}include_blade = false\ny_plus = 20.0\nref_speed = 50.0\nnu = 2e-5\n",
            H.replace("first_cell_height = 1e-3", "first_cell_height = 0.0")
        ),
        3 => format!("{C}c_grid_construction = \"smoothed\"\nfront_gap = 0.4\n"),
        4 => format!("{C}c_grid_construction = \"camber_seam\"\n"),
        5 => format!("{C}c_grid_grading = \"radial_geometric\"\n"),
        6 => format!("{C}c_grid_grading = \"wake_geometric\"\n"),
        7 => format!("{C}c_grid_grading = \"radial_wake_geometric\"\n"),
        8 => format!("{H}station_radius = [0.1, 0.2, 0.3]\nstation_chord = [0.1, 0.085, 0.07]\nstation_stagger = [35.0, 27.5, 20.0]\nstation_camber = [0.04, 0.04, 0.04]\nstation_thickness = [0.1, 0.08, 0.06]\n"),
        9 => format!("{C}include_blade = false\n"),
        _ => unreachable!("R1 to R9"),
    }
}

/// The case text of R`i`: its `[mesh.fan]` and the physics of the shipped examples (laminar, rotating frame, simplec).
fn reg_text(i: usize) -> String {
    let fan = reg_fan(i);
    let blade = if fan.contains("include_blade = false") {
        ""
    } else {
        "[boundaries.blade]\nvelocity = \"fixed\"\n"
    };
    format!(
        "[mesh]\ngenerator = \"axial_fan_sector\"\n[mesh.fan]\n{fan}[physics]\nnu = 0.02\nrho = 1.0\n[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.hub]\nvelocity = \"fixed\"\n{blade}[boundaries.shroud]\nvelocity = \"fixed\"\nvelocity_expression_x = \"20.0 [1/s] * y\"\nvelocity_expression_y = \"-20.0 [1/s] * x\"\n[sources.frame]\ntype = \"rotating_frame\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 20.0\ncentrifugal = true\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 60\n"
    )
}

fn reg_case(i: usize) -> Case {
    Case::parse_toml(&reg_text(i)).unwrap_or_else(|d| panic!("R{i}: {d:?}"))
}

/// The keys R`i` gives in `[mesh.fan]` (one `key = value` line each), with their values as the case reader reads them.
fn reg_given(i: usize) -> Map<String, Value> {
    let c = reg_case(i);
    reg_fan(i)
        .lines()
        .filter_map(|l| l.split_once(" = "))
        .map(|(k, _)| (k.to_string(), c.get(&format!("mesh.fan.{k}")).unwrap()))
        .collect()
}

/// The keys of `mesh.fan` with their schema defaults: the section as the case reader fills it for a case that names the
/// generator and no key of the section (not a case text: ADR 1253, D9).
fn schema_defaults() -> Map<String, Value> {
    let c = Case::from_json(&json!({"mesh": {"source": "generator", "generator": FAMILY}})).unwrap();
    c.get("mesh.fan").unwrap().as_object().cloned().unwrap()
}

/// The `mesh.fan` table of a case.
fn fan_of(k: &Case) -> Map<String, Value> {
    k.get("mesh.fan").unwrap().as_object().cloned().unwrap()
}

// ------------------------------------------------------------------------------------------------- the inventory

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

fn fnv(b: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for x in b {
        h ^= u64::from(*x);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The cases of the inventory that name the generator, then R1 to R9: (source, case).
fn inventory() -> Vec<(String, Case)> {
    let r = repo();
    let mut files = Vec::new();
    walk(&r.join("cases"), &mut files);
    let mut projects: Vec<PathBuf> = std::fs::read_dir(r.join("example-projects"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    projects.sort();
    for p in projects {
        walk(&p.join("cases"), &mut files);
        walk(&p.join("meshes"), &mut files);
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
            if s("mesh.source") == "generator" && s("mesh.generator") == FAMILY {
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
    // the inline cases of baseline_hashes.rs are cavity_2d and box_2d: none names this generator
    for i in 1..=9 {
        out.push((format!("R{i}"), reg_case(i)));
    }
    out
}

/// The sources E1 names: the two shipped examples, the example project's fan01 case and R1 to R9.
fn named() -> Vec<String> {
    let mut v: Vec<String> = [
        "cases/axial_fan_sector/axial_fan_sector.toml",
        "cases/axial_fan_cgrid/axial_fan_cgrid.toml",
        "example-projects/axial-fan/cases/fan01-passage-upwind.toml",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    v.extend((1..=9).map(|i| format!("R{i}")));
    v
}

/// The case's JSON with `edit` applied to its `mesh` table, read again against the case's folder.
fn with_mesh(c: &Case, edit: impl FnOnce(&mut Map<String, Value>)) -> Case {
    let mut v = c.tree.to_json();
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        edit(m);
    }
    Case::from_json_in(&v, &c.base_dir).expect("edited case reads")
}

/// K with `mesh.file` naming the built file and the generator and the section `mesh.fan` removed.
fn k_file(k: &Case, file: &Path) -> Case {
    with_mesh(k, |m| {
        m.remove("generator");
        m.remove("fan");
        m.insert("source".into(), json!("file"));
        m.insert("file".into(), json!(file.to_string_lossy()));
    })
}

/// The finite-volume mesh of a built file.
fn read_back(file: &Path) -> Mesh {
    read_file(file).unwrap().mesh.expect("a finite-volume mesh")
}

/// One built case: (source, K, G0, the built file, the tool's reply).
type BuiltCase = (String, Case, Mesh, PathBuf, Value);

/// The inventory built through the tool, with every key of K's `mesh.fan` as a parameter.
fn built_inventory(tag: &str) -> Vec<BuiltCase> {
    built(tag, |_| true)
}

/// The cases of the inventory whose source `keep` accepts, built as `built_inventory` states.
fn built(tag: &str, keep: impl Fn(&str) -> bool) -> Vec<BuiltCase> {
    let (root, ws) = setup(tag);
    let mut out = Vec::new();
    for (i, (src, k)) in inventory().into_iter().filter(|(s, _)| keep(s)).enumerate() {
        let name = format!("k{i}");
        let reply = call(
            &ws,
            json!({"family": FAMILY, "params": Value::Object(fan_of(&k)), "name": name}),
        )
        .unwrap_or_else(|e| panic!("{src}: {} {:?}", e.message, e.data));
        let g0 = rcfd_api::sim::build_mesh(&with_mesh(&k, |m| {
            m.remove("transform");
        }))
        .expect("legacy mesh");
        out.push((src, k, g0, root.join(format!("meshes/{name}.rcfdmesh")), reply));
    }
    out
}

fn missing(inv: &[BuiltCase]) -> Vec<String> {
    named().into_iter().filter(|s| !inv.iter().any(|x| x.0 == *s)).collect()
}

// ------------------------------------------------------------------------------------------------- F1 to F4

/// Two JSON values equal, numbers compared as `f64` (a case reader may give `35` as `35.0`).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        _ => a == b,
    }
}

/// F1: the family builds R1 and R3, writes its two files and one journal line, and records every key of `mesh.fan`.
#[test]
fn f1_builds_and_records_every_mesh_fan_key() {
    let (root, ws) = setup("f1");
    let defaults = schema_defaults();
    let want_keys: Vec<String> = defaults.keys().cloned().collect();
    println!("F1: the schema's keys of mesh.fan: {} ({want_keys:?})", want_keys.len());
    let mut all = true;
    for i in [1, 3] {
        let name = format!("r{i}");
        let given = reg_given(i);
        let args = json!({"family": FAMILY, "params": Value::Object(given.clone()), "name": name});
        let before = snapshot(&root);
        let r = call(&ws, args);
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
        let step = &rec["steps"][0];
        let p = step["params"].as_object().cloned().unwrap_or_default();
        let got_keys: Vec<String> = p.keys().cloned().collect();
        let ok_keys = got_keys == want_keys && step["family"] == FAMILY && step["kind"] == "build";
        let mut wrong = Vec::new();
        for (k, d) in &defaults {
            let e = &p.get(k).cloned().unwrap_or(Value::Null);
            let ok = match given.get(k) {
                Some(g) => same(&e["value"], g) && e["default"] == false,
                None => same(&e["value"], d) && e["default"] == true,
            };
            if !ok {
                wrong.push(format!("{k}: {e}"));
            }
        }
        let nm = read_file(root.join(format!("meshes/{name}.rcfdmesh")));
        let ok_file = nm.as_ref().is_ok_and(|nm| {
            nm.mesh.is_some()
                && nm.solid.is_none()
                && nm.recipe.as_ref() == Some(&rec)
                && nm.provided.recipe_counts.is_empty()
        });
        let g0 = rcfd_api::sim::build_mesh(&reg_case(i)).expect("legacy mesh");
        let ok_reply = r.as_ref().is_ok_and(|v| {
            v["family"] == FAMILY
                && v["provided"]["recipe_counts"] == json!({})
                && v["cells"] == g0.n_cells()
                && v["faces"] == g0.n_faces()
                && v["content_hash"] == format!("{:016x}", g0.content_hash())
        });
        let ok = ok_files && ok_line && ok_keys && wrong.is_empty() && ok_file && ok_reply;
        all &= ok;
        println!(
            "F1 R{i}: files changed {diff:?}; journal lines added {}; {} params ({} given), wrong {wrong:?}; file read {} (recipe equal, no counts: {ok_file}); reply cells {:?} faces {:?} hash {:?} against G0 {} {} {:016x}: {}",
            added.len(),
            got_keys.len(),
            given.len(),
            nm.is_ok(),
            r.as_ref().ok().map(|v| v["cells"].clone()),
            r.as_ref().ok().map(|v| v["faces"].clone()),
            r.as_ref().ok().map(|v| v["content_hash"].clone()),
            g0.n_cells(),
            g0.n_faces(),
            g0.content_hash(),
            met(ok)
        );
    }
    assert!(all);
}

/// Today's diagnostics of the legacy case naming the generator with the section `fan` (the case reader's, then the
/// generator's): (path, message).
fn today(fan: Value) -> Vec<(String, String)> {
    let v = json!({"mesh": {"source": "generator", "generator": FAMILY, "fan": fan}});
    let d = match Case::from_json(&v) {
        Err(d) => d,
        Ok(c) => match rcfd_api::sim::build_mesh(&c) {
            Err(d) => d,
            Ok(_) => Vec::new(),
        },
    };
    d.into_iter().map(|d| (d.path, d.message)).collect()
}

/// Today's first message at `path` (or a marker that none exists).
fn today_at(fan: Value, path: &str) -> String {
    today(fan)
        .into_iter()
        .find(|(p, _)| p == path)
        .map(|(_, m)| m)
        .unwrap_or_else(|| format!("(no legacy message at {path})"))
}

/// F2: refusals are located, carry today's texts and write nothing.
#[test]
fn f2_refusals_are_located_and_write_nothing() {
    let (root, ws) = setup("f2");
    let three = json!([0.1, 0.2, 0.3]);
    let st = |chord: Value| json!({"station_radius": three, "station_chord": chord, "station_stagger": [35.0, 27.5, 20.0], "station_camber": [0.04, 0.04, 0.04], "station_thickness": [0.1, 0.08, 0.06]});
    let t_b = today_at(json!({"n_blades": 1}), "mesh.fan.n_blades");
    let t_c = today_at(st(json!([0.1, 0.07])), "mesh.fan.station_chord");
    let t_d = today_at(json!({"station_chord": [0.1, 0.07]}), "mesh.fan.station_chord");
    let t_e = today_at(st(json!([0.1, -0.05, 0.07])), "mesh.fan.station_chord[1]");
    let t_f = today_at(json!({"topology": "x"}), "mesh.fan.topology");
    println!("F2: today's texts: (b) {t_b:?}; (c) {t_c:?}; (d) {t_d:?}; (e) {t_e:?}; (f) {t_f:?}");
    let has = |want: Vec<String>| move |m: &str| want.iter().all(|w| m.contains(w.as_str()));
    type Want = Box<dyn Fn(&str) -> bool>;
    let cases: Vec<(&str, Value, &str, Want)> = vec![
        (
            "(a)",
            json!({"family": FAMILY, "params": {"nx": 4}, "name": "a"}),
            "/params/nx",
            Box::new(has(vec![
                "valid:".into(),
                "n_blades".into(),
                "station_radius".into(),
                "topology".into(),
            ])),
        ),
        (
            "(b)",
            json!({"family": FAMILY, "params": {"n_blades": 1}, "name": "b"}),
            "/params/n_blades",
            Box::new(has(vec![t_b])),
        ),
        (
            "(c)",
            json!({"family": FAMILY, "params": st(json!([0.1, 0.07])), "name": "c"}),
            "/params/station_chord",
            Box::new(has(vec![t_c])),
        ),
        (
            "(d)",
            json!({"family": FAMILY, "params": {"station_chord": [0.1, 0.07]}, "name": "d"}),
            "/params/station_chord",
            Box::new(has(vec![t_d])),
        ),
        (
            "(e)",
            json!({"family": FAMILY, "params": st(json!([0.1, -0.05, 0.07])), "name": "e"}),
            "/params/station_chord/1",
            Box::new(has(vec![t_e])),
        ),
        (
            "(f)",
            json!({"family": FAMILY, "params": {"topology": "x"}, "name": "f"}),
            "/params/topology",
            Box::new(has(vec![t_f])),
        ),
        (
            "(g)",
            json!({"family": "axial_fan", "name": "g"}),
            "/family",
            Box::new(has(vec![FAMILY.into(), "cavity_2d".into()])),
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
            "F2 {label}: code {code} at {path} (want {at}); message {dmsg:?}; error {emsg:?}; files changed {diff:?}: {}",
            met(good)
        );
    }
    println!(
        "F2: {n} of {} refused as stated: {}",
        cases.len(),
        met(n == cases.len())
    );
    assert_eq!(n, cases.len());
}

/// F3: every built file of the inventory records the blade count, the sector angle and the rotor zone, and the reply
/// lists them.
#[test]
fn f3_provided_structures_are_recorded() {
    let inv = built_inventory("f3");
    let mut bad = 0;
    for (src, k, _, file, reply) in &inv {
        let n = k.get("mesh.fan.n_blades").unwrap().as_u64().unwrap();
        let angle = std::f64::consts::TAU / n as f64;
        let nm = read_file(file).unwrap();
        let sec: Value = nm
            .other
            .get("provided/fan_sector")
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or(Value::Null);
        let ok_sec = sec
            == json!({"n_blades": n, "sector_angle": angle.to_bits(), "seam_pair": ["seam_lo", "seam_hi"], "rotor_zone": "rotor"});
        let m = nm.mesh.as_ref().unwrap();
        let rot = |name: &str| {
            m.patch(name)
                .and_then(|p| p.rotation.map(|r| (r.axis, r.angle.to_bits())))
        };
        let ok_seams = rot("seam_lo") == Some(([0.0, 0.0, 1.0], angle.to_bits()))
            && rot("seam_hi") == Some(([0.0, 0.0, 1.0], (-angle).to_bits()));
        let all_cells: Vec<usize> = (0..m.n_cells()).collect();
        let ok_zone = m.cell_zones().iter().any(|z| z.name == "rotor" && z.ids == all_cells);
        let fs = &reply["provided"]["fan_sector"];
        let ok_reply = fs["n_blades"] == n
            && fs["sector_angle"].as_f64().map(f64::to_bits) == Some(angle.to_bits())
            && fs["sector_angle_bits"] == angle.to_bits()
            && fs["seam_pair"] == json!(["seam_lo", "seam_hi"])
            && fs["rotor_zone"] == "rotor";
        let good = ok_sec && ok_seams && ok_zone && ok_reply;
        bad += usize::from(!good);
        println!(
            "F3 {src}: n_blades {n}, 2 pi / N = {angle:?}; section {sec}; seams {:?} {:?}; rotor zone of every cell {ok_zone}; reply {fs}: {}",
            rot("seam_lo"),
            rot("seam_hi"),
            met(good)
        );
    }
    let miss = missing(&inv);
    println!(
        "F3: {} files, {bad} wrong; named cases missing {miss:?}: {}",
        inv.len(),
        met(bad == 0 && miss.is_empty())
    );
    assert!(bad == 0 && miss.is_empty());
}

/// F4: verify rebuilds a fan file from its recipe and compares the bytes.
#[test]
fn f4_verify_rebuilds_the_fan_file() {
    let (root, ws) = setup("f4");
    for i in [1, 3] {
        call(
            &ws,
            json!({"family": FAMILY, "params": Value::Object(reg_given(i)), "name": format!("r{i}")}),
        )
        .unwrap();
    }
    // (a), (b)
    let before = snapshot(&root);
    let a = call(&ws, json!({"name": "r1", "verify": true})).unwrap_or(Value::Null);
    let b = call(&ws, json!({"name": "r3", "verify": true})).unwrap_or(Value::Null);
    let diff = changed(&before, &snapshot(&root));
    let ok_a = a["equal"] == true && diff.is_empty();
    let ok_b = b["equal"] == true && diff.is_empty();
    println!("F4 (a): {a}; files changed {diff:?}: {}", met(ok_a));
    println!("F4 (b): {b}: {}", met(ok_b));
    // (c)
    let mp = root.join("meshes/r1.rcfdmesh");
    let mut bytes = std::fs::read(&mp).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&mp, &bytes).unwrap();
    let c = call(&ws, json!({"name": "r1", "verify": true})).unwrap_or(Value::Null);
    let ok_c = c["equal"] == false && c["first_difference"] == last;
    println!("F4 (c): {c} (the changed byte at {last}): {}", met(ok_c));
    // (d)
    let rp = root.join("meshes/r3.recipe.json");
    let mut rec: Value = serde_json::from_str(&std::fs::read_to_string(&rp).unwrap()).unwrap();
    rec["steps"][0]["params"]["n_blades"]["value"] = json!(6);
    std::fs::write(&rp, format!("{}\n", serde_json::to_string_pretty(&rec).unwrap())).unwrap();
    let d = call(&ws, json!({"name": "r3", "verify": true})).unwrap_or(Value::Null);
    let ok_d = d["equal"] == false;
    println!("F4 (d): {d}: {}", met(ok_d));
    assert!(ok_a && ok_b && ok_c && ok_d);
}

// ------------------------------------------------------------------------------------------------- E1 to E3, NC1

/// E1: the built file read back equals the generator's mesh, and the case on it has the generator case's hash.
#[test]
fn e1_built_file_equals_the_generator_mesh() {
    let t = std::time::Instant::now();
    let inv = built_inventory("e1");
    let mut bad = 0;
    for (src, k, g0, file, _) in &inv {
        let m = read_back(file);
        let d = mesh_differences(&m, g0);
        let via_file = rcfd_api::sim::build_mesh(&k_file(k, file)).map(|x| x.content_hash());
        let via_gen = rcfd_api::sim::build_mesh(k).map(|x| x.content_hash());
        let good = d.is_empty() && via_file.is_ok() && via_file.as_ref().ok() == via_gen.as_ref().ok();
        bad += usize::from(!good);
        println!(
            "E1 {src}: {} cells, differences {d:?}, the K_file case's hash {:?} against the case's {:?}: {}",
            g0.n_cells(),
            via_file.map(|h| format!("{h:016x}")),
            via_gen.map(|h| format!("{h:016x}")),
            met(good)
        );
    }
    let miss = missing(&inv);
    println!(
        "E1: {} cases, {bad} with a difference or a refusal; named cases missing {miss:?}: {} ({:.1} s)",
        inv.len(),
        met(bad == 0 && miss.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && miss.is_empty());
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

/// Differing values of the four derived geometry arrays: (face centres, face area vectors, cell centres, volumes).
fn geometry_diffs(m: &Mesh, g: &Mesh) -> [usize; 4] {
    let (va, vb) = (m.cell_volumes(), g.cell_volumes());
    let n_cv = if va.len() != vb.len() {
        va.len().max(vb.len())
    } else {
        va.iter().zip(vb).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
    };
    [
        first_diff(m.face_centres(), g.face_centres()),
        first_diff(m.face_area_vectors(), g.face_area_vectors()),
        first_diff(m.cell_centres(), g.cell_centres()),
        n_cv,
    ]
}

/// E2: the derived geometry bit for bit, by this test's own loop.
#[test]
fn e2_derived_geometry_bit_for_bit() {
    let inv = built_inventory("e2");
    let mut bad = 0;
    for (src, _, g0, file, _) in &inv {
        let d = geometry_diffs(&read_back(file), g0);
        let good = d.iter().sum::<usize>() == 0;
        bad += usize::from(!good);
        println!(
            "E2 {src}: differing values: face centres {}, face area vectors {}, cell centres {}, cell volumes {}: {}",
            d[0],
            d[1],
            d[2],
            d[3],
            met(good)
        );
    }
    println!(
        "E2: {} cases, {bad} with a differing value: {}",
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

/// E3: runs on the built file give the generator path's bits, on every case of the inventory.
#[test]
#[ignore = "heavy record (ADR 1253, D8): 24 runs of 60 iterations, about 200 s in release; the fast test is e3_fast_the_three_files_give_the_generator_bits"]
fn e3_runs_on_the_built_file_give_the_generator_bits() {
    e3(&built_inventory("e3"), &named());
}

/// E3 on the three files of the inventory (both topologies, the stations of fan01): the fast test of the same path.
#[test]
fn e3_fast_the_three_files_give_the_generator_bits() {
    let files: Vec<String> = named().into_iter().take(3).collect();
    e3(&built("e3f", |s| files.iter().any(|f| f == s)), &files);
}

/// The runs of E3 on `inv`; the sources of `wanted` must all be compared.
fn e3(inv: &[BuiltCase], wanted: &[String]) {
    let t = std::time::Instant::now();
    let (mut n, mut bad) = (0, 0);
    let mut in_set = Vec::new();
    for (src, k, _, file, _) in inv {
        let mut sim_g = match Simulation::new(k) {
            Ok(s) => s,
            Err(d) => {
                println!(
                    "E3 {src}: the generator case does not start ({:?}); not in the E3 set",
                    d.iter().map(|x| (&x.path, &x.message)).collect::<Vec<_>>()
                );
                continue;
            }
        };
        n += 1;
        in_set.push(src.clone());
        let mut sim_f = match Simulation::new(&k_file(k, file)) {
            Ok(s) => s,
            Err(d) => {
                bad += 1;
                println!("E3 {src}: the K_file case refused: {d:?}: MISSED");
                continue;
            }
        };
        let a = run(&mut sim_g);
        let b = run(&mut sim_f);
        let good = a == b;
        bad += usize::from(!good);
        println!(
            "E3 {src}: generator ({}, {:016x}), built file ({}, {:016x}): {}",
            a.0,
            a.1,
            b.0,
            b.1,
            met(good)
        );
    }
    let miss: Vec<&String> = wanted.iter().filter(|r| !in_set.contains(r)).collect();
    println!(
        "E3: {n} runs compared, {bad} differ or refused: {}; named cases not in the set {miss:?}: {} ({:.1} s)",
        met(bad == 0),
        met(miss.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && miss.is_empty());
}

/// NC1: the comparisons of E1 and E2 see a different mesh.
#[test]
fn nc1_the_comparison_sees_a_different_mesh() {
    let (root, ws) = setup("nc1");
    call(
        &ws,
        json!({"family": FAMILY, "params": Value::Object(reg_given(1)), "name": "r1"}),
    )
    .unwrap();
    let m = read_back(&root.join("meshes/r1.rcfdmesh"));
    let g = rcfd_api::sim::build_mesh(&Case::parse_toml(&reg_text(1).replace("n_blades = 7", "n_blades = 6")).unwrap())
        .expect("legacy mesh");
    let d = mesh_differences(&m, &g);
    let e2 = geometry_diffs(&m, &g);
    let good = !d.is_empty() && e2.iter().sum::<usize>() > 0;
    println!(
        "NC1: R1's file against the generator mesh of R1 with n_blades 6: differences {d:?}; E2 differing values {e2:?}: {}",
        met(good)
    );
    assert!(good);
}
