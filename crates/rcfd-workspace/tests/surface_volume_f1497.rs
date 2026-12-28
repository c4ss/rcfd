//! ADR 1623 (F-1497): the family `surface` of `build_mesh`: a closed surface file with named regions becomes a volume mesh.
//! Checks B1, R1, F1, F2, O1, V1, S1, Q1 and L1 of the registration. C is the cylinder in a box of
//! `crates/rcfd-io/tests/stl_cylinder_in_box.rs`, D a duct of 2 x 1 x 1 m with the regions `inlet`, `outlet` and `walls`.

use rcfd_io::native_mesh::{self, mesh_differences};
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::quality::compute_metrics;
use rcfd_mesh::surface::{box_surface, cylinder, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeField};
use rcfd_mesh::surface_volume::{orient_shells, surface_faults, volume_mesh, FaultKind, SurfaceFault, VolumeOptions};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Vec3 = [f64; 3];
/// The triangles of each named region.
type Regions = Vec<(&'static str, Vec<[Vec3; 3]>)>;

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1497-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// Every file under `root` with its bytes.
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

fn turned(t: &[[Vec3; 3]]) -> Vec<[Vec3; 3]> {
    t.iter().map(|[a, b, c]| [*a, *c, *b]).collect()
}

fn c_regions() -> Regions {
    let mut c = cylinder(0.5, 1.0, 16, 4);
    c.flip_all();
    let b = box_surface([-2.0, -2.0, -1.0], [2.0, 2.0, 1.0], [4, 4, 2]);
    vec![("box", soup(&b)), ("cylinder", soup(&c))]
}

fn d_regions() -> Regions {
    let all = soup(&box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]));
    let on = |t: &[Vec3; 3], x: f64| t.iter().all(|p| p[0] == x);
    let pick = |f: &dyn Fn(&[Vec3; 3]) -> bool| all.iter().filter(|t| f(t)).copied().collect::<Vec<_>>();
    vec![
        ("inlet", pick(&|t| on(t, 0.0))),
        ("outlet", pick(&|t| on(t, 2.0))),
        ("walls", pick(&|t| !on(t, 0.0) && !on(t, 2.0))),
    ]
}

fn stl_text(r: &Regions) -> String {
    r.iter()
        .map(|(name, t)| {
            stl::write_ascii(&StlSolid {
                name: name.to_string(),
                triangles: t.clone(),
                stored_normals: vec![[0.0, 0.0, 1.0]; t.len()],
            })
            .unwrap()
        })
        .collect()
}

fn joined(r: &Regions) -> TriSurface {
    stl::read_surface(stl_text(r).as_bytes(), "m").unwrap().surface
}

fn params(file: &str, unit: &str, size: f64) -> Value {
    json!({"file": file, "unit": unit, "size": size})
}

fn call(ws: &Workspace, name: &str, params: Value) -> Result<Value, RpcError> {
    ws.build_mesh(&json!({"name": name, "family": "surface", "params": params}))
}

fn mesh_of(root: &Path, name: &str) -> Mesh {
    let nm = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
    nm.mesh.unwrap()
}

fn rel(a: f64, b: f64) -> f64 {
    ((a - b) / b).abs()
}

