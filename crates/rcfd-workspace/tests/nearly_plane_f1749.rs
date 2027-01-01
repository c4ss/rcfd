//! ADR 1805 (F-1749), part 2, row P3: `import_mesh` and `check_case_mesh` name a mirror plane with one point off it, and
//! answer as before for the same mesh with the point in its place.

use rcfd_project::Project;
use rcfd_workspace::{Answer, Workspace};
use serde_json::{json, Value};
use std::fmt::Write;

/// Points of the block in x and y; it has two layers of cells.
const N: usize = 5;

/// A block of hexahedra as MSH 2.2, `mirror` at z = 0 and `rest` round it, with the middle point of `mirror` moved by `d`.
fn block(d: f64) -> String {
    let id = |i: usize, j: usize, k: usize| k * N * N + j * N + i + 1;
    let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n3\n2 1 \"mirror\"\n2 2 \"rest\"\n3 3 \"fluid\"\n$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", 3 * N * N).unwrap();
    for k in 0..3 {
        for j in 0..N {
            for i in 0..N {
                let off = if (i, j, k) == (2, 2, 0) { d } else { 0.0 };
                let (x, y, z) = (0.25 * i as f64, 0.25 * j as f64, 0.25 * k as f64 + off);
                writeln!(s, "{} {x} {y} {z}", id(i, j, k)).unwrap();
            }
        }
    }
    let m = N - 1;
    let mut cells: Vec<(u8, u8, Vec<usize>)> = Vec::new();
    for a in 0..m {
        for b in 0..m {
            let flat = |k| vec![id(a, b, k), id(a + 1, b, k), id(a + 1, b + 1, k), id(a, b + 1, k)];
            cells.push((3, 1, flat(0)));
            cells.push((3, 2, flat(2)));
            for k in 0..2 {
                cells.push((5, 3, [flat(k), flat(k + 1)].concat()));
            }
        }
        for k in 0..2 {
            for e in [0, m] {
                cells.push((
                    3,
                    2,
                    vec![id(e, a, k), id(e, a + 1, k), id(e, a + 1, k + 1), id(e, a, k + 1)],
                ));
                cells.push((
                    3,
                    2,
                    vec![id(a, e, k), id(a + 1, e, k), id(a + 1, e, k + 1), id(a, e, k + 1)],
                ));
            }
        }
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", cells.len()).unwrap();
    for (n, (kind, tag, ids)) in cells.iter().enumerate() {
        let ids: Vec<String> = ids.iter().map(usize::to_string).collect();
        writeln!(s, "{} {kind} 2 {tag} {tag} {}", n + 1, ids.join(" ")).unwrap();
    }
    s + "$EndElements\n"
}

fn call(ws: &Workspace, name: &str, args: Value) -> Value {
    match ws.call(name, &args).expect("a workspace command") {
        Ok(Answer::Value(v)) => v,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn p3_the_tools_name_a_mirror_plane_with_a_point_off_it() {
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1749-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, "nearly", "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let root = ws.root().to_path_buf();
    let both = |name: &str, d: f64| {
        std::fs::create_dir_all(root.join("incoming")).unwrap();
        std::fs::create_dir_all(root.join("cases")).unwrap();
        std::fs::write(root.join(format!("incoming/{name}.msh")), block(d)).unwrap();
        let imported = call(&ws, "import_mesh", json!({"path": format!("incoming/{name}.msh")}));
        let case = format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/{name}.msh\"\n");
        std::fs::write(root.join(format!("cases/{name}.toml")), case).unwrap();
        let checked = call(&ws, "check_case_mesh", json!({"case": format!("cases/{name}.toml")}));
        (imported, checked)
    };

    let (imported, checked) = both("off", 0.01);
    println!("P3 off: {}; {}", imported["warnings"], checked["nearly_plane"]);
    assert_eq!(imported["warnings_total"], 1, "{imported}");
    let w = &imported["warnings"][0];
    assert_eq!(
        (&w["code"], &w["name"]),
        (&json!("nearly_plane_group"), &json!("mirror")),
        "{w}"
    );
    assert_eq!((&w["points"], &w["of"]), (&json!(1), &json!(25)), "{w}");
    assert!((w["distance"].as_f64().unwrap() - 0.01).abs() < 1e-9, "{w}");
    assert_eq!(w["place"], json!([0.5, 0.5, 0.01]), "{w}");
    assert!(
        w["message"]
            .as_str()
            .unwrap()
            .contains("group 'mirror' is nearly plane: 1 of 25 points"),
        "{w}"
    );
    assert_eq!(checked["nearly_plane"], json!([w]), "{checked}");

    let (imported, checked) = both("flat", 0.0);
    println!("P3 flat: {}; {}", imported["warnings"], checked["nearly_plane"]);
    assert_eq!(
        (&imported["warnings_total"], &imported["warnings"]),
        (&json!(0), &json!([]))
    );
    let mut keys: Vec<&str> = checked.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["case", "mesh", "ok", "patches", "patches_total", "report"]);
    let _ = std::fs::remove_dir_all(&dir);
}
