//! F-1040 (ADR 1288 addendum 2, S1 and S2): `rcfd-solid-run` on a static case with shell sections says which of its requests
//! it leaves out (the field store of `--store-dir`, the stress monitors), and says nothing on a solid case.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A plate `[0, 1]^2` of 4 x 4 quadrilaterals in the surface group `plate`.
fn plate() -> String {
    let (mut nodes, mut cells) = (String::new(), String::new());
    for j in 0..5 {
        for i in 0..5 {
            nodes += &format!("{} {:?} {:?} 0.0\n", 5 * j + i + 1, i as f64 / 4.0, j as f64 / 4.0);
        }
    }
    for j in 0..4 {
        for i in 0..4 {
            let a = 5 * j + i + 1;
            cells += &format!("{} 3 2 1 1 {a} {} {} {}\n", 4 * j + i + 1, a + 1, a + 6, a + 5);
        }
    }
    format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n1\n2 1 \"plate\"\n$EndPhysicalNames\n$Nodes\n25\n{nodes}$EndNodes\n$Elements\n16\n{cells}$EndElements\n")
}

const SHELL: &str = r#"
[mesh]
source = "file"
file = "plate.msh"

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[shell_sections.a]
element_set = "plate"
thickness = 0.01
material = "steel"

[node_sets.root]
box_min = [-1.0e-6, -9.0, -9.0]
box_max = [1.0e-6, 9.0, 9.0]

[constraints.root]
set = "root"
components = ["x", "y", "z"]
rotations = ["x", "y", "z"]

[loads.gravity]
kind = "gravity"
acceleration = [0.0, 0.0, -9.81]

[output]
vtu = "r.vtu"
report = "r.json"
"#;

struct Ran {
    dir: PathBuf,
    code: i32,
    stderr: String,
    reason: String,
    report: Value,
}

impl Ran {
    /// Where `word` stands: the report's warnings, the error stream, the reason of the `finish` event.
    fn says(&self, word: &str) -> [bool; 3] {
        let list = self.report["warnings"].as_array().cloned().unwrap_or_default();
        let in_report = list.iter().any(|w| w.as_str().is_some_and(|w| w.contains(word)));
        [in_report, self.stderr.contains(word), self.reason.contains(word)]
    }
}

fn drive(tag: &str, text: &str, report: &str, store: bool) -> Ran {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1040-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("plate.msh"), plate()).unwrap();
    std::fs::write(dir.join("case.snapshot"), text).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"));
    c.arg("run").arg(dir.join("case.snapshot"));
    c.arg("--case-dir").arg(&dir).arg("--out").arg(dir.join("output"));
    c.arg("--status-file").arg(dir.join("status.jsonl"));
    if store {
        c.arg("--store-dir").arg(dir.join("fields"));
    }
    let o = c.output().unwrap();
    let status = std::fs::read_to_string(dir.join("status.jsonl")).unwrap();
    let last: Value = serde_json::from_str(status.lines().last().unwrap()).unwrap();
    let written = std::fs::read_to_string(dir.join("output").join(report)).unwrap_or_default();
    let ran = Ran {
        code: o.status.code().unwrap(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        reason: last["reason"].as_str().unwrap_or("").to_string(),
        report: serde_json::from_str(&written).unwrap_or_default(),
        dir,
    };
    println!(
        "{tag}: exit {}\n  reason {}\n  stderr {}\n  warnings {}",
        ran.code, ran.reason, ran.stderr, ran.report["warnings"]
    );
    ran
}

#[test]
fn s1_a_store_and_monitors_that_a_shell_case_leaves_out_are_named() {
    let r = drive("s1", SHELL, "r.json", true);
    let rows = [
        ("exit 0", r.code == 0),
        (".vtu written", r.dir.join("output/r.vtu").is_file()),
        ("no store", !r.dir.join("fields").exists()),
        ("resultants", r.report["shell_resultants"].is_object()),
        ("--store-dir named", r.says("--store-dir") == [true; 3]),
        ("monitors named", r.says("element_von_mises_max") == [true; 3]),
    ];
    println!("S1: {rows:?}");
    assert!(rows.iter().all(|x| x.1), "S1: {rows:?}");
}

#[test]
fn s2_nothing_is_said_without_the_request_or_without_shells() {
    let r = drive("s2a", SHELL, "r.json", false);
    let shell = r.code == 0 && r.says("--store-dir") == [false; 3] && r.says("element_von_mises_max") == [true; 3];
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-api/tests/solid_cases/cantilever_hex8.toml");
    let r = drive(
        "s2b",
        &std::fs::read_to_string(from).unwrap(),
        "cantilever_hex8.json",
        true,
    );
    let solid = r.code == 0 && r.dir.join("fields").is_dir() && r.report["stress"].is_object();
    let silent = r.report.get("warnings").is_none() && r.says("warning") == [false; 3];
    println!("S2: shell {shell}, solid {solid}, silent {silent}");
    assert!(shell && solid && silent);
}
