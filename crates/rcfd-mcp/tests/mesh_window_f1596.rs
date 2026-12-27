//! ADR 1681 (F-1596), checks M1 to M7, M10 and M14 to M18, and the engine's half of M8: a window that shows a mesh, its
//! making and then a run on it, through the `rcfd-mcp` and `rcfd` binaries. The numbers of the box of 4 x 3 x 2 cells are
//! counted by hand in the registration; those of the recorded Gmsh files (`data/gmsh_box_f1596`) are counted here from
//! their text.

mod common;

use common::{ok, Mcp};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_post::picture::{read_primitives, Attribute, Primitive};
use rcfd_tsstore::{Location, Precision, Reader, WriteOptions, Writer};
use rcfd_workspace::meshes::{cell_measure, MEASURES};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PATCHES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
const BOX: &str = "[mesh]\ngenerator = \"box_3d\"\nnx = 4\nny = 3\nnz = 2\nlx = 0.4\nly = 0.3\nlz = 0.2\n[physics]\nnu = 0.1\n[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"fixed\"\n[boundaries.zmax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 5\n";

struct Proj {
    dir: PathBuf,
    c: Mcp,
    _studio: Mcp,
}

fn d(p: &Path) -> String {
    p.display().to_string()
}

fn proj_with(tag: &str, more: &[&str]) -> Proj {
    let dir = common::project(&format!("f1596-{tag}"));
    std::fs::write(dir.join("cases/box.toml"), BOX).unwrap();
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    let at = d(&dir);
    let mut args = vec!["--project", at.as_str()];
    args.extend(more);
    Proj {
        c: Mcp::start(&args),
        dir,
        _studio: studio,
    }
}

fn proj(tag: &str) -> Proj {
    proj_with(tag, &[])
}

impl Proj {
    fn build(&mut self, name: &str) -> Value {
        let params = json!({"nx": 4, "ny": 3, "nz": 2, "lx": 0.4, "ly": 0.3, "lz": 0.2});
        self.c.call(
            "build_mesh",
            json!({"name": name, "family": "box_3d", "params": params}),
        )
    }

    fn open(&mut self, name: &str, scene: Value) -> Value {
        ok(&self.c.call("open_window", json!({"window": name, "scene": scene})))
    }

    fn window(&mut self, name: &str) -> Value {
        let l = ok(&self.c.call("list_windows", json!({})));
        let w = l["windows"].as_array().unwrap().iter().find(|w| w["name"] == name);
        w.unwrap_or_else(|| panic!("no window {name}: {l}")).clone()
    }

    fn making(&self, mesh: &str, args: &[&str]) -> (i32, Value) {
        let dir = d(&self.dir);
        let mut all = vec!["project", "mesh-making", dir.as_str(), mesh];
        all.extend(args);
        cli(&all)
    }

    fn making_ok(&self, mesh: &str, args: &[&str]) -> Value {
        let (code, v) = self.making(mesh, args);
        assert_eq!(code, 0, "{args:?}: {v}");
        v
    }

    /// Every file but those of the engine's own folder and the journal, with its bytes.
    fn files(&self, all: bool) -> Vec<(String, Vec<u8>)> {
        fn walk(root: &Path, at: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for e in std::fs::read_dir(at).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(root, &p, out);
                } else {
                    let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                    out.push((rel, std::fs::read(&p).unwrap_or_default()));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.dir, &self.dir, &mut out);
        out.retain(|(n, _)| all || !(n.starts_with(".rcfd/making/") || n.starts_with(".rcfd/scenes/")));
        out.retain(|(n, _)| !n.contains("/locks/") && !n.contains("canvas"));
        out.sort();
        out
    }
}

fn cli(args: &[&str]) -> (i32, Value) {
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd).args(args).output().unwrap();
    let code = o.status.code().unwrap();
    let text = String::from_utf8(if code == 0 { o.stdout } else { o.stderr }).unwrap();
    (code, serde_json::from_str(text.trim()).unwrap_or(json!(text)))
}

/// The picture `rcfd post derive` makes of the store `dir`.
fn picture(dir: &Path, args: &[&str]) -> (Value, Vec<Primitive>) {
    let out = dir
        .parent()
        .unwrap()
        .join(format!("picture-{}.glb", args.join("").replace("--", "-")));
    let (store, file) = (d(dir), d(&out));
    let mut all = vec!["post", "derive", store.as_str(), "--out", file.as_str()];
    all.extend(args);
    let (code, v) = cli(&all);
    assert_eq!(code, 0, "{args:?}: {v}");
    let glb = std::fs::read(&out).unwrap();
    std::fs::remove_file(&out).unwrap();
    (v, read_primitives(&glb).unwrap().1)
}

fn surface() -> Value {
    json!({"body": {"show": "surface"}})
}

fn both() -> Value {
    json!({"body": {"show": "surface"}, "cells": {"show": "cut", "axis": "x", "at": 0.05}})
}

fn on(mesh: &str, objects: Value) -> Value {
    json!({"version": 1, "mesh": mesh, "objects": objects})
}

fn error(r: &Value) -> Value {
    assert_eq!(r["isError"], true, "{r}");
    r["structuredContent"]["error"].clone()
}