/// `(path, message)` of every diagnostic of a refusal with `code`.
fn told(r: Result<Value, RpcError>, code: i64) -> Vec<(String, String)> {
    let e = r.expect_err("refused");
    println!("{} {}", e.code, e.message);
    assert_eq!(e.code, code, "{}", e.message);
    let d = e.data.unwrap_or(Value::Null);
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    d["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| (text(&x["path"]), text(&x["message"])))
        .collect()
}

/// B1: the tool gives the mesh of the library chain, written out here as in `stl_cylinder_in_box.rs`.
#[test]
fn b1_the_cylinder_in_a_box_is_the_mesh_of_the_library_chain() {
    let (root, ws) = setup("b1");
    let text = stl_text(&c_regions());
    std::fs::write(root.join("c.stl"), &text).unwrap();
    let r = call(&ws, "c", params("c.stl", "m", 1.0)).unwrap();

    let back = stl::read_bytes(text.as_bytes()).unwrap();
    let mut s = TriSurface::from_soup(&back[0].triangles, 0.0);
    let mut cyl = TriSurface::from_soup(&back[1].triangles, 0.0);
    cyl.set_tag(1);
    s.append(&cyl);
    let field = SizeField::Curvature {
        theta: 0.5,
        h_min: 0.1,
        h_max: 1.0,
    };
    let (surface, _) = remesh(&s, &field, &RemeshOptions::default()).unwrap();
    let names = BTreeMap::from([(0, "box".to_string()), (1, "cylinder".to_string())]);
    let chain = tetrahedralize(&surface, &TetOptions::default())
        .unwrap()
        .to_mesh(&names)
        .unwrap();
    let got = mesh_of(&root, "c");
    let d = mesh_differences(&got, &chain);
    println!("B1: {} cells, differences {d:?}", got.n_cells());
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(got.content_hash(), chain.content_hash());
    assert_eq!(r["cells"], chain.n_cells());
    assert_eq!(r["mesh_file"], "../meshes/c.rcfdmesh");
}

/// R1: every region is a patch with its name and area; the volume is exact.
#[test]
fn r1_regions_become_patches() {
    let (root, ws) = setup("r1");
    std::fs::write(root.join("d.stl"), stl_text(&d_regions())).unwrap();
    let r = call(&ws, "d", params("d.stl", "m", 0.25)).unwrap();
    let m = mesh_of(&root, "d");
    let mut areas = BTreeMap::new();
    for p in m.patches() {
        let a: f64 = (p.start..p.start + p.size)
            .map(|f| {
                let s = m.face_area_vectors()[f];
                (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt()
            })
            .sum();
        areas.insert(p.name.clone(), a);
    }
    println!("R1: {areas:?}, volume {}", m.total_volume());
    for (name, exact) in [("inlet", 1.0), ("outlet", 1.0), ("walls", 8.0)] {
        assert!(rel(areas[name], exact) <= 1e-12, "{name}: {}", areas[name]);
    }
    assert_eq!(areas.len(), 3);
    assert!(rel(m.total_volume(), 2.0) <= 1e-12);
    assert_eq!(r["patches_total"], 3);
}

fn mean(p: &[Vec3]) -> Vec3 {
    let n = p.len() as f64;
    [0, 1, 2].map(|k| p.iter().map(|q| q[k]).sum::<f64>() / n)
}

/// F1: a surface with a hole, a turned triangle, a fin, or two sheets that touch is refused with the place and the region;
/// the project folder does not change.
#[test]
fn f1_a_bad_surface_is_refused_by_place() {
    let (root, ws) = setup("f1");
    let [mut hole, mut turn, mut fin] = [d_regions(), d_regions(), d_regions()];
    let t = hole[2].1.remove(0);
    turn[2].1[0] = [t[0], t[2], t[1]];
    fin[2].1.push([t[0], t[1], [1.0, 5.0, 5.0]]);
    let cube = |a: f64| soup(&box_surface([a; 3], [a + 1.0; 3], [1; 3]));
    let touch: Regions = vec![("lower", cube(0.0)), ("upper", cube(1.0))];
    let close = |f: &SurfaceFault, at: Vec3| (0..3).all(|k| (f.at[k] - at[k]).abs() <= 1e-12);
    let kinds = |f: &[SurfaceFault]| f.iter().map(|x| (x.kind, x.count)).collect::<Vec<_>>();

    let f = surface_faults(&joined(&hole));
    assert_eq!(kinds(&f), [(FaultKind::Hole, 3)]);
    assert!(close(&f[0], mean(&t)), "{f:?}");
    let f = surface_faults(&joined(&turn));
    assert_eq!(kinds(&f), [(FaultKind::TurnedTriangles, 3)]);
    let sides = [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]];
    assert!(sides.iter().any(|e| close(&f[0], mean(e))), "{f:?}");
    let f = surface_faults(&joined(&fin));
    assert_eq!(kinds(&f), [(FaultKind::OpenEdges, 2), (FaultKind::SharedEdges, 1)]);
    assert!(close(&f[1], mean(&[t[0], t[1]])), "{f:?}");
    let f = surface_faults(&joined(&touch));
    assert_eq!(kinds(&f), [(FaultKind::TouchingSheets, 1)]);
    assert!(close(&f[0], [1.0; 3]), "{f:?}");
    assert!(surface_faults(&joined(&d_regions())).is_empty());

    for (name, regions, words) in [
        ("hole", &hole, ["a hole of 3 edges", "'walls'"]),
        ("turn", &turn, ["point to different sides", "'walls'"]),
        ("fin", &fin, ["one triangle", "'walls'"]),
        (
            "touch",
            &touch,
            ["touch in 1 vertices, the first at [1, 1, 1] m", "'lower', 'upper'"],
        ),
    ] {
        std::fs::write(root.join(format!("{name}.stl")), stl_text(regions)).unwrap();
        let before = snapshot(&root);
        let d = told(call(&ws, name, params(&format!("{name}.stl"), "m", 0.25)), 1003);
        assert!(d.iter().all(|x| x.0 == "/params/file"), "{d:?}");
        assert!(words.iter().all(|w| d[0].1.contains(w)), "{name}: {d:?}");
        assert!(snapshot(&root) == before, "{name}: the folder changed");
    }
}

/// F2: a wrong argument is refused at its place; the project folder does not change.
#[test]
fn f2_a_wrong_argument_is_refused_at_its_place() {
    let (root, ws) = setup("f2");
    std::fs::write(root.join("d.stl"), stl_text(&d_regions())).unwrap();
    std::fs::write(root.join("d.txt"), "a surface").unwrap();
    let before = snapshot(&root);
    let with = |k: &str, v: Value| {
        let mut p = params("d.stl", "m", 0.25);
        p[k] = v;
        p
    };
    let without = |k: &str| {
        let mut p = params("d.stl", "m", 0.25);
        p.as_object_mut().unwrap().remove(k);
        p
    };
    for (p, key) in [
        (without("file"), "file"),
        (without("unit"), "unit"),
        (without("size"), "size"),
        (with("file", json!("none.stl")), "file"),
        (with("file", json!("../d.stl")), "file"),
        (with("file", json!("d.txt")), "file"),
        (with("unit", json!("stone")), "unit"),
        (with("unit", json!("s")), "unit"),
        (with("size", json!(0.0)), "size"),
        (with("size", json!(-1.0)), "size"),
        (with("size", json!("small")), "size"),
        (with("size_min", json!(0.5)), "size_min"),
        (with("feature_angle", json!(200.0)), "feature_angle"),
        (with("colour", json!("red")), "colour"),
        (with("layers", json!({})), "layers"),
        (with("regions", json!([])), "regions"),
    ] {
        let d = told(call(&ws, "d", p), 1003);
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0].0, format!("/params/{key}"));
    }
    assert!(snapshot(&root) == before, "the folder changed");
}

