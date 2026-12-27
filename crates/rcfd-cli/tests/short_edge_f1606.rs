//! ADR 1691 (F-1606), row E4: `rcfd check-mesh` says that a bad cell hangs on a single short edge.

#[path = "../../rcfd-mesh/tests/f1606/mod.rs"]
mod f1606;

use std::process::Command;

#[test]
fn e4_check_mesh_says_it() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1606_cli_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut out = Vec::new();
    for (name, t) in [("split", f1606::seam_split(&f1606::body())), ("body", f1606::body())] {
        let file = dir.join(format!("{name}.msh"));
        std::fs::write(&file, t.msh()).unwrap();
        let run = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .arg("check-mesh")
            .arg(&file)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&run.stdout).into_owned();
        println!("{name}: {:?}\n{text}", run.status.code());
        out.push((run.status.success(), text.contains("an edge of 4.000e-3")));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out, [(false, true), (true, false)]);
}
