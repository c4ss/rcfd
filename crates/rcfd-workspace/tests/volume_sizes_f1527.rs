//! ADR 1631 (F-1527): the parameters `regions`, `box` and `join` of the family `surface` of `build_mesh`. Checks B3, S1 to
//! S3, X1, X2, J1 and L1 of the registration. The duct is that of ADR 1623: 2 x 1 x 1 m, regions `inlet`, `outlet`, `walls`.

use rcfd_io::native_mesh;
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

type Vec3 = [f64; 3];
type Regions = Vec<(&'static str, Vec<[Vec3; 3]>)>;

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1527-{}-{tag}", std::process::id()));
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

fn soup(s: &TriSurface) -> Vec<[Vec3; 3]> {
    (0..s.n_tris()).map(|i| s.tri_points(i)).collect()
}

fn duct() -> Regions {
    let all = soup(&box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]));
    let on = |t: &[Vec3; 3], x: f64| t.iter().all(|p| p[0] == x);
    let pick = |f: &dyn Fn(&[Vec3; 3]) -> bool| all.iter().filter(|t| f(t)).copied().collect::<Vec<_>>();
    vec![
        ("inlet", pick(&|t| on(t, 0.0))),
        ("outlet", pick(&|t| on(t, 2.0))),
        ("walls", pick(&|t| !on(t, 0.0) && !on(t, 2.0))),
    ]
}

fn write(root: &Path, file: &str, r: &Regions) {
    let solid = |(name, t): &(&str, Vec<[Vec3; 3]>)| {
        stl::write_ascii(&StlSolid {
            name: name.to_string(),
            triangles: t.clone(),
            stored_normals: vec![[0.0, 0.0, 1.0]; t.len()],
        })
        .unwrap()
    };
    std::fs::write(root.join(file), r.iter().map(solid).collect::<String>()).unwrap();
}

/// The parameters of `file` with `size` and `more`.
fn params(file: &str, size: f64, more: Value) -> Value {
    let mut p = json!({"file": file, "unit": "m", "size": size});
    for (k, v) in more.as_object().unwrap() {
        p[k] = v.clone();
    }
    p
}

fn call(ws: &Workspace, name: &str, params: Value) -> Result<Value, RpcError> {
    ws.build_mesh(&json!({"name": name, "family": "surface", "params": params}))
}

fn verified(ws: &Workspace, name: &str) -> bool {
    ws.build_mesh(&json!({"name": name, "verify": true})).unwrap()["equal"] == true
}

fn mesh_of(root: &Path, name: &str) -> Mesh {
    let nm = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
    nm.mesh.unwrap()
}

/// The place and the message of the first diagnostic of a refusal with 1003.
fn told(r: Result<Value, RpcError>) -> (String, String) {
    let e = r.expect_err("refused");
    println!("{} {}", e.code, e.message);
    assert_eq!(e.code, 1003);
    let d = &e.data.unwrap()["diagnostics"][0];
    let text = |k: &str| d[k].as_str().unwrap().to_string();
    (text("path"), text("message"))
}

/// The lengths of the edges of `faces` with both ends in the box `lo` to `hi`.
fn edges_in(m: &Mesh, faces: std::ops::Range<usize>, lo: Vec3, hi: Vec3) -> Vec<f64> {
    let mut seen = BTreeSet::new();
    for f in faces {
        let p = m.face_points(f);
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            seen.insert((a.min(b), a.max(b)));
        }
    }
    let inside = |v: usize| (0..3).all(|k| lo[k] <= m.points()[v][k] && m.points()[v][k] <= hi[k]);
    seen.into_iter()
        .filter(|&(a, b)| inside(a) && inside(b))
        .map(|(a, b)| {
            let (p, q) = (m.points()[a], m.points()[b]);
            (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt()
        })
        .collect()
}

/// B3: without the new parameters the recipe names none of them.
#[test]
fn b3_a_recipe_without_the_options_is_as_before() {
    let (root, ws) = setup("b3");
    write(&root, "d.stl", &duct());
    let r = call(&ws, "d", params("d.stl", 0.25, json!({}))).unwrap();
    let text = std::fs::read_to_string(root.join("meshes/d.recipe.json")).unwrap();
    let recipe: Value = serde_json::from_str(&text).unwrap();
    let mut keys: Vec<&String> = recipe["steps"][0]["params"].as_object().unwrap().keys().collect();
    keys.sort();
    let six = ["curvature_angle", "feature_angle", "file", "size", "size_min", "unit"];
    assert_eq!(keys, six);
    assert!(r["surface"].get("joined").is_none());
}

