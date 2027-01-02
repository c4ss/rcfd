//! F-1671 (ADR 1753, H): a heat and stress case with `cg` and its default preconditioner that needed 1.3 GB runs under a
//! limit of 1.2 GB.

use std::path::Path;
use std::process::Command;

#[test]
fn h_a_case_runs_under_a_limit_that_refused_it() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1671");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let divisions = [22, 14, 14];
    let lengths = divisions.map(|n| 0.01 * n as f64);
    let text = format!(
        "[mesh]\nelement = \"tet10\"\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n\
         [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [temperature]\nreference = 300.0\n\n[temperature.materials.m]\nconductivity = [20.0]\n\n\
         [temperature.boundaries.gas]\nsurface = \"xmax\"\nfilm_coefficient = 700.0\ngas_temperature = 900.0\n\n\
         [temperature.boundaries.wall]\nsurface = \"xmin\"\ntemperature = 320.0\n\n\
         [solver]\nmethod = \"cg\"\n\n[output]\nvtu = \"block.vtu\"\nreport = \"block.json\"\n"
    );
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let o = c
        .arg("solid")
        .arg(&file)
        .args(["--max-memory", "1.2GB"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{said}");
    assert!(dir.join("block.json").is_file());
}
