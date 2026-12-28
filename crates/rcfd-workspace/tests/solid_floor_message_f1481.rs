//! ADR 1607, amendment 2 (F-1481): the finish event of a project run says that modes were taken at the rounding floor, in
//! the words of the report; no other run's does.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const BEAM: &str =
    "[mesh]\nelement = \"hex8\"\nlengths = [2.0, 0.1, 0.1]\ndivisions = [40, 2, 2]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.root]\nset = \"xmin\"\n\
    components = [\"x\", \"y\", \"z\"]\n\n[analysis]\ntype = \"modal\"\nmodes = 3\n";

/// The reason of the finish event and the warning of the report, which is there or not.
fn run(name: &str, text: &str) -> (String, Option<String>) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1481-{name}-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.snapshot"), text).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"));
    c.arg("run").arg(dir.join("case.snapshot")).arg("--case-dir").arg(&dir);
    c.arg("--out")
        .arg(dir.join("output"))
        .arg("--status-file")
        .arg(dir.join("status.jsonl"));
    assert!(c.output().unwrap().status.success(), "{name}");
    let json = |t: &str| -> Value { serde_json::from_str(t).unwrap() };
    let status = std::fs::read_to_string(dir.join("status.jsonl")).unwrap();
    let reason = json(status.lines().last().unwrap())["reason"]
        .as_str()
        .unwrap()
        .to_string();
    let report = json(&std::fs::read_to_string(dir.join("output/report.json")).unwrap());
    let warning = report["warnings"][0].as_str().map(String::from);
    println!("{name}: {reason}");
    std::fs::remove_dir_all(&dir).unwrap();
    (reason, warning)
}

#[test]
fn the_finish_event_says_the_floor() {
    let file = |n: &str| {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../rcfd-api/tests/mode_wall_f1051/{n}.toml"));
        std::fs::read_to_string(p).unwrap()
    };
    let backward = BEAM.to_string() + "residual_test = \"backward\"\n";
    // a modal case takes the old way of the driver, the case with the Coriolis option the new one
    for (name, text, head, floor) in [
        ("beam", BEAM.to_string(), "modal analysis of the solid case done", true),
        (
            "whirl",
            file("coriolis_whirl"),
            "rotating split analysis of the solid case done",
            true,
        ),
        (
            "beam-backward",
            backward,
            "modal analysis of the solid case done",
            false,
        ),
        ("static", file("static"), "static solve of the solid case done", false),
    ] {
        let (reason, warning) = run(name, &text);
        assert_eq!(warning.is_some(), floor, "{name}: the report");
        let tail = warning.map_or(String::new(), |w| format!("; warning: {w}"));
        assert_eq!(reason, head.to_string() + &tail, "{name}");
        assert!(!floor || tail.contains("tolerance 1e-10"), "{name}");
    }
}