/// O1: a shell that points the wrong way is turned and named, wherever it lies.
#[test]
fn o1_shells_are_turned_by_their_place() {
    let (root, ws) = setup("o1");
    let right = joined(&c_regions());
    let mut body = c_regions();
    body[1].1 = turned(&body[1].1);
    let mut s = joined(&body);
    let found = orient_shells(&mut s);
    println!(
        "O1: {found:?}, volume {} against {}",
        s.enclosed_volume(),
        right.enclosed_volume()
    );
    assert_eq!((found.count, found.volumes, found.turned.len()), (2, 1, 1));
    assert!(rel(s.enclosed_volume(), right.enclosed_volume()) <= 1e-10);
    let field = SizeField::Curvature {
        theta: 0.5,
        h_min: 0.1,
        h_max: 1.0,
    };
    let v = volume_mesh(&s, &BTreeMap::new(), &VolumeOptions::new(field)).unwrap();
    assert!(rel(v.mesh.total_volume(), v.surface.enclosed_volume()) <= 1e-10);
    let mut same = right.clone();
    assert!(orient_shells(&mut same).turned.is_empty() && same == right);

    std::fs::write(root.join("body.stl"), stl_text(&body)).unwrap();
    let r = call(&ws, "body", params("body.stl", "m", 1.0)).unwrap();
    assert_eq!(r["surface"]["turned"], json!([["cylinder"]]));
    assert!(rel(r["surface"]["volume"].as_f64().unwrap(), right.enclosed_volume()) <= 1e-10);

    let inside_out: Regions = d_regions().iter().map(|(n, t)| (*n, turned(t))).collect();
    std::fs::write(root.join("d.stl"), stl_text(&inside_out)).unwrap();
    let r = call(&ws, "d", params("d.stl", "m", 0.25)).unwrap();
    assert_eq!(r["surface"]["turned"], json!([["inlet", "outlet", "walls"]]));
    assert!(rel(mesh_of(&root, "d").total_volume(), 2.0) <= 1e-10);
}

