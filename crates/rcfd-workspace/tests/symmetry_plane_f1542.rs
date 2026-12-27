//! ADR 1648 (F-1542): the parameter `symmetry` of the family `surface` of `build_mesh`: checks K3 and K4.

use rcfd_io::native_mesh;
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::surface::{box_surface, cylinder, TriSurface};
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1542-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// `s` as the file `<file>.stl` with the one region `region`.
fn write(root: &Path, file: &str, region: &str, s: &TriSurface) {
    let triangles: Vec<[[f64; 3]; 3]> = (0..s.n_tris()).map(|i| s.tri_points(i)).collect();
    let solid = StlSolid {
        name: region.to_string(),
        stored_normals: vec![[0.0, 0.0, 1.0]; triangles.len()],
        triangles,
    };
    std::fs::write(root.join(format!("{file}.stl")), stl::write_ascii(&solid).unwrap()).unwrap();
}

fn call(ws: &Workspace, file: &str, more: Value) -> Result<Value, RpcError> {
    let mut p = json!({"file": format!("{file}.stl"), "unit": "m", "size": 0.1});
    for (k, v) in more.as_object().unwrap() {
        p[k] = v.clone();
    }
    ws.build_mesh(&json!({"name": "m", "family": "surface", "params": p}))
}

/// K3: a quarter of a cylinder, above x = 0 and below y = 0.
#[test]
fn k3_a_quarter_of_a_cylinder() {
    let (root, ws) = setup("k3");
    let s = cylinder(0.3, 1.0, 48, 4);
    write(&root, "pipe", "wall", &s);
    let planes = json!({"x": {"at": 0.0, "keep": "above"}, "y": {"at": 0, "keep": "below"}});
    let r = call(&ws, "pipe", json!({"curvature_angle": 0.2, "symmetry": planes})).unwrap();
    println!("K3: {} cells, {} {}", r["cells"], r["surface"], r["quality"]);
    assert!(r["quality"]["max_non_orthogonality"].as_f64().unwrap() <= 85.0);
    assert!(r["quality"]["share_above_70"].as_f64().unwrap() <= 0.02);
    let cut = &r["surface"]["cut"];
    assert_eq!(cut["sides"], json!(["symmetry_x", "symmetry_y"]));
    assert!((cut["volume_before"].as_f64().unwrap() / s.enclosed_volume() - 1.0).abs() <= 1e-9);
    let m = native_mesh::read_file(root.join("meshes/m.rcfdmesh"))
        .unwrap()
        .mesh
        .unwrap();
    let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["wall", "symmetry_x", "symmetry_y"]);
    // the kept quarter is the one asked for
    assert!(m.points().iter().all(|p| p[0] >= 0.0 && p[1] <= 0.0));
    let share = m.total_volume() / s.enclosed_volume();
    assert!((share / 0.25 - 1.0).abs() <= 0.02, "{share}");
    for (name, k) in [("symmetry_x", 0), ("symmetry_y", 1)] {
        let p = m.patches().iter().find(|p| p.name == name).unwrap();
        let on = |f: usize| m.face_points(f).iter().all(|&v| m.points()[v][k] == 0.0);
        assert!((p.start..p.start + p.size).all(on), "{name} is not flat");
    }
    let again = ws.build_mesh(&json!({"name": "m", "verify": true})).unwrap();
    assert_eq!(again["equal"], true);
}

/// K4: what cannot be cut is refused at its place, and nothing is written.
#[test]
fn k4_wrong_planes_are_refused_at_their_place() {
    let (root, ws) = setup("k4");
    let duct = box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]);
    write(&root, "duct", "wall", &duct);
    write(&root, "named", "symmetry_x", &duct);
    let files = || -> BTreeMap<PathBuf, Vec<u8>> {
        let mut out = BTreeMap::new();
        let mut todo = vec![root.clone()];
        while let Some(d) = todo.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                match e.path() {
                    p if p.is_dir() => todo.push(p),
                    p => {
                        out.insert(p.clone(), std::fs::read(&p).unwrap());
                    }
                }
            }
        }
        out
    };
    let before = files();
    let x = |at: f64| json!({"symmetry": {"x": {"at": at, "keep": "above"}}});
    let bx = json!({"min": [-1, -1, -1], "max": [3, 2, 2]});
    for (file, more, place) in [
        ("duct", x(3.0), "/params/symmetry/x"),
        ("duct", x(-1.0), "/params/symmetry/x"),
        ("duct", x(1.995), "/params/symmetry/x"),
        ("duct", x(0.0), "/params/symmetry/x"),
        ("named", x(1.0), "/params/symmetry"),
        ("duct", json!({"symmetry": {}}), "/params/symmetry"),
        ("duct", json!({"symmetry": "x"}), "/params/symmetry"),
        (
            "duct",
            json!({"symmetry": {"w": {"at": 1, "keep": "above"}}}),
            "/params/symmetry/w",
        ),
        (
            "duct",
            json!({"symmetry": {"y": {"keep": "above"}}}),
            "/params/symmetry/y",
        ),
        (
            "duct",
            json!({"symmetry": {"y": {"at": 0.5, "keep": "left"}}}),
            "/params/symmetry/y",
        ),
        (
            "duct",
            json!({"symmetry": {"y": {"at": 0.5, "keep": "above", "n": 1}}}),
            "/params/symmetry/y",
        ),
        (
            "duct",
            json!({"symmetry": {"y": {"at": 0.5, "keep": "above"}}, "box": bx}),
            "/params/symmetry",
        ),
    ] {
        let e = call(&ws, file, more).expect_err("refused");
        let d = e.data.unwrap()["diagnostics"][0].clone();
        println!("K4 {}: {} {}", e.code, d["path"], d["message"]);
        assert_eq!((e.code, d["path"].as_str().unwrap()), (1003, place));
    }
    assert!(files() == before, "the folder changed");
}
