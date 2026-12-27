//! ADR 1688 (F-1603): a file that an entry of `set` names stays inside the project. S1 to S4 and S8 `start_run`, S5 `edit_case` and
//! `validate_case`, S6 the design tools, C1 the controls (as dry runs, so that no run is queued).

#[path = "../../rcfd-api/tests/relative_root_f1306/mod.rs"]
mod base;
mod common;

use base::{flow, report, Folder};
use common::{call, cavity, err_code, ok, server};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::Path;

const REFUSED: i64 = 1004;
const KEYS: [&str; 11] = [
    "mesh.file",
    "restart.from",
    "chemistry.mechanism",
    "chemistry.thermo",
    "tables.t.file",
    "udf.f.file",
    "motions.m.inertia_from.solid_case",
    "solid.case",
    "output.directory",
    "particles.output_file",
    "restart.source_case",
];
const REPORT: &str = "[reports.mean]\ntype = \"volume_average\"\nfield = \"speed\"\n";

/// The folders of F-1306 as a project: `flow.toml` on a mesh file, `gen.toml` a generator case that carries the name of an
/// outside mesh, and a recipe of an outside mesh.
fn project(tag: &str) -> (Folder, McpServer) {
    let f = Folder::new(Path::new(env!("CARGO_TARGET_TMPDIR")), &format!("f1603{tag}"));
    Project::create(&f.root(), tag, "test").unwrap();
    f.put("a/b/proj/cases/flow.toml", &flow("m.msh", REPORT));
    let gen = cavity(4, 5).replace("[mesh]\n", "[mesh]\nfile = \"../../out/m.msh\"\n");
    f.put("a/b/proj/cases/gen.toml", &gen);
    let recipe = json!({"source": {"path": "../../out/m.msh"}});
    f.put("a/b/proj/meshes/far.recipe.json", &recipe.to_string());
    let s = server(&f.root(), Policy::default());
    (f, s)
}

/// Every file of the project with its bytes; links are not followed.
fn files(f: &Folder) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![f.root()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let (p, kind) = (e.path(), e.file_type().unwrap());
            if kind.is_dir() {
                stack.push(p.clone());
            }
            let bytes = if kind.is_file() {
                std::fs::read(&p).unwrap()
            } else {
                Vec::new()
            };
            out.push((p.to_string_lossy().into_owned(), bytes));
        }
    }
    out.sort();
    out
}

/// Whether `r` is a refusal with 1004 and a diagnostic at `key`.
fn refused_at(r: &Value, key: &str) -> bool {
    r["isError"] == true
        && err_code(r) == REFUSED
        && r["structuredContent"]["error"]["data"]["diagnostics"]
            .as_array()
            .is_some_and(|d| d.iter().filter(|d| d["path"] == key).count() == 1)
}

fn entry(key: &str, file: &str) -> String {
    format!("{key}={}", json!(file))
}

/// S1, S2 and S3: a call with `set` is refused at `key`, and the project has the files it had.
fn seed(rows: &mut Vec<(String, bool)>, f: &Folder, s: &McpServer, case: &str, set: &[String], key: &str) {
    let before = files(f);
    let r = call(s, "start_run", json!({"case": case, "set": set}));
    let same = files(f) == before;
    rows.push((
        format!(
            "{case} {set:?}, files kept {same}: {}",
            f.plain(&r["structuredContent"])
        ),
        refused_at(&r, key) && same,
    ));
}

#[test]
fn s1_s3_each_key_is_refused_before_anything_is_written() {
    let (f, s) = project("s1");
    let mut rows = Vec::new();
    for (_, at) in f.seeds(true) {
        for key in KEYS {
            let mut set = vec![entry(key, &format!("{at}m.msh"))];
            if key == "mesh.file" {
                set.insert(0, "mesh.source=file".into());
            }
            seed(&mut rows, &f, &s, "cases/flow.toml", &set, key);
        }
    }
    report("S1, S3", &rows);
}

