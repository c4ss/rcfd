//! ADR 1364 (F-1095), amendment 2: a box built before the lattice was recorded loses nothing. O1 to O3 read the files under
//! `tests/data/old_built_box_f1095/`, which the code of d05b59a84 wrote: this file compiles there too, and its ignored
//! `write_the_old_files` was run there once (`F1095_OLD_OUT` names the folder). Everything the old code said of its files is
//! recorded beside them by the same function that O1 calls.

mod common;

use common::{call, ok, project, server};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{self, mesh_differences};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1095{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/old_built_box_f1095")
}

const TAIL: &str =
    "[physics]\nnu = 0.01\n[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 20\n";

/// The three boxes: (name, family, parameters, the patch that moves, the patches at rest).
fn boxes() -> [(&'static str, &'static str, Value, &'static str, &'static [&'static str]); 3] {
    [
        (
            "old_cavity",
            "cavity_2d",
            json!({"nx": 8, "ny": 5, "lx": 2.0}),
            "lid",
            &["walls"],
        ),
        (
            "old_box_2d",
            "box_2d",
            json!({"nx": 16, "ny": 4, "lx": 2.0, "ly": 0.5}),
            "ymax",
            &["xmin", "xmax", "ymin"],
        ),
        (
            "old_box_3d",
            "box_3d",
            json!({"nx": 4, "ny": 3, "nz": 5, "lx": 1.0, "ly": 0.75, "lz": 1.25}),
            "ymax",
            &["xmin", "xmax", "ymin", "zmin", "zmax"],
        ),
    ]
}

/// The lid-driven flow on the mesh keys `mesh`; `table` stands between them and the physics.
fn text(mesh: &str, table: &str, lid: &str, rest: &[&str]) -> String {
    let walls: String = rest
        .iter()
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n"))
        .collect();
    format!("[mesh]\n{mesh}\n{table}[boundaries.{lid}]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{walls}{TAIL}")
}

fn on_file(root: &Path, name: &str) -> String {
    let file = root.join(format!("meshes/{name}.rcfdmesh"));
    format!(
        "source = \"file\"\nfile = \"{}\"",
        file.to_string_lossy().replace('\\', "/")
    )
}

/// The case `text`, run to its end: the iterations and the hashes of the bits of velocity, pressure and face flux.
fn run(text: &str) -> Value {
    let mut sim = Simulation::new(&Case::parse_toml(text).expect("the case reads")).expect("the case starts");
    sim.run(20);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let u: Vec<f64> = sim.velocity().values.iter().flatten().copied().collect();
    let hash = |v: &[f64]| hash_bytes(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>());
    json!({
        "u": hash(&u), "p": hash(&sim.pressure().values), "flux": hash(sim.flux()),
        "iterations": sim.monitors.get("res_u").expect("a residual").y.len(),
    })
}

/// What the tools and a run say of `meshes/<name>.rcfdmesh`.
fn facts(s: &McpServer, root: &Path, name: &str, lid: &str, rest: &[&str]) -> Value {
    let mut verify = ok(&call(s, "build_mesh", json!({"name": name, "verify": true})));
    // the package version is no property of the file
    verify.as_object_mut().unwrap().remove("rcfd_version_now");
    let inspect = ok(&call(
        s,
        "inspect_mesh",
        json!({"path": format!("meshes/{name}.rcfdmesh")}),
    ));
    let ran = run(&text(&on_file(root, name), "", lid, rest));
    json!({"verify": verify, "inspect": inspect, "run": ran})
}

/// Not a check: writes the files and the facts of the code it is compiled with into `F1095_OLD_OUT`.
#[test]
#[ignore = "writes the committed files; run once with the code of d05b59a84 (ADR 1364, amendment 2)"]
fn write_the_old_files() {
    let out = PathBuf::from(std::env::var("F1095_OLD_OUT").expect("F1095_OLD_OUT names the folder"));
    std::fs::create_dir_all(&out).unwrap();
    let round = |n: usize| {
        let root = setup(&format!("write{n}"));
        let s = server(&root, Policy::default());
        let mut all = json!({});
        for (name, family, params, lid, rest) in boxes() {
            ok(&call(
                &s,
                "build_mesh",
                json!({"family": family, "params": params, "name": name}),
            ));
            for ext in ["rcfdmesh", "recipe.json"] {
                let file = format!("{name}.{ext}");
                std::fs::copy(root.join("meshes").join(&file), out.join(&file)).unwrap();
            }
            all[name] = facts(&s, &root, name, lid, rest);
        }
        all
    };
    let (a, b) = (round(1), round(2));
    assert_eq!(a, b, "the facts do not depend on the folder or the moment");
    std::fs::write(out.join("facts.json"), serde_json::to_string_pretty(&a).unwrap() + "\n").unwrap();
}

/// A project that holds the old files.
fn with_old_files(name: &str) -> (PathBuf, McpServer) {
    let root = setup(name);
    for (name, ..) in boxes() {
        for ext in ["rcfdmesh", "recipe.json"] {
            let file = format!("{name}.{ext}");
            std::fs::copy(data().join(&file), root.join("meshes").join(&file)).expect("the committed file");
        }
    }
    let s = server(&root, Policy::default());
    (root, s)
}

/// The recorded keys whose value is another one now, as paths; a key that a later item adds is none of them.
fn changed(was: &Value, now: &Value, at: &str) -> Vec<String> {
    match (was, now) {
        (Value::Object(w), Value::Object(_)) => w
            .iter()
            .flat_map(|(k, v)| changed(v, &now[k.as_str()], &format!("{at}/{k}")))
            .collect(),
        _ if was == now => vec![],
        _ => vec![format!("{at}: {was} is now {now}")],
    }
}

/// O1: the old files verify equal, inspect as the old code said, and run to the old bits, which are the generator's.
#[test]
fn o1_an_old_file_verifies_inspects_and_runs_as_before() {
    let (root, s) = with_old_files("o1");
    let old: Value = serde_json::from_slice(&std::fs::read(data().join("facts.json")).unwrap()).unwrap();
    let mut n = 0;
    for (name, family, params, lid, rest) in boxes() {
        let mut was = old[name].clone();
        let now = facts(&s, &root, name, lid, rest);
        let keys: String = params
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| format!("{k} = {v}\n"))
            .collect();
        let generator = run(&text(&format!("generator = \"{family}\"\n{keys}"), "", lid, rest));
        if !cfg!(all(windows, target_arch = "x86_64")) {
            // the bits of a run are those of the platform that wrote the files
            was["run"] = generator.clone();
        }
        let d = changed(&was, &now, "");
        let bare = native_mesh::read_file(&data().join(format!("{name}.rcfdmesh")))
            .unwrap()
            .provided
            .lattice
            .is_none();
        let good = d.is_empty()
            && bare
            && was["verify"]["equal"] == true
            && was["inspect"].is_object()
            && was["inspect"]["provided"]["lattice"].is_null()
            && now["run"] == generator;
        n += usize::from(good);
        println!(
            "O1 {name}: no lattice in it {bare}, equal {}, changed {d:?}, the generator's bits {}: {}",
            now["verify"]["equal"],
            now["run"] == generator,
            met(good)
        );
    }
    println!("O1: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// O2: adaptation refuses an old file and gives the `build_mesh` call that builds it with its lattice; that call, sent as it
/// stands with a name, gives a file of the same mesh which adaptation takes.
#[test]
fn o2_the_refusal_of_an_old_file_says_how_to_rebuild_it() {
    let (root, s) = with_old_files("o2");
    let adapt = "[mesh.adapt]\ncycles = 1\n";
    let mut n = 0;
    for (name, family, params, lid, rest) in boxes() {
        let on = |mesh: &str| Case::parse_toml(&text(&on_file(&root, mesh), adapt, lid, rest));
        let refused = on(name).err().unwrap_or_default();
        let said = refused
            .iter()
            .find(|d| d.path == "mesh.source")
            .map(|d| d.message.clone())
            .unwrap_or_default();
        let call_text = said
            .split_once("build it again under another name with build_mesh ")
            .and_then(|(_, t)| t.split_once(" and give the new file as mesh.file"))
            .map(|(t, _)| t.to_string())
            .unwrap_or_default();
        let mut args: Value = serde_json::from_str(&call_text).unwrap_or_default();
        let named =
            said.contains("holds no section 'provided/lattice'") && args == json!({"family": family, "params": params});
        let mut taken = false;
        if named {
            let new = format!("new_{name}");
            args["name"] = json!(new);
            ok(&call(&s, "build_mesh", args));
            let mesh = |m: &str| {
                native_mesh::read_file(&root.join(format!("meshes/{m}.rcfdmesh")))
                    .unwrap()
                    .mesh
                    .unwrap()
            };
            taken = mesh_differences(&mesh(&new), &mesh(name)).is_empty()
                && on(&new).is_ok_and(|c| Simulation::new(&c).is_ok());
        }
        n += usize::from(named && taken);
        println!(
            "O2 {name}: {said}; rebuilt by that call and taken {taken}: {}",
            met(named && taken)
        );
    }
    println!("O2: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}
