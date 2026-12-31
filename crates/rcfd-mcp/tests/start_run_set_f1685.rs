//! F-1685 (ADR 1769): `start_run` checks the case as it will run, with the entries of its own `set`, and the unit of a mesh
//! is asked for early. A1 to A6 of the ADR, through the `rcfd-mcp` binary with the real runner; needs `rcfd` and
//! `rcfd-runner` next to it (one cargo build profile).

mod common;

use common::*;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A project whose runner ends, and whose folder goes, with the value.
struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let exe = format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX);
        let runner = binaries().with_file_name(exe);
        let _ = rcfd_runner::client::Client::new(&self.0, &runner).shutdown(Duration::from_secs(10));
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

impl Project {
    fn new(name: &str) -> (Project, Mcp) {
        let dir = project(name);
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/hex_v4.1_ascii.msh");
        std::fs::create_dir_all(dir.join("incoming")).unwrap();
        std::fs::copy(data, dir.join("incoming/h.msh")).unwrap();
        let d = dir.to_string_lossy().to_string();
        let mcp = Mcp::start(&["--project", &d, "--root", &d]);
        (Project(dir), mcp)
    }

    /// The runs that the project has.
    fn runs(&self) -> usize {
        std::fs::read_dir(self.0.join("runs"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("run.json").is_file())
            .count()
    }

    /// The record of the check of the revision of `cases/<name>.toml`.
    fn record(&self, name: &str) -> Value {
        let bytes = std::fs::read(self.0.join(format!("cases/{name}.toml"))).unwrap();
        let hash = hash_bytes(&bytes);
        let file = format!(".rcfd/revisions/{}.validation.json", hash.trim_start_matches("fnv64:"));
        serde_json::from_str(&std::fs::read_to_string(self.0.join(file)).unwrap()).unwrap()
    }
}

/// A flow at rest in the mesh file `mesh`, three iterations; `scale` a line for the table of the mesh. The one patch of the
/// file has the name that the reader gives it.
fn case(mesh: &str, patches: &[String], scale: &str) -> String {
    let walls: String = patches
        .iter()
        .map(|p| format!("[boundaries.\"{p}\"]\nvelocity = \"fixed\"\n"))
        .collect();
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{mesh}\"\n{scale}[physics]\nnu = 0.1\n{walls}\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 3\n"
    )
}

/// Imports the mesh as `name` and gives the answer and the names of its patches.
fn import(m: &mut Mcp, name: &str, unit: Option<&str>) -> (Value, Vec<String>) {
    let mut args = json!({"path": "incoming/h.msh", "name": name});
    if let Some(u) = unit {
        args["length_unit"] = json!(u);
    }
    let got = ok(&m.call("import_mesh", args));
    let patches = got["patches"].as_array().unwrap().iter();
    let names = patches
        .map(|p| {
            p["name"]
                .as_str()
                .or(p.as_str())
                .unwrap_or_else(|| panic!("{p}"))
                .to_string()
        })
        .collect();
    (got, names)
}

fn ends(m: &mut Mcp, started: &Value) {
    let run = started["run"]
        .as_str()
        .unwrap_or_else(|| panic!("{started}"))
        .to_string();
    for _ in 0..4 {
        let w = ok(&m.call("wait_run", json!({"run": run, "timeout_s": 60})));
        let state = w["state"].as_str().unwrap_or("").to_string();
        if !["queued", "starting", "running"].contains(&state.as_str()) {
            println!("{run}: {state}");
            assert!(state == "finished" || state == "converged", "{w}");
            return;
        }
    }
    panic!("{run} does not end");
}

#[test]
fn a1_a2_a5_the_scale_in_set_counts() {
    let (p, mut m) = Project::new("f1685a");
    let (_, patches) = import(&mut m, "h.msh", None);
    let text = case("../meshes/h.msh", &patches, "");
    ok(&m.call("new_case", json!({"name": "box", "toml": text})));

    let refused = m.call("start_run", json!({"case": "cases/box.toml"}));
    assert_eq!(err_code(&refused), 1003);
    assert!(refused.to_string().contains("RP101"), "{refused}");
    assert_eq!(p.runs(), 0);
    assert!(p.record("box").get("set").is_none(), "{}", p.record("box"));

    let started = ok(&m.call("start_run", json!({"case": "cases/box.toml", "set": ["mesh.scale=1"]})));
    assert_eq!(p.record("box")["set"], json!(["mesh.scale=1"]));
    assert_eq!(p.record("box")["counts"]["error"], 0);
    ends(&mut m, &started);
    // the file has not changed
    assert_eq!(std::fs::read_to_string(p.0.join("cases/box.toml")).unwrap(), text);
}

#[test]
fn a3_a_new_case_with_set_in_one_call() {
    let (p, mut m) = Project::new("f1685b");
    let (_, patches) = import(&mut m, "h.msh", None);
    let new = json!({"name": "box", "toml": case("../meshes/h.msh", &patches, "")});
    let started = ok(&m.call("start_run", json!({"new_case": new, "set": ["mesh.scale=1"]})));
    assert_eq!(p.record("box")["set"], json!(["mesh.scale=1"]));
    ends(&mut m, &started);
}

#[test]
fn a4_an_entry_that_breaks_the_case_is_seen() {
    let (p, mut m) = Project::new("f1685c");
    let (_, patches) = import(&mut m, "h.msh", Some("m"));
    let toml = case("../meshes/h.msh", &patches, "");
    ok(&m.call("new_case", json!({"name": "box", "toml": toml})));
    let set = json!(["mesh.file=../meshes/none.msh"]);
    let refused = m.call("start_run", json!({"case": "cases/box.toml", "set": set}));
    assert_eq!(err_code(&refused), 1003);
    assert!(refused.to_string().contains("none.msh"), "{refused}");
    assert_eq!(p.runs(), 0);
}

#[test]
fn a6_the_unit_is_asked_for_early() {
    let (p, mut m) = Project::new("f1685d");
    let hinted = |v: &Value| v["hint"].as_str().is_some_and(|h| h.contains("mesh.scale"));
    let (none, patches) = import(&mut m, "h.msh", None);
    assert!(hinted(&none), "{none}");
    let (known, _) = import(&mut m, "k.msh", Some("m"));
    assert!(known.get("hint").is_none(), "{known}");
    for (name, mesh, scale, want) in [
        ("a", "../meshes/h.msh", "", true),
        ("b", "../meshes/h.msh", "scale = 1.0\n", false),
        ("c", "../meshes/k.msh", "", false),
    ] {
        let made = ok(&m.call("new_case", json!({"name": name, "toml": case(mesh, &patches, scale)})));
        assert_eq!(made.get("hint").is_some(), want, "{made}");
        assert!(!want || hinted(&made), "{made}");
    }
    let made = ok(&m.call("new_case", json!({"name": "d", "copy": "cases/cavity.toml"})));
    assert!(made.get("hint").is_none(), "{made}");
    drop(p);
}
