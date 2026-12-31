//! F-1628 (ADR 1709 H): a project run of a solid case with `[fatigue.states]` through `rcfd-mcp` with the real runner
//! finishes with the files that `rcfd solid` writes. Needs `rcfd`, `rcfd-runner` and `rcfd-solid-run` next to `rcfd-mcp`.

mod common;

use common::{binaries, scratch, Mcp};
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const CASE: &str = "[mesh]\nelement = \"hex8\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = [4, 1, 1]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.clamp]\nset = \"xmin\"\n\
    components = [\"x\", \"y\", \"z\"]\n\n[loads.push]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [-5.0e7, 0.0, 0.0]\n\n\
    [loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [8.0e7, 0.0, 0.0]\n\n[fatigue]\nfrequency = 10.0\n\
    fatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 6.0e8\nfields = true\n\n[fatigue.states]\n\
    in = [\"push\"]\nout = [\"pull\"]\n\n[output]\nvtu = \"result.vtu\"\n";

/// The report without its paths and the text of the `.vtu` of an output folder.
fn result(dir: &Path) -> (Value, String) {
    let text = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    let report = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .find(|n| n.ends_with(".json"))
        .unwrap();
    let mut v: Value = serde_json::from_str(&text(&report)).unwrap();
    v.as_object_mut().unwrap().remove("outputs");
    (v, text("result.vtu"))
}

#[test]
fn h_a_project_run_of_the_states() {
    let dir = scratch("f1628").join("proj");
    Project::create(&dir, "f1628", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    std::fs::write(dir.join("cases/states.toml"), CASE).unwrap();
    let root = dir.to_string_lossy().to_string();
    let mut c = Mcp::start(&["--project", &root, "--root", &root]);
    let r = c.call("start_run", json!({"case": "cases/states.toml", "reason": "ADR 1709"}));
    assert_eq!(r["isError"], false, "{r}");
    let id = r["structuredContent"]["run"].as_str().unwrap().to_string();
    let (t0, mut state) = (Instant::now(), String::new());
    while state.is_empty() && t0.elapsed() < Duration::from_secs(180) {
        let w = c.call("wait_run", json!({"run": id, "timeout_s": 10}));
        if w["structuredContent"]["terminal"] == true {
            state = w["structuredContent"]["state"].as_str().unwrap().to_string();
        }
    }
    let bin = |name: &str| binaries().with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let _ = rcfd_runner::client::Client::new(&dir, bin("rcfd-runner")).shutdown(Duration::from_secs(10));
    let run = dir.join("runs").join(&id);
    let status = std::fs::read_to_string(run.join("status.json")).unwrap_or_default();
    assert_eq!(state, "finished", "{status}");
    let own = dir.join("own");
    let o = Command::new(bin("rcfd"))
        .arg("solid")
        .arg(dir.join("cases/states.toml"))
        .arg("--out")
        .arg(&own)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let (got, want) = (result(&run.join("output")), result(&own));
    assert_eq!(got.0, want.0);
    assert!(got.1 == want.1, "result.vtu differs");
    assert_eq!(got.0["largest_damage"]["states"], json!(["in", "out"]));
}
