//! ADR 1732, F-1651 (part 1), W9: `solid_check`, `solid_run` and `validate_case` (`MG008`) say that nodes of the mesh file are
//! left out; on a linear file none does.

mod common;

use common::{call, ok, project, server};
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};
use std::path::Path;

const SAYS: &str = "nodes and only the";

#[test]
fn w9_the_tools_say_it() {
    let dir = project("f1651");
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    std::fs::create_dir_all(dir.join("meshes")).unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data");
    let s = server(&dir, Policy::default());
    for (name, file, loss) in [
        ("curved", "gmsh_f1039_tet10_curved_v4.1.msh", 1),
        ("linear", "gmsh_f1039_tet4_v4.1.msh", 0),
    ] {
        std::fs::copy(data.join(file), dir.join("meshes").join(file)).unwrap();
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"../meshes/{file}\"\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
             poisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
             [loads.own]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n"
        );
        let rel = format!("cases/{name}.toml");
        std::fs::write(dir.join(&rel), text).unwrap();
        let of = |v: &Value| {
            let list = v["warnings"].as_array().cloned().unwrap_or_default();
            list.iter().filter(|w| w.as_str().unwrap().contains(SAYS)).count()
        };
        let check = ok(&call(&s, "solid_check", json!({"path": rel})));
        let run = ok(&call(&s, "solid_run", json!({"path": rel})));
        let valid = ok(&call(&s, "validate_case", json!({"case": rel})));
        let coded: Vec<Value> = valid["diagnostics"].as_array().unwrap().to_vec();
        let coded: Vec<Value> = coded.into_iter().filter(|d| d["code"] == "MG008").collect();
        println!(
            "W9 {name}: check {check}\n  run {}\n  validate {coded:?}",
            run["report"]["warnings"]
        );
        assert_eq!([of(&check), of(&run["report"]), coded.len()], [loss; 3], "W9 {name}");
        assert!(loss == 1 || check.get("warnings").is_none(), "W9 {name}");
        assert_eq!(
            (&check["ok"], &valid["ok"]),
            (&json!(true), &json!(true)),
            "W9 {name}: {valid}"
        );
        for d in coded {
            assert_eq!(
                (&d["severity"], &d["path"], &d["line"]),
                (&json!("warning"), &json!("mesh.file"), &json!(3))
            );
        }
    }
}
