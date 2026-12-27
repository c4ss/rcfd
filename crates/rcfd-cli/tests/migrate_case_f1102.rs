//! ADR 1555 C10 (F-1102): `rcfd project migrate-case` writes the three files of the project tool `migrate_case` byte for
//! byte; a refusal is one JSON line on stderr with exit status 1, a wrong call has exit status 2, and both write nothing.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CASE: &str = "# a wedge\n[mesh]\ngenerator = \"wedge_2d\" # which\nnx = 12\nny = 6\nramp_angle = 12.0\n[physics]\nnu = 0.01 # air\n";

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn project(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1102-cli-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    std::fs::write(dir.join("cases/a.toml"), CASE).unwrap();
    dir
}

const FILES: [&str; 3] = ["cases/b.toml", "meshes/b.rcfdmesh", "meshes/b.recipe.json"];

fn files(dir: &Path) -> Vec<Option<Vec<u8>>> {
    FILES.iter().map(|f| std::fs::read(dir.join(f)).ok()).collect()
}

#[test]
fn c10_the_command_writes_the_files_of_the_tool() {
    let (by_cli, by_tool) = (project("cli"), project("tool"));
    let dir = by_cli.to_string_lossy().into_owned();
    let wrong = rcfd(&["project", "migrate-case", &dir]);
    let unknown = rcfd(&["project", "migrate-case", &dir, "cases/a.toml", "--to", "b"]);
    assert_eq!((wrong.status.code(), unknown.status.code()), (Some(2), Some(2)));
    assert_eq!(files(&by_cli), [None, None, None]);

    let call = [
        "project",
        "migrate-case",
        &dir,
        "cases/a.toml",
        "--name",
        "b",
        "--reason",
        "c10",
    ];
    let o = rcfd(&call);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let printed: Value = serde_json::from_slice(&o.stdout).unwrap();
    let ws = rcfd_workspace::Workspace::open(&by_tool).unwrap();
    let answered = ws
        .migrate_case(&json!({"case": "cases/a.toml", "name": "b", "reason": "c10"}))
        .unwrap();
    assert_eq!(printed, answered);
    let (a, b) = (files(&by_cli), files(&by_tool));
    println!("C10: files equal {}: {printed}", a == b);
    assert!(a.iter().all(Option::is_some));
    assert_eq!(a, b);

    let again = rcfd(&call);
    let e: Value = serde_json::from_slice(&again.stderr).unwrap();
    assert_eq!((again.status.code(), &e["code"]), (Some(1), &json!(1004)));
    assert_eq!(files(&by_cli), a);
}