/// V1: a rebuild gives equal bytes; a changed surface is refused by name.
#[test]
fn v1_verify_rebuilds_from_the_surface() {
    let (root, ws) = setup("v1");
    let verify = |n: &str| ws.build_mesh(&json!({"name": n, "verify": true}));
    for (name, regions, size) in [("c", c_regions(), 1.0), ("d", d_regions(), 0.25)] {
        let file = format!("{name}.stl");
        std::fs::write(root.join(&file), stl_text(&regions)).unwrap();
        call(&ws, name, params(&file, "m", size)).unwrap();
        let before = snapshot(&root);
        let r = verify(name).unwrap();
        println!("V1 {name}: {r}");
        assert_eq!(r["equal"], true);
        assert!(snapshot(&root) == before);
        std::fs::write(root.join(&file), stl_text(&regions) + "\n").unwrap();
        let d = told(verify(name), 1003);
        assert_eq!(d[0].0, "/steps/0/sources/0");
        assert!(d[0].1.contains(&file), "{d:?}");
    }
}

fn obj_text(r: &Regions) -> String {
    let (mut out, mut n) = (String::new(), 0);
    for (name, tris) in r {
        out.push_str(&format!("o {name}\n"));
        for t in tris {
            for p in t {
                out.push_str(&format!("v {} {} {}\n", p[0], p[1], p[2]));
            }
            out.push_str(&format!("f {} {} {}\n", n + 1, n + 2, n + 3));
            n += 3;
        }
    }
    out
}

/// The glTF document of `r` and its buffer.
fn gltf(r: &Regions) -> (Value, Vec<u8>) {
    let (mut bin, mut views, mut accessors) = (Vec::new(), Vec::new(), Vec::new());
    for (_, tris) in r {
        let start = bin.len();
        for c in tris.iter().flatten().flatten() {
            bin.extend_from_slice(&(*c as f32).to_le_bytes());
        }
        accessors
            .push(json!({"bufferView": views.len(), "componentType": 5126, "count": 3 * tris.len(), "type": "VEC3"}));
        views.push(json!({"buffer": 0, "byteOffset": start, "byteLength": bin.len() - start}));
    }
    let nodes: Vec<Value> = r
        .iter()
        .enumerate()
        .map(|(i, (n, _))| json!({"name": n, "mesh": i}))
        .collect();
    let meshes: Vec<Value> = (0..r.len())
        .map(|i| json!({"primitives": [{"attributes": {"POSITION": i}}]}))
        .collect();
    let doc = json!({
        "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": (0..r.len()).collect::<Vec<_>>()}],
        "nodes": nodes, "meshes": meshes, "accessors": accessors, "bufferViews": views,
        "buffers": [{"byteLength": bin.len()}],
    });
    (doc, bin)
}

fn glb(doc: &Value, bin: &[u8]) -> Vec<u8> {
    let mut text = doc.to_string().into_bytes();
    while text.len() % 4 != 0 {
        text.push(b' ');
    }
    let mut out = b"glTF".to_vec();
    for n in [2, 28 + text.len() + bin.len(), text.len()] {
        out.extend_from_slice(&(n as u32).to_le_bytes());
    }
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&text);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(bin);
    out
}

