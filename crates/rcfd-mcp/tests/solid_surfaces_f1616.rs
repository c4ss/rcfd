//! ADR 1699 (F-1616), checks S1 to S8: the surfaces of a solid run have the names of its mesh in the windows, through
//! `rcfd-mcp` with the real runner. The faces that a name must have are found from the coordinates of the stored mesh, not
//! from the sets. Needs `rcfd`, `rcfd-runner` and `rcfd-solid-run` next to `rcfd-mcp`.

mod common;

use common::{binaries, ok, scratch, Mcp};
use rcfd_fem::{ElementKind, FaceRef, SolidMesh};
use rcfd_io::native_mesh::{read_file, write_file, NativeMesh, EXTENSION};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_tsstore::{Location, Precision, Reader, WriteOptions, Writer};
use rcfd_workspace::derive::derive_dir;
use rcfd_workspace::surfaces::plain_mesh;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

type P = [f64; 3];
/// Whether a face with this centre belongs to a surface.
type On = fn(P) -> bool;

const CASE: &str = "[mesh]\nsource = \"file\"\nfile = \"../meshes/bar.rcfdmesh\"\n\n[materials.steel]\n\
    youngs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.clamp]\nset = \"clamp\"\n\
    components = [\"x\", \"y\", \"z\"]\n\n[loads.pull]\nkind = \"traction\"\nset = \"load\"\ntraction = [0.0, 0.0, -1.0e5]\n";

fn at(x: f64, v: f64) -> bool {
    (x - v).abs() < 1e-9
}

fn outer(c: P) -> bool {
    at(c[0], 0.0) || at(c[0], 2.0) || at(c[1], 0.0) || at(c[1], 1.0) || at(c[2], 0.0) || at(c[2], 1.0)
}

/// The names in the order they are listed, with their faces: three that do not meet, the rest, and one that meets two.
const WANT: [(&str, On); 5] = [
    ("clamp", |c| at(c[0], 0.0)),
    ("load", |c| at(c[0], 2.0)),
    ("top", |c| at(c[2], 1.0)),
    ("defaultFaces", |c| {
        !at(c[0], 0.0) && !at(c[0], 2.0) && !at(c[2], 1.0) && outer(c)
    }),
    ("upper_end", |c| at(c[0], 2.0) || at(c[2], 1.0)),
];

/// The box of 2 x 1 x 1 m of second-order tetrahedra, with its surface sets under `names`, and `inside`, whose only face
/// lies between two elements.
fn bar(names: [&str; 4]) -> SolidMesh {
    let tets = rcfd_fem::builders::tet_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let (tets, _) = rcfd_fem::builders::upgrade_to_tet10(&tets).unwrap();
    let mut m = SolidMesh::new(tets.nodes().to_vec()).unwrap();
    m.add_block(ElementKind::Tet10, tets.blocks()[0].connectivity().to_vec())
        .unwrap();
    let mut of: BTreeMap<&str, Vec<FaceRef>> = BTreeMap::new();
    for element in 0..m.n_elements() {
        for (face, local) in m.element_kind(element).faces().iter().enumerate() {
            let nodes = m.element_nodes(element);
            let p = local[..3].iter().map(|&l| m.nodes()[nodes[l]]);
            let c = p.fold([0.0; 3], |a, p| [0, 1, 2].map(|k| a[k] + p[k] / 3.0));
            for (name, on) in names.iter().zip([WANT[0].1, WANT[1].1, WANT[2].1, WANT[4].1]) {
                if on(c) {
                    of.entry(name).or_default().push(FaceRef { element, face });
                }
            }
            if !outer(c) && !of.contains_key("inside") {
                of.insert("inside", vec![FaceRef { element, face }]);
            }
        }
    }
    for (name, faces) in of {
        m.add_surface_set(name, faces).unwrap();
    }
    let clamped = (0..m.nodes().len()).filter(|&n| at(m.nodes()[n][0], 0.0)).collect();
    m.add_node_set("clamp", clamped).unwrap();
    m.add_element_set("all", (0..m.n_elements()).collect()).unwrap();
    m
}

fn write_bar(path: &Path, names: [&str; 4]) {
    let nm = NativeMesh {
        solid: Some(bar(names)),
        ..Default::default()
    };
    write_file(path, &nm).unwrap();
}

const NAMES: [&str; 4] = ["clamp", "load", "top", "upper_end"];

/// A project with one finished run of [`CASE`]; its runner is ended on drop.
struct Place {
    dir: PathBuf,
    run: String,
    /// The Studio's reading server, which makes the project open in a Studio.
    _studio: Mcp,
}