fn says(w: &Value) -> String {
    let all = |v: &Value| -> Vec<String> {
        let a = v.as_array().cloned().unwrap_or_default();
        a.iter().filter_map(|s| s.as_str().map(String::from)).collect()
    };
    all(&w["mesh"]["says"]).join(" | ")
}

fn stage<'a>(w: &'a Value, name: &str) -> &'a Value {
    let s = w["mesh"]["stages"]
        .as_array()
        .unwrap_or_else(|| panic!("no stages: {w}"));
    s.iter().find(|s| s["stage"] == name).unwrap()
}

fn positions(p: &Primitive) -> &[f32] {
    match &p.attributes["POSITION"] {
        Attribute::F32(v, 3) => v,
        other => panic!("no positions: {other:?}"),
    }
}

/// The ends of the lines of a picture, in bits, each line with its smaller end first.
fn lines(p: &[Primitive]) -> Vec<[[u32; 3]; 2]> {
    let mut all = Vec::new();
    for l in p.iter().filter(|p| p.mode == 1) {
        let v = positions(l);
        for s in v.chunks_exact(6) {
            let end = |k: usize| [0, 1, 2].map(|i| (s[3 * k + i] + 0.0).to_bits());
            let (a, b) = (end(0), end(1));
            all.push(if a <= b { [a, b] } else { [b, a] });
        }
    }
    all
}

/// The sides of the faces in `faces`, as a set, from the mesh itself.
fn sides(m: &Mesh, faces: impl Iterator<Item = usize>) -> BTreeSet<[[u32; 3]; 2]> {
    let bits = |i: usize| m.points()[i].map(|x| (x as f32 + 0.0).to_bits());
    let mut all = BTreeSet::new();
    for f in faces {
        let q = m.face_points(f);
        for k in 0..q.len() {
            let (a, b) = (bits(q[k]), bits(q[(k + 1) % q.len()]));
            all.insert(if a <= b { [a, b] } else { [b, a] });
        }
    }
    all
}

/// A run of `case` with one snapshot on `mesh`, made as the run service records it.
fn run(p: &Proj, case: &str, file: Option<&str>, mesh: &Mesh, fields: &[&str]) -> String {
    let project = rcfd_project::Project::open(&p.dir).unwrap();
    let id = project.create_run(case, file, "test", json!({})).unwrap().id;
    let mut w = Writer::create(
        &p.dir.join("runs").join(&id).join("fields"),
        mesh,
        WriteOptions::default(),
    )
    .unwrap();
    let mut s = w.snapshot(1, 0.0).unwrap();
    for f in fields {
        let v: Vec<f64> = mesh.cell_centres().iter().map(|c| 1.0 + c[0]).collect();
        let unit = if *f == "p" { "Pa" } else { "m/s" };
        s.field(f, unit, Location::Cell, &v, Precision::F64).unwrap();
    }
    s.commit().unwrap();
    w.finish().unwrap();
    id
}