/// S1: one surface as STL, OBJ, glTF and GLB is one mesh; a file in mm gives the same size.
#[test]
fn s1_the_formats_give_one_mesh() {
    let (root, ws) = setup("s1");
    std::fs::create_dir_all(root.join("geometry")).unwrap();
    let r = d_regions();
    let (mut doc, bin) = gltf(&r);
    std::fs::write(root.join("geometry/d.glb"), glb(&doc, &bin)).unwrap();
    doc["buffers"][0]["uri"] = json!("d.bin");
    std::fs::write(root.join("geometry/d.gltf"), doc.to_string()).unwrap();
    std::fs::write(root.join("geometry/d.bin"), &bin).unwrap();
    std::fs::write(root.join("geometry/d.stl"), stl_text(&r)).unwrap();
    std::fs::write(root.join("geometry/d.obj"), obj_text(&r)).unwrap();
    let mut first: Option<Mesh> = None;
    for ext in ["stl", "obj", "gltf", "glb"] {
        let a = call(&ws, ext, params(&format!("geometry/d.{ext}"), "m", 0.25)).unwrap();
        println!("S1 {ext}: {} {}", a["cells"], a["surface"]["sources"]);
        assert_eq!(
            a["surface"]["sources"].as_array().unwrap().len(),
            if ext == "gltf" { 2 } else { 1 }
        );
        let m = mesh_of(&root, ext);
        let f = first.get_or_insert_with(|| m.clone());
        assert!(mesh_differences(&m, f).is_empty(), "{ext}");
    }
    std::fs::write(root.join("geometry/d.bin"), [&bin[..], &[0; 4]].concat()).unwrap();
    let d = told(ws.build_mesh(&json!({"name": "gltf", "verify": true})), 1003);
    assert!(d[0].1.contains("geometry/d.bin"), "{d:?}");

    let mm: Regions = r
        .iter()
        .map(|(n, t)| (*n, t.iter().map(|t| t.map(|p| p.map(|x| x * 1000.0))).collect()))
        .collect();
    std::fs::write(root.join("mm.stl"), stl_text(&mm)).unwrap();
    call(&ws, "mm", params("mm.stl", "mm", 0.25)).unwrap();
    assert!(rel(mesh_of(&root, "mm").total_volume(), 2.0) <= 1e-6);
}

/// Q1: the hard limit of 85 degrees, the share above 70, and the answer against the numbers counted here.
#[test]
fn q1_quality_is_within_the_limits_and_told() {
    let (root, ws) = setup("q1");
    for (name, regions, size) in [("c", c_regions(), 1.0), ("d", d_regions(), 0.25)] {
        std::fs::write(root.join(format!("{name}.stl")), stl_text(&regions)).unwrap();
        let r = call(&ws, name, params(&format!("{name}.stl"), "m", size)).unwrap();
        let m = mesh_of(&root, name);
        let angles = compute_metrics(&m).non_orthogonality;
        let max = angles.iter().copied().fold(0.0, f64::max);
        let inner = m.n_internal_faces();
        let above = angles[..inner].iter().filter(|a| **a > 70.0).count();
        let share = above as f64 / inner as f64;
        println!(
            "Q1 {name}: {} cells, largest {max:.2} degrees, {above} of {inner} above 70: {share:.5}",
            m.n_cells()
        );
        let q = &r["quality"];
        assert_eq!(q["max_non_orthogonality"].as_f64(), Some(max));
        assert_eq!(q["faces_above_70"], above);
        assert_eq!(q["share_above_70"].as_f64(), Some(share));
        assert!(max <= 85.0, "{max}");
        assert!(share <= 0.02, "{share}");
    }
}

/// L1: the cell limit stops a much too small size before the mesh is made, and a mesh that has too many cells.
#[test]
fn l1_the_cell_limit_holds_before_and_after() {
    let (root, _) = setup("l1");
    let ws = Workspace::open(&root).unwrap().with_max_cells(100);
    std::fs::write(root.join("d.stl"), stl_text(&d_regions())).unwrap();
    let before = snapshot(&root);
    for (size, early) in [(0.01, true), (0.25, false)] {
        let e = call(&ws, "d", params("d.stl", "m", size)).expect_err("over the limit");
        println!("L1 {size}: {} {}", e.code, e.message);
        assert_eq!(e.code, 1004);
        assert_eq!(e.message.contains("at least"), early);
        assert!(e.message.contains("limit is 100"));
    }
    assert!(snapshot(&root) == before, "the folder changed");
}