#[test]
fn s2_s3_no_way_to_write_the_entry_gets_past() {
    let (f, s) = project("s2");
    let far = "../../out/m.msh";
    let v = json!(far);
    let mut rows = Vec::new();
    let mut sets = vec![
        vec![format!("  mesh.file  =  {v}  ")],
        vec![format!("\"mesh.file\"={v}")],
        vec![format!("mesh.\"file\"={v}")],
        vec![format!("mesh={}", json!({"source": "file", "file": far}))],
        vec![format!("mesh.file={far}")],
        vec![format!("mesh.file='{far}'")],
        vec![entry("mesh.file", "../meshes/m.msh"), format!("mesh.file={v}")],
        vec![entry("mesh.file", "../meshes/far.recipe.json")],
        vec![entry("mesh.file", "../../out/none.msh")],
    ];
    if cfg!(windows) {
        let abs = f.top.join("out").join("m.msh").to_string_lossy().into_owned();
        for file in [abs.to_uppercase(), abs.to_lowercase(), format!("\\\\?\\{abs}")] {
            sets.push(vec![entry("mesh.file", &file)]);
        }
        sets.push(vec![entry("mesh.file", "\\\\localhost\\none\\m.msh")]);
    }
    for set in &sets {
        seed(&mut rows, &f, &s, "cases/flow.toml", set, "mesh.file");
    }
    // the case carries the outside name and does not read it; the entry makes it read it
    let set = ["mesh.source=file".to_string()];
    seed(&mut rows, &f, &s, "cases/gen.toml", &set, "mesh.file");
    report("S2, S3", &rows);
}

#[test]
fn s8_no_later_entry_hides_an_outside_file() {
    let (f, s) = project("s8");
    let far = entry("mesh.file", "../../out/m.msh");
    let near = "../meshes/m.msh";
    let mut rows = Vec::new();
    for hide in [
        format!("mesh..file={near}"),
        "mesh={\"source\":\"generator\"}".to_string(),
        format!("\"mesh.file\"={near}"),
        format!("mesh. file={near}"),
        entry("mesh.file", near),
    ] {
        let set = ["mesh.source=file".to_string(), far.clone(), hide];
        seed(&mut rows, &f, &s, "cases/flow.toml", &set, "mesh.file");
    }
    // a stage of the case changed by its index, and a stage that replaces its own file
    let chain = "[chain]\nsequence = [\"a\"]\n[chain.stages.a]\nset = [\"solver.max_iterations=3\"]\n";
    f.put("a/b/proj/cases/chain.toml", &flow("m.msh", chain));
    let index = [format!("chain.stages.a.set.0={}", json!(far))];
    seed(&mut rows, &f, &s, "cases/chain.toml", &index, "chain.stages.a.set.0");
    let two = [format!("chain.stages.a.set={}", json!([far, entry("mesh.file", near)]))];
    seed(&mut rows, &f, &s, "cases/chain.toml", &two, "chain.stages.a.set.0");
    report("S8", &rows);
}

#[test]
fn s4_new_cases_dry_runs_chains_and_reruns_are_asked_too() {
    let (f, s) = project("s4");
    let far = entry("mesh.file", "../../out/m.msh");
    let stage = format!("chain.stages.a.set={}", json!([far]));
    let chain = json!(["chain.sequence=[\"a\"]", stage]);
    let new = json!({"name": "made", "copy": "cases/flow.toml"});
    let own = json!({"set": [far]});
    let run = Project::open(&f.root())
        .unwrap()
        .create_run("cases/flow.toml", None, "test", own)
        .unwrap()
        .id;
    let mut rows = Vec::new();
    for (args, key) in [
        (json!({"new_case": new, "set": [far]}), "mesh.file"),
        (json!({"new_case": new, "set": [far], "dry_run": true}), "mesh.file"),
        (
            json!({"case": "cases/flow.toml", "set": [far], "dry_run": true}),
            "mesh.file",
        ),
        (
            json!({"case": "cases/flow.toml", "set": [far], "store": "none"}),
            "mesh.file",
        ),
        (json!({"case": "cases/flow.toml", "set": chain}), "chain.stages.a.set.0"),
        (json!({"from_run": run}), "mesh.file"),
    ] {
        let before = files(&f);
        let r = call(&s, "start_run", args.clone());
        let same = files(&f) == before;
        rows.push((
            format!("{args}, files kept {same}: {}", f.plain(&r["structuredContent"])),
            refused_at(&r, key) && same,
        ));
    }
    report("S4", &rows);
}

