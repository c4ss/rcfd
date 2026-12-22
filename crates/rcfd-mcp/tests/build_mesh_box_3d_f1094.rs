//! ADR 1361 (F-1094): the build family `box_3d` with its three sections, the layer stack its files record, and
//! `dynamic_mesh.deformation = "layering"` on such a file. B1 to B3, E1 to E4, L1 to L5, V1 and R1 of the registration.
//! The parameters, the records and the refusal texts are written out here, not taken from the code under test; "the
//! generator's mesh" is `rcfd_api::sim::build_mesh` of the generator case.

mod common;

use common::{call, ok, project, rpc_call, server};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_io::native_mesh::{self, mesh_differences, LayerStackRecord, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::layering::{ExtrudedStack, LayerStack, Section};
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

const PARAMS: [&str; 7] = ["lx", "ly", "lz", "nx", "ny", "nz", "section"];
const LAYERING: &str = "provided/layering";

fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1094{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

/// M1 to M5: the parameters of a call.
fn m(i: usize) -> Value {
    let sized = |s: &str| json!({"nx": 5, "ny": 3, "nz": 2, "lx": 1.5, "ly": 0.6, "lz": 0.4, "section": s});
    match i {
        1 => sized("box"),
        2 => sized("rectangles"),
        3 => sized("triangles"),
        4 => json!({}),
        5 => json!({"nx": 1, "ny": 4, "nz": 3}),
        _ => unreachable!(),
    }
}

/// The steady flow of M1 to M5: a lid over five walls.
const LID: &str = "[physics]\nnu = 0.1\nrho = 1.0\n[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"fixed\"\n[boundaries.zmax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 60\n";

/// ADR 0191's compressible piston, period 4, compressed and back.
const PISTON: &str = "[solver]\nalgorithm = \"compressible\"\nend_time = 8.0\n[compressible]\nflux = \"hllc\"\nreconstruction = \"tvd_van_leer\"\nrk_order = 3\ncfl = 0.4\ngamma = 1.4\n[compressible.initial.left]\ndensity = 1.0\npressure = 1.0\n[dynamic_mesh]\nenabled = true\ndeformation = \"layering\"\nmoving_patches = [\"xmax\"]\ndisplacement_expression_x = \"-0.3 [m] * (1 - cos(pi * t / 4 [s]))\"\n";

/// ADR 0257's `piso` channel with the piston at `sign` t^2.
fn channel(sign: i32) -> String {
    let open: String = ["ymin", "ymax", "zmin", "zmax"]
        .iter()
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"zero_gradient\"\n"))
        .collect();
    format!(
        "[physics]\nnu = 0.01\nrho = 1.0\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n{open}[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\ndt = 0.005\nend_time = 0.6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\n[dynamic_mesh]\nenabled = true\ndeformation = \"layering\"\nmoving_patches = [\"xmax\"]\ndisplacement_expression_x = \"{sign} [m/s^2] * t^2\"\n"
    )
}

/// P1 to P7: the parameters of the build and the rest of the case.
fn p(i: usize) -> (Value, String) {
    let tube = |s: &str| json!({"nx": 10, "ny": 1, "nz": 1, "lx": 1.0, "ly": 0.1, "lz": 0.1, "section": s});
    let duct = |s: &str| json!({"nx": 20, "ny": 2, "nz": 2, "lx": 1.0, "ly": 0.2, "lz": 0.2, "section": s});
    match i {
        1 => (tube("box"), PISTON.into()),
        2 => (tube("rectangles"), PISTON.into()),
        3 => (tube("triangles"), PISTON.into()),
        4 => (duct("rectangles"), channel(-1)),
        5 => (duct("triangles"), channel(-1)),
        6 => (duct("rectangles"), channel(1)),
        7 => (duct("triangles"), channel(1)),
        _ => unreachable!(),
    }
}

/// The `mesh` table of the generator case of a build call.
fn generator_table(params: &Value) -> Value {
    let mut t = params.clone();
    let section = t.as_object_mut().unwrap().remove("section");
    if let Some(s) = section {
        t["box_3d"] = json!({ "section": s });
    }
    t["source"] = json!("generator");
    t["generator"] = json!("box_3d");
    t
}

fn file_table(file: &Path) -> Value {
    json!({"source": "file", "file": file.to_string_lossy()})
}

/// The case of `rest` on `mesh` (its table).
fn on_mesh(mesh: Value, rest: &str) -> Result<Case, Vec<Diagnostic>> {
    let mut v = Case::parse_toml(rest).expect("the physics read").tree.to_json();
    v["mesh"] = mesh;
    Case::from_json(&v)
}

fn read_case(mesh: Value, rest: &str) -> Case {
    on_mesh(mesh, rest).unwrap_or_else(|d| panic!("the case reads: {d:?}"))
}

/// How a test reads a case: (its `mesh` table, the rest of it as TOML).
type Reader = fn(Value, &str) -> Case;

