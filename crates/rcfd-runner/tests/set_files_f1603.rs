//! ADR 1688 (F-1603), S7 and the store's part of C1: `FsStore` makes no run whose `set` entries name a file outside the project,
//! and leaves what the case file itself names alone.

use rcfd_runner::records::RunSettings;
use rcfd_runner::store::{FsStore, RunStore};
use serde_json::json;
use std::path::PathBuf;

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

fn create(top: &std::path::Path, case: &str, set: &[String]) -> Result<String, String> {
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
