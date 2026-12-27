//! ADR 1688 (F-1603), S7, S9 to S11 and the store's part of C1: `FsStore` makes no run whose `set` entries name a file outside the project,
//! and leaves what the case file itself names alone.

use rcfd_runner::files;
use rcfd_runner::mesh::case_mesh;
use rcfd_runner::records::RunSettings;
use rcfd_runner::store::{FsStore, RunStore};
use serde_json::json;
use std::path::{Path, PathBuf};

const CASE: &str = "title = \"t\"\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n";

/// `proj` with a case and a mesh, and a mesh beside it.
fn folders(tag: &str) -> PathBuf {
    let top = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1603_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    for d in ["out", "proj/cases", "proj/meshes"] {
        std::fs::create_dir_all(top.join(d)).unwrap();
    }
    for f in ["out/m.msh", "proj/meshes/m.msh"] {
        std::fs::write(top.join(f), "x").unwrap();
    }
    std::fs::write(top.join("proj/cases/c.toml"), CASE).unwrap();
    let own = CASE.replace("generator", "source = \"file\"\nfile = \"../../out/m.msh\"\ngenerator");
    std::fs::write(top.join("proj/cases/own.toml"), own).unwrap();
    top
}

fn create(top: &Path, case: &str, set: &[String]) -> Result<String, String> {
    let settings = RunSettings {
        set: set.to_vec(),
        ..RunSettings::default()
    };
    FsStore::new(top.join("proj"))
        .create_run(&top.join("proj/cases").join(case), &settings, None)
        .map_err(|e| e.to_string())
}

#[test]
fn s7_the_store_makes_no_run_of_an_outside_file() {
    let top = folders("s7");
    let abs = top.join("out/m.msh").to_string_lossy().replace('\\', "/");
    let mut missed = Vec::new();
    for file in ["../../out/m.msh", "../../out/none.msh", abs.as_str()] {
        let v = json!(file);
        for set in [
            vec!["mesh.source=file".to_string(), format!("mesh.file={v}")],
            vec![format!(" mesh.file = {v} ")],
            vec![format!("\"mesh.file\"={v}")],
            vec![format!("mesh={}", json!({"source": "file", "file": file}))],
        ] {
            let r = create(&top, "c.toml", &set);
            println!("S7 {set:?}: {r:?}");
            let right = r
                .as_ref()
                .is_err_and(|m| m.starts_with("mesh.file: ") && m.contains(file));
            if !right || top.join("proj/runs").exists() {
                missed.push(set);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&top);
    assert!(missed.is_empty(), "S7: {missed:?}");
}

/// Entries that follow an outside `mesh.file` and hide it.
const HIDE: [&str; 5] = [
    "mesh..file=../meshes/m.msh",
    "mesh={\"source\":\"generator\"}",
    "\"mesh.file\"=../meshes/m.msh",
    "mesh. file=../meshes/m.msh",
    "mesh.file=../meshes/m.msh",
];

#[test]
fn s9_no_later_entry_and_no_format_hides_an_outside_file_from_the_store() {
    let top = folders("s9");
    let mut missed = Vec::new();
    let mut see = |what: &str, r: Result<String, String>| {
        println!("S9 {what}: {r:?}");
        let once = r.as_ref().is_err_and(|m| m.matches("mesh.file: ").count() == 1);
        if !once || top.join("proj/runs").exists() {
            missed.push(what.to_string());
        }
    };
    for hide in HIDE {
        let set = ["mesh.source=file", "mesh.file=../../out/m.msh", hide].map(String::from);
        see(hide, create(&top, "c.toml", &set));
    }
    let toml = "[mesh]\nsource = \"generator\"\nfile = \"../../out/m.msh\"\n";
    let json = r#"{"mesh": {"source": "generator", "file": "../../out/m.msh"}}"#;
    for (name, text) in [("t.json", toml), ("j.toml", json)] {
        std::fs::write(top.join("proj/cases").join(name), text).unwrap();
        see(name, create(&top, name, &["mesh.source=file".to_string()]));
    }
    // S11
    let recipe = r#"{"source": {"path": "../../out/m.msh"}}"#;
    std::fs::write(top.join("proj/meshes/far.recipe.json"), recipe).unwrap();
    for file in ["../meshes/far.recipe.json", "../meshes/far.recipe.json/."] {
        let set = ["mesh.source=file".to_string(), format!("mesh.file={file}")];
        let r = files::set_files(
            &top.join("proj"),
            &top.join("proj/cases"),
            CASE.as_bytes(),
            Path::new("c.toml"),
            &set,
        );
        println!("S11 {file}: {r:?}");
        // Unix opens no file by a name with `/.` behind it, neither here nor for the hash
        if r.len() != 1 && (cfg!(windows) || !file.ends_with("/.")) {
            missed.push(file.to_string());
        }
    }
    let _ = std::fs::remove_dir_all(&top);
    assert!(missed.is_empty(), "S9, S11: {missed:?}");
}

#[test]
fn s10_the_mesh_of_a_record_is_the_one_the_rule_judged() {
    let dir = Path::new("/p/cases");
    let mesh = |last: &str| {
        let set = ["mesh.source=file", "mesh.file=a.msh", last].map(String::from);
        case_mesh(CASE.as_bytes(), Path::new("c.toml"), dir, &set)
    };
    let b = Some(dir.join("../meshes/m.msh"));
    let got = HIDE.map(mesh);
    println!("S10 {got:?}");
    assert_eq!(got, [b.clone(), None, b.clone(), b.clone(), b], "S10");
}

#[test]
fn c1_the_store_takes_inside_files_and_leaves_the_case_file_alone() {
    let top = folders("c1");
    let abs = top.join("proj/meshes/m.msh").to_string_lossy().replace('\\', "/");
    let mut missed = Vec::new();
    for (case, set) in [
        ("c.toml", vec![]),
        ("c.toml", vec!["mesh.nx=5".to_string()]),
        (
            "c.toml",
            vec!["mesh.source=file".into(), "mesh.file=../meshes/m.msh".into()],
        ),
        (
            "c.toml",
            vec!["mesh.source=file".into(), format!("mesh.file={}", json!(abs))],
        ),
        ("own.toml", vec!["mesh.nx=5".into()]),
    ] {
        let r = create(&top, case, &set);
        println!("C1 {case} {set:?}: {r:?}");
        if r.is_err() {
            missed.push((case, set));
        }
    }
    let _ = std::fs::remove_dir_all(&top);
    assert!(missed.is_empty(), "C1: {missed:?}");
}