#[test]
fn m1_a_mesh_file_and_a_case_are_shown_by_patch() {
    let mut p = proj("m1");
    ok(&p.build("box"));
    for (name, mesh) in [("file", "meshes/box.rcfdmesh"), ("case", "cases/box.toml")] {
        let a = p.open(name, on(mesh, surface()));
        assert_eq!(a["mesh"]["showing"], "mesh", "{a}");
        let w = p.window(name);
        let b = &w["draw"]["body"];
        eprintln!(
            "M1 {name}: {} triangles, {} edges, patches {}",
            b["triangles"], b["edges"], b["patches"]
        );
        assert_eq!(b["triangles"], 104);
        assert_eq!(b["edges"], 104);
        assert_eq!(b["field"], "patch");
        let got: BTreeSet<&str> = b["patches"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(got, BTreeSet::from(PATCHES));
        assert_eq!(b["box"], json!({"min": [0.0, 0.0, 0.0], "max": [0.4, 0.3, 0.2]}));
        assert!(b.get("run").is_none(), "{b}");
        assert!(w["view"]["eye"].is_array(), "{w}");
    }
}

#[test]
fn m2_a_cut_of_a_mesh_shows_whole_cells() {
    let mut p = proj("m2");
    ok(&p.build("box"));
    let cut = |at: f64| json!({"cells": {"show": "cut", "axis": "x", "at": at}});
    // through the middle of the first layer of 3 x 2 cells, and between the second and the third
    for (name, at, cells, lo, hi) in [("middle", 0.05, 6, 0.0, 0.1), ("between", 0.2, 12, 0.1, 0.3)] {
        p.open(name, on("meshes/box.rcfdmesh", cut(at)));
        let w = p.window(name);
        let c = &w["draw"]["cells"];
        eprintln!("M2 at {at}: {} cells, box {}", c["cells"], c["box"]);
        assert_eq!(c["cells"], cells, "{c}");
        assert_eq!(c["field"], "non_orthogonality");
        for (side, x) in [("min", lo), ("max", hi)] {
            assert_eq!(c["box"][side][0].as_f64().unwrap() as f32, x as f32, "{c}");
        }
    }
}

#[test]
fn m3_edges_are_the_sides_of_the_faces_each_once_and_no_diagonal() {
    let mut p = proj("m3");
    ok(&p.build("box"));
    p.open("a", on("meshes/box.rcfdmesh", both()));
    let w = p.window("a");
    let store = p
        .dir
        .join(".rcfd/scenes")
        .join(w["draw"]["body"]["mesh"].as_str().unwrap());
    let m = Reader::open(&store).unwrap().mesh_at(0).unwrap();
    let (_, all) = picture(&store, &["--kind", "edges"]);
    let got = lines(&all);
    eprintln!("M3: {} edges of the surface", got.len());
    assert_eq!(got.len(), 104);
    assert_eq!(BTreeSet::from_iter(got), sides(&m, m.n_internal_faces()..m.n_faces()));
    // one patch: 3 x 2 faces have 17 sides
    let (_, one) = picture(&store, &["--kind", "edges", "--patch", "xmin"]);
    assert_eq!(lines(&one).len(), 17);
    let args = [
        "--kind", "slice", "--field", "skewness", "--axis", "x", "--at", "0.05", "--whole", "--edges",
    ];
    let (v, cut) = picture(&store, &args);
    // the whole cells of the first layer, 1 x 3 x 2: 2 (3 + 2 + 6) = 22 faces outside, a closed surface of 44 sides
    assert_eq!(lines(&cut).len(), 44, "{v}");
    assert_eq!(v["edges"], 44);
    assert_eq!(w["draw"]["cells"]["edges"], 44);
}

#[test]
fn m4_the_edges_of_a_run_are_those_of_the_mesh_of_the_time() {
    let mut p = proj("m4");
    let still = box_mesh([4, 3, 2], [0.4, 0.3, 0.2], [Grading::Uniform; 3]).unwrap();
    let rest = run(&p, "cases/box.toml", None, &still, &["p"]);
    let moving = {
        let project = rcfd_project::Project::open(&p.dir).unwrap();
        project
            .create_run("cases/box.toml", None, "test", json!({}))
            .unwrap()
            .id
    };
    let at = p.dir.join("runs").join(&moving).join("fields");
    let time = |i: usize| box_mesh([4, 3, 2], [0.4 - 0.05 * i as f64, 0.3, 0.2], [Grading::Uniform; 3]).unwrap();
    let mut w = Writer::create_moving(&at, &time(0), WriteOptions::default()).unwrap();
    for i in 0..3 {
        let m = time(i);
        let mut s = w.snapshot(i as u64, 0.1 * i as f64).unwrap();
        s.mesh(&m).unwrap();
        s.field("p", "Pa", Location::Cell, &vec![1.0; m.n_cells()], Precision::F64)
            .unwrap();
        s.commit().unwrap();
    }
    w.finish().unwrap();
    let fields = |r: &str| p.dir.join("runs").join(r).join("fields");
    for (r, i, m) in [
        (&rest, 0, still.clone()),
        (&moving, 0, time(0)),
        (&moving, 1, time(1)),
        (&moving, 2, time(2)),
    ] {
        let n = i.to_string();
        let (_, g) = picture(&fields(r), &["--kind", "edges", "--snapshot", &n]);
        let got = lines(&g);
        assert_eq!(got.len(), 104, "{r} at {i}");
        assert_eq!(
            BTreeSet::from_iter(got),
            sides(&m, m.n_internal_faces()..m.n_faces()),
            "{r} at {i}"
        );
        // the section: every end is on the plane, and there are lines for 4 x 2 cells
        let args = [
            "--kind",
            "slice",
            "--field",
            "p",
            "--axis",
            "y",
            "--at",
            "0.15",
            "--edges",
            "--snapshot",
            &n,
        ];
        let (v, g) = picture(&fields(r), &args);
        let l = lines(&g);
        assert_eq!(v["edges"].as_u64(), Some(l.len() as u64));
        assert!(!l.is_empty());
        assert!(
            l.iter().flatten().all(|e| f32::from_bits(e[1]) == 0.15f32),
            "{r} at {i}"
        );
    }
    // in a window: only where they are asked for
    let scene = json!({"version": 1, "run": rest, "objects": {
        "with": {"show": "surface", "field": "p", "edges": true}, "without": {"show": "surface", "field": "p"}}});
    p.open("run", scene);
    let w = p.window("run");
    assert_eq!(w["draw"]["with"]["edges"], 104);
    assert!(w["draw"]["without"].get("edges").is_none(), "{w}");
    assert!(w.get("mesh").is_none() && w.get("since").is_none(), "{w}");
}

#[test]
fn m5_the_measures_are_those_of_the_mesh_checks() {
    let mut p = proj("m5");
    common_gmsh(&p, "imports/box.msh");
    ok(&p.c.call("import_mesh", json!({"path": "imports/box.msh"})));
    for field in MEASURES {
        p.open(
            "one",
            on("meshes/box.msh", json!({"body": {"show": "surface", "field": field}})),
        );
        let w = p.window("one");
        let b = &w["draw"]["body"];
        let mut r = Reader::open(&p.dir.join(".rcfd/scenes").join(b["mesh"].as_str().unwrap())).unwrap();
        let m = r.mesh_at(0).unwrap();
        let want = cell_measure(&m, field).unwrap();
        let got = r.read_field(0, field).unwrap();
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(&want), "{field}");
        let own = (m.n_internal_faces()..m.n_faces()).map(|f| want[m.owner()[f]]);
        let hi = own.fold(f64::NEG_INFINITY, f64::max);
        // written and read as a decimal number
        let got = b["range"][1].as_f64().unwrap();
        assert!((got - hi).abs() <= 4.0 * f64::EPSILON * hi, "{field}: {got} for {hi}");
    }
}

