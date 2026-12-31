//! ADR 1623 (F-1497), W2: `rcfd project build-mesh` writes the files of the project tool `build_mesh` byte for byte, and
//! `rcfd run` runs a case on them. A refusal has exit status 1, a wrong call 2, and both write nothing.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

/// A project with `duct.stl`, a box of 2 x 1 x 1 m whose ends are the regions `inlet` and `outlet`.
fn project(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1497-cli-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    // corners by the bits x, y, z; each side counter-clockwise seen from outside
    let sides = [
        ("inlet", vec![[0, 1, 3, 2]]),
        ("outlet", vec![[4, 6, 7, 5]]),
        ("walls", vec![[0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]]),
    ];
    let mut text = String::new();
    for (name, quads) in sides {
        text += &format!("solid {name}\n");
        for q in quads {
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                text += "facet normal 0 0 0\nouter loop\n";
                for v in t {
                    text += &format!("vertex {} {} {}\n", 2 * (v >> 2), (v >> 1) & 1, v & 1);
                }
                text += "endloop\nendfacet\n";
            }
        }
        text += &format!("endsolid {name}\n");
    }
    std::fs::write(dir.join("duct.stl"), text).unwrap();
    dir
}

fn files(dir: &Path) -> Vec<Option<Vec<u8>>> {
    ["meshes/duct.rcfdmesh", "meshes/duct.recipe.json"]
        .iter()
        .map(|f| std::fs::read(dir.join(f)).ok())
        .collect()
}

#[test]
fn w2_the_command_writes_the_files_of_the_tool_and_the_case_runs() {
    let (by_cli, by_tool) = (project("cli"), project("tool"));
    let dir = by_cli.to_string_lossy().into_owned();
    let build = |rest: &[&str]| rcfd(&[&["project", "build-mesh", &dir], rest].concat());
    let wrong = [
        build(&[]),
        build(&["duct", "--colour", "red"]),
        build(&["duct", "--param", "size"]),
    ];
    assert!(wrong.iter().all(|o| o.status.code() == Some(2)));
    let refused = build(&["duct", "--family", "surface", "--param", "file=duct.stl"]);
    let e: Value = serde_json::from_slice(&refused.stderr).unwrap();
    assert_eq!((refused.status.code(), &e["code"]), (Some(1), &json!(1003)));
    assert_eq!(files(&by_cli), [None, None]);

    let o = build(&[
        "duct",
        "--family",
        "surface",
        "--param",
        "file=duct.stl",
        "--param",
        "unit=m",
        "--param",
        "size=0.25",
        "--reason",
        "w2",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let printed: Value = serde_json::from_slice(&o.stdout).unwrap();
    println!("W2: {printed}");
    let ws = rcfd_workspace::Workspace::open(&by_tool).unwrap();
    let params = json!({"file": "duct.stl", "unit": "m", "size": 0.25});
    let answered = ws
        .build_mesh(&json!({"name": "duct", "family": "surface", "params": params, "reason": "w2"}))
        .unwrap();
    assert_eq!(printed, answered);
    let (a, b) = (files(&by_cli), files(&by_tool));
    assert!(a.iter().all(Option::is_some));
    assert!(a == b, "the files differ");
    let v = build(&["duct", "--verify"]);
    let v: Value = serde_json::from_slice(&v.stdout).unwrap();
    assert_eq!(v["equal"], true);

    let case = by_cli.join("cases/duct.toml");
    let text = "[mesh]\nsource = \"file\"\nfile = \"../meshes/duct.rcfdmesh\"\n[physics]\nnu = 0.1\n\
        [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
        [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.walls]\nvelocity = \"fixed\"\n\
        [solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 20\n";
    std::fs::write(&case, text).unwrap();
    let out = by_cli.join("out");
    let run = rcfd(&["run", case.to_str().unwrap(), "--out", out.to_str().unwrap(), "--quiet"]);
    // 20 iterations end above the tolerances: status 5, with the results written
    assert_eq!(run.status.code(), Some(5), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(out.join("solution.vtu").is_file());
}