/// [`read_case`] as amendment 2 corrects it: the physics is read on a valid box, and the static checks are not run, so a case
/// that they refuse can be given to them.
fn read_unchecked(mesh: Value, rest: &str) -> Case {
    let valid = format!("[mesh]\ngenerator = \"box_3d\"\nnx = 20\n[mesh.box_3d]\nsection = \"rectangles\"\n{rest}");
    let mut v = Case::parse_toml(&valid)
        .expect("the physics read on a valid box")
        .tree
        .to_json();
    v["mesh"] = mesh;
    let mut c = Case::new();
    c.tree.set("", v).expect("the settings fit the schema");
    c
}

fn generator_mesh(params: &Value) -> Mesh {
    build_mesh(&read_case(generator_table(params), LID)).expect("the generator builds")
}

/// The file `build_mesh` writes for `params`.
fn build(s: &McpServer, root: &Path, name: &str, family: &str, params: &Value) -> (Value, PathBuf) {
    let r = call(
        s,
        "build_mesh",
        json!({"family": family, "params": params, "name": name}),
    );
    assert_eq!(r["isError"], false, "{name}: {r}");
    (
        r["structuredContent"].clone(),
        root.join(format!("meshes/{name}.rcfdmesh")),
    )
}

fn read(file: &Path) -> NativeMesh {
    native_mesh::read_file(file).expect("the built file reads")
}

/// The stack a box with `params` must record, built from the library's constructors: thresholds 0.4 and 1.6.
fn stack(params: &Map<String, Value>) -> LayerStackRecord {
    let n = |k: &str| params[k]["value"].as_u64().unwrap() as usize;
    let f = |k: &str| params[k]["value"].as_f64().unwrap();
    let (cross, size) = ([n("ny"), n("nz")], [f("ly"), f("lz")]);
    let section = match params["section"]["value"].as_str().unwrap() {
        "box" => {
            return LayerStackRecord::Planar(LayerStack::uniform(n("nx"), f("lx"), cross, size, 0.4, 1.6).unwrap())
        }
        "rectangles" => Section::rect(cross, size),
        _ => Section::rect_triangles(cross, size),
    };
    LayerStackRecord::Extruded(ExtrudedStack::uniform(section.unwrap(), n("nx"), f("lx"), 0.4, 1.6).unwrap())
}

/// B1: the parameters, the counts and the record of every build.
#[test]
fn b1_the_file_records_its_parameters_and_its_layer_stack() {
    let root = setup("b1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for i in 1..=5 {
        let given = m(i);
        let (reply, file) = build(&s, &root, &format!("m{i}"), "box_3d", &given);
        let nm = read(&file);
        let recipe = nm.recipe.clone().unwrap_or_default();
        let step = &recipe["steps"][0];
        let defaults = Case::new();
        let want: Map<String, Value> = PARAMS
            .iter()
            .map(|k| {
                let default = match *k {
                    "section" => json!("box"),
                    _ => defaults.get(&format!("mesh.{k}")).unwrap(),
                };
                let v = given.get(k).cloned();
                (
                    k.to_string(),
                    json!({"default": v.is_none(), "value": v.unwrap_or(default)}),
                )
            })
            .collect();
        let ok_params =
            step["family"] == "box_3d" && step["kind"] == "build" && step["params"] == Value::Object(want.clone());
        let ok_counts = nm.provided.recipe_counts.len() == 3
            && ["nx", "ny", "nz"]
                .iter()
                .all(|k| nm.provided.recipe_counts.get(*k).copied() == want[*k]["value"].as_u64());
        let layers = want["nx"]["value"].as_u64().unwrap();
        let record = nm
            .other
            .get(LAYERING)
            .and_then(|b| serde_json::from_slice::<Value>(b).ok());
        let inspected = ok(&call(
            &s,
            "inspect_mesh",
            json!({"path": format!("meshes/m{i}.rcfdmesh")}),
        ))["provided"]["layer_stack"]
            .clone();
        let said = &reply["provided"]["layer_stack"];
        let ok_record = if i == 5 {
            nm.provided.layer_stack.is_none() && record.is_none() && said.is_null() && inspected.is_null()
        } else {
            nm.provided.layer_stack == Some(stack(&want))
                && record == Some(json!({"axis": "x", "layers": layers, "piston_patch": "xmax"}))
                && said["layers"] == json!(layers)
                && said["axis"] == "x"
                && said["piston_patch"] == "xmax"
                && said["cells"] == reply["cells"]
                && *said == inspected
        };
        let good = ok_params && ok_counts && ok_record;
        n += usize::from(good);
        println!(
            "B1 M{i}: parameters {}; counts {:?} {}; record {record:?}, reply {said}: {}",
            met(ok_params),
            nm.provided.recipe_counts,
            met(ok_counts),
            met(ok_record)
        );
    }
    println!("B1: {n} of 5: {}", met(n == 5));
    assert_eq!(n, 5);
}