/// The recorded mesh of Gmsh, as `path` of the project.
fn common_gmsh(p: &Proj, path: &str) {
    let to = p.dir.join(path);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    let name = if path.ends_with(".stl") {
        "surface.stl"
    } else {
        "box.msh"
    };
    std::fs::copy(recorded(name), to).unwrap();
}

fn recorded(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/gmsh_box_f1596")
        .join(name)
}

#[test]
fn m6_each_stage_says_what_is_known_and_no_more() {
    let mut p = proj("m6");
    let a = p.open("w", on("meshes/fan.msh", both()));
    assert_eq!(a["mesh"]["showing"], "waiting", "{a}");
    assert_eq!(a["view"], json!({}));
    let w = p.window("w");
    assert_eq!(w["draw"], json!({}));
    assert!(
        says(&w).contains("waits for meshes/fan.msh: it is not there yet"),
        "{w}"
    );

    p.making_ok("fan.msh", &["--stage", "surface", "--state", "now", "--tool", "gmsh"]);
    let w = p.window("w");
    assert_eq!(w["mesh"]["showing"], "waiting");
    assert_eq!(
        stage(&w, "surface")["says"],
        "surface: now",
        "a number that is not known: {w}"
    );
    assert_eq!(stage(&w, "inside")["says"], "inside: waiting");
    assert_eq!(w["mesh"]["making"]["tool"], "gmsh");

    common_gmsh(&p, "imports/surface.stl");
    let args = [
        "--stage",
        "surface",
        "--state",
        "done",
        "--surface",
        "imports/surface.stl",
    ];
    p.making_ok("fan.msh", &args);
    p.making_ok("fan.msh", &["--stage", "inside", "--state", "now"]);
    let w = p.window("w");
    assert_eq!(w["mesh"]["showing"], "surface");
    assert_eq!(
        w["draw"].as_object().unwrap().keys().collect::<Vec<_>>(),
        ["body"],
        "{w}"
    );
    assert!(says(&w).contains("no picture of this stage"), "{w}");
    assert!(says(&w).contains("cells: a cut waits for the mesh"), "{w}");
    // planted fault 2: a stage that has not ended is not done and has no number
    assert_eq!(stage(&w, "inside")["state"], "now", "{w}");
    assert_eq!(stage(&w, "inside")["says"], "inside: now", "{w}");
    let view = w["view"].clone();
    assert!(view["eye"].is_array(), "{w}");

    p.making_ok(
        "fan.msh",
        &[
            "--stage", "inside", "--state", "done", "--cells", "1200", "--points", "400",
        ],
    );
    p.making_ok("fan.msh", &["--end", "done"]);
    let w = p.window("w");
    let inside = stage(&w, "inside")["says"].as_str().unwrap().to_string();
    assert!(inside.starts_with("inside: done, 1200 cells, 400 points"), "{inside}");
    assert_eq!(stage(&w, "layers")["state"], "not made");
    assert_eq!(stage(&w, "quality")["state"], "not made");
    assert!(says(&w).contains("made; not imported yet"), "{w}");
    assert_eq!(w["mesh"]["showing"], "surface");
    assert_eq!(w["view"], view, "the camera stays");

    // a build by the engine itself, with a window that waits for it
    p.open("own", on("meshes/own.rcfdmesh", surface()));
    ok(&p.build("own"));
    let w = p.window("own");
    assert_eq!(w["mesh"]["showing"], "mesh");
    for (s, state) in [
        ("surface", "not made"),
        ("inside", "done"),
        ("layers", "not made"),
        ("quality", "done"),
    ] {
        assert_eq!(stage(&w, s)["state"], state, "{s}: {w}");
    }
    assert!(
        stage(&w, "inside")["says"]
            .as_str()
            .unwrap()
            .contains("24 cells, 60 points"),
        "{w}"
    );
    assert!(
        stage(&w, "quality")["says"]
            .as_str()
            .unwrap()
            .contains("0 faces over 70 degrees"),
        "{w}"
    );
    // nobody looks at this one, so its quality is not worked out
    ok(&p.build("unseen"));
    let r: Value =
        serde_json::from_slice(&std::fs::read(p.dir.join(".rcfd/making/unseen.rcfdmesh.json")).unwrap()).unwrap();
    assert_eq!(r["stages"]["quality"]["state"], "not made", "{r}");
}

#[test]
fn m7_a_refused_build_says_so_and_without_windows_nothing_is_written() {
    let mut p = proj("m7");
    ok(&p.build("quiet"));
    assert!(!p.dir.join(".rcfd/making").exists());
    p.open("w", on("meshes/bad.rcfdmesh", surface()));
    let r = p.c.call(
        "build_mesh",
        json!({"name": "bad", "family": "box_3d", "params": {"nx": -1}}),
    );
    let refusal = error(&r)["message"].as_str().unwrap().to_string();
    let w = p.window("w");
    assert_eq!(w["mesh"]["showing"], "waiting");
    assert_eq!(w["mesh"]["making"]["state"], "failed", "{w}");
    assert!(says(&w).contains("failed"), "{w}");
    let reason = w["mesh"]["making"]["reason"].as_str().unwrap();
    assert!(refusal.replace('\n', " ").starts_with(reason), "{reason} / {refusal}");
    assert_eq!(stage(&w, "inside")["state"], "failed");
    assert!(!p.dir.join("meshes/bad.rcfdmesh").exists());
}