/// S1 and S2: the size is met inside the region, and the mesh is within the limits of quality.
#[test]
fn s1_the_size_is_met_in_a_region() {
    let (root, ws) = setup("s1");
    write(&root, "d.stl", &duct());
    let h = 0.05;
    let (lo, hi) = ([0.5, 0.2, 0.2], [1.5, 0.8, 0.8]);
    let more = json!({"regions": [{"min": lo, "max": hi, "size": h}]});
    let r = call(&ws, "d", params("d.stl", 0.25, more)).unwrap();
    let m = mesh_of(&root, "d");
    let edges = edges_in(&m, 0..m.n_faces(), lo.map(|x| x + h), hi.map(|x| x - h));
    let root2 = std::f64::consts::SQRT_2;
    let good = edges.iter().filter(|l| h / root2 <= **l && **l <= h * root2).count();
    let share = good as f64 / edges.len() as f64;
    let mean = edges.iter().sum::<f64>() / edges.len() as f64 / h;
    println!(
        "S1: {} cells, {} edges inside, {share:.4} in the range, mean {mean:.3} h; quality {}",
        m.n_cells(),
        edges.len(),
        r["quality"]
    );
    assert!(edges.len() > 1000 && share >= 0.95);
    assert!(r["quality"]["max_non_orthogonality"].as_f64().unwrap() <= 85.0);
    assert!(r["quality"]["share_above_70"].as_f64().unwrap() <= 0.02);
}

/// S3: a region at the end of the duct holds on the patch too, and a rebuild gives equal bytes.
#[test]
fn s3_the_size_is_met_on_the_surface() {
    let (root, ws) = setup("s3");
    write(&root, "d.stl", &duct());
    let h = 0.08;
    let (lo, hi) = ([-0.1, 0.2, 0.2], [0.3, 0.8, 0.8]);
    let more = json!({"regions": [{"min": lo, "max": hi, "size": h}]});
    call(&ws, "d", params("d.stl", 0.25, more)).unwrap();
    let m = mesh_of(&root, "d");
    let p = m.patches().iter().find(|p| p.name == "inlet").unwrap();
    let edges = edges_in(&m, p.start..p.start + p.size, lo, hi);
    let mean = edges.iter().sum::<f64>() / edges.len() as f64 / h;
    println!("S3: {} edges on the patch, mean {mean:.3} h", edges.len());
    assert!((0.7..=1.4).contains(&mean));
    assert!(verified(&ws, "d"));
}

/// X1: a sphere in a box.
#[test]
fn x1_a_box_is_put_around_the_body() {
    let (root, ws) = setup("x1");
    write(&root, "ball.stl", &vec![("ball", soup(&icosphere(0.5, 3)))]);
    let (lo, hi) = ([-1.3, -1.5, -1.5], [2.7, 1.5, 1.5]);
    let near = ([-0.6; 3], [0.6; 3]);
    let more = json!({"box": {"min": lo, "max": hi}, "regions": [{"min": near.0, "max": near.1, "size": 0.2}]});
    let r = call(&ws, "ball", params("ball.stl", 0.6, more)).unwrap();
    println!("X1: {} cells, {} {}", r["cells"], r["surface"], r["quality"]);
    let m = mesh_of(&root, "ball");
    let area = |p: &rcfd_mesh::Patch| -> f64 {
        let s = &m.face_area_vectors()[p.start..p.start + p.size];
        s.iter().map(|a| a.iter().map(|x| x * x).sum::<f64>().sqrt()).sum()
    };
    let got: BTreeMap<&str, f64> = m.patches().iter().map(|p| (p.name.as_str(), area(p))).collect();
    let sides = [
        ("xmin", 9.0),
        ("xmax", 9.0),
        ("ymin", 12.0),
        ("ymax", 12.0),
        ("zmin", 12.0),
        ("zmax", 12.0),
    ];
    assert_eq!(got.len(), 7);
    for (name, exact) in sides {
        assert!((got[name] / exact - 1.0).abs() <= 1e-12, "{name}: {}", got[name]);
    }
    // the ball's own faces close it: its volume by the divergence theorem
    let ball = m.patches().iter().find(|p| p.name == "ball").unwrap();
    let hole: f64 = (ball.start..ball.start + ball.size)
        .map(|f| {
            let (s, c) = (m.face_area_vectors()[f], m.face_centres()[f]);
            -(0..3).map(|k| s[k] * c[k]).sum::<f64>() / 3.0
        })
        .sum();
    println!("X1: the ball has {hole}");
    assert!((0.45..0.53).contains(&hole));
    assert!((m.total_volume() / (36.0 - hole) - 1.0).abs() <= 1e-10);
    assert_eq!(r["surface"]["turned"], json!([["ball"]]));
    assert!(verified(&ws, "ball"));
}