impl Place {
    fn new(tag: &str) -> Place {
        let dir = scratch(&format!("f1616-{tag}")).join("proj");
        Project::create(&dir, tag, "test").unwrap();
        for f in ["cases", "meshes"] {
            std::fs::create_dir_all(dir.join(f)).unwrap();
        }
        assert_eq!(EXTENSION, "rcfdmesh");
        write_bar(&dir.join("meshes/bar.rcfdmesh"), NAMES);
        std::fs::write(dir.join("cases/bar.toml"), CASE).unwrap();
        let d = dir.display().to_string();
        let mut studio = Mcp::start(&["--project", &d, "--client", "studio", "--read-only", "--canvas"]);
        studio.request("tools/list", json!({}));
        let mut p = Place {
            dir,
            run: String::new(),
            _studio: studio,
        };
        let mut c = p.client();
        let r = ok(&c.call("start_run", json!({"case": "cases/bar.toml", "reason": "ADR 1699"})));
        p.run = r["run"].as_str().unwrap().to_string();
        let t0 = Instant::now();
        let end = loop {
            let w = ok(&c.call("wait_run", json!({"run": p.run, "timeout_s": 10})));
            if w["terminal"] == true || t0.elapsed() > Duration::from_secs(180) {
                break w;
            }
        };
        assert_eq!(end["state"], "finished", "{end}");
        p
    }

    fn client(&self) -> Mcp {
        let d = self.dir.display().to_string();
        Mcp::start(&["--project", &d, "--root", &d])
    }

    fn at(&self) -> PathBuf {
        self.dir.join("runs").join(&self.run)
    }

    fn stored(&self) -> Mesh {
        Reader::open(&self.at().join("fields")).unwrap().mesh_at(0).unwrap()
    }

    /// Writes the store of the run as it was written before F-1616: the same values on a mesh without names.
    fn before(&self) {
        let dir = self.at().join("fields");
        let mut r = Reader::open(&dir).unwrap();
        let of: Vec<_> = r.fields(0).unwrap().into_iter().map(|f| (f.name, f.unit)).collect();
        let values: Vec<Vec<f64>> = of.iter().map(|(n, _)| r.read_field(0, n).unwrap()).collect();
        drop(r);
        std::fs::remove_dir_all(&dir).unwrap();
        let solid = read_file(self.dir.join("meshes/bar.rcfdmesh")).unwrap().solid.unwrap();
        let mut w = Writer::create(&dir, &plain_mesh(&solid).unwrap(), WriteOptions::default()).unwrap();
        let mut s = w.snapshot(1, 0.0).unwrap();
        for ((name, unit), v) in of.iter().zip(&values) {
            s.field(name, unit, Location::Cell, v, Precision::F64).unwrap();
        }
        s.commit().unwrap();
        w.finish().unwrap();
        let names: Vec<String> = self.stored().patches().iter().map(|p| p.name.clone()).collect();
        assert_eq!(names, ["defaultFaces"]);
    }

    /// Changes `run.json` by `f`.
    fn record(&self, f: impl Fn(&mut Value)) {
        let p = self.at().join("run.json");
        let mut v: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        f(&mut v);
        std::fs::write(&p, v.to_string()).unwrap();
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.dir, &exe).shutdown(Duration::from_secs(10));
    }
}

fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(files(&p));
        } else {
            out.insert(p.clone(), std::fs::read(&p).unwrap());
        }
    }
    out
}

/// The outer faces of `m` whose centre is `on` the surface.
fn faces(m: &Mesh, on: On) -> Vec<usize> {
    (m.n_internal_faces()..m.n_faces())
        .filter(|&f| on(m.face_centres()[f]))
        .collect()
}

fn surface(patch: Option<&str>) -> Value {
    let mut o = json!({"show": "surface", "field": "von_mises"});
    if let Some(p) = patch {
        o["patch"] = json!(p);
    }
    o
}

/// The refusal of a surface that the run has not: the list, and the reason in words.
fn refusal(c: &mut Mcp, run: &str) -> (Value, String) {
    let scene = json!({"version": 1, "run": run, "objects": {"x": surface(Some("nowhere"))}});
    let r = c.call("open_window", json!({"window": "no", "scene": scene}));
    assert_eq!(r["isError"], true, "{r}");
    let e = &r["structuredContent"]["error"]["data"]["errors"][0];
    assert_eq!(e["key"], "scene.objects.x.patch", "{r}");
    (e["possible"].clone(), e["reason"].as_str().unwrap().to_string())
}

