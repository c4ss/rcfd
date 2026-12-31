//! ADR 1732, F-1651 (part 1), W8: `rcfd-solid-run` says on its error stream, in the reason of its last event and in the report
//! that nodes of the mesh file are left out.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const SAYS: &str = "nodes and only the";

#[test]
fn w8_a_project_run_says_it() {
    for (tag, file, tail, loss) in [
        ("static", "gmsh_f1039_tet10_curved_v4.1.msh", "", 1),
        (
            "nonlinear",
            "gmsh_f1039_tet10_curved_v4.1.msh",
            "[nonlinear]\nsteps = 1\n\n",
            1,
        ),
        ("linear", "gmsh_f1039_tet4_v4.1.msh", "", 0),
    ] {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1651-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data");
        std::fs::copy(data.join(file), dir.join(file)).unwrap();
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
             poisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
             [loads.own]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n{tail}[output]\nreport = \"r.json\"\n"
        );
        std::fs::write(dir.join("case.snapshot"), text).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"))
            .arg("run")
            .arg(dir.join("case.snapshot"))
            .arg("--case-dir")
            .arg(&dir)
            .arg("--out")
            .arg(dir.join("output"))
            .arg("--status-file")
            .arg(dir.join("status.jsonl"))
            .output()
            .unwrap();
        let status = std::fs::read_to_string(dir.join("status.jsonl")).unwrap();
        let last: Value = serde_json::from_str(status.lines().last().unwrap()).unwrap();
        let report = std::fs::read_to_string(dir.join("output/r.json")).unwrap_or_default();
        let err = String::from_utf8_lossy(&o.stderr);
        let reason = last["reason"].as_str().unwrap_or_default();
        let said = [&err, reason, &report].map(|t| t.matches(SAYS).count());
        println!("W8 {tag}: exit {:?}, {said:?}, {reason}", o.status.code());
        assert_eq!(o.status.code(), Some(0), "W8 {tag}: {err}");
        assert_eq!(said, [loss; 3], "W8 {tag}");
    }
}
