//! F-1315 (ADR 1387): `rcfd run` ends with the warning that the residuals have grown, and its report page has it. The case
//! is that of `rcfd-api`'s `residual_growth_f1315`, a template, so `rules_w19c` E2 does not evaluate it.

use std::process::{Command, Output};

const CASE: &str = r#"[mesh]
generator = "@GEN@"
nx = 40
ny = 20
lx = 4.0
ly = 4.46
ramp_angle = 60.0
ramp_start = 2.0

[physics]
nu = 0.5

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "simplec"
convection = "upwind"
velocity_correction = "face_flux"
max_iterations = 600
tolerance_u = 1e-7
tolerance_p = 1e-7
"#;

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

#[test]
fn a4_the_last_words_of_a_run_that_left_its_solution() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1315_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let at = |name: &str| dir.join(name).display().to_string();
    let settles = CASE.replace("@GEN@", "wedge_2d");
    std::fs::write(at("settles.toml"), &settles).unwrap();
    let drifts = settles.replace("face_flux", "gradient").replace("1e-7", "1e-12");
    std::fs::write(at("drifts.toml"), drifts).unwrap();
    let first = rcfd(&["run", &at("settles.toml"), "--out", &at("a")]);
    let words = String::from_utf8_lossy(&first.stderr).to_string();
    assert_eq!(first.status.code(), Some(0), "{words}");
    assert!(!words.contains("has grown"), "{words}");
    let checkpoint = dir.join("a/restart.rcfd").display().to_string();
    let second = rcfd(&[
        "run",
        &at("drifts.toml"),
        "--out",
        &at("b"),
        "--continue-from",
        &checkpoint,
    ]);
    let words = String::from_utf8_lossy(&second.stderr).to_string();
    println!("A4: {words}");
    assert_eq!(second.status.code(), Some(5), "{words}");
    let last = words.lines().last().unwrap();
    let page = std::fs::read_to_string(dir.join("b/report.html")).unwrap();
    for text in [last, page.as_str()] {
        for part in [
            "residual has grown: lowest",
            "at iteration",
            "times",
            "are not a solution",
            "face_flux",
        ] {
            assert!(text.contains(part), "no '{part}' in: {text}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