#[test]
fn m8_one_window_goes_from_waiting_to_the_mesh_and_on_to_the_run() {
    let mut p = proj("m8");
    // a run from before the window was opened is not taken up
    let still = box_mesh([4, 3, 2], [0.4, 0.3, 0.2], [Grading::Uniform; 3]).unwrap();
    run(&p, "cases/box.toml", None, &still, &["p", "ux", "uy"]);
    std::thread::sleep(std::time::Duration::from_millis(20));
    p.open("flow", on("meshes/box.rcfdmesh", both()));
    p.open(
        "stay",
        json!({"version": 1, "mesh": "meshes/box.rcfdmesh", "follow": false, "objects": surface()}),
    );
    p.open("case", on("cases/box.toml", surface()));
    let file = |p: &Proj| std::fs::read(p.dir.join(".rcfd/windows/flow.json")).unwrap();
    let before = file(&p);
    assert_eq!(p.window("flow")["mesh"]["showing"], "waiting");
    ok(&p.build("box"));
    let w = p.window("flow");
    assert_eq!(w["mesh"]["showing"], "mesh");
    let view = w["view"].clone();
    assert!(view["eye"].is_array());

    // a run on the file that has stored nothing yet
    let project = rcfd_project::Project::open(&p.dir).unwrap();
    let empty = project
        .create_run("cases/cavity.toml", Some("meshes/box.rcfdmesh"), "test", json!({}))
        .unwrap()
        .id;
    let w = p.window("flow");
    assert_eq!(w["mesh"]["showing"], "mesh");
    assert!(
        says(&w).contains(&format!("run {empty} has stored no picture yet")),
        "{w}"
    );

    let id = run(
        &p,
        "cases/cavity.toml",
        Some("meshes/box.rcfdmesh"),
        &still,
        &["p", "ux", "uy"],
    );
    let w = p.window("flow");
    assert_eq!(w["mesh"]["showing"], "run", "{w}");
    assert_eq!(w["mesh"]["run"], id);
    assert_eq!(w["draw"]["body"]["field"], "p");
    assert_eq!(w["draw"]["cells"]["field"], "speed");
    assert_eq!(w["draw"]["body"]["edges"], 104, "the edges stay");
    assert!(
        w["draw"]["cells"]["derive"].get("whole").is_none(),
        "a run is cut through: {w}"
    );
    assert!(
        says(&w).contains("body by p in place of patch, cells by speed in place of non_orthogonality"),
        "{w}"
    );
    assert_eq!(w["view"], view, "the camera stays");
    assert_eq!(file(&p), before, "what comes into being changes no file");
    assert_eq!(p.window("stay")["mesh"]["showing"], "mesh");
    // that run is of another case
    assert_eq!(p.window("case")["mesh"]["showing"], "mesh");
    let id = run(&p, "cases/box.toml", None, &still, &["T"]);
    let w = p.window("case");
    assert_eq!(w["mesh"]["run"], id, "{w}");
    assert_eq!(w["draw"]["body"]["field"], "T");

    // the clock and a place are those of the run
    let a = ok(&p
        .c
        .call("seek", json!({"window": "flow", "to": {"at": [0.05, 0.05, 0.05]}})));
    assert!(a["place"]["cell"].is_u64(), "{a}");
    let e = error(&p.c.call(
        "place_probe",
        json!({"window": "flow", "probe": "a", "field": "p", "at": [0.05, 0.05, 0.05]}),
    ));
    let m = e["message"].as_str().unwrap();
    assert!(
        m.contains("shows the mesh") && m.contains("open a window with run"),
        "{m}"
    );

    // a run without the patch the scene asks for leaves the mesh
    let patch = json!({"body": {"show": "surface", "patch": "xmin"}});
    p.open("case", on("cases/box.toml", patch));
    let other = {
        let mut t = still.topology().clone();
        for q in &mut t.patches {
            q.name = format!("other_{}", q.name);
        }
        run(&p, "cases/box.toml", None, &Mesh::from_topology(t).unwrap(), &["p"])
    };
    let w = p.window("case");
    assert_eq!(w["mesh"]["showing"], "mesh", "{w}");
    assert!(
        says(&w).contains(&format!("run {other} cannot be shown in its place")),
        "{w}"
    );
}

