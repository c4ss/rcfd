//! F-1690 (ADR 1775) M5: `rcfd check <case> --motion`: its table, its JSON and its exit codes.

use serde_json::Value;
use std::path::Path;
use std::process::Command;

fn piston(speed: f64) -> String {
    format!(
        "[mesh]\ngenerator = \"box_3d\"\nnx = 8\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2\n\
         [solver]\nalgorithm = \"compressible\"\nend_time = 1.0\n\
         [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n\
         [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"xmax\"]\nfixed_patches = [\"xmin\"]\n\
         displacement_expression_x = \"-{speed:?} [m/s] * t\"\n"
    )
}

fn check(case: &Path, args: &[&str]) -> (String, String, i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("check")
        .arg(case)
        .arg("--motion")
        .args(args)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (text(&o.stdout), text(&o.stderr), o.status.code().unwrap_or(-1))
}

#[test]
fn m5_the_command_says_what_the_cells_have_left() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1690-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let case = dir.join("piston.toml");

    std::fs::write(&case, piston(0.6)).unwrap();
    let (out, err, code) = check(&case, &["--poses", "4"]);
    println!("{out}");
    assert_eq!(code, 0, "{err}");
    for part in [
        "laplacian (case)  inverse_volume 1  inverse_distance 1",
        "1.00000e0",
        "0.400",
        "worst cell with",
    ] {
        assert!(out.contains(part), "'{part}' in {out}");
    }

    let (out, err, code) = check(
        &case,
        &[
            "--poses",
            "4",
            "--json",
            "--set",
            "dynamic_mesh.smoothing.method=inverse_volume",
        ],
    );
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["case"]["method"], "inverse_volume");
    assert_eq!(v["others"].as_array().unwrap().len(), 2);
    assert_eq!(v["case"]["ratio"].as_array().unwrap().len(), 4);

    std::fs::write(&case, piston(1.2)).unwrap();
    let (out, _, code) = check(&case, &["--json"]);
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((code, &v["ok"]), (4, &Value::Bool(false)));
    assert_eq!(v["times"].as_array().unwrap().len(), 20);

    std::fs::write(&case, piston(0.6).replace("enabled = true", "enabled = false")).unwrap();
    let (_, err, code) = check(&case, &[]);
    assert_eq!(code, 3);
    assert!(err.contains("dynamic_mesh.enabled"), "{err}");
    assert_eq!(check(&case, &["--poses", "0"]).2, 2);
    std::fs::remove_dir_all(&dir).unwrap();
}
