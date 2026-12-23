//! F-1325 (ADR 1399): row C2, the words of the program for a fan whose wall layers do not fit the tip gap.

use std::process::Command;

#[test]
fn c2_rcfd_check_prints_the_key_and_a_height_that_fits() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1325");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("fan.toml");
    std::fs::write(
        &file,
        "[mesh]\ngenerator = \"axial_fan_sector\"\n[mesh.fan]\ntip_clearance = 0.001\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("check")
        .arg(&file)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    println!("C2 {said}");
    assert!(!out.status.success());
    assert!(
        said.contains("mesh.fan.n_gap: ") && said.contains("Set first_cell_height = "),
        "{said}"
    );
}