#[test]
fn m10_a_wrong_scene_is_refused_at_its_key_and_writes_nothing() {
    let mut p = proj_with("m10", &["--max-cells", "20"]);
    ok(&p.c.call(
        "build_mesh",
        json!({"name": "small", "family": "box_3d", "params": {"nx": 2, "ny": 2, "nz": 2}}),
    ));
    let before = p.files(true);
    let small = "meshes/small.rcfdmesh";
    let object = |o: Value| on(small, json!({"a": o}));
    for (scene, key) in [
        (
            json!({"version": 1, "mesh": small, "run": "r-x", "objects": surface()}),
            "scene.mesh",
        ),
        (on("../outside.msh", surface()), "scene.mesh"),
        (on("meshes/../../x.msh", surface()), "scene.mesh"),
        (on("meshes/CON.msh", surface()), "scene.mesh"),
        (on("notes/x.md", surface()), "scene.mesh"),
        (on("cases/none.toml", surface()), "scene.mesh"),
        (on("cases/box.toml", surface()), "scene.mesh"),
        (json!({"version": 1, "mesh": 7, "objects": surface()}), "scene.mesh"),
        (
            json!({"version": 1, "mesh": small, "follow": 1, "objects": surface()}),
            "scene.follow",
        ),
        (
            object(json!({"show": "iso", "of": "p", "level": 1})),
            "scene.objects.a.show",
        ),
        (object(json!({"show": "streamlines"})), "scene.objects.a.show"),
        (
            object(json!({"show": "surface", "field": "p"})),
            "scene.objects.a.field",
        ),
        (
            object(json!({"show": "cut", "axis": "x", "at": 0.5, "field": "patch"})),
            "scene.objects.a.field",
        ),
        (
            object(json!({"show": "cut", "axis": "x", "at": 9.0})),
            "scene.objects.a.at",
        ),
        (
            object(json!({"show": "surface", "patch": "nose"})),
            "scene.objects.a.patch",
        ),
        (
            object(json!({"show": "surface", "edges": "yes"})),
            "scene.objects.a.edges",
        ),
        (
            object(json!({"show": "surface", "range": [0, 1]})),
            "scene.objects.a.range",
        ),
        (object(json!({"show": "surface", "run": "r-x"})), "scene.objects.a.run"),
    ] {
        let e = error(&p.c.call("open_window", json!({"window": "w", "scene": scene})));
        assert_eq!(e["data"]["errors"][0]["key"], key, "{scene}: {e}");
    }
    let limit = error(&p.c.call(
        "open_window",
        json!({"window": "w", "scene": on("cases/box.toml", surface())}),
    ));
    assert!(
        limit["message"]
            .as_str()
            .unwrap()
            .contains("mesh has 24 cells, limit is 20"),
        "{limit}"
    );
    // a store of the good mesh may have been made; nothing else
    let after: Vec<_> = p
        .files(true)
        .into_iter()
        .filter(|f| !f.0.starts_with(".rcfd/scenes/"))
        .collect();
    assert_eq!(after, before, "a refused scene writes nothing");

    // what a changed window file claims is not believed
    p.open("w", on(small, surface()));
    let at = p.dir.join(".rcfd/windows/w.json");
    let mut f: Value = serde_json::from_slice(&std::fs::read(&at).unwrap()).unwrap();
    let hash = f["draw"]["body"]["mesh"].clone();
    f["draw"]["body"]["mesh"] = json!("../../../secret");
    std::fs::write(&at, f.to_string()).unwrap();
    assert_eq!(p.window("w")["draw"]["body"]["mesh"], hash);
}

/// Triangles by region of the recorded surface, counted in its text.
fn regions() -> Vec<(String, usize)> {
    let text = std::fs::read_to_string(recorded("surface.stl")).unwrap();
    let mut all = Vec::new();
    for l in text.lines() {
        if let Some(n) = l.strip_prefix("solid ") {
            all.push((n.trim().to_string(), 0));
        } else if l.trim_start().starts_with("facet ") {
            all.last_mut().unwrap().1 += 1;
        }
    }
    all
}

/// Every folder and file of `.rcfd/scenes` with the time it was changed.
fn scenes(p: &Proj) -> Vec<(PathBuf, std::time::SystemTime)> {
    let mut out = Vec::new();
    let mut at = vec![p.dir.join(".rcfd/scenes")];
    while let Some(d) = at.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                at.push(e.path());
            }
            out.push((e.path(), e.metadata().unwrap().modified().unwrap()));
        }
    }
    out.sort();
    out
}

fn listed(c: &mut Mcp, name: &str) -> Value {
    let l = ok(&c.call("list_windows", json!({})));
    let w = l["windows"].as_array().unwrap().iter().find(|w| w["name"] == name);
    w.unwrap().clone()
}

#[test]
fn m17_a_read_only_server_makes_no_picture_and_says_so() {
    let mut p = proj("m17");
    p.open("a", on("meshes/hand.rcfdmesh", both()));
    // the files of two meshes, not made for the window
    for (name, nx) in [("one", 4), ("two", 5)] {
        let params = json!({"nx": nx, "ny": 3, "nz": 2, "lx": 0.4, "ly": 0.3, "lz": 0.2});
        let r = p.c.call(
            "build_mesh",
            json!({"name": name, "family": "box_3d", "params": params}),
        );
        ok(&r);
    }
    assert!(scenes(&p).is_empty(), "no window shows these");
    let file = |n: &str| p.dir.join(format!("meshes/{n}.rcfdmesh"));
    let (one, two, hand) = (file("one"), file("two"), file("hand"));
    for (from, faces) in [(&one, 52), (&two, 62)] {
        std::fs::copy(from, &hand).unwrap();
        let before = (p.files(true), scenes(&p));
        let w = listed(&mut p._studio, "a");
        let w2 = listed(&mut p._studio, "a");
        for w in [&w, &w2] {
            assert_eq!(w["mesh"]["showing"], "waiting", "{w}");
            assert_eq!(w["draw"], json!({}), "{w}");
            assert!(says(w).contains("this server only reads the project"), "{w}");
        }
        assert_eq!((p.files(true), scenes(&p)), before, "a read writes nothing");
        // any write of the other server makes it
        ok(&p.c.call(
            "change_scene",
            json!({"window": "a", "place": if faces == 52 { "top-left" } else { "top-right" }}),
        ));
        let w = listed(&mut p._studio, "a");
        assert_eq!(w["mesh"]["showing"], "mesh", "{w}");
        assert_eq!(w["draw"]["body"]["triangles"], 2 * faces, "{w}");
        assert!(!says(&w).contains("only reads"), "{w}");
    }
    // a build for the window: the reader shows it with no call between
    p.open("b", on("meshes/box.rcfdmesh", surface()));
    ok(&p.build("box"));
    let w = listed(&mut p._studio, "b");
    assert_eq!(w["mesh"]["showing"], "mesh", "{w}");
    // more pictures than are kept: the reader removes none
    for i in 0..12 {
        std::fs::create_dir_all(p.dir.join(format!(".rcfd/scenes/{i:016x}"))).unwrap();
    }
    let before = scenes(&p);
    listed(&mut p._studio, "a");
    assert_eq!(scenes(&p), before);
}

