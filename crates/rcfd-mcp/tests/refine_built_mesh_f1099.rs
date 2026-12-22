//! ADR 1343 (F-1099): `refine_case_mesh`, the coarse pre-solve and the cell estimates of a case on a mesh `build_mesh`
//! wrote, from its recorded recipe. R1 to R5, C1 to C3, E1, E2 and N1 to N3 of the registration. "The generator" is
//! `rcfd_api::sim::build_mesh` of a case that names it; the counts that are multiplied are written again here, not taken
//! from `rcfd_api::refine::count_keys`.

mod common;

use common::*;
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::facts::{case_facts, FactsError, InText};
use rcfd_api::mesh_preview::{self, cell_estimate, estimate, Request};
use rcfd_api::refine::{count_refinement, Refusal};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_io::native_mesh::{self, mesh_differences, NativeMesh, Provided};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_workspace::plan::Plan;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// The parameters that are cell counts, and whether the family is 3-D.
const COUNTS: [&str; 6] = ["nx", "ny", "nz", "nx_right", "ny_right", "nz_right"];

fn three_d(family: &str) -> bool {
    family.starts_with("annulus_3d") || family == "pipe_sweep"
}

const N_M: usize = 13;

/// M1 to M13: (family, the parameters given).
fn m(i: usize) -> (&'static str, Value) {
    match i {
        1 => ("cavity_2d", json!({"nx": 6, "ny": 5, "lx": 1.0, "ly": 0.8})),
        2 => (
            "box_2d",
            json!({"nx": 8, "ny": 10, "lx": 2.0, "ly": 1.0, "grading": 2.0, "wall_layers": 4, "first_layer_height": 0.01, "layer_growth": 1.3, "layer_walls": "lower"}),
        ),
        3 => (
            "box_2d",
            json!({"nx": 6, "ny": 10, "lx": 1.0, "ly": 1.0, "wall_layers": 3, "target_y_plus": 1.0, "layer_reference_velocity": 1.0, "layer_reference_length": 1.0, "layer_growth": 1.2, "nu": 0.001}),
        ),
        4 => (
            "channel_2d",
            json!({"nx": 12, "ny": 10, "lx": 2.0, "ly": 0.5, "wall_layers": 3, "first_layer_height": 0.005, "layer_growth": 1.25}),
        ),
        5 => (
            "channel_2d_interface",
            json!({"nx": 6, "ny": 4, "nx_right": 8, "ny_right": 6, "lx": 2.0, "ly": 0.5, "depth": 0.1, "grading": 2.0}),
        ),
        6 => ("wedge_2d", json!({"nx": 12, "ny": 6})),
        7 => ("nozzle_2d", json!({"nx": 12, "ny": 6})),
        8 => (
            "cylinder_ogrid",
            json!({"nx": 24, "ny": 10, "r_in": 0.5, "r_out": 5.0, "grading": 4.0, "depth": 0.2}),
        ),
        9 => (
            "annulus_3d",
            json!({"nx": 16, "ny": 4, "nz": 4, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 2.0}),
        ),
        10 => (
            "annulus_3d_interface",
            json!({"nx": 16, "ny": 4, "nz": 2, "ny_right": 6, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 2.0}),
        ),
        11 => (
            "annulus_3d_stage",
            json!({"nx": 16, "ny": 4, "nz": 2, "nx_right": 24, "ny_right": 4, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5}),
        ),
        12 => (
            "annulus_3d_sector",
            json!({"nx": 6, "ny": 4, "nz": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "sector_angle": 40.0, "grading": 1.5}),
        ),
        13 => (
            "pipe_sweep",
            json!({"nx": 5, "ny": 3, "nz": 4, "r_out": 0.5, "lz": 1.0, "core_fraction": 0.4, "grading": 1.5, "periodic_z": true}),
        ),
        _ => unreachable!(),
    }
}

/// `params` with every count times `k`.
fn times(params: &Value, k: u64) -> Value {
    let mut p = params.clone();
    for c in COUNTS {
        if let Some(n) = p.get(c).and_then(Value::as_u64) {
            p[c] = json!(n * k);
        }
    }
    p
}

/// The generator case of `family` with `params` alone.
fn generator_case(family: &str, params: &Value) -> Case {
    let mut v = json!({"mesh": {"source": "generator", "generator": family}});
    for (p, x) in params.as_object().unwrap() {
        match p.as_str() {
            "nu" => v["physics"] = json!({"nu": x}),
            _ => v["mesh"][p] = x.clone(),
        }
    }
    Case::from_json(&v).expect("generator case reads")
}

