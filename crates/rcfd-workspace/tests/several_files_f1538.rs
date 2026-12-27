//! ADR 1643 (F-1538): the parameter `add` of the family `surface` of `build_mesh`: a surface in several files. Checks A1 to
//! A5 of the registration. The duct is that of ADR 1623: 2 x 1 x 1 m, here one file for each patch.

use rcfd_io::native_mesh;
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Triangles = Vec<[[f64; 3]; 3]>;

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1538-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

fn solid(name: &str, t: &Triangles) -> String {
    let text = stl::write_ascii(&StlSolid {
        name: name.to_string(),
        stored_normals: vec![[0.0, 0.0, 1.0]; t.len()],
        triangles: t.clone(),
    });
    text.unwrap()
}

fn triangles(s: &TriSurface) -> Triangles {
    (0..s.n_tris()).map(|i| s.tri_points(i)).collect()
}

/// The three parts of the duct.
fn parts() -> [(&'static str, Triangles); 3] {
    let all = triangles(&box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]));
    let end = |t: &[[f64; 3]; 3], x: f64| t.iter().all(|p| p[0] == x);
    let pick = |f: &dyn Fn(&[[f64; 3]; 3]) -> bool| all.iter().filter(|t| f(t)).copied().collect::<Triangles>();
    [
        ("inlet", pick(&|t| end(t, 0.0))),
        ("outlet", pick(&|t| end(t, 2.0))),
        ("walls", pick(&|t| !end(t, 0.0) && !end(t, 2.0))),
    ]
}

/// The parts in the folder `cad`, each a solid without a name.
fn write_parts(root: &Path) {
    std::fs::create_dir_all(root.join("cad")).unwrap();
    for (name, t) in parts() {
        std::fs::write(root.join(format!("cad/{name}.stl")), solid("", &t)).unwrap();
    }
}

fn call(ws: &Workspace, file: &str, size: f64, add: Value, join: Option<f64>) -> Result<Value, RpcError> {
    let mut p = json!({"file": file, "unit": "m", "size": size, "add": add});
    if let Some(j) = join {
        p["join"] = json!(j);
    }
    ws.build_mesh(&json!({"name": "m", "family": "surface", "params": p}))
}

fn mesh_of(root: &Path) -> Mesh {
    let nm = native_mesh::read_file(root.join("meshes/m.rcfdmesh")).unwrap();
    nm.mesh.unwrap()
}

/// The patches in their order, with their areas.
fn areas(m: &Mesh) -> Vec<(String, f64)> {
    let area = |f: usize| m.face_area_vectors()[f].iter().map(|x| x * x).sum::<f64>().sqrt();
    let of = |p: &rcfd_mesh::Patch| (p.name.clone(), (p.start..p.start + p.size).map(area).sum());
    m.patches().iter().map(of).collect()
}

fn told(r: Result<Value, RpcError>) -> (String, String) {
    let e = r.expect_err("refused");
    println!("{} {}", e.code, e.message);
    assert_eq!(e.code, 1003);
    let d = &e.data.unwrap()["diagnostics"][0];
    let text = |k: &str| d[k].as_str().unwrap().to_string();
    (text("path"), text("message"))
}

fn is_the_duct(m: &Mesh, within: f64) {
    let got = areas(m);
    println!("{got:?}, volume {}", m.total_volume());
    let exact = [("inlet", 1.0), ("outlet", 1.0), ("walls", 8.0)];
    assert_eq!(got.len(), 3);
    for ((name, area), (n, a)) in got.iter().zip(exact) {
        assert!(name == n && (area / a - 1.0).abs() <= within, "{name}: {area}");
    }
    assert!((m.total_volume() / 2.0 - 1.0).abs() <= within);
}

fn two(unit: &str) -> Value {
    json!([{"file": "cad/outlet.stl", "unit": unit}, {"file": "cad/walls.stl", "unit": unit}])
}