#[test]
fn m18_a_chart_and_a_mesh_are_not_in_one_scene() {
    let mut p = proj("m18");
    let before = p.files(true);
    let scene = json!({"version": 1, "mesh": "cases/box.toml", "chart": {"of": "progress", "run": "r-none"}});
    let r = p.c.call("open_window", json!({"window": "a", "scene": scene}));
    let e = r.to_string();
    assert!(e.contains("scene.mesh"), "{e}");
    assert_eq!(p.files(true), before);
}

#[test]
fn m14_a_script_with_gmsh_shows_its_surface_and_then_its_mesh_in_one_window() {
    let mut p = proj("m14");
    let of = regions();
    let n: usize = of.iter().map(|r| r.1).sum();
    assert_eq!(
        of.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
        ["inlet", "outlet", "walls"]
    );
    p.open("w", on("meshes/box.msh", surface()));
    common_gmsh(&p, "imports/surface.stl");
    let args = [
        "--stage",
        "surface",
        "--state",
        "done",
        "--surface",
        "imports/surface.stl",
        "--tool",
        "gmsh 5",
    ];
    p.making_ok("box.msh", &args);
    p.making_ok("box.msh", &["--stage", "inside", "--state", "now"]);
    let w = p.window("w");
    let b = &w["draw"]["body"];
    eprintln!(
        "M14: {} triangles, {} edges, {}",
        b["triangles"], b["edges"], b["patches"]
    );
    assert_eq!(w["mesh"]["showing"], "surface");
    assert_eq!(b["patches"], json!(["inlet", "outlet", "walls"]));
    assert_eq!(b["triangles"], n);
    assert_eq!(b["edges"], 3 * n / 2, "three sides for two triangles");
    // the picture the Studio reads: one primitive of triangles and one of lines for each region
    let dir = p.dir.join(".rcfd/scenes").join(b["mesh"].as_str().unwrap());
    let (_, g) = picture(&dir, &["--kind", "surface"]);
    for (r, (name, n)) in of.iter().enumerate() {
        let t = g.iter().find(|g| g.mode == 4 && g.extras["region"] == r).unwrap();
        assert_eq!(positions(t).len(), 9 * n, "{name}");
        assert!(g.iter().any(|g| g.mode == 1 && g.extras["region"] == r), "{name}");
    }

    p.making_ok("box.msh", &["--stage", "inside", "--state", "done"]);
    p.making_ok("box.msh", &["--end", "done"]);
    assert!(says(&p.window("w")).contains("made; not imported yet"));
    let view = p.window("w")["view"].clone();
    common_gmsh(&p, "imports/box.msh");
    let r = ok(&p.c.call("import_mesh", json!({"path": "imports/box.msh"})));
    let w = p.window("w");
    assert_eq!(w["mesh"]["showing"], "mesh", "{w}");
    assert_eq!(
        w["draw"]["body"]["triangles"], n,
        "the mesh has the surface it was filled from"
    );
    assert_eq!(w["draw"]["body"]["edges"], 3 * n / 2);
    assert_eq!(w["view"], view);
    let read = stage(&w, "inside")["says"].as_str().unwrap();
    assert!(read.starts_with(&format!("read: done, {} cells", r["cells"])), "{read}");
    assert_eq!(
        stage(&w, "surface")["state"],
        "done",
        "what the script said of it stays"
    );
    assert_eq!(stage(&w, "quality")["state"], "done");
}

