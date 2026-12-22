//! F-842 (ADR 1270 L1): `rcfd solid` on a case with `[nonlinear] indefinite_retry = true`, a column past its Euler load:
//! the increment lines show the inertia and the retry flag, and the warnings on standard error and in `--json` are those of
//! the report.

use serde_json::Value;
use std::path::Path;
use std::process::Command;

/// The column COL of ADR 1270.
const COLUMN: &str = r#"title = "COL"
[mesh]
element = "hex8"
lengths = [1.0, 0.05, 0.05]
divisions = [20, 1, 1]

[node_sets.pin0]
box_min = [-1e-9, -1e-9, -1e-9]
box_max = [1e-9, 1e-9, 1e-9]

[node_sets.pin1]
box_min = [-1e-9, 0.049999999, -1e-9]
box_max = [1e-9, 0.050000001, 1e-9]

[materials.rubber]
kind = "hyperelastic"
mu = 1.0e6
kappa = 3.0e6
density = 1100.0

[constraints.a_root]
set = "xmin"
components = ["x"]

[constraints.b_pin0]
set = "pin0"
components = ["y", "z"]

[constraints.c_pin1]
set = "pin1"
components = ["z"]

[constraints.d_end]
set = "xmax"
components = ["x"]
value = -0.006

[nonlinear]
steps = 4
formulation = "incompatible"
indefinite_retry = true
"#;

#[test]
fn l1_the_summary_shows_the_inertia_and_the_warnings_of_the_report() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f842");
    std::fs::create_dir_all(&dir).unwrap();
    let case = dir.join("column.toml");
    std::fs::write(&case, COLUMN).unwrap();
    let rcfd = |extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .arg("solid")
            .arg(&case)
            .arg("--out")
            .arg(&dir)
            .args(extra)
            .output()
            .unwrap();
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        assert!(out.status.success(), "{}", text(&out.stderr));
        (text(&out.stdout), text(&out.stderr))
    };
    let (stdout, stderr) = rcfd(&[]);
    let shown: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("increment "))
        .filter_map(|l| l.split_once(", inertia ").map(|x| x.1))
        .collect();
    println!("L1 increments: {shown:?}");
    let warned: Vec<&str> = stderr.lines().filter_map(|l| l.strip_prefix("warning: ")).collect();
    println!("L1 warnings: {warned:#?}");
    let (stdout, _) = rcfd(&["--json"]);
    let reply: Value = serde_json::from_str(&stdout).unwrap();
    let list = |v: &Value| -> Vec<String> {
        let texts = v.as_array().expect("a list of warnings");
        texts.iter().map(|w| w.as_str().unwrap().to_string()).collect()
    };
    let report = list(&reply["report"]["warnings"]);
    assert_eq!(
        shown,
        [
            "0, retried false",
            "2, retried true",
            "2, retried true",
            "2, retried true"
        ]
    );
    assert_eq!(report.len(), 3);
    assert_eq!(warned, report);
    assert_eq!(list(&reply["warnings"]), report);
}