fn generator_mesh(family: &str, params: &Value) -> Mesh {
    build_mesh(&generator_case(family, params)).expect("generator mesh builds")
}

fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1099{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

fn build(s: &McpServer, name: &str, family: &str, params: &Value) {
    let r = call(
        s,
        "build_mesh",
        json!({"family": family, "params": params, "name": name}),
    );
    assert_eq!(r["isError"], false, "{name}: {r}");
}

/// A case file on `file` with comments an edit keeps.
fn file_text(file: &str) -> String {
    format!("title = \"f1099\" # kept\n[mesh]\nsource = \"file\"\nfile = \"{file}\" # the mesh\n[physics]\nnu = 0.01 # kept too\n")
}

fn write_case(root: &Path, rel: &str, text: &str) {
    std::fs::write(root.join(rel), text).unwrap();
}

/// `refine_case_mesh` by 2 with the hash of the file as it is.
fn refine(s: &McpServer, root: &Path, rel: &str) -> Value {
    let h = hash_bytes(&std::fs::read(root.join(rel)).unwrap());
    rpc_call(
        s,
        "refine_case_mesh",
        json!({"case": rel, "factor": 2, "base_hash": h, "reason": "finer"}),
    )
}

/// The error of a refused call: (code, message).
fn error(r: &Value) -> (i64, String) {
    let e = match r.get("error") {
        Some(e) => e,
        None => &r["result"]["structuredContent"]["error"],
    };
    (
        e["code"].as_i64().unwrap_or(0),
        e["message"].as_str().unwrap_or_default().to_string(),
    )
}

fn read_back(file: &Path) -> Mesh {
    native_mesh::read_file(file)
        .expect("built file reads")
        .mesh
        .expect("a mesh")
}

/// Every file under `root` with its bytes (relative paths with `/`).
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn go(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                go(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    let mut out = BTreeMap::new();
    go(root, root, &mut out);
    out
}

fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).cloned().collect()
}