/// X2: wrong options are refused at their place, and nothing is written.
#[test]
fn x2_wrong_options_are_refused_at_their_place() {
    let (root, ws) = setup("x2");
    write(&root, "d.stl", &duct());
    let mut named = duct();
    named[0].0 = "xmin";
    write(&root, "named.stl", &named);
    let before = snapshot(&root);
    let around = |lo: f64, hi: f64| json!({"box": {"min": [lo, lo, lo], "max": [hi, hi, hi]}});
    let region = |r: Value| json!({ "regions": [r] });
    let (a, b) = ([0.1; 3], [0.2; 3]);
    for (file, more, place) in [
        ("d.stl", around(0.5, 3.0), "/params/box"),
        ("d.stl", around(0.0, 3.0), "/params/box"),
        ("d.stl", around(3.0, -1.0), "/params/box"),
        ("d.stl", json!({"box": {"min": a}}), "/params/box/max"),
        (
            "d.stl",
            json!({"box": {"min": a, "max": b, "sides": 6}}),
            "/params/box/sides",
        ),
        ("named.stl", around(-1.0, 3.0), "/params/box"),
        ("d.stl", json!({"regions": []}), "/params/regions"),
        ("d.stl", region(json!({"min": a, "max": b})), "/params/regions/0/size"),
        (
            "d.stl",
            region(json!({"min": b, "max": a, "size": 0.1})),
            "/params/regions/0",
        ),
        (
            "d.stl",
            region(json!({"min": a, "max": b, "size": 0.1, "h": 1})),
            "/params/regions/0/h",
        ),
        ("d.stl", json!({"join": 0.025}), "/params/join"),
        ("d.stl", json!({"join": 0.0}), "/params/join"),
        ("d.stl", json!({"join": -1e-6}), "/params/join"),
        ("d.stl", json!({"join": "yes"}), "/params/join"),
    ] {
        assert_eq!(told(call(&ws, "d", params(file, 0.25, more))).0, place);
    }
    assert!(snapshot(&root) == before, "the folder changed");
}

/// J1: a region whose vertices are off by less than 1e-6 m is refused without `join` and closed with it.
#[test]
fn j1_vertices_that_nearly_touch_are_joined() {
    let (root, ws) = setup("j1");
    let mut r = duct();
    for (i, p) in r[0].1.iter_mut().flatten().enumerate() {
        // the same move for the same vertex: by its place, not by its number
        let n = (2.0 * p[1] + 6.0 * p[2]) as i32;
        assert!(i < 24);
        p[0] += 4e-7 + 3e-8 * f64::from(n);
        p[1] -= 5e-7;
    }
    write(&root, "d.stl", &r);
    let (place, message) = told(call(&ws, "d", params("d.stl", 0.25, json!({}))));
    assert_eq!(place, "/params/file");
    assert!(message.contains("open") && message.contains("give join"), "{message}");
    let a = call(&ws, "d", params("d.stl", 0.25, json!({"join": 1e-5}))).unwrap();
    println!("J1: {}", a["surface"]);
    let j = &a["surface"]["joined"];
    // the end of the duct has 9 vertices, 8 of them on its rim
    assert_eq!((&j["vertices"], &j["triangles_dropped"]), (&json!(8), &json!(0)));
    let largest = j["largest_move"].as_f64().unwrap();
    assert!((6e-7..1.5e-6).contains(&largest));
    assert!((mesh_of(&root, "d").total_volume() / 2.0 - 1.0).abs() <= 1e-5);
    assert!(verified(&ws, "d"));
}

/// L1: a region that is much too fine is stopped before the mesh is made.
#[test]
fn l1_a_much_too_fine_region_is_stopped() {
    let (root, _) = setup("l1");
    let ws = Workspace::open(&root).unwrap().with_max_cells(1000);
    write(&root, "d.stl", &duct());
    let before = snapshot(&root);
    let more = json!({"regions": [{"min": [0.5, 0.2, 0.2], "max": [1.5, 0.8, 0.8], "size": 0.001}]});
    let e = call(&ws, "d", params("d.stl", 0.25, more)).expect_err("over the limit");
    println!("L1: {} {}", e.code, e.message);
    assert_eq!(e.code, 1004);
    assert!(e.message.contains("at least"));
    assert!(snapshot(&root) == before);
}