#[test]
fn m15_wrong_input_of_a_script_is_refused_and_changes_nothing() {
    let mut p = proj("m15");
    p.open("w", on("meshes/fan.msh", surface()));
    common_gmsh(&p, "imports/good.stl");
    let good = std::fs::read_to_string(p.dir.join("imports/good.stl")).unwrap();
    let write = |n: &str, b: &[u8]| std::fs::write(p.dir.join("imports").join(n), b).unwrap();
    write("mesh.txt", good.as_bytes());
    write("short.stl", &good.as_bytes()[..good.len() / 2]);
    let vertex = good
        .lines()
        .find(|l| l.trim_start().starts_with("vertex"))
        .unwrap()
        .to_string();
    write("nan.stl", good.replacen(&vertex, "vertex nan 0 0", 1).as_bytes());
    write("inf.stl", good.replacen(&vertex, "vertex 1e300 0 0", 1).as_bytes());
    let mut many = vec![0u8; 84];
    many[80..84].copy_from_slice(&2_000_001u32.to_le_bytes());
    write("many.stl", &many);
    std::fs::write(p.dir.parent().unwrap().join("outside.stl"), &good).unwrap();
    let before = p.files(true);
    let long = "x".repeat(201);
    for name in [
        "a/b", "a\\b", "..", "../x.msh", "C:x.msh", "NUL.msh", ".hidden", "a b", "",
    ] {
        let (code, v) = p.making(name, &["--stage", "inside", "--state", "now"]);
        assert_eq!(code, 1, "{name}: {v}");
    }
    let outside = d(&p.dir.parent().unwrap().join("outside.stl"));
    for file in [
        "../outside.stl",
        outside.as_str(),
        "imports/mesh.txt",
        "imports/none.stl",
        "imports",
        "imports/short.stl",
        "imports/nan.stl",
        "imports/inf.stl",
        "imports/many.stl",
        "imports/good.stl:other",
    ] {
        let (code, v) = p.making("fan.msh", &["--stage", "surface", "--state", "done", "--surface", file]);
        eprintln!("M15 {file}: {}", v["message"]);
        assert_eq!(code, 1, "{file}: {v}");
    }
    let dead = {
        let mut c = Command::new(common::binaries())
            .arg("--help")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        c.wait().unwrap();
        c.id().to_string()
    };
    for args in [
        &["--stage", "inside", "--state", "now", "--tool", &long][..],
        &["--end", "failed", "--reason", &long],
        &["--stage", "inside", "--state", "now", "--pid", &dead],
        &["--stage", "inside", "--state", "now", "--cells", "-1"],
        &["--stage", "inside", "--state", "now", "--cells", "9007199254740993"],
        &["--stage", "outside", "--state", "now"],
        &["--stage", "inside", "--state", "waiting"],
        &["--stage", "inside", "--state", "done", "--surface", "imports/good.stl"],
        &["--end", "done", "--cells", "3"],
    ] {
        let (code, v) = p.making("fan.msh", args);
        assert_eq!(code, 1, "{args:?}: {v}");
    }
    assert_eq!(p.files(true), before, "a refusal changes nothing");

    // what is taken: control characters are not
    let v = p.making_ok(
        "fan.msh",
        &["--stage", "inside", "--state", "now", "--tool", "a\u{1b}[31mb"],
    );
    assert_eq!(v["tool"], "a [31mb");
    let at = p.dir.join(".rcfd/making/fan.msh.json");
    let good: Value = serde_json::from_slice(&std::fs::read(&at).unwrap()).unwrap();
    assert!(p.window("w")["mesh"]["making"].is_object());
    let wrong: [(&str, Value); 6] = [
        ("/extra", json!(1)),
        ("/mesh", json!("other.msh")),
        ("/stages/surface/picture", json!("../../runs")),
        ("/stages/inside/state", json!("almost")),
        ("/stages/inside/cells", json!(-3)),
        ("/tool", json!("a\nb")),
    ];
    for (key, v) in wrong {
        let mut r = good.clone();
        let (parent, name) = key.rsplit_once('/').unwrap();
        r.pointer_mut(parent).unwrap()[name] = v;
        std::fs::write(&at, r.to_string()).unwrap();
        let w = p.window("w");
        assert!(w["mesh"].get("making").is_none(), "{key}: {w}");
        assert!(says(&w).contains("it is not there yet"), "{key}: {w}");
    }
    let mut r = good.clone();
    r["tool"] = json!("x");
    std::fs::write(&at, format!("{r}{}", " ".repeat(64 << 10))).unwrap();
    assert!(p.window("w")["mesh"].get("making").is_none(), "over 64 KiB");
}

#[test]
fn m16_a_script_that_dies_ended_without_a_result() {
    let mut p = proj("m16");
    p.open("w", on("meshes/fan.msh", surface()));
    common_gmsh(&p, "imports/surface.stl");
    // a process that lives until its input is closed stands in for the script
    let mut script = Command::new(common::binaries())
        .args(["--project", &d(&p.dir)])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = script.id().to_string();
    let args = [
        "--stage",
        "surface",
        "--state",
        "done",
        "--surface",
        "imports/surface.stl",
        "--pid",
        &pid,
    ];
    p.making_ok("fan.msh", &args);
    p.making_ok("fan.msh", &["--stage", "inside", "--state", "now", "--pid", &pid]);
    let w = p.window("w");
    assert_eq!(w["mesh"]["making"]["state"], "working", "{w}");
    drop(script.stdin.take());
    script.wait().unwrap();
    let w = p.window("w");
    assert_eq!(w["mesh"]["making"]["state"], "lost", "{w}");
    assert!(says(&w).contains("ended without a result"), "{w}");
    assert!(!says(&w).contains("no picture of this stage"), "{w}");
    assert_eq!(w["mesh"]["showing"], "surface", "{w}");

    // without a process number nothing says that it works
    p.making_ok("fan.msh", &["--end", "failed"]);
    p.making_ok("fan.msh", &["--stage", "inside", "--state", "now"]);
    let w = p.window("w");
    assert_eq!(w["mesh"]["making"]["state"], "silent", "{w}");
    assert!(says(&w).contains("whether it still works is not known"), "{w}");
}