/// Opens a window with one object for each name but the rest, and gives what the Studio draws of them.
fn drawn(c: &mut Mcp, run: &str) -> Value {
    let objects: Value = [0, 1, 2, 4]
        .iter()
        .map(|&i| (WANT[i].0.to_string(), surface(Some(WANT[i].0))))
        .collect::<serde_json::Map<_, _>>()
        .into();
    let scene = json!({"version": 1, "run": run, "objects": objects});
    ok(&c.call("open_window", json!({"window": "bar", "scene": scene})));
    let all = ok(&c.call("list_windows", json!({})));
    let own = all["windows"].as_array().unwrap().iter().find(|w| w["name"] == "bar");
    own.unwrap()["draw"].clone()
}

fn check_drawn(draw: &Value, m: &Mesh, patches: bool) {
    for i in [0, 1, 2, 4] {
        let (name, on) = WANT[i];
        let (o, own) = (&draw[name], faces(m, on));
        assert_eq!(o["triangles"], own.len(), "{name}: {o}");
        for k in 0..3 {
            let x = own.iter().flat_map(|&f| m.face_points(f)).map(|&p| m.points()[p][k]);
            let (lo, hi) = x.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
            assert_eq!(o["box"]["min"][k], lo, "{name}");
            assert_eq!(o["box"]["max"][k], hi, "{name}");
        }
        // three are patches of a new store; what is no patch is made by the engine
        assert_eq!(o["patch_index"].is_number(), patches && i < 4, "{name}: {o}");
        assert_eq!(o["derive"]["kind"] == "patch", !(patches && i < 4), "{name}: {o}");
    }
}

