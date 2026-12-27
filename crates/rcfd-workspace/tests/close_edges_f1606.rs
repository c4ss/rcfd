//! ADR 1691 (F-1606): `import_mesh` with `close_edges_below`, and the warning of a single short edge in every import. E4 the
//! sentence in `check_case_mesh`, SV011 and `import_mesh` (`rcfd check-mesh` is `crates/rcfd-cli/tests/short_edge_f1606.rs`),
//! J5 a run on the mesh made, R1 to R3 the refusals and the source file, R4 millimetres, N1 the import without the option.

#[path = "../../rcfd-mesh/tests/f1606/mod.rs"]
mod f1606;

use f1606::{body, body_at, fan, seam_split, Tets, GAP};
use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, mesh_context};
use rcfd_api::sim::Simulation;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::short_edges::close_edges;
use rcfd_project::Project;
use rcfd_workspace::{Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const HANGS: &str = "an edge of 4.000e-3";

/// A new project with the file `incoming/part.msh`.
fn project(name: &str, t: &Tets) -> (PathBuf, Workspace, Vec<u8>) {
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1606-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let root = ws.root().to_path_buf();
    std::fs::create_dir_all(root.join("incoming")).unwrap();
    let bytes = t.msh().into_bytes();
    std::fs::write(root.join("incoming/part.msh"), &bytes).unwrap();
    (root, ws, bytes)
}

fn call(ws: &Workspace, name: &str, args: Value) -> Result<Value, RpcError> {
    match ws.call(name, &args).expect("a workspace command")? {
        Answer::Value(v) => Ok(v),
        other => panic!("{name}: not a value: {other:?}"),
    }
}

/// Every file under `dir` with its bytes.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.strip_prefix(dir).unwrap().to_path_buf(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

fn case(file: &str) -> String {
    format!(
        "title = \"f1606\"\n[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 0.1\n\
         [boundaries.bottom]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n\
         [boundaries.top]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n\
         [boundaries.cylinder]\nvelocity = \"fixed\"\n[boundaries.cone]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 5\npressure_rel_tol = 1e-10\npressure_max_iter = 2000\n"
    )
}

fn short_edge(v: &Value) -> Vec<&Value> {
    let list = v["warnings"].as_array().unwrap();
    list.iter().filter(|w| w["code"] == "short_edge").collect()
}

#[test]
fn e4_every_check_says_it() {
    let (root, ws, _) = project("e4", &seam_split(&body()));
    let v = call(&ws, "import_mesh", json!({"path": "incoming/part.msh"})).unwrap();
    println!("import_mesh: {:#}", v["warnings"]);
    let told = short_edge(&v);
    assert_eq!(told.len(), 1, "{:#}", v["warnings"]);
    assert!(told[0]["message"].as_str().unwrap().contains(HANGS));
    let text = std::fs::read_to_string(root.join("meshes/part.msh.import.json")).unwrap();
    assert!(text.contains(HANGS), "the sidecar has the warnings");

    std::fs::create_dir_all(root.join("cases")).unwrap();
    std::fs::write(root.join("cases/a.toml"), case("../meshes/part.msh")).unwrap();
    let c = call(&ws, "check_case_mesh", json!({"case": "cases/a.toml"})).unwrap();
    let errors = c["report"]["errors"].to_string();
    println!("check_case_mesh: {errors}");
    assert!(c["ok"] == false && errors.contains(HANGS), "{errors}");

    let settings = Case::parse_toml(&case("unused.msh")).unwrap();
    let bad = check_mesh(&seam_split(&body()).mesh());
    let said = |q| -> Vec<String> {
        let all = check_case(&settings, Some(&mesh_context(q)));
        all.into_iter().filter(|d| d.id == "SV011").map(|d| d.message).collect()
    };
    let sv011 = said(&bad);
    println!("SV011: {sv011:?}");
    let start = "the maximum non-orthogonality exceeds 85 degrees; ";
    assert!(
        sv011.len() == 1 && sv011[0].starts_with(start) && sv011[0].contains(HANGS),
        "{sv011:?}"
    );
    assert!(said(&check_mesh(&body().mesh())).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn j5_the_closed_mesh_is_written_and_runs() {
    let (root, ws, source) = project("j5", &seam_split(&body()));
    let args = json!({"path": "incoming/part.msh", "length_unit": "m", "close_edges_below": 0.005});
    let v = call(&ws, "import_mesh", args).unwrap();
    println!("{:#}", v["closed_edges"]);
    assert_eq!(v["path"], "meshes/part.rcfdmesh");
    assert_eq!(v["closed_edges"]["edges"], 1);
    assert!(short_edge(&v).is_empty(), "{:#}", v["warnings"]);
    assert_eq!(std::fs::read(root.join("incoming/part.msh")).unwrap(), source, "R3");

    // the file holds what the library makes of the source
    let file = root.join("meshes/part.rcfdmesh");
    let got = rcfd_io::native_mesh::read_file(&file).unwrap().mesh.unwrap();
    let read = rcfd_io::gmsh::read_file(root.join("incoming/part.msh")).unwrap();
    let (want, report) = close_edges(&read, 0.005, 1.0).unwrap();
    assert!(got.topology() == want.topology());
    assert_eq!(v["closed_edges"], json!(report));
    let side = std::fs::read_to_string(root.join("meshes/part.rcfdmesh.import.json")).unwrap();
    let side: Value = serde_json::from_str(&side).unwrap();
    assert_eq!(side["closed_edges"], v["closed_edges"]);
    assert_eq!(side["source"], "incoming/part.msh");

    let path = file.to_string_lossy().replace('\\', "/");
    let mut sim = Simulation::new(&Case::parse_toml(&case(&path)).unwrap()).unwrap();
    let steps = sim.run(5);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let through = |name: &str| -> f64 {
        let p = sim.geom.mesh.patch(name).unwrap();
        p.faces().map(|f| sim.flux()[f]).sum()
    };
    let (flow_in, flow_out) = (through("bottom"), through("top"));
    let off = ((flow_in + flow_out) / flow_in).abs();
    println!("J5: {steps} iterations, in {flow_in:e}, out {flow_out:e}, off by {off:e} (limit 1e-6)");
    assert!(steps == 5 && flow_in < 0.0 && off <= 1e-6, "{off:e}");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn r1_r2_r3_a_refusal_writes_nothing() {
    let split = seam_split(&body());
    let layer = {
        let mut heights = vec![0.0, GAP];
        heights.extend((1..=f1606::LAYERS).map(|z| 0.4 * z as f64));
        body_at(&heights)
    };
    // two points of the patch `slit`, each on another line of its rim
    let h = GAP / 2.0;
    let base = [
        [0.0, 0.0, 0.0],
        [GAP, 0.0, 0.0],
        [h, 1.0, 0.0],
        [h, -1.0, 0.0],
        [-2.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
    ];
    let faces = [
        ("slit", [0, 1, 2]),
        ("slit", [1, 0, 3]),
        ("base", [4, 0, 2]),
        ("base", [5, 2, 1]),
        ("base", [4, 3, 0]),
        ("base", [5, 1, 3]),
    ];
    let torn = fan(&base, &faces, [h, 0.0, 1.5]);
    let mut missed = Vec::new();
    for (name, t, args, code, part) in [
        (
            "torn",
            &torn,
            json!({"length_unit": "m", "close_edges_below": 0.005}),
            1003,
            "would be torn",
        ),
        (
            "layer",
            &layer,
            json!({"length_unit": "m", "close_edges_below": 0.005}),
            1003,
            "a wall layer",
        ),
        (
            "none",
            &split,
            json!({"length_unit": "m", "close_edges_below": 0.003}),
            1003,
            "no edge is shorter",
        ),
        (
            "no_unit",
            &split,
            json!({"close_edges_below": 0.005}),
            -32602,
            "length_unit",
        ),
        (
            "unknown",
            &split,
            json!({"length_unit": "unknown", "close_edges_below": 0.005}),
            -32602,
            "length_unit",
        ),
        (
            "zero",
            &split,
            json!({"length_unit": "m", "close_edges_below": 0}),
            -32602,
            "above 0",
        ),
        (
            "negative",
            &split,
            json!({"length_unit": "m", "close_edges_below": -0.005}),
            -32602,
            "above 0",
        ),
        (
            "a_text",
            &split,
            json!({"length_unit": "m", "close_edges_below": "5 mm"}),
            -32602,
            "above 0",
        ),
    ] {
        let (root, ws, _) = project(name, t);
        let before = files(&root);
        let mut args = args;
        args["path"] = json!("incoming/part.msh");
        let said = call(&ws, "import_mesh", args);
        let met = said
            .as_ref()
            .err()
            .is_some_and(|e| e.code == code && e.message.contains(part))
            && files(&root) == before;
        println!(
            "{} {name}: {:?}",
            if met { "met" } else { "MISSED" },
            said.as_ref().err()
        );
        if !met {
            missed.push(name);
        }
        let _ = std::fs::remove_dir_all(root);
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn r1_a_solid_deck_is_refused() {
    let (root, ws, _) = project("deck", &body());
    let deck = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/calculix_cantilever_hex8.inp");
    std::fs::copy(deck, root.join("incoming/beam.inp")).unwrap();
    let before = files(&root);
    let args = json!({"path": "incoming/beam.inp", "length_unit": "m", "close_edges_below": 0.005});
    let e = call(&ws, "import_mesh", args).unwrap_err();
    println!("{e:?}");
    assert!(e.code == 1003 && e.message.contains("solid deck"), "{e:?}");
    assert!(files(&root) == before);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn r4_millimetres() {
    let (root, ws, _) = project("r4", &seam_split(&body()).scaled(1000.0));
    let args =
        json!({"path": "incoming/part.msh", "length_unit": "mm", "close_edges_below": 0.005, "name": "b.rcfdmesh"});
    let v = call(&ws, "import_mesh", args).unwrap();
    let c = &v["closed_edges"];
    println!("{c:#}");
    let moved = c["largest_movement"].as_f64().unwrap();
    assert!((moved / GAP - 1.0).abs() <= 1e-9, "{moved:e}");
    let volume = c["volume"][1].as_f64().unwrap();
    let want = body().mesh().total_volume();
    assert!((volume / want - 1.0).abs() <= 1e-9, "{volume} against {want}");
    assert_eq!(v["path"], "meshes/b.rcfdmesh");
    let _ = std::fs::remove_dir_all(root);
}

/// The keys of `import_mesh`'s answer and of its sidecar on main at cfbe880fe.
const ANSWER: &str = "bounds cells copied faces files format internal_faces length_unit mesh_file notes patches \
                      patches_total path points sidecar sidecar_written source warnings warnings_total zones zones_total";
const SIDECAR: &str = "files form format inventory length_unit mesh notes source source_hash warnings";

#[test]
fn n1_without_the_option_nothing_is_new() {
    let (root, ws, source) = project("n1", &body());
    let v = call(&ws, "import_mesh", json!({"path": "incoming/part.msh"})).unwrap();
    let keys = |v: &Value| {
        let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
        k.sort();
        k.join(" ")
    };
    assert_eq!(keys(&v), ANSWER);
    assert_eq!(v["warnings_total"], 0, "{:#}", v["warnings"]);
    assert_eq!(std::fs::read(root.join("meshes/part.msh")).unwrap(), source);
    let side = std::fs::read_to_string(root.join("meshes/part.msh.import.json")).unwrap();
    assert_eq!(keys(&serde_json::from_str(&side).unwrap()), SIDECAR);
    let report = serde_json::to_value(check_mesh(&body().mesh())).unwrap();
    assert!(report.get("short_edge").is_none());
    let _ = std::fs::remove_dir_all(root);
}