/// A1 and A4: one file for each patch; the recipe holds all three, and a change in one is seen.
#[test]
fn a1_one_file_for_each_patch() {
    let (root, ws) = setup("a1");
    write_parts(&root);
    call(&ws, "cad/inlet.stl", 0.25, two("m"), None).unwrap();
    is_the_duct(&mesh_of(&root), 1e-10);

    let text = std::fs::read_to_string(root.join("meshes/m.recipe.json")).unwrap();
    let recipe: Value = serde_json::from_str(&text).unwrap();
    let sources = recipe["steps"][0]["sources"].as_array().unwrap();
    let paths: Vec<&str> = sources.iter().map(|s| s["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["cad/inlet.stl", "cad/outlet.stl", "cad/walls.stl"]);
    let verify = || ws.build_mesh(&json!({"name": "m", "verify": true}));
    assert_eq!(verify().unwrap()["equal"], true);
    let walls = root.join("cad/walls.stl");
    let changed = std::fs::read_to_string(&walls).unwrap() + "\n";
    std::fs::write(&walls, changed).unwrap();
    assert_eq!(told(verify()).0, "/steps/0/sources/2");
}

/// A2: a sphere in millimetres in a tunnel of its own file.
#[test]
fn a2_a_body_and_its_tunnel() {
    let (root, ws) = setup("a2");
    let tunnel = triangles(&box_surface([-1.5; 3], [1.5; 3], [3; 3]));
    std::fs::write(root.join("tunnel.stl"), solid("", &tunnel)).unwrap();
    std::fs::write(root.join("part7.stl"), solid("", &triangles(&icosphere(500.0, 3)))).unwrap();
    let add = json!([{"file": "part7.stl", "unit": "mm", "name": "ball"}]);
    let r = call(&ws, "tunnel.stl", 0.5, add, None).unwrap();
    println!("A2: {} cells, {} {}", r["cells"], r["surface"], r["quality"]);
    let m = mesh_of(&root);
    let names: Vec<String> = areas(&m).into_iter().map(|a| a.0).collect();
    assert_eq!(names, ["tunnel", "ball"]);
    let ball = m.patches().iter().find(|p| p.name == "ball").unwrap();
    let hole: f64 = (ball.start..ball.start + ball.size)
        .map(|f| {
            let (s, c) = (m.face_area_vectors()[f], m.face_centres()[f]);
            -(0..3).map(|k| s[k] * c[k]).sum::<f64>() / 3.0
        })
        .sum();
    println!("A2: the ball has {hole}");
    assert!((0.42..0.53).contains(&hole));
    assert!((m.total_volume() / (27.0 - hole) - 1.0).abs() <= 1e-10);
}

/// A3: the inlet in inches, whose rim is off in the last digits, closed by `join`.
#[test]
fn a3_rims_that_differ_in_the_last_digits() {
    let (root, ws) = setup("a3");
    write_parts(&root);
    // with 9 digits, as a program writes them
    let inch = |x: f64| format!("{:.8e}", x / 0.0254).parse::<f64>().unwrap();
    let inlet: Triangles = parts()[0].1.iter().map(|t| t.map(|p| p.map(inch))).collect();
    std::fs::write(root.join("cad/inlet.stl"), solid("", &inlet)).unwrap();
    let add = json!([{"file": "cad/outlet.stl", "unit": "m"}, {"file": "cad/inlet.stl", "unit": "in"}]);
    let r = call(&ws, "cad/walls.stl", 0.25, add, Some(1e-6)).unwrap();
    println!("A3: {}", r["surface"]);
    let mut m = areas(&mesh_of(&root));
    m.sort_by(|a, b| a.0.cmp(&b.0));
    for ((name, area), (n, a)) in m.iter().zip([("inlet", 1.0), ("outlet", 1.0), ("walls", 8.0)]) {
        assert!(name == n && (area / a - 1.0).abs() <= 1e-6, "{name}: {area}");
    }
}

/// A5: wrong files are refused at their place, and nothing is written.
#[test]
fn a5_wrong_files_are_refused_at_their_place() {
    let (root, ws) = setup("a5");
    write_parts(&root);
    let [inlet, outlet, walls] = parts();
    let both = solid("a", &inlet.1) + &solid("b", &outlet.1);
    std::fs::write(root.join("cad/both.stl"), both).unwrap();
    std::fs::write(root.join("cad/again.stl"), solid("outlet", &walls.1)).unwrap();
    let files = || -> BTreeMap<PathBuf, Vec<u8>> {
        let (mut out, mut todo) = (BTreeMap::new(), vec![root.clone()]);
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
    let walls = json!({"file": "cad/walls.stl", "unit": "m"});
    let outlet = json!({"file": "cad/outlet.stl", "unit": "m"});
    for (add, place, word) in [
        (
            json!([walls, {"file": "cad/none.stl", "unit": "m"}]),
            "/params/add/1/file",
            "none.stl",
        ),
        (json!([{"file": "cad/walls.stl"}]), "/params/add/0/unit", "required"),
        (
            json!([{"file": "cad/walls.stl", "unit": "kg"}]),
            "/params/add/0/unit",
            "kg",
        ),
        (
            json!([{"file": "cad/walls.stl", "unit": "m", "scale": 2}]),
            "/params/add/0/scale",
            "unknown",
        ),
        // amendment 2: refused by its name, before the file is looked for
        (
            json!([{"file": "cad/walls.step", "unit": "mm"}]),
            "/params/add/0/file",
            "cannot be added",
        ),
        (json!([]), "/params/add", "list"),
        (json!("cad/walls.stl"), "/params/add", "list"),
        (
            json!([{"file": "cad/both.stl", "unit": "m", "name": "x"}]),
            "/params/add/0/name",
            "'a', 'b'",
        ),
        (
            json!([outlet, {"file": "cad/again.stl", "unit": "m"}]),
            "/params/add/1",
            "'outlet'",
        ),
        // no outlet: the surface as a whole is open
        (json!([walls]), "/params/file", "open"),
    ] {
        let (path, message) = told(call(&ws, "cad/inlet.stl", 0.25, add, None));
        assert_eq!(path, place);
        assert!(message.contains(word), "{message}");
    }
    assert!(files() == before, "the folder changed");
}
