//! F-1040 (ADR 1288 V2): `inspect_mesh` of a solid case whose element set of shells comes from `[shell_sections]`: the set
//! with its elements and the role `deformable`, and no element set of that name without the table.

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};

/// 8 x 4 quadrilaterals of the surface `z = 0.1 x^2`, `skin` for x < 0.5 and `tip`; the cells of `tip` cut in two.
fn panel() -> String {
    let id = |i: usize, j: usize| j * 9 + i + 1;
    let mut nodes = String::new();
    for j in 0..5 {
        for i in 0..9 {
            let x = i as f64 / 8.0;
            nodes += &format!("{} {x:?} {:?} {:?}\n", id(i, j), j as f64 / 8.0, 0.1 * x * x);
        }
    }
    let (mut elements, mut n) = (String::new(), 0);
    let mut put = |kind: usize, group: usize, ids: &[usize]| {
        n += 1;
        let ids: Vec<String> = ids.iter().map(usize::to_string).collect();
        elements += &format!("{n} {kind} 2 {group} {group} {}\n", ids.join(" "));
    };
    for j in 0..4 {
        for i in 0..8 {
            let c = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)];
            if i < 4 {
                put(3, 1, &c);
            } else {
                put(2, 2, &[c[0], c[1], c[2]]);
                put(2, 2, &[c[0], c[2], c[3]]);
            }
        }
    }
    format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"skin\"\n2 2 \"tip\"\n$EndPhysicalNames\n$Nodes\n45\n{nodes}$EndNodes\n$Elements\n{n}\n{elements}$EndElements\n")
}

const CASE: &str = "[mesh]\nsource = \"file\"\nfile = \"../meshes/panel.msh\"\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n";
const SECTIONS: &str = "\n[shell_sections.a]\nelement_set = \"skin\"\nthickness = 0.008\nmaterial = \"steel\"\n\n[shell_sections.b]\nelement_set = \"tip\"\nthickness = 0.005\nmaterial = \"steel\"\n";

#[test]
fn v2_inspect_mesh_gives_the_shell_set_and_its_role() {
    let dir = scratch("f1040-v2").join("proj");
    rcfd_project::Project::create(&dir, "f1040-v2", "test").unwrap();
    std::fs::create_dir_all(dir.join("meshes")).unwrap();
    std::fs::write(dir.join("meshes/panel.msh"), panel()).unwrap();
    std::fs::write(dir.join("cases/with.toml"), format!("{CASE}{SECTIONS}")).unwrap();
    std::fs::write(dir.join("cases/without.toml"), CASE).unwrap();
    let s = server(&dir, Policy::default());
    let skin = |case: &str| -> Option<Value> {
        let r = rpc_call(
            &s,
            "inspect_mesh",
            json!({"case": format!("cases/{case}.toml"), "limit": 500}),
        );
        println!("  V2 {case}: {}", r.to_string().chars().take(400).collect::<String>());
        let v = if r.get("error").is_none() && r["result"]["isError"] != true {
            ok(&r["result"])
        } else {
            return None;
        };
        let all = v["regions"].as_array().unwrap().clone();
        all.into_iter()
            .find(|x| x["entity"] == "element_set" && x["name"] == "skin")
    };
    let (with, without) = (skin("with"), skin("without"));
    println!("V2 with the table: {with:?}; without: {without:?}");
    let r = with.expect("V2: skin is no element set");
    assert!(r.to_string().contains("16"), "V2: 16 elements expected: {r}");
    assert_eq!(r["roles"]["solid"], "deformable", "V2: {r}");
    assert!(without.is_none(), "V2: skin is an element set without the table");
}
