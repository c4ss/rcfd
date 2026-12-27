//! ADR 1559 (follow-up of F-1102): a solid case is known by every material table. M1 the rule against the schemas; M2
//! `validate_case`'s check, M3 `inspect_mesh` and M4 `set_feature` for the solid case files whose only materials are
//! orthotropic, viscoelastic or creep materials; M6 and M7 every other case file is classified, checked and inspected as
//! before (M7 prints one hash per reply, for a comparison of two builds). M5 is in `rcfd-mcp`'s test of the same name.

use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_runner::mesh::solid_case;
use rcfd_workspace::{revisions, Workspace};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The solid case files without a table `materials`.
const FILES: [&str; 4] = [
    "creep_arrhenius_cube",
    "creep_rotating_bar",
    "ortho_off_axis_30",
    "visco_relaxation_cube",
];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(name: &str) -> String {
    std::fs::read_to_string(repo().join(format!("crates/rcfd-api/tests/solid_cases_si/{name}.toml"))).unwrap()
}

/// A fresh project; its canonical root and its workspace.
fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-a1559-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Project::create(&dir.join("proj"), tag, "test").unwrap();
    let root = Project::open(&dir.join("proj")).unwrap().root().to_path_buf();
    std::fs::create_dir_all(root.join("cases")).unwrap();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// The first `n` characters.
fn short(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

/// `validate_case`'s check of the project file `rel`: kind, error messages, the whole reply as text.
fn check(root: &Path, rel: &str) -> (String, Vec<String>, String) {
    let path = root.join(rel);
    let bytes = std::fs::read(&path).unwrap();
    let text = String::from_utf8(bytes.clone()).unwrap();
    let r = revisions::check(root, &path, &bytes, &text, rel.ends_with(".json"));
    let errors: Vec<String> = r
        .diagnostics
        .iter()
        .filter(|d| d["severity"] == "error")
        .map(|d| format!("{}: {}", d["path"], d["message"]))
        .collect();
    let whole = json!({"kind": r.kind, "diagnostics": r.diagnostics, "spec": r.spec, "graph": r.setup_graph});
    (r.kind.to_string(), errors, whole.to_string())
}

fn inspect(ws: &Workspace, rel: &str) -> (bool, String) {
    match ws.inspect_mesh(&json!({"case": rel})) {
        Ok(v) => (true, v.to_string()),
        Err(e) => (
            false,
            json!({"code": e.code, "message": e.message, "data": e.data}).to_string(),
        ),
    }
}

/// The key in a text of its own, as a top-level table.
fn known(key: &str) -> bool {
    solid_case(format!("[{key}.x]\n").as_bytes(), Path::new("a.toml"))
}

#[test]
fn m1_every_material_table_of_the_schemas_is_known_and_no_flow_key() {
    let keys = |s: Value| s["properties"].as_object().unwrap().clone();
    let mut tables = Vec::new();
    for schema in [
        rcfd_api::solid_case::schema().to_json_schema(),
        rcfd_api::solid_case::intermediate_schema().to_json_schema(),
        rcfd_api::solid_case::nonlinear_schema().to_json_schema(),
    ] {
        for (key, node) in keys(schema) {
            if node["additionalProperties"]["properties"].get("density").is_some() {
                tables.push(key);
            }
        }
    }
    tables.sort();
    let missed: Vec<&String> = tables.iter().filter(|k| !known(k)).collect();
    let flow: Vec<String> = keys(rcfd_api::schema::case_schema().to_json_schema())
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    let taken: Vec<&String> = flow.iter().filter(|k| known(k)).collect();
    println!(
        "M1: material tables {tables:?}, not known {missed:?}; {} flow keys, taken {taken:?}",
        flow.len()
    );
    for t in [
        "creep_materials",
        "materials",
        "orthotropic_materials",
        "viscoelastic_materials",
    ] {
        assert!(
            tables.iter().any(|k| k == t),
            "M1 {t} is no material table of the schemas"
        );
    }
    assert!(flow.len() > 20 && missed.is_empty() && taken.is_empty(), "M1");
}

#[test]
fn m2_validate_case_checks_them_as_solid_cases() {
    let (root, _ws) = setup("m2");
    let mut good = 0;
    for f in FILES {
        let rel = format!("cases/{f}.toml");
        std::fs::write(root.join(&rel), read(f)).unwrap();
        let (kind, errors, _) = check(&root, &rel);
        println!(
            "M2 {f}: kind {kind}, {} errors, the first: {}",
            errors.len(),
            errors.first().map(|e| short(e, 160)).unwrap_or_default()
        );
        good += usize::from(kind == "solid" && errors.is_empty());
    }
    println!("M2: {good} of 4");
    assert_eq!(good, 4, "M2");
}

#[test]
fn m3_inspect_mesh_lists_their_sets() {
    let (root, ws) = setup("m3");
    let mut good = 0;
    for f in FILES {
        let rel = format!("cases/{f}.toml");
        std::fs::write(root.join(&rel), read(f)).unwrap();
        let (ok, reply) = inspect(&ws, &rel);
        println!("M3 {f}: {ok}, {}", short(&reply, 300));
        good += usize::from(ok && reply.contains("xmax"));
    }
    println!("M3: {good} of 4");
    assert_eq!(good, 4, "M3");
}

#[test]
fn m4_set_feature_edits_them_as_solid_cases() {
    let (root, ws) = setup("m4");
    let mut good = 0;
    for f in FILES {
        let rel = format!("cases/{f}.toml");
        std::fs::write(root.join(&rel), read(f)).unwrap();
        let r = ws.set_feature(&json!({
            "case": rel, "feature": "loads", "enabled": true,
            "regions": {"loads.q.set": "xmax"},
            "params": {"loads.q": {"kind": "pressure", "pressure": 500.0}},
        }));
        let (ok, said) = match r {
            Ok(v) => (v["written"] == true, v.to_string()),
            Err(e) => (false, format!("{}: {}", e.code, e.message)),
        };
        let (kind, errors, _) = check(&root, &rel);
        println!(
            "M4 {f}: written {ok}, then {kind} with {} errors; {}",
            errors.len(),
            short(&said, 300)
        );
        good += usize::from(ok && kind == "solid" && errors.is_empty());
    }
    println!("M4: {good} of 4");
    assert_eq!(good, 4, "M4");
}

/// The case files under `dir` (`.toml`, `.json`), sorted, as paths from the repository.
fn cases_under(dir: &str, out: &mut Vec<String>) {
    let mut names: Vec<_> = std::fs::read_dir(repo().join(dir))
        .unwrap()
        .flatten()
        .map(|e| (e.path().is_dir(), e.file_name().to_string_lossy().into_owned()))
        .collect();
    names.sort();
    for (folder, name) in names {
        let rel = format!("{dir}/{name}");
        if folder {
            cases_under(&rel, out);
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(rel);
        }
    }
}

fn inventory() -> Vec<String> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(repo().join("example-projects")).unwrap().flatten() {
        let dir = format!("example-projects/{}/cases", e.file_name().to_string_lossy());
        if repo().join(&dir).is_dir() {
            cases_under(&dir, &mut out);
        }
    }
    cases_under("crates/rcfd-api/tests/solid_cases", &mut out);
    cases_under("crates/rcfd-api/tests/solid_cases_si", &mut out);
    out.sort();
    out
}

