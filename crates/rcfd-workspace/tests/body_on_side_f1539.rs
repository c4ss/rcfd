//! ADR 1644 (F-1539): `cut` of the parameter `box` of the family `surface` of `build_mesh`: a body that stands on a side of
//! the box or goes through it. Checks M1 to M3, N1 to N3 and U2 of the registration.

use rcfd_io::native_mesh;
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::surface::{box_surface, cylinder, icosphere, torus, TriSurface};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Vec3 = [f64; 3];

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1539-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let (mut out, mut todo) = (BTreeMap::new(), vec![root.to_path_buf()]);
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
}

/// `s`, each point moved by `f`, as the file `<name>.stl` with one region of this name.
fn write(root: &Path, name: &str, s: &TriSurface, f: impl Fn(Vec3) -> Vec3) {
    let triangles: Vec<[Vec3; 3]> = (0..s.n_tris()).map(|i| s.tri_points(i).map(&f)).collect();
    let solid = StlSolid {
        name: name.to_string(),
        stored_normals: vec![[0.0, 0.0, 1.0]; triangles.len()],
        triangles,
    };
    std::fs::write(root.join(format!("{name}.stl")), stl::write_ascii(&solid).unwrap()).unwrap();
}

fn call(ws: &Workspace, file: &str, name: &str, size: f64, bx: Value) -> Result<Value, RpcError> {
    let params = json!({"file": format!("{file}.stl"), "unit": "m", "size": size, "box": bx});
    ws.build_mesh(&json!({"name": name, "family": "surface", "params": params}))
}

fn verified(ws: &Workspace, name: &str) -> bool {
    ws.build_mesh(&json!({"name": name, "verify": true})).unwrap()["equal"] == true
}

fn mesh_of(root: &Path, name: &str) -> Mesh {
    let nm = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
    nm.mesh.unwrap()
}

/// The area of each patch, and the volume that the faces of `body` and its foot take from the box: by the divergence theorem
/// about the point `foot`, which lies in every side the body stands on, those sides add nothing.
fn measured(m: &Mesh, body: &str, foot: Vec3) -> (BTreeMap<String, f64>, f64) {
    let mut taken = 0.0;
    let mut areas = BTreeMap::new();
    for p in m.patches() {
        let mut area = 0.0;
        for f in p.start..p.start + p.size {
            let (s, c) = (m.face_area_vectors()[f], m.face_centres()[f]);
            area += s.iter().map(|x| x * x).sum::<f64>().sqrt();
            if p.name == body {
                taken -= (0..3).map(|k| s[k] * (c[k] - foot[k])).sum::<f64>() / 3.0;
            }
        }
        areas.insert(p.name.clone(), area);
    }
    (areas, taken)
}

fn within_quality(r: &Value) {
    println!("{} cells, {} {}", r["cells"], r["surface"], r["quality"]);
    assert!(r["quality"]["max_non_orthogonality"].as_f64().unwrap() <= 85.0);
    assert!(r["quality"]["share_above_70"].as_f64().unwrap() <= 0.02);
}

fn block() -> TriSurface {
    box_surface([1.0, 1.0, 0.0], [2.0, 2.0, 0.6], [2, 2, 1])
}

/// M1: a block on the ground.
#[test]
fn m1_a_block_stands_on_the_ground() {
    let (root, ws) = setup("m1");
    write(&root, "block", &block(), |p| p);
    let bx = json!({"min": [0, 0, 0], "max": [4, 3, 2], "cut": true});
    let r = call(&ws, "block", "m", 0.4, bx).unwrap();
    within_quality(&r);
    assert_eq!(r["surface"]["cut"]["sides"], json!(["zmin"]));
    let m = mesh_of(&root, "m");
    let (areas, taken) = measured(&m, "block", [0.0; 3]);
    let names: Vec<&str> = areas.keys().map(String::as_str).collect();
    assert_eq!(names, ["block", "xmax", "xmin", "ymax", "ymin", "zmax", "zmin"]);
    assert!((areas["zmin"] / 11.0 - 1.0).abs() <= 1e-10, "{}", areas["zmin"]);
    assert!((taken / 0.6 - 1.0).abs() <= 1e-10, "{taken}");
    assert!((m.total_volume() / 23.4 - 1.0).abs() <= 1e-10, "{}", m.total_volume());
    assert!(verified(&ws, "m"));
}

