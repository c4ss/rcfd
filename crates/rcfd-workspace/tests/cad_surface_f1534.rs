//! ADR 1639 (F-1534): STEP and IGES files of the family `surface` of `build_mesh`, through the user's own Gmsh. Gmsh is a
//! stand-in, built here from [`STAND_IN`], that writes what Gmsh 4.15.2 wrote from the same file (`fixtures/cad`). Checks
//! G1 to G3, H1, H2, P1, P2, L1, L2, U1, V1 and O1 of the registration; R1 needs a real Gmsh and is skipped without it.

use rcfd_api::cancel;
use rcfd_io::native_mesh;
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// Beside itself it reads `mode`, `version` and `result.stl`, and adds each start to `calls`: the folder, `GMSH_HOME` and the
/// arguments. In the mode `waits` it and a child of its own write to `beat-parent` and `beat-child` for 60 s.
const STAND_IN: &str = r#"
use std::io::Write;
use std::time::Duration;
fn main() {
    let at = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let add = |name: &str, text: &str| {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(at.join(name)).unwrap();
        f.write_all(text.as_bytes()).unwrap();
    };
    let beat = |name: &str| {
        for _ in 0..1200 {
            add(name, ".");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    if args == ["child"] {
        beat("beat-child");
        return;
    }
    let here = std::env::current_dir().unwrap();
    let home = std::env::var("GMSH_HOME").unwrap();
    add("calls", &format!("{}\n{home}\n{}\n", here.display(), args.join("\u{1f}")));
    if args == ["-version"] {
        println!("{}", std::fs::read_to_string(at.join("version")).unwrap());
        return;
    }
    let result = std::fs::read(at.join("result.stl")).unwrap();
    match std::fs::read_to_string(at.join("mode")).unwrap().as_str() {
        "good" => std::fs::write("out.stl", result).unwrap(),
        "fails" => {
            println!("no such luck");
            std::process::exit(3);
        }
        "nothing" => {}
        "empty" => std::fs::write("out.stl", "solid Created by Gmsh\nendsolid Created by Gmsh\n").unwrap(),
        "error" => {
            eprintln!("\u{1b}[1m\u{1b}[31mError   : Could not read the file\u{1b}[0m");
            std::fs::write("out.stl", result).unwrap();
        }
        "large" => {
            std::fs::File::create("out.stl").unwrap().set_len((1 << 30) + 1).unwrap();
            beat("beat-parent");
        }
        "waits" => {
            let _child = std::process::Command::new(std::env::current_exe().unwrap()).arg("child").spawn().unwrap();
            beat("beat-parent");
        }
        m => panic!("{m}"),
    }
}
"#;

/// The tests change the environment of the process, so one runs at a time; what it changed is put back at the end.
struct Alone {
    before: Vec<(&'static str, Option<OsString>)>,
    _turn: MutexGuard<'static, ()>,
}

const VARS: [&str; 3] = ["RCFD_GMSH", "RCFD_GMSH_TIMEOUT_S", "PATH"];

fn alone() -> Alone {
    static TURN: Mutex<()> = Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    Alone {
        before: VARS.iter().map(|v| (*v, std::env::var_os(v))).collect(),
        _turn: turn,
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        for (k, v) in &self.before {
            match v {
                Some(v) => std::env::set_var(k, v),
                None => std::env::remove_var(k),
            }
        }
    }
}

fn fixture(name: &str) -> Vec<u8> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cad");
    std::fs::read(dir.join(name)).unwrap()
}

fn fresh(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1534-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn compiled() -> &'static Path {
    static EXE: OnceLock<PathBuf> = OnceLock::new();
    EXE.get_or_init(|| {
        let dir = fresh("stand-in");
        let (source, exe) = (dir.join("stand_in.rs"), dir.join("stand-in.exe"));
        std::fs::write(&source, STAND_IN).unwrap();
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let o = Command::new(rustc)
            .args(["--edition", "2021", "-o"])
            .args([&exe, &source])
            .output()
            .expect("rustc starts");
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        exe
    })
}

struct Gmsh {
    dir: PathBuf,
    exe: PathBuf,
}

impl Gmsh {
    /// The stand-in in `dir`, with the name of Gmsh.
    fn put(dir: &Path, result: &str) -> Gmsh {
        std::fs::create_dir_all(dir).unwrap();
        let exe = dir.join(format!("gmsh{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(compiled(), &exe).unwrap();
        let g = Gmsh {
            dir: dir.to_path_buf(),
            exe,
        };
        g.set("mode", "good");
        g.set("version", "4.15.2");
        std::fs::write(dir.join("result.stl"), fixture(result)).unwrap();
        g
    }

    /// The stand-in beside the project, named by the setting.
    fn named(tag: &str, result: &str) -> Gmsh {
        let g = Gmsh::put(&fresh(&format!("{tag}-gmsh")), result);
        std::env::set_var("RCFD_GMSH", &g.exe);
        g
    }

    fn set(&self, file: &str, text: &str) {
        std::fs::write(self.dir.join(file), text).unwrap();
    }

    /// Folder, `GMSH_HOME` and arguments of each start.
    fn calls(&self) -> Vec<(String, String, Vec<String>)> {
        let text = std::fs::read_to_string(self.dir.join("calls")).unwrap_or_default();
        let l: Vec<&str> = text.lines().collect();
        l.chunks(3)
            .map(|c| {
                let args = c[2].split('\u{1f}').map(str::to_string).collect();
                (c[0].to_string(), c[1].to_string(), args)
            })
            .collect()
    }
}

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = fresh(tag);
    std::fs::remove_dir_all(&dir).unwrap();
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

/// The private folders of this process that are still there.
fn left_behind() -> Vec<PathBuf> {
    let mine = format!("rcfd-cad-{}-", std::process::id());
    let all = std::fs::read_dir(std::env::temp_dir()).unwrap().flatten();
    all.map(|e| e.path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(&mine))
        .collect()
}

fn build(ws: &Workspace, name: &str, params: Value) -> Result<Value, RpcError> {
    ws.build_mesh(&json!({"name": name, "family": "surface", "params": params}))
}

fn mesh_of(root: &Path, name: &str) -> Mesh {
    let nm = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
    nm.mesh.unwrap()
}

/// The one diagnostic of a refusal: its place and its text.
fn told(r: Result<Value, RpcError>) -> (String, String) {
    let e = r.expect_err("refused");
    println!("{} {}", e.code, e.message);
    assert_eq!(e.code, 1003, "{}", e.message);
    let d = e.data.unwrap_or_default()["diagnostics"].clone();
    assert_eq!(d.as_array().unwrap().len(), 1, "{d}");
    let text = |k: &str| d[0][k].as_str().unwrap().to_string();
    (text("path"), text("message"))
}

/// The arguments that ADR 1639 D5 registers.
fn registered(input: &str, around: &str, longest: &str, last: [&str; 3]) -> Vec<String> {
    let text = format!(
        "{input} -2 -format stl -v 2 -nt 1 -setnumber Mesh.Binary 0 -setnumber Mesh.StlOneSolidPerSurface 1 \
         -setnumber Geometry.OCCImportLabels 0 -setnumber Mesh.MeshSizeFromCurvature {around} -clmax {longest} {} -o out.stl",
        last.join(" ")
    );
    text.split(' ').map(str::to_string).collect()
}

const METRES: [&str; 3] = ["-setstring", "Geometry.OCCTargetUnit", "M"];
const SEWN: [&str; 3] = ["-setnumber", "Geometry.OCCSewFaces", "1"];

fn is_the_box(root: &Path, name: &str, r: &Value) {
    let m = mesh_of(root, name);
    let off = (m.total_volume() / 2.4e-5 - 1.0).abs();
    println!("{name}: {} cells, volume off by {off:e}", m.n_cells());
    assert!(off <= 1e-9, "{off:e}");
    let mut names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["face_1", "face_2", "face_3", "face_4", "face_5", "face_6"]);
    assert_eq!(r["surface"]["unit"], "mm");
}

fn is_the_pipe(root: &Path, name: &str) {
    let exact = std::f64::consts::PI * (0.02f64.powi(2) - 0.01f64.powi(2)) * 0.05;
    let short = 1.0 - mesh_of(root, name).total_volume() / exact;
    println!("{name}: volume short by {short:e}");
    assert!(short > 0.0 && short <= 0.1, "{short:e}");
}

/// G1 and G3: a box as STEP and as IGES.
#[test]
fn g1_g3_a_box_becomes_a_mesh() {
    let _alone = alone();
    let (root, ws) = setup("g1");
    for (file, input, longest, last) in [
        ("box_mm.step", "in.step", "0.02", METRES),
        ("box_mm.igs", "in.igs", "20", SEWN),
    ] {
        let g = Gmsh::named("g1", &format!("{file}.stl"));
        std::fs::write(root.join(file), fixture(file)).unwrap();
        let name = file.replace('.', "-");
        let r = build(&ws, &name, json!({"file": file, "size": 0.02})).unwrap();
        is_the_box(&root, &name, &r);
        let converter = json!({"program": "gmsh", "version": "4.15.2"});
        assert_eq!(r["surface"]["converter"], converter);
        let recipe = std::fs::read_to_string(root.join(r["recipe"].as_str().unwrap())).unwrap();
        let recipe: Value = serde_json::from_str(&recipe).unwrap();
        assert_eq!(recipe["steps"][0]["converter"], converter);
        assert_eq!(recipe["steps"][0]["sources"][0]["path"], file);
        assert!(recipe["steps"][0]["params"].get("unit").is_none());
        let calls = g.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].2, ["-version"]);
        assert_eq!(calls[1].2, registered(input, "26", longest, last));
        let folder = |p: &str| Path::new(p).file_name().unwrap().to_string_lossy().into_owned();
        assert!(folder(&calls[1].0).starts_with("rcfd-cad-"), "{calls:?}");
        assert_eq!(folder(&calls[1].0), folder(&calls[1].1));
    }
    assert!(left_behind().is_empty(), "{:?}", left_behind());
}

/// G2: a pipe, with its curved faces.
#[test]
fn g2_a_pipe_becomes_a_mesh() {
    let _alone = alone();
    let (root, ws) = setup("g2");
    let g = Gmsh::named("g2", "pipe_mm.step.stl");
    std::fs::write(root.join("pipe.stp"), fixture("pipe_mm.step")).unwrap();
    let p = json!({"file": "pipe.stp", "size": 0.015, "curvature_angle": 1.05});
    build(&ws, "pipe", p).unwrap();
    is_the_pipe(&root, "pipe");
    assert_eq!(g.calls()[1].2, registered("in.step", "12", "0.015", METRES));
}

/// G2 as it was registered, with `size` 0.02: the mesher of the volume gives up (amendment 1).
#[test]
#[ignore = "known miss of ADR 1639: the mesher ends in 'Steiner point budget exhausted' after about 60 s"]
fn g2_as_registered_known_miss() {
    let _alone = alone();
    let (root, ws) = setup("g2-miss");
    let _g = Gmsh::named("g2-miss", "pipe_mm.step.stl");
    std::fs::write(root.join("pipe.stp"), fixture("pipe_mm.step")).unwrap();
    let p = json!({"file": "pipe.stp", "size": 0.02, "curvature_angle": 1.05});
    build(&ws, "pipe", p).unwrap();
    is_the_pipe(&root, "pipe");
}

/// H1: what is not a STEP or IGES file, or names another file, never reaches Gmsh.
#[test]
fn h1_a_hostile_file_never_reaches_gmsh() {
    let _alone = alone();
    let (root, ws) = setup("h1");
    let g = Gmsh::named("h1", "box_mm.step.stl");
    let script = "SystemCall \"echo x > marker.txt\";\n";
    let step = String::from_utf8(fixture("box_mm.step")).unwrap();
    let iges = String::from_utf8(fixture("box_mm.igs")).unwrap();
    let with = |t: &str, from: &str, to: &str| {
        assert!(t.contains(from), "{from}");
        t.replacen(from, to, 1)
    };
    let entry = format!("{:<72}D0000999\n", "     416       1");
    for (file, text, why) in [
        ("script.step", script.to_string(), "not a STEP file"),
        (
            "script.stp",
            format!("ISO-10303-21;\n{script}"),
            "states no length unit",
        ),
        ("cut.step", step[..step.len() / 2].to_string(), "not a whole STEP file"),
        (
            "section.step",
            with(&step, "DATA;", "REFERENCE;\n#9000 = <other.step>;\nENDSEC;\nDATA;"),
            "REFERENCE section",
        ),
        (
            "document.step",
            with(
                &step,
                "DATA;",
                "DATA;\n#9000 = Document_File('\\\\there\\a.step','','',#1,'',$);",
            ),
            "DOCUMENT_FILE",
        ),
        (
            "unit.step",
            with(&step, "LENGTH_UNIT()", "MASS_UNIT()"),
            "no length unit",
        ),
        ("script.igs", script.to_string(), "not an IGES file"),
        (
            "script.iges",
            format!("{:<72}S0000001\n{script}", ""),
            "not an IGES file",
        ),
        ("entity.igs", format!("{iges}{entry}"), "entity 416"),
        ("scale.igs", with(&iges, ",1.,2,2HMM", ",.5,2,2HMM"), "scale .5"),
    ] {
        std::fs::write(root.join(file), text).unwrap();
        let before = snapshot(&root);
        let (place, message) = told(build(&ws, "m", json!({"file": file, "size": 0.02})));
        assert_eq!(place, "/params/file");
        assert!(message.contains(why), "{file}: {message}");
        assert!(snapshot(&root) == before, "{file}: the folder changed");
    }
    assert!(g.calls().is_empty(), "Gmsh was started");
}

/// H2: the user's file name never reaches the command line.
#[test]
fn h2_a_file_name_is_no_argument() {
    let _alone = alone();
    let (root, ws) = setup("h2");
    let g = Gmsh::named("h2", "box_mm.step.stl");
    let file = "-o x & 'y'; %z%.step";
    std::fs::write(root.join(file), fixture("box_mm.step")).unwrap();
    build(&ws, "m", json!({"file": file, "size": 0.02})).unwrap();
    assert_eq!(g.calls()[1].2, registered("in.step", "26", "0.02", METRES));
}

/// P1 and P2: which program is started.
#[test]
fn p_only_an_allowed_program_starts() {
    let _alone = alone();
    let (root, ws) = setup("p");
    let inside = Gmsh::put(&root.join("tools"), "box_mm.step.stl");
    let outside = Gmsh::put(&fresh("p-gmsh"), "box_mm.step.stl");
    std::fs::write(root.join("box.step"), fixture("box_mm.step")).unwrap();
    let call = |name: &str| build(&ws, name, json!({"file": "box.step", "size": 0.02}));
    let no = |case: &str| {
        let before = snapshot(&root);
        let (place, message) = told(call("m"));
        assert_eq!(place, "/params/file");
        for w in ["https://gmsh.info", "RCFD_GMSH", "STL"] {
            assert!(message.contains(w), "{case}: {message}");
        }
        assert!(snapshot(&root) == before, "{case}: the folder changed");
    };
    let missing = outside.dir.join("none.exe");
    for p in [
        Path::new("gmsh"),
        Path::new("./gmsh.exe"),
        &missing,
        &outside.dir,
        &inside.exe,
    ] {
        std::env::set_var("RCFD_GMSH", p);
        no(&p.display().to_string());
    }

    std::env::remove_var("RCFD_GMSH");
    // a relative entry that does lead to a program, seen from the folder the test runs in
    let near = Gmsh::put(
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1534-near"),
        "box_mm.step.stl",
    );
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let mut entries = vec![inside.dir.clone()];
    match near.dir.strip_prefix(repository) {
        Ok(rel) => {
            let rel = Path::new("../..").join(rel);
            assert!(rel.is_dir(), "{}", rel.display());
            entries.push(rel);
        }
        Err(_) => println!("P1: the target folder is not in the repository, the relative entry is not checked"),
    }
    std::env::set_var("PATH", std::env::join_paths(&entries).unwrap());
    no("PATH");
    assert!(inside.calls().is_empty() && near.calls().is_empty() && outside.calls().is_empty());

    entries.push(outside.dir.clone());
    std::env::set_var("PATH", std::env::join_paths(&entries).unwrap());
    call("m").unwrap();
    assert!(inside.calls().is_empty() && near.calls().is_empty());
    assert_eq!(outside.calls().len(), 2);
}

/// L1: a conversion that fails, gives nothing, gives too much or takes too long.
#[test]
fn l1_a_failed_conversion_is_refused_with_its_reason() {
    let _alone = alone();
    let (root, ws) = setup("l1");
    let g = Gmsh::named("l1", "box_mm.step.stl");
    std::fs::write(root.join("box.step"), fixture("box_mm.step")).unwrap();
    let before = snapshot(&root);
    for (mode, why) in [
        ("fails", "no such luck"),
        ("nothing", "wrote no triangles"),
        ("empty", "no usable surface"),
        ("error", "Could not read the file"),
        ("large", "more than 1073741824 bytes"),
        ("waits", "ended after 1 s"),
    ] {
        g.set("mode", mode);
        if mode == "waits" {
            std::env::set_var("RCFD_GMSH_TIMEOUT_S", "1");
        }
        let (place, message) = told(build(&ws, "m", json!({"file": "box.step", "size": 0.02})));
        assert_eq!(place, "/params/file");
        assert!(message.contains(why), "{mode}: {message}");
        assert!(snapshot(&root) == before, "{mode}: the folder changed");
        assert!(left_behind().is_empty(), "{mode}: {:?}", left_behind());
    }
}

/// L2: a cancelled call ends Gmsh and the processes that Gmsh started.
#[test]
fn l2_a_cancelled_call_ends_the_process_tree() {
    let _alone = alone();
    let (root, ws) = setup("l2");
    let g = Gmsh::named("l2", "box_mm.step.stl");
    g.set("mode", "waits");
    std::fs::write(root.join("box.step"), fixture("box_mm.step")).unwrap();
    let before = snapshot(&root);
    let beats = || ["beat-parent", "beat-child"].map(|f| std::fs::metadata(g.dir.join(f)).map_or(0, |m| m.len()));
    let token = cancel::Token::new();
    let cancelled = std::thread::scope(|s| {
        let work = s.spawn(|| {
            let r = cancel::run(&token, || build(&ws, "m", json!({"file": "box.step", "size": 0.02})));
            (r.is_none(), Instant::now())
        });
        let start = Instant::now();
        while beats().contains(&0) {
            assert!(start.elapsed() < Duration::from_secs(60), "the stand-in did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        let asked = Instant::now();
        assert!(token.cancel());
        let (none, end) = work.join().unwrap();
        println!("L2: ended after {:?}", end - asked);
        assert!(end - asked < Duration::from_secs(10));
        none
    });
    assert!(cancelled, "the call gave an answer");
    let at_end = beats();
    std::thread::sleep(Duration::from_millis(1000));
    assert_eq!(beats(), at_end, "a process still runs");
    assert!(left_behind().is_empty(), "{:?}", left_behind());
    assert!(snapshot(&root) == before, "the folder changed");
}

/// U1: a CAD file states its unit, a surface file does not.
#[test]
fn u1_the_unit_of_a_cad_file_is_not_an_argument() {
    let _alone = alone();
    let (root, ws) = setup("u1");
    let g = Gmsh::named("u1", "box_mm.step.stl");
    std::fs::write(root.join("box.step"), fixture("box_mm.step")).unwrap();
    std::fs::write(root.join("box.stl"), fixture("box_mm.step.stl")).unwrap();
    for (p, why) in [
        (
            json!({"file": "box.step", "unit": "mm", "size": 0.02}),
            "leave unit out",
        ),
        (json!({"file": "box.stl", "size": 0.02}), "unit is required"),
    ] {
        let (place, message) = told(build(&ws, "m", p));
        assert_eq!(place, "/params/unit");
        assert!(message.contains(why), "{message}");
    }
    assert!(g.calls().is_empty());
}

/// V1: verify converts again and names the versions; a changed file is refused.
#[test]
fn v1_verify_names_the_versions_of_gmsh() {
    let _alone = alone();
    let (root, ws) = setup("v1");
    let g = Gmsh::named("v1", "box_mm.step.stl");
    std::fs::write(root.join("box.step"), fixture("box_mm.step")).unwrap();
    build(&ws, "m", json!({"file": "box.step", "size": 0.02})).unwrap();
    let verify = || ws.build_mesh(&json!({"name": "m", "verify": true}));
    let r = verify().unwrap();
    assert_eq!(r["equal"], true, "{r}");
    assert_eq!(r["converter"]["same_version"], true, "{r}");
    assert!(r["converter"].get("note").is_none(), "{r}");
    g.set("version", "4.16.0");
    let r = verify().unwrap();
    println!("V1: {r}");
    assert_eq!(r["equal"], true);
    assert_eq!(r["converter"]["same_version"], false);
    let note = r["converter"]["note"].as_str().unwrap();
    assert!(note.contains("4.15.2") && note.contains("4.16.0"), "{note}");
    let mut other = fixture("box_mm.step");
    other.push(b'\n');
    std::fs::write(root.join("box.step"), other).unwrap();
    let (_, message) = told(verify());
    assert!(message.contains("box.step is not the file"), "{message}");
}

/// O1: an IGES file whose faces do not join.
#[test]
fn o1_an_open_iges_file_is_refused_with_a_way_out() {
    let _alone = alone();
    let (root, ws) = setup("o1");
    let g = Gmsh::named("o1", "box_mm.igs.stl");
    let text = String::from_utf8(fixture("box_mm.igs.stl")).unwrap();
    let start = text.find("facet normal").unwrap();
    let end = start + text[start..].find("endfacet").unwrap() + "endfacet".len();
    g.set("result.stl", &format!("{}{}", &text[..start], &text[end..]));
    std::fs::write(root.join("box.igs"), fixture("box_mm.igs")).unwrap();
    let before = snapshot(&root);
    let (place, message) = told(build(&ws, "m", json!({"file": "box.igs", "size": 0.02})));
    assert_eq!(place, "/params/file");
    for w in [
        "a hole of 3 edges around [",
        "'face_1'",
        "export the shape as STEP or STL",
    ] {
        assert!(message.contains(w), "{message}");
    }
    assert!(snapshot(&root) == before);
}

/// R1: with the user's own Gmsh, when `RCFD_GMSH` names one.
#[test]
fn r1_a_real_gmsh_gives_the_box_and_the_pipe() {
    let _alone = alone();
    if std::env::var_os("RCFD_GMSH").is_none() {
        println!("R1: skipped, RCFD_GMSH names no Gmsh");
        return;
    }
    let (root, ws) = setup("r1");
    for f in ["box_mm.step", "box_mm.igs", "pipe_mm.step"] {
        std::fs::write(root.join(f), fixture(f)).unwrap();
    }
    for (name, file) in [("step", "box_mm.step"), ("iges", "box_mm.igs")] {
        let r = build(&ws, name, json!({"file": file, "size": 0.02})).unwrap();
        println!("R1: {}", r["surface"]);
        is_the_box(&root, name, &r);
    }
    let p = json!({"file": "pipe_mm.step", "size": 0.015, "curvature_angle": 1.05});
    build(&ws, "pipe", p).unwrap();
    is_the_pipe(&root, "pipe");
}
