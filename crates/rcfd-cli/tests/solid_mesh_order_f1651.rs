//! ADR 1732, F-1651 (part 1), W7: `rcfd solid` and `rcfd solid --check` say once that nodes of the mesh file are left out,
//! and say nothing on a linear file.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const SAYS: &str = "nodes and only the";

#[test]
fn w7_the_command_says_it_once() {
    let mut bad = Vec::new();
    for (tag, file, tail, loss) in [
        ("curved", "gmsh_f1039_tet10_curved_v4.1.msh", "", true),
        (
            "curved-nonlinear",
            "gmsh_f1039_tet10_curved_v4.1.msh",
            "[nonlinear]\nsteps = 1\n",
            true,
        ),
        ("linear", "gmsh_f1039_tet4_v4.1.msh", "", false),
    ] {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1651-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data");
        std::fs::copy(data.join(file), dir.join(file)).unwrap();
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
             poisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
             [loads.own]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n{tail}"
        );
        std::fs::write(dir.join("case.toml"), text).unwrap();
        for args in [&["--check"][..], &["--check", "--json"], &[], &["--json"]] {
            let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
                .arg("solid")
                .arg(dir.join("case.toml"))
                .args(args)
                .output()
                .unwrap();
            let (out, err) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
            let reply: Value = serde_json::from_str(&out).unwrap_or_default();
            let said = if args.contains(&"--json") {
                let list = reply["warnings"].as_array().cloned().unwrap_or_default();
                list.iter().filter(|w| w.as_str().unwrap().contains(SAYS)).count()
            } else {
                err.lines()
                    .filter(|l| l.starts_with("warning: ") && l.contains(SAYS))
                    .count()
            };
            println!("W7 {tag} {args:?}: exit {:?}, said {said}", o.status.code());
            let no_key = loss || args != ["--check", "--json"] || reply.get("warnings").is_none();
            if o.status.code() != Some(0) || said != usize::from(loss) || !no_key {
                bad.push(format!("{tag} {args:?}: {out}\n{err}"));
            }
        }
    }
    assert!(bad.is_empty(), "W7: {bad:#?}");
}
