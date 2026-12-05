//! F-729 (ADR 1035) C1p and C2p: a case file with a planar slider sliding against a stator of the same period beyond one
//! period (`[mesh.sliding]` with `[mesh.sliding.planar]` on `mesh.generator = "box_2d"`, `periodic_x = true`) run by the
//! `rcfd` binary, against the in-process run of the same text, and the located error of the table through `rcfd
//! validate`. The case text is written to a temporary folder (no case file is added to the repository).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::path::PathBuf;
use std::process::{Command, Output};

/// C1p of ADR 1035: the binary's values against an in-process run of the same text.
const SAME: f64 = 1e-12;

/// CL of ADR 1035: FL1 (plane Couette flow with the slider's wall and the perturbation `psi = 0.5 sin(2 pi x) y^2 (1 -
/// y)^2`) for 1.1 s (one re-imaging step), with two reports.
const CL: &str = r#"title = "F-729 CL: a planar slider against a stator of the same period"

[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true

[mesh.sliding]
rotor_walls = "rotating"

[mesh.sliding.planar]
slide_velocity = 1.0
stator_nx = 16

[physics]
nu = 0.1

[initial]
velocity_expression_x = "1 [m/s] * y / 1 [m] + 0.5 [m/s] * sin(2 * pi * x / 1 [m]) * 2 * (y / 1 [m]) * (1 - y / 1 [m]) * (1 - 2 * y / 1 [m])"
velocity_expression_y = "0 [m/s] - 0.5 [m/s] * 2 * pi * cos(2 * pi * x / 1 [m]) * (y / 1 [m])^2 * (1 - y / 1 [m])^2"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.00493
end_time = 1.1

[reports.ux_mean]
type = "volume_average"
field = "ux"

[reports.uy_mean]
type = "volume_average"
field = "uy"
"#;

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f729_{}_{name}", std::process::id()));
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
fn c1_planar_sliding_case_file_through_the_binary() {
    let d = tmp("c1");
    let case = d.join("planar.toml");
    std::fs::write(&case, CL).unwrap();
    let out = d.join("out");
    let o = rcfd(&["run", case.to_str().unwrap(), "--out", out.to_str().unwrap(), "--quiet"]);
    let code = o.status.code();
    println!(
        "C1p: exit {code:?}; stderr {}",
        String::from_utf8_lossy(&o.stderr).trim()
    );
    assert_eq!(code, Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let names = ["sliding_offset", "sliding_image", "ux_mean", "uy_mean"];
    let cli = last_values(&std::fs::read_to_string(out.join("monitors.csv")).unwrap(), &names);
    let mut s = Simulation::new(&Case::parse_toml(CL).unwrap()).unwrap();
    let steps = s.run(1_000_000);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    let lib: Vec<f64> = names
        .iter()
        .map(|n| *s.monitors.get(n).unwrap().y.last().unwrap())
        .collect();
    let diff: Vec<f64> = cli.iter().zip(&lib).map(|(a, b)| (a - b).abs()).collect();
    println!(
        "C1p: binary {cli:?}, in process {lib:?} ({steps} steps); differences {diff:?} (limit {SAME:e}); offset {:.6} (>= 1), image {} (1)",
        cli[0], cli[1]
    );
    let _ = std::fs::remove_dir_all(&d);
    assert!(diff.iter().all(|x| *x <= SAME), "C1p {diff:?}");
    assert!(cli[0] >= 1.0 && cli[1] == 1.0, "C1p beyond one period");
}

#[test]
fn c2_validate_locates_the_negative_slide_velocity() {
    let d = tmp("c2");
    let bad = CL.replace("slide_velocity = 1.0", "slide_velocity = -1.0");
    assert_ne!(bad, CL);
    let f = d.join("bad.toml");
    std::fs::write(&f, &bad).unwrap();
    let o = rcfd(&["validate", f.to_str().unwrap()]);
    let err = String::from_utf8_lossy(&o.stderr);
    println!("C2p: exit {:?}: {}", o.status.code(), err.trim());
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(o.status.code(), Some(3), "{err}");
    assert!(err.contains("mesh.sliding.planar.slide_velocity"), "{err}");
}