/// B2: refused builds, with the generator path's words.
#[test]
fn b2_refused_builds_say_what_the_generator_says() {
    let root = setup("b2");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for (params, legacy, key) in [
        (
            json!({"section": "hexagons"}),
            json!({"box_3d": {"section": "hexagons"}}),
            "box_3d.section",
        ),
        (
            json!({"nx": 1, "section": "rectangles"}),
            json!({"nx": 1, "box_3d": {"section": "rectangles"}}),
            "nx",
        ),
        (json!({"grading": 2.0}), json!({"grading": 2.0}), "grading"),
    ] {
        let mut t = legacy;
        t["source"] = json!("generator");
        t["generator"] = json!("box_3d");
        let said = match Case::from_json(&json!({ "mesh": t })) {
            Err(d) => d,
            Ok(c) => build_mesh(&c).err().unwrap_or_default(),
        };
        let said: Vec<String> = said
            .into_iter()
            .filter(|d| d.path == format!("mesh.{key}"))
            .map(|d| d.message)
            .collect();
        let r = rpc_call(
            &s,
            "build_mesh",
            json!({"family": "box_3d", "params": params, "name": "bad"}),
        );
        let e = &r["result"]["structuredContent"]["error"];
        let d = &e["data"]["diagnostics"][0];
        let at = format!("/params/{}", key.trim_start_matches("box_3d."));
        let msg = d["message"].as_str().unwrap_or_default();
        let good = e["code"] == 1003
            && d["path"] == json!(at)
            && !said.is_empty()
            && said.iter().all(|t| !t.is_empty() && msg.contains(t.as_str()))
            && !root.join("meshes/bad.rcfdmesh").exists()
            && !root.join("meshes/bad.recipe.json").exists();
        n += usize::from(good);
        println!(
            "B2 {params}: {} at {} ({msg}); the generator says {said:?}: {}",
            e["code"],
            d["path"],
            met(good)
        );
    }
    println!("B2: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// B3: `verify`, and a changed recipe.
#[test]
fn b3_verify_rebuilds_the_file() {
    let root = setup("b3");
    let s = server(&root, Policy::default());
    let verify = |name: &str| ok(&call(&s, "build_mesh", json!({"name": name, "verify": true})))["equal"] == true;
    let mut n = 0;
    for i in 1..=5 {
        build(&s, &root, &format!("m{i}"), "box_3d", &m(i));
        let equal = verify(&format!("m{i}"));
        n += usize::from(equal);
        println!("B3 M{i}: equal {equal}");
    }
    let path = root.join("meshes/m2.recipe.json");
    let mut recipe: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    recipe["steps"][0]["params"]["section"]["value"] = json!("triangles");
    std::fs::write(&path, serde_json::to_string_pretty(&recipe).unwrap()).unwrap();
    let changed = verify("m2");
    let good = n == 5 && !changed;
    println!(
        "B3: {n} of 5 equal; with another section in M2's recipe equal {changed}: {}",
        met(good)
    );
    assert!(good);
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The rule of `case_hashes_w48u.rs` `walk`, written again.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for p in rd.flatten().map(|e| e.path()) {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "runs" && name != "target" && name != "reference" {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

/// The fenced TOML blocks of the documents under `dir`: (file, block text), as `case_hashes_w48u.rs` reads them.
fn doc_blocks(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    for p in std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
        if p.is_dir() {
            doc_blocks(&p, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            let text = std::fs::read_to_string(&p).unwrap();
            let mut block: Option<String> = None;
            for line in text.lines() {
                let t = line.trim_start();
                match &mut block {
                    None if t.starts_with("```toml") => block = Some(String::new()),
                    Some(b) if t.starts_with("```") => {
                        out.push((p.clone(), std::mem::take(b)));
                        block = None;
                    }
                    Some(b) => {
                        b.push_str(line);
                        b.push('\n');
                    }
                    None => {}
                }
            }
        }
    }
}

/// I: the cases of the inventory on the generator `box_3d`.
fn inventory() -> Vec<(String, Case)> {
    let r = repo();
    let mut files = Vec::new();
    walk(&r.join("cases"), &mut files);
    for p in ["quick-start", "wind-tunnel"] {
        for d in ["cases", "meshes"] {
            walk(&r.join("example-projects").join(p).join(d), &mut files);
        }
    }
    for c in std::fs::read_dir(r.join("crates")).unwrap().flatten() {
        walk(&c.path().join("tests").join("fixtures"), &mut files);
    }
    let mut blocks = Vec::new();
    doc_blocks(&r.join("docs"), &mut blocks);
    let loaded = files.iter().map(|f| (f.display().to_string(), Case::load(f)));
    let written = blocks
        .iter()
        .map(|(f, t)| (f.display().to_string(), Case::parse_toml_in(t, f.parent().unwrap())));
    loaded
        .chain(written)
        .filter_map(|(at, c)| Some((at, c.ok()?)))
        .filter(|(_, c)| c.get("mesh.source").unwrap() == "generator" && c.get("mesh.generator").unwrap() == "box_3d")
        .collect()
}

/// A case of E1 to E4: its name, the generator case, and the same case on the built file.
struct Pair {
    name: String,
    gen: Case,
    file: Case,
    path: PathBuf,
}

/// M1 to M5 with the lid, P1 to P7 and I, each built through the tool.
fn pairs(tag: &str, reader: Reader) -> Vec<Pair> {
    let root = setup(tag);
    let s = server(&root, Policy::default());
    let mut out = Vec::new();
    let own = (1..=5)
        .map(|i| (format!("M{i}"), m(i), LID.to_string()))
        .chain((1..=7).map(|i| (format!("P{i}"), p(i).0, p(i).1)));
    for (name, params, rest) in own {
        let (_, path) = build(&s, &root, &name, "box_3d", &params);
        out.push(Pair {
            gen: reader(generator_table(&params), &rest),
            file: reader(file_table(&path), &rest),
            name,
            path,
        });
    }
    for (k, (at, gen)) in inventory().into_iter().enumerate() {
        let params: Map<String, Value> = PARAMS
            .iter()
            .map(|p| match *p {
                "section" => (p.to_string(), gen.get("mesh.box_3d.section").unwrap()),
                _ => (p.to_string(), gen.get(&format!("mesh.{p}")).unwrap()),
            })
            .collect();
        let (_, path) = build(&s, &root, &format!("i{k}"), "box_3d", &Value::Object(params));
        let mut v = gen.tree.to_json();
        let mesh = v["mesh"].as_object_mut().unwrap();
        for key in PARAMS.iter().chain(&["box_3d", "generator"]) {
            mesh.remove(*key);
        }
        mesh.insert("source".into(), json!("file"));
        mesh.insert("file".into(), json!(path.to_string_lossy()));
        out.push(Pair {
            name: format!("I {at}"),
            file: Case::from_json_in(&v, &gen.base_dir).expect("the inventory case reads on the file"),
            gen,
            path,
        });
    }
    out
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

/// E1, E2: the file holds the generator's mesh and its derived geometry, bit for bit.
fn check_e1_e2(reader: Reader) {
    let all = pairs("e1", reader);
    let (mut n1, mut n2) = (0, 0);
    for x in &all {
        let want = build_mesh(&x.gen).expect("the generator builds");
        let got = read(&x.path).mesh.expect("a mesh");
        let d = mesh_differences(&got, &want);
        let hash = build_mesh(&x.file).map(|m| m.content_hash());
        let e1 = d.is_empty() && hash == Ok(want.content_hash());
        let g = geometry_diffs(&got, &want);
        n1 += usize::from(e1);
        n2 += usize::from(g == 0);
        println!(
            "E1 {}: {} cells, differences {d:?}, hash {hash:x?} against {:x}: {}; E2 {g} values differ: {}",
            x.name,
            got.n_cells(),
            want.content_hash(),
            met(e1),
            met(g == 0)
        );
    }
    let inline = std::fs::read_to_string(repo().join("crates/rcfd-api/tests/baseline_hashes.rs")).unwrap();
    let none = !inline.contains("box_3d");
    println!(
        "E1: {n1}, E2: {n2} of {} (want 13); baseline_hashes.rs names box_3d: {}: {}",
        all.len(),
        !none,
        met((n1, n2, all.len()) == (13, 13, 13) && none)
    );
    assert_eq!((n1, n2, all.len()), (13, 13, 13));
    assert!(none, "a case of baseline_hashes.rs uses box_3d; the inventory needs it");
}

/// FNV-1a, as `baseline_hashes.rs`.
fn fnv1a(b: impl Iterator<Item = u8>) -> u64 {
    b.fold(0xcbf2_9ce4_8422_2325_u64, |h, x| {
        (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The hash of the bits of `fields` (those the run has) and of the face flux.
fn hash_of(sim: &Simulation, fields: &[&str]) -> u64 {
    let values: Vec<f64> = fields
        .iter()
        .filter_map(|f| sim.field(f).ok())
        .flatten()
        .chain(sim.flux().iter().copied())
        .collect();
    fnv1a(values.iter().flat_map(|x| x.to_bits().to_le_bytes()))
}

/// E3: 60 iterations on the built file give the bits of the generator path.
fn check_e3(reader: Reader) {
    let run = |c: &Case| {
        Simulation::new(c).map(|mut s| (s.run(60), hash_of(&s, &["ux", "uy", "p", "T"]), s.failure().is_none()))
    };
    let (mut n, mut all) = (0, 0);
    for x in pairs("e3", reader).iter().filter(|x| !x.name.starts_with('P')) {
        let (g, f) = (run(&x.gen), run(&x.file));
        let good = matches!((&g, &f), (Ok(g), Ok(f)) if g == f && g.0 > 0 && g.2);
        all += 1;
        n += usize::from(good);
        println!("E3 {}: generator {g:x?}, built file {f:x?}: {}", x.name, met(good));
    }
    println!("E3: {n} of {all} (want 6): {}", met((n, all) == (6, 6)));
    assert_eq!((n, all), (6, 6));
}

/// A layering run to its end: the cells after every step and the hash of the last state.
fn layered(c: &Case) -> Result<(Vec<usize>, u64), Vec<Diagnostic>> {
    let mut s = Simulation::new(c)?;
    let mut cells = vec![s.geom.n_cells()];
    loop {
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        cells.push(s.geom.n_cells());
        if done {
            return Ok((cells, hash_of(&s, &["rho", "ux", "uy", "uz", "p", "T"])));
        }
    }
}

/// E4: layering on the built file gives the bits of the generator path, through every layer change.
fn check_e4(reader: Reader) {
    let (mut n, mut all) = (0, 0);
    for x in pairs("e4", reader).iter().filter(|x| x.name.starts_with('P')) {
        let (g, f) = (layered(&x.gen), layered(&x.file));
        let changes = |up: bool| match &g {
            Ok((c, _)) => c
                .windows(2)
                .filter(|w| if up { w[1] > w[0] } else { w[1] < w[0] })
                .count(),
            Err(_) => 0,
        };
        let (added, removed) = (changes(true), changes(false));
        let moved = match x.name.as_str() {
            "P1" | "P2" | "P3" => added > 0 && removed > 0,
            _ => added + removed > 0,
        };
        let same = matches!((&g, &f), (Ok(g), Ok(f)) if g == f);
        all += 1;
        n += usize::from(same && moved);
        println!(
            "E4 {}: {} steps, {removed} layers removed, {added} added, hash {:x?}; built file {:x?}, equal {same}: {}",
            x.name,
            g.as_ref().map_or(0, |r| r.0.len() - 1),
            g.as_ref().map(|r| r.1),
            f.as_ref().map(|r| r.1),
            met(same && moved)
        );
    }
    println!("E4: {n} of {all} (want 7): {}", met((n, all) == (7, 7)));
    assert_eq!((n, all), (7, 7));
}

/// The message at `mesh.source` of the static check and of the start of the run, `None` where it is not refused there.
fn refusals(c: &Case) -> [Option<String>; 2] {
    let at = |d: Vec<Diagnostic>| d.into_iter().find(|d| d.path == "mesh.source").map(|d| d.message);
    [
        at(rcfd_api::dynmesh::check(c)),
        at(Simulation::new(c).err().unwrap_or_default()),
    ]
}

/// `nm` changed by `edit` and written as `name`.
fn planted(root: &Path, name: &str, nm: &NativeMesh, edit: impl FnOnce(&mut NativeMesh)) -> PathBuf {
    let mut nm = nm.clone();
    edit(&mut nm);
    let file = root.join(format!("meshes/{name}.rcfdmesh"));
    native_mesh::write_file(&file, &nm).unwrap();
    file
}

/// Each file refused at `mesh.source` by both checks with every word of its list: how many are.
fn refused_naming(id: &str, reader: Reader, files: &[(&str, PathBuf, &[&str])]) -> usize {
    let mut n = 0;
    for (what, file, words) in files {
        let got = refusals(&reader(file_table(file), PISTON));
        let good = got.iter().all(|g| {
            g.as_ref().is_some_and(|t| {
                t.starts_with("layering needs the generated mesh") && words.iter().all(|w| t.contains(w))
            })
        });
        n += usize::from(good);
        println!("{id} {what}: {got:?}: {}", met(good));
    }
    println!("{id}: {n} of {}: {}", files.len(), met(n == files.len()));
    n
}

/// L1: a file without the record, or without the recipe behind it, is refused by name.
fn check_l1(reader: Reader) {
    let root = setup("l1");
    let s = server(&root, Policy::default());
    let (_, cavity) = build(&s, &root, "cavity", "cavity_2d", &json!({"nx": 4, "ny": 4}));
    let (_, one) = build(&s, &root, "one", "box_3d", &m(5));
    let (_, m1) = build(&s, &root, "m1", "box_3d", &m(1));
    let nm = read(&m1);
    let neither = planted(&root, "neither", &nm, |f| {
        f.provided.layer_stack = None;
        f.other.remove(LAYERING);
    });
    let no_axis = planted(&root, "no_axis", &nm, |f| {
        f.other.remove(LAYERING);
    });
    let no_recipe = planted(&root, "no_recipe", &nm, |f| f.recipe = None);
    let gmsh = root.join("meshes/cad.msh");
    std::fs::copy(
        repo().join("crates/rcfd-io/tests/data/region_roles/cad_export.msh"),
        &gmsh,
    )
    .unwrap();
    let stack = "holds no section 'provided/layer_stack'";
    let n = refused_naming(
        "L1",
        reader,
        &[
            ("a cavity", cavity, &[stack]),
            ("a box of one layer", one, &[stack]),
            ("neither section", neither, &[stack]),
            ("no axis and patch", no_axis, &["holds no section 'provided/layering'"]),
            ("no recipe", no_recipe, &["holds no build recipe of the family box_3d"]),
            ("a Gmsh file", gmsh, &[stack]),
        ],
    );
    assert_eq!(n, 6);
}

/// L2: a record that does not fit the recipe is refused, though the mesh is untouched.
fn check_l2(reader: Reader) {
    let root = setup("l2");
    let s = server(&root, Policy::default());
    let (_, m1) = build(&s, &root, "m1", "box_3d", &m(1));
    let (_, m2) = build(&s, &root, "m2", "box_3d", &m(2));
    let (nm, extruded) = (read(&m1), read(&m2).provided.layer_stack);
    // the untouched file is taken, so what refuses the others is what was planted
    let clean = refusals(&reader(file_table(&m1), PISTON));
    let record = |key: &'static str, v: Value| {
        move |f: &mut NativeMesh| {
            let mut r: Value = serde_json::from_slice(&f.other[LAYERING]).unwrap();
            r[key] = v;
            f.other.insert(LAYERING.into(), r.to_string().into_bytes());
        }
    };
    let planar = |edit: fn(&mut LayerStack)| {
        move |f: &mut NativeMesh| match &mut f.provided.layer_stack {
            Some(LayerStackRecord::Planar(s)) => edit(s),
            other => panic!("M1 records a planar stack, not {other:?}"),
        }
    };
    let plant = |name: &str, edit: Box<dyn FnOnce(&mut NativeMesh)>| planted(&root, name, &nm, edit);
    let files: Vec<(&str, PathBuf, &[&str])> = vec![
        (
            "axis y",
            plant("axis", Box::new(record("axis", json!("y")))),
            &["records axis = \"y\"", "builds \"x\""],
        ),
        (
            "4 layers",
            plant("layers", Box::new(record("layers", json!(4)))),
            &["records layers = 4", "builds 5"],
        ),
        (
            "piston xmin",
            plant("xmin", Box::new(record("piston_patch", json!("xmin")))),
            &["records piston_patch = \"xmin\"", "builds \"xmax\""],
        ),
        (
            "piston ymax",
            plant("ymax", Box::new(record("piston_patch", json!("ymax")))),
            &["records piston_patch = \"ymax\"", "builds \"xmax\""],
        ),
        (
            "a stack of 4 layers",
            plant(
                "stack4",
                Box::new(planar(|s| {
                    *s = LayerStack::uniform(4, 1.5, [3, 2], [0.6, 0.4], 0.4, 1.6).unwrap()
                })),
            ),
            &["another set of layer planes"],
        ),
        (
            "h0 one bit larger",
            plant("h0", Box::new(planar(|s| s.h0 = f64::from_bits(s.h0.to_bits() + 1)))),
            &["another layer height"],
        ),
        (
            "the extruded stack of M2",
            plant(
                "extruded",
                Box::new(move |f: &mut NativeMesh| f.provided.layer_stack = extruded),
            ),
            &["another form"],
        ),
        (
            "a recipe of 4 layers",
            plant(
                "recipe4",
                Box::new(|f: &mut NativeMesh| {
                    f.recipe.as_mut().unwrap()["steps"][0]["params"]["nx"]["value"] = json!(4);
                    f.provided.recipe_counts.insert("nx".into(), 4);
                }),
            ),
            &["records layers = 5", "builds 4"],
        ),
    ];
    let n = refused_naming("L2", reader, &files);
    println!("L2: the untouched file {clean:?}: {}", met(clean == [None, None]));
    assert_eq!(n, 8);
    assert_eq!(clean, [None, None]);
}

/// L3: a record and a recipe that fit each other do not carry a mesh they do not describe.
/// The periodic pair is made on `pair`: its file's name and parameters, the rest of the case and the offset.
fn check_l3(reader: Reader, pair: (&str, Value, String, f64)) {
    let root = setup("l3");
    let s = server(&root, Policy::default());
    let (_, m1) = build(&s, &root, "m1", "box_3d", &m(1));
    let nm = read(&m1);
    let longer = planted(&root, "longer", &nm, |f| {
        let mut params = m(1);
        params["lx"] = json!(f64::from_bits(1.5f64.to_bits() + 1));
        f.mesh = Some(generator_mesh(&params));
    });
    let renamed = planted(&root, "renamed", &nm, |f| {
        let mut t = f.mesh.as_ref().unwrap().topology().clone();
        t.patches.iter_mut().find(|p| p.name == "ymin").unwrap().name = "side".into();
        f.mesh = Some(Mesh::from_topology(t).unwrap());
    });
    let with = |key: &str, v: Value| {
        let mut t = file_table(&m1);
        t[key] = v;
        t
    };
    let (name, params, rest, offset) = pair;
    let (_, pair_file) = build(&s, &root, name, "box_3d", &params);
    let mut paired = file_table(&pair_file);
    paired["periodic_pairs"] =
        json!({"y": {"a": "ymin", "b": "ymax", "type": "translational", "offset": [0.0, offset, 0.0]}});
    let mut n = 0;
    for (what, mesh, rest) in [
        ("one bit longer", file_table(&longer), PISTON),
        ("ymin renamed", file_table(&renamed), PISTON),
        ("mesh.scale 2", with("scale", json!(2.0)), PISTON),
        ("a periodic pair", paired, rest.as_str()),
    ] {
        let got = refusals(&reader(mesh, rest))[1].clone();
        let good = got
            .as_ref()
            .is_some_and(|t| t.contains("the case's mesh is not the one that the file's recipe builds"));
        n += usize::from(good);
        println!("L3 {what}: {got:?}: {}", met(good));
    }
    let turned = |mut mesh: Value| {
        mesh["transform"] = json!({"rotate_z_deg": 360.0});
        let c = reader(mesh, PISTON);
        (rcfd_api::dynmesh::check(&c).is_empty(), Simulation::new(&c).is_ok())
    };
    let (g, f) = (turned(generator_table(&m(1))), turned(file_table(&m1)));
    println!(
        "L3: {n} of 4: {}; turned by 360 degrees, (check, start) taken: generator {g:?}, file {f:?}: {}",
        met(n == 4),
        met(g == f)
    );
    assert_eq!(n, 4);
    assert_eq!(g, f);
}

/// L4, L5: the texts of the base, on the generator path and where a file reaches them.
fn check_l4_l5(reader: Reader) {
    let root = setup("l4");
    let s = server(&root, Policy::default());
    let (_, m1) = build(&s, &root, "m1", "box_3d", &m(1));
    let needs_section = "layering with piso / pimple needs the extruded layer stack (F-257, ADR 0213): set [mesh.box_3d] section = \"rectangles\" or \"triangles\"";
    let mut on_file = file_table(&m1);
    on_file["box_3d"] = json!({"section": "triangles"});
    let mut n = 0;
    let rows = [
        (
            "L4 box_2d",
            json!({"source": "generator", "generator": "box_2d"}),
            PISTON.to_string(),
            "mesh.generator",
            "layering needs mesh.generator = \"box_3d\": a uniform stack of nx layers along x whose last plane, the patch xmax, is the piston (ADR 0191 W3)",
        ),
        (
            "L4 piso with box",
            generator_table(&m(1)),
            channel(-1),
            "dynamic_mesh.deformation",
            needs_section,
        ),
        (
            "L4 nx 1",
            generator_table(&m(5)),
            PISTON.to_string(),
            "mesh.nx",
            "layering needs at least 2 layers (mesh.nx >= 2)",
        ),
        (
            "L4 the table on a file",
            on_file,
            PISTON.to_string(),
            "mesh.box_3d.section",
            "section = \"triangles\" belongs to mesh.generator = \"box_3d\"; remove the table [mesh.box_3d] or use that generator",
        ),
        (
            "L5 piso on the file of M1",
            file_table(&m1),
            channel(-1),
            "dynamic_mesh.deformation",
            needs_section,
        ),
    ];
    for (what, mesh, rest, path, text) in rows {
        let d = rcfd_api::dynmesh::check(&reader(mesh, &rest));
        let good = d.len() == 1 && d[0].path == path && d[0].message == text;
        n += usize::from(good);
        println!("{what}: {d:?}: {}", met(good));
    }
    println!("L4 and L5: {n} of 5: {}", met(n == 5));
    assert_eq!(n, 5);
}

/// A case file of the project on `meshes/<name>`; its path in the project.
fn case_file(root: &Path, name: &str, rest: &str) -> String {
    let rel = format!("cases/{name}.toml");
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/{name}.rcfdmesh\"\n{rest}");
    std::fs::write(root.join(&rel), text).unwrap();
    rel
}

/// V1: `validate_case` takes a built box and names what another file lacks.
#[test]
fn v1_validate_case_takes_a_built_box() {
    let root = setup("v1");
    let s = server(&root, Policy::default());
    let errors = |rel: &str| -> Vec<Value> {
        let v = ok(&call(&s, "validate_case", json!({ "case": rel })));
        v["diagnostics"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|d| d["severity"] == "error")
            .collect()
    };
    let (mut n, mut named) = (0, 0);
    for i in [1, 4] {
        let (params, rest) = p(i);
        let (_, file) = build(&s, &root, &format!("p{i}"), "box_3d", &params);
        let got = errors(&case_file(&root, &format!("p{i}"), &rest));
        n += usize::from(got.is_empty());
        println!("V1 P{i}: errors {got:?}: {}", met(got.is_empty()));
        planted(&root, &format!("bare{i}"), &read(&file), |f| {
            f.provided.layer_stack = None;
        });
        let got = errors(&case_file(&root, &format!("bare{i}"), &rest));
        let good = got.iter().any(|d| {
            d["path"] == "mesh.source"
                && d["message"]
                    .as_str()
                    .is_some_and(|t| t.contains("'provided/layer_stack'"))
        });
        named += usize::from(good);
        println!("V1 P{i} without its stack: errors {got:?}: {}", met(good));
    }
    println!("V1: {n} of 2 taken, {named} of 2 named: {}", met((n, named) == (2, 2)));
    assert_eq!((n, named), (2, 2));
}

/// R1: a refined built box is the generator's at twice the counts, with the record of its own layers.
#[test]
fn r1_a_refined_box_records_its_own_layers() {
    let root = setup("r1");
    let s = server(&root, Policy::default());
    let (params, rest) = p(5);
    build(&s, &root, "p5", "box_3d", &params);
    let rel = case_file(&root, "p5", &rest);
    let hash = hash_bytes(&std::fs::read(root.join(&rel)).unwrap());
    let r = rpc_call(
        &s,
        "refine_case_mesh",
        json!({"case": rel, "factor": 2, "base_hash": hash, "reason": "finer"}),
    );
    assert_eq!(r["result"]["isError"], false, "{r}");
    let nm = read(&root.join("meshes/p5_x2.rcfdmesh"));
    let mut double = params;
    for (k, v) in [("nx", 40), ("ny", 4), ("nz", 4)] {
        double[k] = json!(v);
    }
    let d = mesh_differences(nm.mesh.as_ref().unwrap(), &generator_mesh(&double));
    let record: Value = serde_json::from_slice(&nm.other[LAYERING]).unwrap();
    let case = Case::load(&root.join(&rel)).expect("the refined case reads");
    let starts = Simulation::new(&case).map(|s| s.geom.n_cells());
    let good = d.is_empty()
        && record == json!({"axis": "x", "layers": 40, "piston_patch": "xmax"})
        && starts == Ok(40 * 4 * 4 * 2);
    println!(
        "R1: differences {d:?}, record {record}, the case starts with {starts:?} cells: {}",
        met(good)
    );
    assert!(good);
}

// The seven tests of the registered run, whose helper could not read a layering case, and the corrected ones.

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_e1_e2_the_file_holds_the_generator_mesh"]
fn e1_e2_the_file_holds_the_generator_mesh() {
    check_e1_e2(read_case);
}

#[test]
fn corrected_e1_e2_the_file_holds_the_generator_mesh() {
    check_e1_e2(read_unchecked);
}

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_e3_runs_give_the_generator_bits"]
fn e3_runs_give_the_generator_bits() {
    check_e3(read_case);
}

#[test]
fn corrected_e3_runs_give_the_generator_bits() {
    check_e3(read_unchecked);
}

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_e4_layering_on_the_file_gives_the_generator_bits"]
fn e4_layering_on_the_file_gives_the_generator_bits() {
    check_e4(read_case);
}

#[test]
fn corrected_e4_layering_on_the_file_gives_the_generator_bits() {
    check_e4(read_unchecked);
}

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_l1_a_file_without_the_record_is_refused_by_name"]
fn l1_a_file_without_the_record_is_refused_by_name() {
    check_l1(read_case);
}

#[test]
fn corrected_l1_a_file_without_the_record_is_refused_by_name() {
    check_l1(read_unchecked);
}

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_l2_a_planted_record_is_refused_not_believed"]
fn l2_a_planted_record_is_refused_not_believed() {
    check_l2(read_case);
}

#[test]
fn corrected_l2_a_planted_record_is_refused_not_believed() {
    check_l2(read_unchecked);
}

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_l3_a_mesh_that_the_recipe_does_not_build_is_refused"]
fn l3_a_mesh_that_the_recipe_does_not_build_is_refused() {
    check_l3(read_case, pair_on_piston());
}

#[test]
#[ignore = "record of the corrected run: the compressible solver refuses its periodic pair before this item's check (ADR 1361 amendment 3); see corrected2_l3_a_mesh_that_the_recipe_does_not_build_is_refused"]
fn corrected_l3_a_mesh_that_the_recipe_does_not_build_is_refused() {
    check_l3(read_unchecked, pair_on_piston());
}

/// The pair of the first two runs, in the compressible piston case.
fn pair_on_piston() -> (&'static str, Value, String, f64) {
    ("m1_pair", m(1), PISTON.into(), 0.6)
}

#[test]
fn corrected2_l3_a_mesh_that_the_recipe_does_not_build_is_refused() {
    let (params, rest) = p(4);
    let open = |patch: &str| format!("[boundaries.{patch}]\nvelocity = \"zero_gradient\"\n");
    let rest = rest.replace(&open("ymin"), "").replace(&open("ymax"), "");
    check_l3(read_unchecked, ("p4_pair", params, rest, 0.2));
}

#[test]
#[ignore = "record of the registered run: its helper cannot read a layering case (ADR 1361 amendment 2); see corrected_l4_l5_the_other_refusals_keep_their_texts"]
fn l4_l5_the_other_refusals_keep_their_texts() {
    check_l4_l5(read_case);
}

#[test]
fn corrected_l4_l5_the_other_refusals_keep_their_texts() {
    check_l4_l5(read_unchecked);
}