/// M2: half a sphere at a symmetry plane, sunk into the ground.
#[test]
fn m2_half_a_sphere_at_a_symmetry_plane_and_the_ground() {
    let (root, ws) = setup("m2");
    write(&root, "ball", &icosphere(0.5, 3), |p| [p[0], p[1], p[2] + 0.3]);
    let bx = json!({"min": [-1.5, 0, 0], "max": [2.5, 1.5, 1.5], "cut": true});
    let r = call(&ws, "ball", "m", 0.4, bx).unwrap();
    within_quality(&r);
    assert_eq!(r["surface"]["cut"]["sides"], json!(["ymin", "zmin"]));
    let m = mesh_of(&root, "m");
    assert_eq!(m.patches().len(), 7);
    let (_, taken) = measured(&m, "ball", [0.0; 3]);
    println!("M2: the ball takes {taken}");
    // half of a ball of 0.5236 m3, less a cap of height 0.2
    assert!((0.17..0.24).contains(&taken));
    assert!((m.total_volume() / (9.0 - taken) - 1.0).abs() <= 1e-10);
}

/// M3: a lying cylinder that meets the ground at 21 degrees: a usable mesh or a refusal, never a bad mesh.
#[test]
fn m3_a_flat_angle_gives_a_usable_mesh_or_none() {
    let (root, ws) = setup("m3");
    // its axis along y, 0.28 above the ground
    write(&root, "roll", &cylinder(0.3, 0.8, 48, 4), |p| [p[1], p[2], p[0] + 0.28]);
    let before = snapshot(&root);
    let bx = json!({"min": [-1.5, -1.5, 0], "max": [1.5, 1.5, 1.5], "cut": true});
    match call(&ws, "roll", "m", 0.3, bx) {
        Ok(r) => {
            println!("M3: a mesh, {} {}", r["cells"], r["quality"]);
            assert!(r["quality"]["max_non_orthogonality"].as_f64().unwrap() <= 85.0);
        }
        Err(e) => {
            println!("M3: refused, {} {}", e.code, e.message);
            assert_eq!(e.code, 1003);
            assert!(snapshot(&root) == before);
        }
    }
}

/// N1: what cannot be cut cleanly is refused at its place, and nothing is written.
#[test]
fn n1_what_cannot_be_cut_is_refused() {
    let (root, ws) = setup("n1");
    write(&root, "block", &block(), |p| p);
    // one vertex of this sphere is its lowest point
    let ball = icosphere(0.5, 2);
    let low = ball
        .points
        .iter()
        .fold(ball.points[0], |m, p| if p[2] < m[2] { *p } else { m });
    write(&root, "ball", &ball, |p| p);
    // a square prism on its edge
    write(&root, "prism", &box_surface([0.0; 3], [1.0; 3], [1; 3]), |p| {
        [p[0] - p[1], p[2], p[0] + p[1]]
    });
    write(&root, "ring", &torus(1.0, 0.3, 48, 16), |p| p);
    let before = snapshot(&root);
    let bx = |lo: Vec3, hi: Vec3| json!({"min": lo, "max": hi, "cut": true});
    for (file, b, place, word) in [
        ("block", bx([0.0, 0.0, -0.02], [4.0, 3.0, 2.0]), "/params/box", "zmin"),
        ("ball", bx([-2.0, -2.0, low[2]], [2.0, 2.0, 2.0]), "/params/box", "zmin"),
        ("prism", bx([-3.0, -2.0, 0.0], [3.0, 3.0, 4.0]), "/params/box", "zmin"),
        ("block", bx([1.2, 1.2, 0.3], [1.8, 1.8, 2.0]), "/params/box", "zmin"),
        ("ring", bx([0.7, -2.0, -2.0], [3.0, 2.0, 2.0]), "/params/box", "xmin"),
        (
            "block",
            json!({"min": [0, 0, 0], "max": [4, 3, 2], "cut": 1}),
            "/params/box/cut",
            "true or false",
        ),
        (
            "block",
            json!({"min": [0, 0, 0], "max": [4, 3, 2]}),
            "/params/box",
            "\"cut\": true",
        ),
    ] {
        let e = call(&ws, file, "m", 0.4, b).expect_err("refused");
        let d = e.data.unwrap()["diagnostics"][0].clone();
        println!("N1 {file}: {} {}", e.code, d["message"]);
        assert_eq!((e.code, d["path"].as_str().unwrap()), (1003, place), "{file}");
        assert!(
            d["message"].as_str().unwrap().contains(word),
            "{file}: {}",
            d["message"]
        );
    }
    assert!(snapshot(&root) == before, "the folder changed");
}