#[test]
fn m6_only_the_four_files_are_classified_anew() {
    let mut files = inventory();
    cases_under("cases", &mut files);
    let mut anew = Vec::new();
    let mut solid = 0;
    for f in &files {
        let path = repo().join(f);
        let bytes = std::fs::read(&path).unwrap();
        // the rule of ADR 0840 D1
        let before = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|t| rcfd_api::feature_toggle::document(t, f.ends_with(".json")))
            .is_some_and(|v| v.get("materials").is_some());
        let now = solid_case(&bytes, &path);
        solid += usize::from(now);
        if now != before {
            anew.push(path.file_stem().unwrap().to_string_lossy().into_owned());
        }
    }
    anew.sort();
    println!("M6: {} files, {solid} solid, classified anew: {anew:?}", files.len());
    assert!(files.len() > 60, "M6 the inventory");
    assert_eq!(anew, FILES, "M6");
}

/// Prints `M7 <file> <hash of the check> <hash of the inspection>`; two builds are compared by these lines.
#[test]
fn m7_the_replies_for_the_inventory() {
    let (root, ws) = setup("m7");
    let own = |text: String| {
        let r = root.to_string_lossy().into_owned();
        let escaped: Value = json!(r);
        let escaped = escaped.to_string();
        text.replace(escaped.trim_matches('"'), "<root>").replace(&r, "<root>")
    };
    let files = inventory();
    let mut read = 0;
    for f in &files {
        let name = f.rsplit('/').next().unwrap();
        let rel = format!("cases/{name}");
        std::fs::copy(repo().join(f), root.join(&rel)).unwrap();
        let (_, _, checked) = check(&root, &rel);
        let (ok, inspected) = inspect(&ws, &rel);
        read += usize::from(ok);
        println!(
            "M7 {f} {} {}",
            hash_bytes(own(checked).as_bytes()),
            hash_bytes(own(inspected).as_bytes())
        );
        std::fs::remove_file(root.join(&rel)).unwrap();
    }
    println!("M7: {} files, {read} inspected", files.len());
    assert!(read > 20, "M7 too few files are read");
}