#[test]
fn s5_edits_and_the_check_of_a_chain() {
    let (f, s) = project("s5");
    let path = f.root().join("cases/flow.toml");
    let text = std::fs::read(&path).unwrap();
    let hash = rcfd_project::records::hash_bytes(&text);
    let mut rows = Vec::new();
    for key in ["restart.from", "output.directory"] {
        let set = json!({key: "../../out/m.msh"});
        let r = call(
            &s,
            "edit_case",
            json!({"path": "cases/flow.toml", "base_hash": hash, "set": set}),
        );
        rows.push((
            format!("edit_case {key}: {}", f.plain(&r["structuredContent"])),
            refused_at(&r, key) && std::fs::read(&path).unwrap() == text,
        ));
    }
    let chain = "[chain]\nsequence = [\"a\"]\n[chain.stages.a]\nset = [\"solver.max_iterations=3\", \"mesh.file=../../out/m.msh\"]\n";
    f.put("a/b/proj/cases/chain.toml", &flow("m.msh", chain));
    let r = ok(&call(&s, "validate_case", json!({"case": "cases/chain.toml"})));
    let found = r["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|d| d["path"] == "chain.stages.a.set.1" && d["severity"] == "error");
    rows.push((format!("validate_case: {}", f.plain(&r["diagnostics"])), found));
    report("S5", &rows);
}

#[test]
fn s6_studies_variants_and_maps() {
    let (f, s) = project("s6");
    let far = json!({"mesh.file": "../../out/m.msh"});
    let study = json!({
        "dir": "designs/a", "base": "cases/flow.toml", "name": "a",
        "parameters": [{"name": "nu", "lo": 0.01, "hi": 0.02, "path": "physics.nu"}],
        "conditions": [{"label": "far", "set": far}],
        "objectives": [{"metric": "mean", "sense": "min"}],
        "method": {"type": "lhs", "n": 2, "seed": 1},
    });
    let axes = json!([{"path": "physics.nu", "values": [0.01, 0.02]}]);
    let mut rows = Vec::new();
    for (tool, args) in [
        ("design_create_study", study),
        (
            "design_create_variant",
            json!({"path": "cases/v.toml", "base": "cases/flow.toml", "overrides": far}),
        ),
        (
            "design_run_operating_map",
            json!({"out_dir": "designs/m", "base": "cases/flow.toml", "overrides": far, "axes": axes}),
        ),
        (
            "design_run_operating_map",
            json!({"out_dir": "designs/m", "base": "cases/flow.toml", "points": [{"physics.nu": 0.01}, far]}),
        ),
    ] {
        let before = files(&f);
        let r = call(&s, tool, args);
        let same = files(&f) == before;
        let text = f.plain(&r["structuredContent"]).to_string();
        let right = r["isError"] == true && text.contains("mesh.file: file") && text.contains("outside the sandbox");
        rows.push((format!("{tool}, files kept {same}: {text}"), right && same));
    }
    report("S6", &rows);
}

#[test]
fn c1_inside_files_and_other_entries_pass() {
    let (f, s) = project("c1");
    let abs = f.root().join("meshes").join("m.msh").to_string_lossy().into_owned();
    let mut sets = vec![
        ("flow", vec![]),
        ("flow", vec![entry("mesh.file", "../meshes/m.msh")]),
        ("flow", vec![entry("mesh.file", &abs)]),
        ("flow", vec![entry("output.directory", "../results")]),
        ("flow", vec!["solver.max_iterations=3".to_string()]),
        // the outside name that the case carries and does not read is not the entry's
        ("gen", vec!["solver.max_iterations=3".to_string()]),
    ];
    if cfg!(windows) {
        sets.push(("flow", vec![entry("mesh.file", &abs.to_uppercase())]));
    }
    let mut rows = Vec::new();
    for (case, set) in sets {
        let r = call(
            &s,
            "start_run",
            json!({"case": format!("cases/{case}.toml"), "set": set, "dry_run": true}),
        );
        let right = r["isError"] == false && r["structuredContent"]["check"]["ok"] == true;
        rows.push((
            format!("{case} {set:?}: {}", f.plain(&r["structuredContent"]["check"])),
            right,
        ));
    }
    report("C1", &rows);
}