/// N3: a body that lies wholly outside the box, as after a wrong unit, does not give a mesh of the empty box.
#[test]
fn n3_a_body_outside_the_box_is_refused() {
    let (root, ws) = setup("n3");
    write(&root, "block", &block(), |p| p);
    // the same block in millimetres
    write(&root, "large", &block(), |p| p.map(|x| 1000.0 * x));
    let before = snapshot(&root);
    let bx = |lo: Vec3, hi: Vec3| json!({"min": lo, "max": hi, "cut": true});
    for (file, b) in [
        ("large", bx([0.0; 3], [4.0, 3.0, 2.0])),
        // beside it, over a corner, and with a face in common
        ("block", bx([3.0, 0.0, 0.0], [6.0, 3.0, 2.0])),
        ("block", bx([3.0, 3.0, 3.0], [5.0; 3])),
        ("block", bx([2.0, 0.0, -1.0], [5.0, 3.0, 2.0])),
    ] {
        let e = call(&ws, file, "m", 0.4, b).expect_err("refused");
        let d = e.data.unwrap()["diagnostics"][0].clone();
        println!("N3 {file}: {} {}", e.code, d["message"]);
        assert_eq!((e.code, d["path"].as_str().unwrap()), (1003, "/params/box"), "{file}");
        assert!(d["message"].as_str().unwrap().contains("nothing of the surface"));
    }
    assert!(snapshot(&root) == before, "the folder changed");
}

/// N2: a bottom that is flat to 1e-7 m only, as from 32-bit numbers, is put onto the ground and counted.
#[test]
fn n2_a_nearly_flat_bottom_is_put_onto_the_side() {
    let (root, ws) = setup("n2");
    write(&root, "block", &block(), |p| {
        let off = 1e-7 * (3.0 * p[0] + 5.0 * p[1]).sin();
        [p[0], p[1], if p[2] == 0.0 { off } else { p[2] }]
    });
    let bx = json!({"min": [0, 0, 0], "max": [4, 3, 2], "cut": true});
    let r = call(&ws, "block", "m", 0.4, bx).unwrap();
    println!("N2: {}", r["surface"]);
    let c = &r["surface"]["cut"];
    // the bottom of 2 x 2 squares has 9 vertices
    assert_eq!(c["vertices_moved"], json!(9));
    let largest = c["largest_move"].as_f64().unwrap();
    assert!(0.0 < largest && largest <= 1e-7);
    let (areas, _) = measured(&mesh_of(&root, "m"), "block", [0.0; 3]);
    assert!((areas["zmin"] / 11.0 - 1.0).abs() <= 1e-6);
}

/// U2: for a body that meets no side the key changes nothing in the mesh.
#[test]
fn u2_the_key_changes_nothing_for_a_body_inside() {
    let (root, ws) = setup("u2");
    write(&root, "ball", &icosphere(0.5, 2), |p| p);
    let (lo, hi) = ([-1.5; 3], [1.5; 3]);
    let meshes = [
        json!({"min": lo, "max": hi}),
        json!({"min": lo, "max": hi, "cut": false}),
        json!({"min": lo, "max": hi, "cut": true}),
    ]
    .map(|b| {
        let r = call(&ws, "ball", "m", 0.5, b).unwrap();
        assert!(r["surface"].get("cut").is_none());
        let m = mesh_of(&root, "m");
        for f in ["meshes/m.rcfdmesh", "meshes/m.recipe.json"] {
            std::fs::remove_file(root.join(f)).unwrap();
        }
        let bits: Vec<[u64; 3]> = m.points().iter().map(|p| p.map(f64::to_bits)).collect();
        let faces: Vec<Vec<usize>> = (0..m.n_faces()).map(|f| m.face_points(f).to_vec()).collect();
        (bits, faces)
    });
    assert!(meshes[0] == meshes[1] && meshes[0] == meshes[2]);
}
