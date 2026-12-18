//! ADR 1163, F-312: C1 and C2 (a case file with an overset component, `[mesh.overset]`, run by the `rcfd` binary against
//! the in-process run of the same text, and the located error of a refused generator through `rcfd validate`) and S1
//! (`rcfd schema` lists the table and its keys). The case text is written to a temporary folder (no case file is added to
//! the repository). The limits are those registered in ADR 1163 before this code ran.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::{Command, Output};

/// C1 of ADR 1163 (ADR 0637 C1, as ADR 0257 X3).
const SAME: f64 = 1e-12;

/// CL of ADR 1163: OV for 20 steps with two reports.
const CL: &str = r#"title = "F-312 CL: overset component"

[mesh]
generator = "box_2d"
nx = 80
ny = 40
lx = 4.0
ly = 2.0

[mesh.overset]
n_theta = 48
n_r = 14
r_in = 0.25
r_out = 0.6
hole_radius = 0.4
centre = [1.5, 1.0, 0.0]
velocity = [0.5, 0.0, 0.0]
angular_velocity = 1.0

[physics]
nu = 0.01

[initial]
velocity = [1.0, 0.0, 0.0]

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.ymin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0

[boundaries.c_cylinder]
velocity = "fixed"

[boundaries.c_farfield]
velocity = "zero_gradient"

[solver]
algorithm = "piso"
convection = "central"
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
pressure_abs_tol = 1e-15
momentum_max_iter = 3000
pressure_max_iter = 3000
dt = 0.005
end_time = 0.1

[reports.ux_mean]
type = "volume_average"
field = "ux"

[reports.uy_mean]
type = "volume_average"
field = "uy"
"#;

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f312_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The last value of each named column of a `monitors.csv`.
fn last_values(csv: &str, names: &[&str]) -> Vec<f64> {
    let mut lines = csv.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let cols: Vec<usize> = names
        .iter()
        .map(|n| {
            head.iter()
                .position(|h| h == n)
                .unwrap_or_else(|| panic!("no column {n}: {head:?}"))
        })
        .collect();
    let mut out = vec![f64::NAN; names.len()];
    for l in lines {
        let f: Vec<&str> = l.split(',').collect();
        for (k, &c) in cols.iter().enumerate() {
            if let Some(v) = f.get(c).filter(|v| !v.is_empty()) {
                out[k] = v.parse().unwrap();
            }
        }
    }
    out
}

#[test]
fn c1_overset_case_file_through_the_binary_equals_the_in_process_run() {
    let d = tmp("c1");
    let case = d.join("overset.toml");
    std::fs::write(&case, CL).unwrap();
    let out = d.join("out");
    let o = rcfd(&["run", case.to_str().unwrap(), "--out", out.to_str().unwrap(), "--quiet"]);
    let code = o.status.code();
    println!(
        "C1: exit {code:?}; stderr {}",
        String::from_utf8_lossy(&o.stderr).trim()
    );
    assert_eq!(code, Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let names = ["ux_mean", "uy_mean", "overset_delta", "overset_holes"];
    let cli = last_values(&std::fs::read_to_string(out.join("monitors.csv")).unwrap(), &names);
    let mut s = Simulation::new(&Case::parse_toml(CL).unwrap()).unwrap();
    let steps = s.run(1_000_000);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    let lib: Vec<f64> = names
        .iter()
        .map(|n| *s.monitors.get(n).unwrap().y.last().unwrap())
        .collect();
    let diff: Vec<f64> = cli[..3]
        .iter()
        .zip(&lib[..3])
        .map(|(a, b)| if a == b { 0.0 } else { (a - b).abs() / b.abs() })
        .collect();
    let ok = diff.iter().all(|x| *x <= SAME) && cli[3] >= 1.0;
    println!(
        "C1: binary {cli:?}, in process {lib:?} ({steps} steps); relative differences of ux_mean, uy_mean, overset_delta {diff:?} (limit {SAME:e}); last holes {} (limit >= 1): {}",
        cli[3],
        verdict(ok)
    );
    assert!(ok, "C1");
}

#[test]
fn c2_validate_locates_the_refused_generator() {
    let d = tmp("c2");
    let bad = CL.replace("generator = \"box_2d\"", "generator = \"box_3d\"");
    assert_ne!(bad, CL);
    let f = d.join("bad.toml");
    std::fs::write(&f, &bad).unwrap();
    let o = rcfd(&["validate", f.to_str().unwrap()]);
    let err = String::from_utf8_lossy(&o.stderr);
    let ok = o.status.code() == Some(3) && err.contains("mesh.overset");
    println!("C2: exit {:?}: {} : {}", o.status.code(), err.trim(), verdict(ok));
    assert!(ok, "C2");
}

#[test]
fn s1_rcfd_schema_lists_the_overset_table() {
    let o = rcfd(&["schema"]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let v: Value = serde_json::from_slice(&o.stdout).expect("rcfd schema prints JSON");
    let t = &v["properties"]["mesh"]["properties"]["overset"]["properties"];
    let keys: Vec<String> = t.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    let want = [
        ("n_theta", json!(64)),
        ("n_r", json!(16)),
        ("r_in", json!(0.5)),
        ("r_out", json!(1.0)),
        ("grading", json!(1.0)),
        ("hole_radius", json!(0.75)),
        ("centre", json!([])),
        ("velocity", json!([])),
        ("angular_velocity", json!(0.0)),
    ];
    let mut bad = Vec::new();
    for (k, d) in &want {
        let got = &t[*k]["default"];
        // a vector key is a list of numbers, which the JSON Schema export prints without a default (a list kind has
        // none); its empty list means zero, the default [0, 0, 0] of D1
        let ok = if d == &json!([]) {
            t[*k]["type"] == "array" && t[*k]["items"]["type"] == "number" && got.is_null()
        } else {
            got == d
        };
        if !ok {
            bad.push(format!("{k}: default {got}, expected {d}"));
        }
    }
    let ok = keys.len() == want.len() && bad.is_empty();
    println!(
        "S1: rcfd schema lists mesh.overset with the keys {keys:?}; defaults not as registered {bad:?}: {}",
        verdict(ok)
    );
    assert!(ok, "S1");
}