/// The `_VALUE` of each corner of the first primitive of a GLB.
fn glb_values(glb: &[u8]) -> Vec<f32> {
    let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let v: Value = serde_json::from_slice(&glb[20..20 + n]).unwrap();
    let a = v["meshes"][0]["primitives"][0]["attributes"]["_VALUE"]
        .as_u64()
        .unwrap() as usize;
    let a = &v["accessors"][a];
    let view = &v["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
    let from = 28 + n + (view["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
    let count = a["count"].as_u64().unwrap() as usize;
    let bytes = glb[from..from + 4 * count].chunks_exact(4);
    bytes.map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

/// The report with the folder that its own path names replaced by a sign.
fn no_folder(bytes: &[u8], name: &str) -> String {
    let v: Value = serde_json::from_slice(bytes).unwrap();
    let own = v["outputs"]["report"].as_str().unwrap();
    let sign = serde_json::to_string(own.strip_suffix(name).unwrap()).unwrap();
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace(sign.trim_matches('"'), "<out>")
}

#[test]
fn s1_to_s4_s7_s8_a_new_run_has_the_names_of_its_mesh() {
    let p = Place::new("new");
    let mut c = p.client();
    let m = p.stored();
    let count: Vec<usize> = WANT.iter().map(|(_, on)| faces(&m, *on).len()).collect();
    assert_eq!(count, [8, 8, 16, 48, 24], "the faces found from the coordinates");
    // S1, S3: `inside` has no outer face and no name
    let (possible, why) = refusal(&mut c, &p.run);
    assert_eq!(possible, json!(WANT.map(|w| w.0)));
    assert!(!why.contains("no names"), "{why}");
    let rest = m.patch("defaultFaces").unwrap().faces().collect::<Vec<_>>();
    assert_eq!(rest, faces(&m, WANT[3].1), "S3");
    // S2
    check_drawn(&drawn(&mut c, &p.run), &m, true);
    // S4
    let store = p.at().join("fields");
    let args = json!({"kind": "patch", "patch": "upper_end", "field": "von_mises", "edges": true});
    let d = derive_dir(&store, &args).unwrap();
    let own = faces(&m, WANT[4].1);
    let mut sides: Vec<[usize; 2]> = Vec::new();
    for &f in &own {
        let q = m.face_points(f);
        sides.extend(
            (0..q.len())
                .map(|k| (q[k], q[(k + 1) % q.len()]))
                .map(|(a, b)| [a.min(b), a.max(b)]),
        );
    }
    sides.sort_unstable();
    sides.dedup();
    assert_eq!(d.summary["triangles"], own.len(), "S4");
    assert_eq!(d.summary["edges"], sides.len(), "S4");
    let stored = Reader::open(&store).unwrap().read_field(0, "von_mises").unwrap();
    let want: Vec<f32> = own.iter().flat_map(|&f| [stored[m.owner()[f]] as f32; 3]).collect();
    assert_eq!(glb_values(&d.glb), want, "S4");
    let args = json!({"run": p.run, "kind": "patch", "patch": "upper_end"});
    let tool = c.request("tools/call", json!({"name": "derive_picture", "arguments": args}));
    assert_eq!(tool["error"]["code"], -32602, "S4: {tool}");
    // S7
    let line = json!({"run": p.run, "field": "von_mises", "line": {"patch": "upper_end"}});
    let mean = ok(&c.call("sample_field", line));
    let area = mean["samples"][0]["area"].as_f64().unwrap();
    println!("S7: area {area} of 3");
    assert!((area - 3.0).abs() <= 3e-12, "S7: {mean}");
    let probe =
        json!({"window": "bar", "probe": "a", "field": "von_mises", "patch": "upper_end", "near": [1.9, 0.5, 0.2]});
    let a = ok(&c.call("place_probe", probe));
    let q: P = serde_json::from_value(a["point"].clone()).unwrap();
    assert!((WANT[4].1)(q), "S7: {a}");
    // S8
    let own = p.dir.join("own");
    let rcfd = binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd)
        .arg("solid")
        .arg(p.dir.join("cases/bar.toml"))
        .arg("--out")
        .arg(&own)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let (want, got) = (files(&own), files(&p.at().join("output")));
    let mut kinds = Vec::new();
    for (path, bytes) in &want {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let run = &got[&p.at().join("output").join(&name)];
        if name.ends_with(".json") {
            assert_eq!(no_folder(bytes, &name), no_folder(run, &name), "S8 {name}");
        } else {
            assert!(bytes == run, "S8 {name}");
        }
        kinds.push(name.rsplit('.').next().unwrap().to_string());
    }
    kinds.sort();
    assert_eq!(kinds, ["json", "vtu"], "S8");
}

#[test]
fn s5_a_run_that_is_there_already_gains_the_names() {
    let p = Place::new("before");
    p.before();
    let kept = files(&p.at());
    let mut c = p.client();
    let (possible, _) = refusal(&mut c, &p.run);
    let mut names: Vec<String> = serde_json::from_value(possible).unwrap();
    names.sort();
    let mut want = WANT.map(|w| w.0);
    want.sort_unstable();
    assert_eq!(names, want);
    let m = p.stored();
    check_drawn(&drawn(&mut c, &p.run), &m, false);
    let args = json!({"kind": "patch", "patch": "load", "field": "von_mises"});
    let d = derive_dir(&p.at().join("fields"), &args).unwrap();
    assert_eq!(d.summary["triangles"], faces(&m, WANT[1].1).len());
    assert!(files(&p.at()) == kept, "a file of the run has changed");
}

#[test]
fn s6_no_name_is_guessed() {
    let p = Place::new("guess");
    p.before();
    let mesh = p.dir.join("meshes/bar.rcfdmesh");
    let (bytes, record) = (
        std::fs::read(&mesh).unwrap(),
        std::fs::read(p.at().join("run.json")).unwrap(),
    );
    let nameless = |what: &str, says: &str| {
        // the second look is of the same server, which has the mesh
        let mut c = p.client();
        for _ in 0..2 {
            let (possible, why) = refusal(&mut c, &p.run);
            println!("S6 {what}: {why}");
            assert_eq!(possible, json!(["defaultFaces"]), "{what}");
            assert!(why.contains("have no names") && why.contains(says), "{what}: {why}");
        }
        let scene = json!({"version": 1, "run": p.run, "objects": {"all": surface(None)}});
        ok(&c.call("open_window", json!({"window": "all", "scene": scene})));
    };
    // the same shape with two names exchanged: only the hash tells it from the mesh of the run
    write_bar(&mesh, ["load", "clamp", "top", "upper_end"]);
    nameless("changed", "has changed since the run");
    // another look when the file is as it was
    let mut c = p.client();
    refusal(&mut c, &p.run);
    std::fs::remove_file(&mesh).unwrap();
    assert!(refusal(&mut c, &p.run).1.contains("is gone"));
    std::fs::write(&mesh, &bytes).unwrap();
    assert_eq!(refusal(&mut c, &p.run).0.as_array().unwrap().len(), WANT.len());

    std::fs::remove_file(&mesh).unwrap();
    nameless("removed", "is gone");
    std::fs::write(&mesh, &bytes).unwrap();
    p.record(|v| {
        v.as_object_mut().unwrap().remove("mesh_hash");
    });
    nameless("no hash", "no hash of its mesh file was recorded");
    std::fs::write(p.at().join("run.json"), &record).unwrap();
    // the same bytes, with their right hash, beside the project
    let beside = p.dir.parent().unwrap().join("bar.rcfdmesh");
    std::fs::write(&beside, &bytes).unwrap();
    for outside in ["../bar.rcfdmesh".to_string(), beside.display().to_string()] {
        p.record(|v| v["mesh"] = json!(outside));
        nameless("outside", "does not lie inside the project");
    }
}