/// The lines `.rcfd/edits.jsonl` gained.
fn new_lines(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<Value> {
    let log = |x: &BTreeMap<String, Vec<u8>>| x.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
    String::from_utf8_lossy(&log(b)[log(a).len()..])
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// Differing values of the derived geometry: face centres, area vectors, cell centres, volumes.
fn geometry_diffs(a: &Mesh, b: &Mesh) -> usize {
    let bits = |m: &Mesh| -> Vec<u64> {
        [m.face_centres(), m.face_area_vectors(), m.cell_centres()]
            .into_iter()
            .flatten()
            .flatten()
            .chain(m.cell_volumes())
            .map(|x| x.to_bits())
            .collect()
    };
    let (x, y) = (bits(a), bits(b));
    x.iter().zip(&y).filter(|(p, q)| p != q).count() + x.len().abs_diff(y.len())
}

/// R1, R2: every family refined by the tool.
#[test]
fn r1_r2_the_refined_file_is_the_generator_mesh_at_twice_the_counts() {
    let root = setup("r1");
    let s = server(&root, Policy::default());
    let (mut n1, mut n2) = (0, 0);
    for i in 1..=N_M {
        let (family, params) = m(i);
        build(&s, &format!("m{i}"), family, &params);
        let rel = format!("cases/m{i}.toml");
        write_case(&root, &rel, &file_text(&format!("../meshes/m{i}.rcfdmesh")));
        let r = refine(&s, &root, &rel);
        let file = root.join(format!("meshes/m{i}_x2.rcfdmesh"));
        if r["result"]["isError"] != false || !file.is_file() {
            println!("R1 M{i} {family}: refused {r}: MISSED");
            continue;
        }
        let double = times(&params, 2);
        let (got, want) = (read_back(&file), generator_mesh(family, &double));
        let d = mesh_differences(&got, &want);
        let g = geometry_diffs(&got, &want);
        n1 += usize::from(d.is_empty() && g == 0);
        build(&s, &format!("direct{i}"), family, &double);
        let same = |ext: &str| {
            let read = |stem: String| std::fs::read(root.join(format!("meshes/{stem}.{ext}"))).unwrap();
            read(format!("m{i}_x2")) == read(format!("direct{i}"))
        };
        let (a, b) = (same("rcfdmesh"), same("recipe.json"));
        n2 += usize::from(a && b);
        println!(
            "R1 M{i} {family}: {} cells, differences {d:?}, {g} geometry values: {}; R2 file {}, recipe {}",
            got.n_cells(),
            met(d.is_empty() && g == 0),
            met(a),
            met(b)
        );
    }
    println!(
        "R1: {n1} of {N_M}: {}; R2: {n2} of {N_M}: {}",
        met(n1 == N_M),
        met(n2 == N_M)
    );
    assert_eq!((n1, n2), (N_M, N_M));
}

/// R3: what one refinement changes and says.
#[test]
fn r3_the_edit_the_cells_and_the_journal() {
    let root = setup("r3");
    let s = server(&root, Policy::default());
    std::fs::create_dir_all(root.join("cases/sub")).unwrap();
    let mut good = true;
    for (i, rel, up) in [(1, "cases/a.toml", "../"), (9, "cases/sub/b.toml", "../../")] {
        let (family, params) = m(i);
        build(&s, &format!("m{i}"), family, &params);
        write_case(&root, rel, &file_text(&format!("{up}meshes/m{i}.rcfdmesh")));
        let before = snapshot(&root);
        let v = ok(&refine(&s, &root, rel)["result"]);
        let after = snapshot(&root);
        let (old, new) = (
            format!("{up}meshes/m{i}.rcfdmesh"),
            format!("{up}meshes/m{i}_x2.rcfdmesh"),
        );
        let text = String::from_utf8(after[rel].clone()).unwrap();
        let ok_text = text == file_text(&new);
        let factor = if three_d(family) { 8 } else { 4 };
        let (c, f) = (
            generator_mesh(family, &params).n_cells(),
            generator_mesh(family, &times(&params, 2)).n_cells(),
        );
        let ok_cells = v["cells"] == c && v["cells_after"] == f && f == factor * c;
        let ok_reply = v["edits"] == json!([{"path": "mesh.file", "before": old, "after": new}])
            && v["mesh"]["path"] == format!("meshes/m{i}_x2.rcfdmesh")
            && v["mesh"]["reused"] == false
            && v["counts"][0]
                == json!({"path": "mesh.nx", "before": params["nx"], "after": params["nx"].as_u64().unwrap() * 2})
            && v["written"]["new_hash"] == hash_bytes(text.as_bytes());
        let lines = new_lines(&before, &after);
        let built: Vec<&Value> = lines.iter().filter(|l| l["kind"] == "mesh_built").collect();
        let edits: Vec<&Value> = lines.iter().filter(|l| l["path"] == rel).collect();
        let ok_lines = lines.len() == 2
            && built.len() == 1
            && edits.len() == 1
            && built[0]["who"] == "refine_case_mesh"
            && lines.iter().all(|l| l["reason"] == "finer");
        println!(
            "R3 {rel}: text {}; cells {} to {} against {c} and {f} {}; reply {}; {} journal lines {}",
            met(ok_text),
            v["cells"],
            v["cells_after"],
            met(ok_cells),
            met(ok_reply),
            lines.len(),
            met(ok_lines)
        );
        good &= ok_text && ok_cells && ok_reply && ok_lines;
    }
    assert!(good);
}

/// R4: refined twice, and a second case on the first mesh.
#[test]
fn r4_again_and_a_second_case_on_the_same_mesh() {
    let root = setup("r4");
    let s = server(&root, Policy::default());
    let (family, params) = m(5);
    build(&s, "duct", family, &params);
    for rel in ["cases/a.toml", "cases/b.toml"] {
        write_case(&root, rel, &file_text("../meshes/duct.rcfdmesh"));
    }
    ok(&refine(&s, &root, "cases/a.toml")["result"]);
    let first = snapshot(&root);
    let v = ok(&refine(&s, &root, "cases/b.toml")["result"]);
    let second = snapshot(&root);
    let touched: Vec<String> = changed(&first, &second)
        .into_iter()
        .filter(|f| f.starts_with("meshes/"))
        .collect();
    let ok_reuse =
        v["mesh"]["reused"] == true && touched.is_empty() && second["cases/b.toml"] == second["cases/a.toml"];
    ok(&refine(&s, &root, "cases/a.toml")["result"]);
    let d = mesh_differences(
        &read_back(&root.join("meshes/duct_x4.rcfdmesh")),
        &generator_mesh(family, &times(&params, 4)),
    );
    println!(
        "R4: a second case reuses the file, mesh files changed {touched:?}: {}; refined twice, differences {d:?}: {}",
        met(ok_reuse),
        met(d.is_empty())
    );
    assert!(ok_reuse && d.is_empty());
}

/// A native file with a 2 x 2 cavity and a recipe that says `nx` x `ny`, with `counts` as its recipe counts.
fn crafted(file: &Path, nx: u64, ny: u64, counts: Option<(u64, u64)>, with_recipe: bool) {
    let mesh = generator_mesh("cavity_2d", &json!({"nx": 2, "ny": 2}));
    let p = |v: Value| json!({"value": v, "default": false});
    let recipe = json!({"form": 1, "steps": [{"kind": "build", "family": "cavity_2d", "rcfd_version": "0",
        "params": {"lx": p(json!(1.0)), "ly": p(json!(1.0)), "nx": p(json!(nx)), "ny": p(json!(ny))}}]});
    let mut recipe_counts = BTreeMap::new();
    if let Some((a, b)) = counts {
        recipe_counts.insert("nx".to_string(), a);
        recipe_counts.insert("ny".to_string(), b);
    }
    let nm = NativeMesh {
        mesh: Some(mesh),
        provided: Provided {
            recipe_counts,
            ..Provided::default()
        },
        recipe: with_recipe.then_some(recipe),
        ..NativeMesh::default()
    };
    native_mesh::write_file(file, &nm).unwrap();
}

/// R5: refusals leave every file as it was.
#[test]
#[ignore = "record of the registered run: it expects words that row R5 does not register (ADR 1343 amendment 3); see r5_corrected_refusals_write_nothing"]
fn r5_refusals_write_nothing() {
    let root = setup("r5");
    let s = server(&root, Policy::default());
    let (family, params) = m(1);
    for name in ["a", "taken", "inline"] {
        build(&s, name, family, &params);
        write_case(
            &root,
            &format!("cases/{name}.toml"),
            &file_text(&format!("../meshes/{name}.rcfdmesh")),
        );
    }
    build(&s, "taken_x2", family, &params);
    write_case(
        &root,
        "cases/inline.toml",
        "title = \"i\"\nmesh = {source = \"file\", file = \"../meshes/inline.rcfdmesh\"}\n",
    );
    crafted(&root.join("meshes/huge.rcfdmesh"), 60_000, 2, Some((60_000, 2)), true);
    write_case(&root, "cases/huge.toml", &file_text("../meshes/huge.rcfdmesh"));
    let hash = |rel: &str| hash_bytes(&std::fs::read(root.join(rel)).unwrap());
    let args = |rel: &str, f: u64, h: String| json!({"case": rel, "factor": f, "base_hash": h});
    let cases = [
        (
            "stale hash",
            args("cases/a.toml", 2, hash("cases/taken.toml")),
            1200,
            "changed since it was read",
        ),
        (
            "taken name",
            args("cases/taken.toml", 2, hash("cases/taken.toml")),
            1004,
            "meshes/taken_x2.rcfdmesh",
        ),
        (
            "over the maximum",
            args("cases/huge.toml", 2, hash("cases/huge.toml")),
            1004,
            "mesh.nx would be 120000",
        ),
        (
            "factor 3",
            args("cases/a.toml", 3, hash("cases/a.toml")),
            -32602,
            "only 2",
        ),
        (
            "inline table",
            args("cases/inline.toml", 2, hash("cases/inline.toml")),
            1003,
            "edit_case cannot change",
        ),
    ];
    let mut n = 0;
    for (what, a, code, says) in &cases {
        let before = snapshot(&root);
        let (c, msg) = error(&rpc_call(&s, "refine_case_mesh", a.clone()));
        let diff = changed(&before, &snapshot(&root));
        let good = c == *code && msg.contains(says) && diff.is_empty();
        n += usize::from(good);
        println!("R5 {what}: {c} {msg:?}; files changed {diff:?}: {}", met(good));
    }
    println!("R5: {n} of {}: {}", cases.len(), met(n == cases.len()));
    assert_eq!(n, cases.len());
}

/// R5 as corrected by amendment 3 of ADR 1343: factor 3 is refused by the server's argument check, in its words.
#[test]
fn r5_corrected_refusals_write_nothing() {
    let root = setup("r5c");
    let s = server(&root, Policy::default());
    let (family, params) = m(1);
    for name in ["a", "taken", "inline"] {
        build(&s, name, family, &params);
        write_case(
            &root,
            &format!("cases/{name}.toml"),
            &file_text(&format!("../meshes/{name}.rcfdmesh")),
        );
    }
    build(&s, "taken_x2", family, &params);
    write_case(
        &root,
        "cases/inline.toml",
        "title = \"i\"\nmesh = {source = \"file\", file = \"../meshes/inline.rcfdmesh\"}\n",
    );
    crafted(&root.join("meshes/huge.rcfdmesh"), 60_000, 2, Some((60_000, 2)), true);
    write_case(&root, "cases/huge.toml", &file_text("../meshes/huge.rcfdmesh"));
    let hash = |rel: &str| hash_bytes(&std::fs::read(root.join(rel)).unwrap());
    let args = |rel: &str, f: u64, h: String| json!({"case": rel, "factor": f, "base_hash": h});
    let cases = [
        (
            "stale hash",
            args("cases/a.toml", 2, hash("cases/taken.toml")),
            1200,
            "changed since it was read",
        ),
        (
            "taken name",
            args("cases/taken.toml", 2, hash("cases/taken.toml")),
            1004,
            "meshes/taken_x2.rcfdmesh",
        ),
        (
            "over the maximum",
            args("cases/huge.toml", 2, hash("cases/huge.toml")),
            1004,
            "mesh.nx would be 120000",
        ),
        (
            "factor 3",
            args("cases/a.toml", 3, hash("cases/a.toml")),
            -32602,
            "'factor' must be one of",
        ),
        (
            "inline table",
            args("cases/inline.toml", 2, hash("cases/inline.toml")),
            1003,
            "edit_case cannot change",
        ),
    ];
    let mut n = 0;
    for (what, a, code, says) in &cases {
        let before = snapshot(&root);
        let (c, msg) = error(&rpc_call(&s, "refine_case_mesh", a.clone()));
        let diff = changed(&before, &snapshot(&root));
        let good = c == *code && msg.contains(says) && diff.is_empty();
        n += usize::from(good);
        println!("R5 {what}: {c} {msg:?}; files changed {diff:?}: {}", met(good));
    }
    println!("R5: {n} of {}: {}", cases.len(), met(n == cases.len()));
    assert_eq!(n, cases.len());
}

const WALL: &str = "velocity = \"fixed\"\n";

fn lid(energy: bool) -> String {
    let (e, hot) = if energy {
        (
            "[energy]\nenabled = true\n",
            "temperature = \"fixed\"\ntemperature_value = 1.0\n",
        )
    } else {
        ("", "")
    };
    format!("[physics]\nnu = 0.01\n{e}[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{hot}[boundaries.walls]\n{WALL}[solver]\nalgorithm = \"simple\"\nconvection = \"linear_upwind\"\n")
}

const ANNULAR: &str = "[physics]\nnu = 0.01\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

/// K1 to K7: (family, parameters, the rest of the case).
fn k(i: usize) -> (&'static str, Value, String) {
    match i {
        1 => ("cavity_2d", json!({"nx": 8, "ny": 8}), lid(false)),
        2 => ("cavity_2d", json!({"nx": 8, "ny": 8}), lid(true)),
        3 => (
            "box_2d",
            json!({"nx": 8, "ny": 8, "grading": 2.0}),
            format!("[physics]\nnu = 0.01\n[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.xmin]\n{WALL}[boundaries.xmax]\n{WALL}[boundaries.ymin]\n{WALL}[solver]\nalgorithm = \"simple\"\n"),
        ),
        4 => (
            "channel_2d_interface",
            json!({"nx": 6, "ny": 4, "nx_right": 8, "ny_right": 6}),
            format!("[physics]\nnu = 0.01\n[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.walls]\n{WALL}[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n"),
        ),
        5 => (
            "annulus_3d",
            json!({"nx": 16, "ny": 4, "nz": 4, "r_in": 0.5, "r_out": 1.0, "lz": 0.5}),
            ANNULAR.into(),
        ),
        6 => (
            "annulus_3d_interface",
            json!({"nx": 16, "ny": 4, "nz": 4, "ny_right": 8, "nz_right": 4, "r_in": 0.5, "r_out": 1.0, "lz": 0.5}),
            ANNULAR.into(),
        ),
        7 => (
            "cylinder_ogrid",
            json!({"nx": 24, "ny": 8, "r_in": 0.5, "r_out": 5.0, "grading": 4.0}),
            "[physics]\nnu = 0.05\n[boundaries.cylinder]\nvelocity = \"fixed\"\n[boundaries.farfield]\nvelocity = \"freestream\"\nvelocity_value = [1.0, 0.0, 0.0]\npressure = \"freestream\"\n[solver]\nalgorithm = \"simple\"\n".into(),
        ),
        _ => unreachable!(),
    }
}

/// The case of `rest` on `mesh` (its table) with `initial.method = method` and the coarse factor.
fn flow_case(mesh: Value, rest: &str, method: &str, factor: u64) -> Result<Case, Vec<Diagnostic>> {
    let mut v = Case::parse_toml(rest).expect("the physics read").tree.to_json();
    v["mesh"] = mesh;
    v["initial"]["method"] = json!(method);
    v["initial"]["coarse_factor"] = json!(factor);
    v["initial"]["coarse_iterations"] = json!(20);
    Case::from_json(&v)
}

fn generator_table(family: &str, params: &Value) -> Value {
    let mut t: Map<String, Value> = params.as_object().unwrap().clone();
    t.insert("source".into(), json!("generator"));
    t.insert("generator".into(), json!(family));
    Value::Object(t)
}

fn file_table(file: &Path) -> Value {
    json!({"source": "file", "file": file.to_string_lossy()})
}

/// The hashes of the fields and the flux at the start and after 5 iterations.
fn hashes(case: &Case) -> [u64; 2] {
    let mut sim = Simulation::new(case).expect("the case starts");
    let hash = |sim: &Simulation| {
        let mut b = Vec::new();
        for f in ["ux", "uy", "uz", "p", "T"] {
            for x in sim.field(f).unwrap_or_default() {
                b.extend_from_slice(&x.to_bits().to_le_bytes());
            }
        }
        for x in sim.flux() {
            b.extend_from_slice(&x.to_bits().to_le_bytes());
        }
        fnv1a(&b)
    };
    let start = hash(&sim);
    sim.run(5);
    [start, hash(&sim)]
}

/// FNV-1a, as `baseline_hashes.rs`.
fn fnv1a(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// C1, N3: the coarse pre-solve on the built file and on the generator.
#[test]
fn c1_the_coarse_pre_solve_gives_the_generator_bits() {
    let root = setup("c1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for i in 1..=7 {
        let (family, params, rest) = k(i);
        build(&s, &format!("k{i}"), family, &params);
        let file = root.join(format!("meshes/k{i}.rcfdmesh"));
        let g = hashes(&flow_case(generator_table(family, &params), &rest, "coarse", 2).expect("generator case"));
        let good = match flow_case(file_table(&file), &rest, "coarse", 2) {
            Ok(c) => {
                let f = hashes(&c);
                println!(
                    "C1 K{i} {family}: generator {g:016x?}, built file {f:016x?}: {}",
                    met(g == f)
                );
                g == f
            }
            Err(d) => {
                println!("C1 K{i} {family}: refused {d:?}: MISSED");
                false
            }
        };
        n += usize::from(good);
        if i == 1 {
            let u = hashes(&flow_case(file_table(&file), &rest, "uniform", 2).unwrap());
            println!(
                "N3 K1 without the coarse method: {u:016x?}: {}",
                met(u[0] != g[0] && u[1] != g[1])
            );
            assert!(u[0] != g[0] && u[1] != g[1]);
        }
    }
    println!("C1: {n} of 7: {}", met(n == 7));
    assert_eq!(n, 7);
}

/// C2: the scale and the transform of the case act on the coarse mesh too.
#[test]
fn c2_the_coarse_mesh_takes_the_steps_of_the_file() {
    let root = setup("c2");
    let s = server(&root, Policy::default());
    let (family, params, rest) = k(1);
    build(&s, "k", family, &params);
    let file = root.join("meshes/k.rcfdmesh");
    let run = |mesh: Value| hashes(&flow_case(mesh, &rest, "coarse", 2).expect("the case reads"));
    let mut scaled = file_table(&file);
    scaled["scale"] = json!(2.0);
    let mut large = params.clone();
    large["lx"] = json!(2.0);
    large["ly"] = json!(2.0);
    let (a, b) = (run(generator_table(family, &large)), run(scaled));
    println!(
        "C2 K8 scale: generator {a:016x?}, built file {b:016x?}: {}",
        met(a == b)
    );
    let turn = |mut t: Value| {
        t["transform"] = json!({"rotate_z_deg": 30.0});
        t
    };
    let (c, d) = (
        run(turn(generator_table(family, &params))),
        run(turn(file_table(&file))),
    );
    println!(
        "C2 K9 transform: generator {c:016x?}, built file {d:016x?}: {}",
        met(c == d)
    );
    assert!(a == b && c == d);
}

/// C3: where the generator path refuses the coarse method, the built file is refused at the same key.
#[test]
fn c3_both_paths_refuse_at_the_same_key() {
    let root = setup("c3");
    let s = server(&root, Policy::default());
    let mut good = true;
    let (cavity, square, _) = k(1);
    for (family, params, factor, key) in [
        (m(12).0, m(12).1, 2, "initial.method"),
        (m(11).0, m(11).1, 2, "initial.method"),
        (cavity, square, 3, "initial.coarse_factor"),
    ] {
        build(&s, family, family, &params);
        let file = root.join(format!("meshes/{family}.rcfdmesh"));
        let says = |mesh: Value| flow_case(mesh, ANNULAR, "coarse", factor).err().unwrap_or_default();
        let (g, f) = (says(generator_table(family, &params)), says(file_table(&file)));
        let at = |d: &[Diagnostic]| !d.is_empty() && d.iter().all(|x| x.path == key);
        println!(
            "C3 {family}: generator {g:?}; built file {f:?}: {}",
            met(at(&g) && at(&f))
        );
        good &= at(&g) && at(&f);
    }
    assert!(good);
}

fn case_on(file: &Path) -> Case {
    Case::from_json(&json!({"mesh": file_table(file)})).expect("a case on the file reads")
}

/// E1: the estimates of a built mesh are those of its generator.
#[test]
fn e1_estimates_read_the_recipe() {
    let root = setup("e1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for i in 1..=N_M {
        let (family, params) = m(i);
        build(&s, &format!("m{i}"), family, &params);
        let file = root.join(format!("meshes/m{i}.rcfdmesh"));
        let (g, f) = (generator_case(family, &params), case_on(&file));
        let all = |c: &Case| (estimate(c), cell_estimate(c), Plan::of(c).cells);
        let cells = read_back(&file).n_cells() as u64;
        let good = all(&g) == all(&f) && cell_estimate(&f) == Some(cells);
        n += usize::from(good);
        println!(
            "E1 M{i} {family}: generator {:?}, built file {:?}, {cells} cells: {}",
            all(&g),
            all(&f),
            met(good)
        );
    }
    println!("E1: {n} of {N_M}: {}", met(n == N_M));
    assert_eq!(n, N_M);
}

/// E2: a large built mesh is refused by its recipe's count, without its mesh.
#[test]
fn e2_a_large_built_mesh_is_refused_by_its_count() {
    let root = setup("e2");
    let file = root.join("meshes/large.rcfdmesh");
    crafted(&file, 2000, 2000, Some((2000, 2000)), true);
    let c = case_on(&file);
    let counts = (estimate(&c), cell_estimate(&c));
    let ok_counts = counts == (Some(4_000_000), Some(4_000_000));
    let out = root.join("previews");
    let req = Request::from_json(&json!({"session": "s", "dir": "previews"})).expect("a request");
    let p = mesh_preview::preview(&c, &out, &req, usize::MAX)
        .err()
        .map(|e| e.message);
    let ok_preview = p
        .as_ref()
        .is_some_and(|m| m.contains("about 4000000 cells") && m.contains("\"cavity_2d\""));
    let f = case_facts(&c, InText::NotDefault, Some(1_000_000));
    let ok_facts = matches!(
        f,
        Err(FactsError::TooLarge {
            cells: 4_000_000,
            limit: 1_000_000
        })
    );
    println!(
        "E2: estimates {counts:?} {}; preview {p:?} {}; facts refused by the count {}",
        met(ok_counts),
        met(ok_preview),
        met(ok_facts)
    );
    assert!(ok_counts && ok_preview && ok_facts);
}

/// Two hexahedra along x, as a Gmsh 2.2 file.
fn two_hexes() -> String {
    let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"root\"\n3 2 \"core\"\n$EndPhysicalNames\n$Nodes\n12\n");
    for i in 0..3 {
        for (j, (y, z)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            s += &format!("{} {i} {y} {z}\n", 4 * i + j + 1);
        }
    }
    s + "$EndNodes\n$Elements\n3\n1 3 2 1 1 1 2 3 4\n2 5 2 2 2 1 2 3 4 5 6 7 8\n3 5 2 2 2 5 6 7 8 9 10 11 12\n$EndElements\n"
}

/// The refusal of a refinement at B (`refine.rs`), for the file as the case writes it.
fn refused_today(file: &str) -> String {
    format!("the resolution is set by the mesh file {file}; a mesh file is not refined (its cells would have to be split, which the engine does not do): refine it in the program that made it")
}

/// The refusal of the coarse method at B (`init.rs`).
const COARSE_TODAY: &str = "the coarse pre-solve divides the cell counts of a generated mesh; an imported mesh (mesh.source = \"file\") has none";

/// N1: a mesh file without a recipe of counts is treated as before, and the texts are those of B.
#[test]
fn n1_a_mesh_file_without_a_recipe_keeps_todays_answers() {
    let root = setup("n1");
    let s = server(&root, Policy::default());
    let meshes = root.join("meshes");
    std::fs::create_dir_all(&meshes).unwrap();
    crafted(&meshes.join("plain.rcfdmesh"), 2, 2, None, false);
    crafted(&meshes.join("differ.rcfdmesh"), 4, 4, Some((2, 2)), true);
    std::fs::write(meshes.join("two.msh"), two_hexes()).unwrap();
    build(&s, "base", "cavity_2d", &json!({"nx": 4, "ny": 4}));
    let step =
        json!({"kind": "cell_zone", "name": "part", "select": {"by": "box", "min": [0, 0, -1], "max": [0.5, 1, 1]}});
    let r = call(
        &s,
        "define_region",
        json!({"recipe": "meshes/zoned.recipe.json", "source": "meshes/base.rcfdmesh", "step": step}),
    );
    assert_eq!(r["isError"], false, "{r}");
    build(
        &s,
        "fan",
        "axial_fan_sector",
        &json!({"n_up": 8, "n_chord": 12, "n_down": 8, "n_side": 10, "n_mid": 1, "n_span": 16, "n_gap": 7, "n_bl": 2, "growth": 1.2, "first_cell_height": 1e-3}),
    );
    let mut n = 0;
    let files = [
        ("plain.rcfdmesh", None),
        ("differ.rcfdmesh", None),
        ("two.msh", Some(2)),
        ("zoned.recipe.json", None),
        ("fan.rcfdmesh", None),
    ];
    for (name, count) in files {
        let rel = format!("cases/{}.toml", name.split('.').next().unwrap());
        let file = format!("../meshes/{name}");
        write_case(&root, &rel, &file_text(&file));
        let before = snapshot(&root);
        let (code, msg) = error(&refine(&s, &root, &rel));
        let diff = changed(&before, &snapshot(&root));
        let ok_refine = code == 1009 && msg == format!("{rel}: {}", refused_today(&file)) && diff.is_empty();
        let c = case_on(&meshes.join(name));
        let d = flow_case(file_table(&meshes.join(name)), &lid(false), "coarse", 2)
            .err()
            .unwrap_or_default();
        let ok_coarse = d.len() == 1 && d[0].path == "initial.method" && d[0].message == COARSE_TODAY;
        let all = (estimate(&c), cell_estimate(&c), Plan::of(&c).cells);
        let ok_count = all == (None, count, None);
        let good = ok_refine && ok_coarse && ok_count;
        n += usize::from(good);
        println!(
            "N1 {name}: refine {code} {msg:?}, files changed {diff:?} {}; coarse {d:?} {}; estimates {all:?} {}",
            met(ok_refine),
            met(ok_coarse),
            met(ok_count)
        );
    }
    println!("N1: {n} of 5: {}", met(n == 5));
    assert_eq!(n, 5);
}

/// N2: the ways without a project folder refuse a built mesh as before (ADR 1343 D5).
#[test]
fn n2_the_session_refine_keeps_its_answer() {
    let root = setup("n2");
    let s = server(&root, Policy::default());
    let (family, params) = m(1);
    build(&s, "a", family, &params);
    let file = root.join("meshes/a.rcfdmesh");
    let shown = file.to_string_lossy().into_owned();
    let lib =
        matches!(count_refinement(&case_on(&file), 2, None), Err(Refusal::MeshFile(m)) if m == refused_today(&shown));
    let svc = rcfd_api::service::Service::new(rcfd_api::service::ServiceConfig::default());
    svc.enable_ui();
    let ask = |method: &str, p: Value| {
        svc.handle_request(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": p}))
            .unwrap()
    };
    let made = ask("session.create", json!({"settings": {"mesh": file_table(&file)}}));
    let r = ask(
        "mesh.refine",
        json!({"session": made["result"]["session"], "factor": 2}),
    );
    let served = r["error"]["code"] == 1009 && r["error"]["message"] == refused_today(&shown);
    println!("N2: library {}; service {} {}", met(lib), r["error"], met(served));
    assert!(lib && served);
}
