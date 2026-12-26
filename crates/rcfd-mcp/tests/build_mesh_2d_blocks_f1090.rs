//! ADR 1257 (F-1090), checks of ADR 0999: the build families of the 2-D block generators in the project tool `build_mesh`
//! (`box_2d`, `channel_2d`, `channel_2d_interface`, `wedge_2d`, `nozzle_2d`). P1 to P3, V1, DC, G0, and E1 to E3 of
//! ADR 0942 on the cases of the inventory that use the five generators and the registered cases R1 to R12. The inventory
//! walk and the helpers are those of `build_mesh_annulus_pipe_f1091.rs`, written again here (that file is an existing test
//! and is not edited); the family parameter names are written again from ADR 0999's D1, independently of
//! `rcfd_workspace::build`, and "the legacy mesh" is `rcfd_api::sim::build_mesh` of the case as written.

mod common;

use common::*;
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{self, Lattice, NativeMesh, Provided};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::gen::{axis_coords, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_project::Project;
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

/// The families of ADR 0999 D1: (name, parameters, counts).
const FAMS: [(&str, &[&str], &[&str]); 5] = [
    (
        "box_2d",
        &[
            "first_layer_height",
            "grading",
            "layer_growth",
            "layer_reference_length",
            "layer_reference_velocity",
            "layer_u_tau",
            "layer_walls",
            "lx",
            "ly",
            "nu",
            "nx",
            "ny",
            "periodic_x",
            "periodic_y",
            "target_y_plus",
            "wall_layers",
        ],
        &["nx", "ny"],
    ),
    (
        "channel_2d",
        &[
            "depth",
            "first_layer_height",
            "grading",
            "layer_growth",
            "layer_reference_length",
            "layer_reference_velocity",
            "layer_u_tau",
            "layer_walls",
            "lx",
            "ly",
            "nu",
            "nx",
            "ny",
            "target_y_plus",
            "wall_layers",
        ],
        &["nx", "ny"],
    ),
    (
        "channel_2d_interface",
        &["depth", "grading", "lx", "ly", "nx", "nx_right", "ny", "ny_right"],
        &["nx", "ny", "nx_right", "ny_right"],
    ),
    (
        "wedge_2d",
        &["lx", "ly", "nx", "ny", "ramp_angle", "ramp_start"],
        &["nx", "ny"],
    ),
    (
        "nozzle_2d",
        &["exit_height", "lx", "ly", "nx", "ny", "throat_height"],
        &["nx", "ny"],
    ),
];

fn fam(name: &str) -> (&'static [&'static str], &'static [&'static str]) {
    let f = FAMS.iter().find(|f| f.0 == name).expect("a family of ADR 0999");
    (f.1, f.2)
}

/// The case key of a parameter (ADR 0999 D2).
fn key(p: &str) -> String {
    if p == "nu" {
        "physics.nu".into()
    } else {
        format!("mesh.{p}")
    }
}

/// A fresh project; its canonical root.
fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1090{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

/// Every file under `root` with its bytes (relative paths with `/`).
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn go(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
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

/// The files whose bytes differ (added, removed or changed).
fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).cloned().collect()
}

/// A refused call: (code, the first diagnostic's path, its message).
fn refusal(s: &McpServer, args: Value) -> (Option<i64>, Value, String) {
    let r = rpc_call(s, "build_mesh", args);
    let e = &r["result"]["structuredContent"]["error"];
    (
        e["code"].as_i64().or(r["error"]["code"].as_i64()),
        e["data"]["diagnostics"][0]["path"].clone(),
        e["data"]["diagnostics"][0]["message"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    )
}

/// The `[mesh]` section of a generator with `params`.
fn mesh_text(family: &str, params: &Value) -> String {
    let mut t = format!("[mesh]\ngenerator = \"{family}\"\n");
    for (k, v) in params.as_object().unwrap() {
        t.push_str(&format!("{k} = {v}\n"));
    }
    t
}

/// The legacy case of `family` with `params` alone.
fn legacy_case(family: &str, params: &Value) -> Result<Case, Vec<Diagnostic>> {
    let mut v = json!({"mesh": {"source": "generator", "generator": family}});
    for (p, x) in params.as_object().unwrap() {
        match p.as_str() {
            "nu" => v["physics"] = json!({"nu": x}),
            _ => v["mesh"][p] = x.clone(),
        }
    }
    Case::from_json(&v)
}

fn legacy(family: &str, params: &Value) -> Mesh {
    rcfd_api::sim::build_mesh(&legacy_case(family, params).expect("legacy case reads")).expect("legacy mesh builds")
}

/// What the legacy path says of the case: every diagnostic, or none when it builds.
fn legacy_says(family: &str, params: &Value) -> Vec<Diagnostic> {
    match legacy_case(family, params) {
        Err(d) => d,
        Ok(c) => rcfd_api::sim::build_mesh(&c).err().unwrap_or_default(),
    }
}

const WALL: &str = "velocity = \"fixed\"\n";

/// Body A of ADR 0999: a lid over three walls.
fn body_a(nu: f64) -> String {
    format!(
        "[physics]\nnu = {nu}\n[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.xmin]\n{WALL}[boundaries.xmax]\n{WALL}[boundaries.ymin]\n{WALL}[solver]\nalgorithm = \"simple\"\nconvection = \"linear_upwind\"\nmax_iterations = 60\n"
    )
}

/// Body C of ADR 0999: a channel with an inlet, an outlet and walls.
fn body_c(nu: f64) -> String {
    format!(
        "[physics]\nnu = {nu}\n[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.walls]\n{WALL}[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 60\n"
    )
}

/// Body P of ADR 0999: a flow driven along the periodic y direction between two walls.
fn body_p() -> String {
    format!(
        "[physics]\nnu = 0.01\nbody_force = [0.0, 1.0, 0.0]\n[boundaries.xmin]\n{WALL}[boundaries.xmax]\n{WALL}[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 60\n"
    )
}

/// Bodies S (`ymax` = extrapolate) and N (`ymax` = slip): the tables of `cases/wedge/wedge.toml`.
fn body_s(ymax: &str) -> String {
    format!(
        "[solver]\nalgorithm = \"compressible\"\nend_time = 3.0\n[compressible]\nflux = \"hllc\"\nreconstruction = \"tvd_van_leer\"\nrk_order = 3\ncfl = 0.4\ngamma = 1.4\n[compressible.initial.left]\ndensity = 1.0\nvelocity = [2.0, 0.0, 0.0]\npressure = 0.7142857142857143\n[boundaries.xmin]\ncompressible_bc = \"fixed\"\ndensity_value = 1.0\nvelocity_value = [2.0, 0.0, 0.0]\npressure_value = 0.7142857142857143\n[boundaries.xmax]\ncompressible_bc = \"extrapolate\"\n[boundaries.ymax]\ncompressible_bc = \"{ymax}\"\n[boundaries.ymin]\ncompressible_bc = \"slip\"\n"
    )
}

const N_REG: usize = 12;

/// The registered case Ri (i = 1 to 12): (family, the mesh keys given, the rest of the case text).
fn reg(i: usize) -> (&'static str, Value, String) {
    match i {
        1 => (
            "box_2d",
            json!({"nx": 8, "ny": 10, "lx": 2.0, "ly": 1.0, "grading": 2.0, "wall_layers": 4, "first_layer_height": 0.01, "layer_growth": 1.3, "layer_walls": "lower"}),
            body_a(0.01),
        ),
        2 => (
            "box_2d",
            json!({"nx": 6, "ny": 10, "lx": 1.0, "ly": 1.0, "wall_layers": 3, "target_y_plus": 1.0, "layer_reference_velocity": 1.0, "layer_reference_length": 1.0, "layer_growth": 1.2}),
            body_a(0.001),
        ),
        3 => (
            "box_2d",
            json!({"nx": 6, "ny": 4, "lx": 1.0, "ly": 0.5, "periodic_y": true}),
            body_p(),
        ),
        4 => (
            "channel_2d",
            json!({"nx": 12, "ny": 8, "lx": 2.0, "ly": 0.5, "depth": 0.2, "grading": 3.0}),
            body_c(0.01),
        ),
        5 => (
            "channel_2d",
            json!({"nx": 12, "ny": 10, "lx": 2.0, "ly": 0.5, "wall_layers": 3, "first_layer_height": 0.005, "layer_growth": 1.25}),
            body_c(0.001),
        ),
        6 => (
            "channel_2d",
            json!({"nx": 12, "ny": 8, "lx": 2.0, "ly": 0.5, "wall_layers": 2, "target_y_plus": 2.0, "layer_reference_velocity": 1.0, "layer_reference_length": 2.0, "layer_walls": "lower"}),
            body_c(0.0001),
        ),
        7 => (
            "channel_2d_interface",
            json!({"nx": 6, "ny": 4, "nx_right": 8, "ny_right": 6, "lx": 2.0, "ly": 0.5, "depth": 0.1, "grading": 2.0}),
            body_c(0.01),
        ),
        8 => ("channel_2d_interface", json!({"nx": 6, "ny": 4}), body_c(0.01)),
        9 => ("wedge_2d", json!({"nx": 30, "ny": 10}), body_s("extrapolate")),
        10 => (
            "wedge_2d",
            json!({"nx": 30, "ny": 10, "lx": 1.0, "ly": 0.5, "ramp_start": 0.0, "ramp_angle": 25.0}),
            body_s("extrapolate"),
        ),
        11 => (
            "nozzle_2d",
            json!({"nx": 30, "ny": 8, "lx": 1.0, "ly": 0.2, "throat_height": 0.1, "exit_height": 0.15}),
            body_s("slip"),
        ),
        12 => ("nozzle_2d", json!({"nx": 30, "ny": 8}), body_s("slip")),
        _ => unreachable!(),
    }
}

fn reg_case(i: usize) -> Case {
    let (f, p, rest) = reg(i);
    Case::parse_toml(&format!("{}{rest}", mesh_text(f, &p))).expect("registered case parses")
}

fn read_back(file: &Path) -> Mesh {
    native_mesh::read_file(file)
        .expect("built file reads")
        .mesh
        .expect("a mesh")
}

/// The build call of a case: every parameter of its family with the case's value.
fn build_params(k: &Case, family: &str) -> Map<String, Value> {
    fam(family)
        .0
        .iter()
        .map(|p| (p.to_string(), k.get(&key(p)).unwrap()))
        .collect()
}

/// P1: a call with no parameter builds the family's defaults and records every one of them.
#[test]
fn p1_each_family_materialises_its_defaults() {
    let root = setup("p1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for (f, names, counts) in FAMS {
        let r = call(&s, "build_mesh", json!({"family": f, "params": {}, "name": f}));
        let is_result = r["isError"] == false;
        let v = r["structuredContent"].clone();
        let text = std::fs::read_to_string(root.join(format!("meshes/{f}.recipe.json"))).unwrap_or_default();
        let rec: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let step = &rec["steps"][0];
        let defaults = legacy_case(f, &json!({})).expect("default case");
        let want: Map<String, Value> = names
            .iter()
            .map(|p| {
                (
                    p.to_string(),
                    json!({"value": defaults.get(&key(p)).unwrap(), "default": true}),
                )
            })
            .collect();
        let ok_params = step["params"] == Value::Object(want) && step["family"] == f && step["kind"] == "build";
        let want_counts: BTreeMap<String, u64> = counts
            .iter()
            .map(|c| (c.to_string(), defaults.get(&key(c)).unwrap().as_u64().unwrap()))
            .collect();
        let nm = native_mesh::read_file(root.join(format!("meshes/{f}.rcfdmesh")));
        let ok_native = nm
            .as_ref()
            .is_ok_and(|nm| nm.recipe.as_ref() == Some(&rec) && nm.provided.recipe_counts == want_counts);
        let ok_reply = v["provided"]["recipe_counts"] == json!(want_counts);
        let g = legacy(f, &json!({}));
        let hash = nm.ok().and_then(|nm| nm.mesh).map(|m| m.content_hash());
        let ok_mesh = hash == Some(g.content_hash()) && v["content_hash"] == format!("{:016x}", g.content_hash());
        let good = is_result && ok_params && ok_native && ok_reply && ok_mesh;
        n += usize::from(good);
        println!(
            "P1 {f}: a result {is_result}; params {}: {}; native recipe and counts {want_counts:?}: {}; reply counts: {}; {} cells, hash {:016x}: {}",
            step["params"],
            met(ok_params),
            met(ok_native),
            met(ok_reply),
            g.n_cells(),
            g.content_hash(),
            met(ok_mesh)
        );
    }
    println!("P1: {n} of 5 families as stated: {}", met(n == 5));
    assert_eq!(n, 5);
}

/// A refused call with its place and what its message must satisfy.
type Refused = (String, Value, String, Box<dyn Fn(&str) -> bool>);

/// Run the refused calls: each must give 1003 at its place, a message as stated, and change no file.
fn refused_as_stated(check: &str, s: &McpServer, root: &Path, cases: &[Refused]) -> usize {
    let mut n = 0;
    for (label, args, at, want) in cases {
        let before = snapshot(root);
        let (code, path, dmsg) = refusal(s, args.clone());
        let diff = changed(&before, &snapshot(root));
        let good = code == Some(1003) && path == *at && want(&dmsg) && diff.is_empty();
        n += usize::from(good);
        println!(
            "{check} {label}: code {code:?} at {path} (want {at}); message {dmsg:?}; files changed {diff:?}: {}",
            met(good)
        );
    }
    println!(
        "{check}: {n} of {} refused as stated: {}",
        cases.len(),
        met(n == cases.len())
    );
    n
}

/// The parameter names a refusal lists after "valid: ".
fn valid_list(m: &str) -> Vec<String> {
    let list = m.split("valid: ").nth(1).unwrap_or_default();
    let list = list.split(';').next().unwrap_or_default();
    list.split(", ").map(|x| x.trim().to_string()).collect()
}

/// The first generator of `mesh.generator` that is not a build family, or `nope` (ADR 1257, edit 1).
fn not_a_family(listed: &str) -> String {
    let families = valid_list(listed);
    let schema = rcfd_api::schema::case_schema().to_json_schema();
    let names = schema["properties"]["mesh"]["properties"]["generator"]["enum"].as_array();
    names
        .expect("the enumeration of mesh.generator")
        .iter()
        .filter_map(Value::as_str)
        .find(|n| !families.iter().any(|f| f == n))
        .unwrap_or("nope")
        .to_string()
}

/// P2: the families and the parameters a refusal lists.
#[test]
fn p2_the_families_and_their_parameters() {
    let root = setup("p2");
    let s = server(&root, Policy::default());
    let other = not_a_family(&refusal(&s, json!({"family": "nope", "name": "a"})).2);
    let mut cases: Vec<Refused> = vec![(
        "(i) nope".into(),
        json!({"family": "nope", "name": "a"}),
        "/family".into(),
        Box::new(|m: &str| m.contains("cavity_2d, box_2d, channel_2d, channel_2d_interface, wedge_2d, nozzle_2d")),
    )];
    let cavity: (&str, &[&str], &[&str]) = ("cavity_2d", &["lx", "ly", "nx", "ny"], &["nx", "ny"]);
    for (f, names, _) in [cavity].into_iter().chain(FAMS) {
        cases.push((
            format!("(ii) {f}"),
            json!({"family": f, "params": {"zz": 1}, "name": "a"}),
            "/params/zz".into(),
            Box::new(move |m: &str| valid_list(m) == names),
        ));
    }
    let is_generator = other != "nope";
    cases.push((
        format!("(iii) {other}"),
        json!({"family": other, "name": "a"}),
        "/family".into(),
        Box::new(move |m: &str| !is_generator || m.contains("not yet a build family")),
    ));
    let n = refused_as_stated("P2", &s, &root, &cases);
    assert_eq!((n, cases.len()), (8, 8));
}

/// P3: every refusal of today's `check_mesh_options` and of the generators keeps its text.
#[test]
fn p3_refusals_keep_todays_text() {
    let root = setup("p3");
    let s = server(&root, Policy::default());
    let mut cases: Vec<Refused> = Vec::new();
    // (a) the options a family does not use
    for (f, names, _) in FAMS {
        let mut keys = vec![
            ("periodic_z", json!(true)),
            ("core_fraction", json!(0.3)),
            ("r_interface", json!(0.5)),
            ("isotropic_interface", json!(true)),
            ("sector_angle", json!(30.0)),
        ];
        if f != "box_2d" {
            keys.push(("periodic_x", json!(true)));
            keys.push(("periodic_y", json!(true)));
        }
        if !matches!(f, "box_2d" | "channel_2d") {
            keys.push(("wall_layers", json!(3)));
        }
        if matches!(f, "wedge_2d" | "nozzle_2d") {
            keys.push(("grading", json!(2.0)));
        }
        for (k, v) in keys {
            let mut params = Map::new();
            params.insert(k.into(), v);
            let params = Value::Object(params);
            let said: Vec<String> = legacy_says(f, &params)
                .into_iter()
                .filter(|d| d.path == format!("mesh.{k}"))
                .map(|d| d.message)
                .collect();
            cases.push((
                format!("(a) {f} {k}"),
                json!({"family": f, "params": params, "name": "a"}),
                format!("/params/{k}"),
                Box::new(move |m: &str| {
                    valid_list(m) == names && !said.is_empty() && said.iter().all(|t| !t.is_empty() && m.contains(t))
                }),
            ));
        }
    }
    let n_a = cases.len();
    // (b) values the generator refuses
    for (f, params, at) in [
        ("box_2d", json!({"wall_layers": 3}), "wall_layers"),
        (
            "box_2d",
            json!({"wall_layers": 3, "target_y_plus": 1.0, "layer_u_tau": 1.0, "nu": 0.0}),
            "nu",
        ),
        (
            "box_2d",
            json!({"wall_layers": 3, "target_y_plus": 1.0}),
            "target_y_plus",
        ),
        (
            "channel_2d",
            json!({"ny": 7, "wall_layers": 2, "first_layer_height": 0.01}),
            "wall_layers",
        ),
        ("wedge_2d", json!({"ramp_angle": 70.0}), "ramp_angle"),
        ("nozzle_2d", json!({"throat_height": 0.0}), "throat_height"),
        ("channel_2d_interface", json!({"nx_right": -1}), "nx_right"),
    ] {
        let said = legacy_says(f, &params).into_iter().next().map(|d| d.message);
        cases.push((
            format!("(b) {f} {params}"),
            json!({"family": f, "params": params, "name": "b"}),
            format!("/params/{at}"),
            Box::new(move |m: &str| said.as_deref() == Some(m) && !m.is_empty()),
        ));
    }
    println!("P3: {n_a} calls of (a), {} of (b)", cases.len() - n_a);
    let n = refused_as_stated("P3", &s, &root, &cases);
    assert_eq!((n, n_a, cases.len()), (45, 38, 45));
}

/// V1: verify rebuilds the file of every registered case, the counts of the second block among them.
#[test]
fn v1_verify_rebuilds_each_family() {
    let root = setup("v1");
    let s = server(&root, Policy::default());
    for i in 1..=N_REG {
        let f = reg(i).0;
        let params = build_params(&reg_case(i), f);
        ok(&call(
            &s,
            "build_mesh",
            json!({"family": f, "params": params, "name": format!("r{i}")}),
        ));
    }
    let mut n = 0;
    for i in 1..=N_REG {
        let before = snapshot(&root);
        let v = ok(&call(
            &s,
            "build_mesh",
            json!({"name": format!("r{i}"), "verify": true}),
        ));
        let diff = changed(&before, &snapshot(&root));
        let good = v["equal"] == true && diff.is_empty();
        n += usize::from(good);
        println!(
            "V1 R{i}: equal {} (first difference {}); files changed {diff:?}: {}",
            v["equal"],
            v["first_difference"],
            met(good)
        );
    }
    let rp = root.join("meshes/r7.recipe.json");
    let mut rec: Value = serde_json::from_str(&std::fs::read_to_string(&rp).unwrap()).unwrap();
    rec["steps"][0]["params"]["nx_right"]["value"] = json!(9);
    std::fs::write(&rp, format!("{}\n", serde_json::to_string_pretty(&rec).unwrap())).unwrap();
    let v = ok(&call(&s, "build_mesh", json!({"name": "r7", "verify": true})));
    let ok_changed = v["equal"] == false;
    println!(
        "V1: {n} of {N_REG} equal: {}; R7 with nx_right 9 in its recipe: equal {}: {}",
        met(n == N_REG),
        v["equal"],
        met(ok_changed)
    );
    assert!(n == N_REG && ok_changed);
}

/// DC: a `cavity_2d` call writes the bytes it wrote before the 2-D block families.
#[test]
fn dc_cavity_2d_writes_the_bytes_it_wrote() {
    let root = setup("dc");
    let s = server(&root, Policy::default());
    let given = json!({"nx": 8, "ny": 5, "lx": 2.0});
    ok(&call(
        &s,
        "build_mesh",
        json!({"family": "cavity_2d", "params": given, "name": "p"}),
    ));
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": "cavity_2d",
            "params": {
                "lx": {"value": 2.0, "default": false},
                "ly": {"value": 1.0, "default": true},
                "nx": {"value": 8, "default": false},
                "ny": {"value": 5, "default": false},
            },
            "rcfd_version": env!("CARGO_PKG_VERSION"),
        }],
    });
    // ADR 1364 D1: a built cavity records its base lattice
    let sides = ["walls", "walls", "walls", "lid", "frontAndBack", "frontAndBack"];
    let lattice = Lattice {
        coords: [(8, 2.0), (5, 1.0), (1, 0.25)].map(|(n, l)| axis_coords(n, l, Grading::Uniform).unwrap()),
        axes: [true, true, false],
        max_level: 0,
        patches: sides.map(|s| {
            let empty = s == "frontAndBack";
            (s.to_string(), if empty { PatchKind::Empty } else { PatchKind::Wall })
        }),
    };
    let want = NativeMesh {
        mesh: Some(legacy("cavity_2d", &given)),
        provided: Provided {
            lattice: Some(lattice),
            recipe_counts: [("nx".to_string(), 8), ("ny".to_string(), 5)].into_iter().collect(),
            ..Provided::default()
        },
        recipe: Some(recipe.clone()),
        ..NativeMesh::default()
    };
    let bytes = std::fs::read(root.join("meshes/p.rcfdmesh")).unwrap();
    let text = std::fs::read_to_string(root.join("meshes/p.recipe.json")).unwrap();
    let ok_mesh = bytes == native_mesh::to_bytes(&want).unwrap();
    let ok_recipe = text == format!("{}\n", serde_json::to_string_pretty(&recipe).unwrap());
    println!(
        "DC: {} bytes of the mesh file: {}; {} bytes of the recipe: {}",
        bytes.len(),
        met(ok_mesh),
        text.len(),
        met(ok_recipe)
    );
    assert!(ok_mesh && ok_recipe);
}

/// G0: the tool's entry in the live list is the golden's.
#[test]
fn g0_the_build_mesh_entry_equals_the_golden() {
    let golden: Value = serde_json::from_str(include_str!("golden/tools_list_project_f270.json")).unwrap();
    let root = setup("g0");
    let s = server(&root, Policy::default());
    let live = s
        .handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}))
        .unwrap();
    let entry = |v: &Value| -> Vec<Value> {
        let tools = v["tools"].as_array().cloned().unwrap_or_default();
        tools.into_iter().filter(|t| t["name"] == "build_mesh").collect()
    };
    let (a, b) = (entry(&live["result"]), entry(&golden));
    let good = a.len() == 1 && a == b;
    println!(
        "G0: build_mesh listed {} time(s) live, {} in the golden, equal: {}",
        a.len(),
        b.len(),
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
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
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

/// The fenced TOML blocks of `docs/**/*.md`: (file, block text), as `case_hashes_w48u.rs` reads them.
fn doc_blocks() -> Vec<(PathBuf, String)> {
    fn md(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut es: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                md(&p, out);
            } else if p.extension().is_some_and(|e| e == "md") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    md(&repo().join("docs"), &mut files);
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let mut block: Option<String> = None;
        for line in text.lines() {
            match &mut block {
                None if line.trim_start().starts_with("```toml") => block = Some(String::new()),
                Some(b) if line.trim_start().starts_with("```") => {
                    out.push((f.clone(), std::mem::take(b)));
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
    out
}

fn fnv(b: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for x in b {
        h ^= u64::from(*x);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The heated-cavity case of `baseline_hashes.rs` (its lines 24 to 65), written again.
const HEATED: &str = r#"
[mesh]
generator = "box_2d"
nx = 24
ny = 24
lx = 1.0
ly = 1.0
grading = 4.0
[physics]
nu = 0.71
rho = 1.0
cp = 1.0
conductivity = 1.0
reference_temperature = 0.5
thermal_expansion = 1.0
gravity = [0.0, -710.0, 0.0]
[energy]
enabled = true
[initial]
temperature = 0.5
[boundaries.xmin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 1.0
[boundaries.xmax]
velocity = "fixed"
temperature = "fixed"
temperature_value = 0.0
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "ALG"
convection = "tvd_van_leer"
alpha_u = 0.8
max_iterations = 60
end_time = 0.2
dt = 0.005
"#;

/// The registered (steps, hash) of `baseline_hashes.rs` that fall on the five generators (ADR 0999: 7 values).
const REGISTERED: [(&str, usize, u64); 7] = [
    ("baseline_hashes inline heated simple", 60, 0x30a23d946786fd8a),
    ("baseline_hashes inline heated simplec", 60, 0x7d35b1f2f7fcc4b7),
    ("baseline_hashes inline heated piso", 40, 0xfe7b5aa0a252ec0f),
    ("cases/packed_bed/packed_bed.toml", 16, 0xfb46cdfee5d0d781),
    ("cases/sod/sod.toml", 60, 0xe1612365139bf898),
    ("cases/wedge/wedge.toml", 60, 0xe198a93b898bd79b),
    ("cases/channel/kepsilon_channel.toml", 60, 0x6ddc55969af2a835),
];

/// The number of cases: 17 of the inventory and the 12 registered.
const N_CASES: usize = 29;

/// The cases of the inventory that use the five generators, then R1 to R12: (source, case).
fn inventory() -> Vec<(String, Case)> {
    let r = repo();
    let mut files = Vec::new();
    walk(&r.join("cases"), &mut files);
    for p in ["quick-start", "wind-tunnel"] {
        walk(&r.join("example-projects").join(p).join("cases"), &mut files);
        walk(&r.join("example-projects").join(p).join("meshes"), &mut files);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests").join("fixtures"), &mut files);
    }
    let rel = |p: &Path| {
        p.strip_prefix(&r)
            .map(|q| q.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.display().to_string())
    };
    let mut out: Vec<(String, Case)> = Vec::new();
    let mut keep = |src: String, c: Result<Case, Vec<rcfd_api::case::Diagnostic>>| {
        if let Ok(c) = c {
            let s = |k: &str| {
                c.get(k)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default()
            };
            let n = |k: &str| c.get(k).ok().and_then(|v| v.as_u64()).unwrap_or(0);
            if s("mesh.source") == "generator"
                && FAMS.iter().any(|f| f.0 == s("mesh.generator"))
                && n("mesh.nx") * n("mesh.ny") <= 400_000
            {
                out.push((src, c));
            }
        }
    };
    for f in &files {
        keep(rel(f), Case::load(f));
    }
    for (f, text) in doc_blocks() {
        let parsed = Case::parse_toml_in(&text, f.parent().unwrap());
        keep(format!("{} block {:016x}", rel(&f), fnv(text.as_bytes())), parsed);
    }
    for alg in ["simple", "simplec", "piso"] {
        keep(
            format!("baseline_hashes inline heated {alg}"),
            Case::parse_toml(&HEATED.replace("\"ALG\"", &format!("\"{alg}\"\nsimplec_wall_compensation = false"))),
        );
    }
    for i in 1..=N_REG {
        out.push((format!("R{i}"), reg_case(i)));
    }
    out
}

/// The case's JSON with `edit` applied to its `mesh` table, read again against the case's folder.
fn with_mesh(c: &Case, edit: impl FnOnce(&mut Map<String, Value>)) -> Case {
    let mut v = c.tree.to_json();
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        edit(m);
    }
    Case::from_json_in(&v, &c.base_dir).expect("edited case reads")
}

fn generator(k: &Case) -> String {
    k.get("mesh.generator")
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// The out-of-scope refusals (F-1095, F-1099): adaptation or the coarse pre-solve on a mesh file.
fn out_of_scope(d: &[Diagnostic]) -> bool {
    d.iter().any(|x| {
        (x.path == "mesh.source" && x.message.starts_with("a mesh file is not available with [mesh.adapt]"))
            || (x.path == "initial.method" && x.message.contains("an imported mesh (mesh.source = \"file\") has none"))
    })
}

/// K with `mesh.file` naming the built file and the generator and the family's mesh keys removed (`physics.nu` is kept).
fn k_file(k: &Case, file: &Path) -> Result<Case, Vec<Diagnostic>> {
    let mut v = k.tree.to_json();
    let names = fam(&generator(k)).0;
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        m.remove("generator");
        for p in names.iter().filter(|p| **p != "nu") {
            m.remove(*p);
        }
        m.insert("source".into(), json!("file"));
        m.insert("file".into(), json!(file.to_string_lossy()));
    }
    Case::from_json_in(&v, &k.base_dir)
}

/// The inventory built through the tool: (source, K, the legacy mesh without the transform, path of the built file).
fn built_inventory(tag: &str) -> Vec<(String, Case, Mesh, PathBuf)> {
    let root = setup(tag);
    let s = server(&root, Policy::default());
    let mut out = Vec::new();
    for (i, (src, k)) in inventory().into_iter().enumerate() {
        let f = generator(&k);
        let name = format!("k{i}");
        let r = call(
            &s,
            "build_mesh",
            json!({"family": f, "params": build_params(&k, &f), "name": name}),
        );
        assert_eq!(r["isError"], false, "{src}: {r}");
        let g0 = rcfd_api::sim::build_mesh(&with_mesh(&k, |m| {
            m.remove("transform");
        }))
        .expect("legacy mesh");
        out.push((src, k, g0, root.join(format!("meshes/{name}.rcfdmesh"))));
    }
    out
}

/// The cases of the registered values that `inv` lacks.
fn registered_missing(inv: &[(String, Case, Mesh, PathBuf)]) -> Vec<&'static str> {
    let lacks = |s: &&str| !inv.iter().any(|x| x.0 == *s);
    REGISTERED.iter().map(|r| r.0).filter(lacks).collect()
}

/// E1: the built file read back equals the generator's mesh, and the case on it has the generator case's hash.
#[test]
fn e1_built_file_equals_the_generator_mesh() {
    let t = std::time::Instant::now();
    let inv = built_inventory("e1");
    let mut bad = 0;
    for (src, k, g0, file) in &inv {
        let d = native_mesh::mesh_differences(&read_back(file), g0);
        let via_file = k_file(k, file).and_then(|c| rcfd_api::sim::build_mesh(&c));
        let via_gen = rcfd_api::sim::build_mesh(k)
            .map(|x| x.content_hash())
            .expect("legacy mesh");
        let (case_part, said) = match via_file {
            Ok(m) => (m.content_hash() == via_gen, format!("hash {:016x}", m.content_hash())),
            Err(d) if out_of_scope(&d) => (true, "out of scope (F-1095, F-1099)".into()),
            Err(d) => (false, format!("refused {d:?}")),
        };
        let good = d.is_empty() && case_part;
        bad += usize::from(!good);
        println!(
            "E1 {src} ({}): {} cells, differences {d:?}; the K_file case {said} against {via_gen:016x}: {}",
            generator(k),
            g0.n_cells(),
            met(good)
        );
    }
    let missing = registered_missing(&inv);
    let good = bad == 0 && missing.is_empty() && inv.len() == N_CASES;
    println!(
        "E1: {} cases (want {N_CASES}), {bad} with a difference or a refusal; registered values' cases missing {missing:?}: {} ({:.1} s)",
        inv.len(),
        met(good),
        t.elapsed().as_secs_f64()
    );
    assert!(good);
}

fn first_diff(a: &[[f64; 3]], b: &[[f64; 3]]) -> usize {
    if a.len() != b.len() {
        return a.len().max(b.len());
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| (0..3).filter(|&i| x[i].to_bits() != y[i].to_bits()).count())
        .sum()
}

/// Differing values of the four derived geometry arrays: (face centres, face area vectors, cell centres, volumes).
fn geometry_diffs(m: &Mesh, g: &Mesh) -> [usize; 4] {
    let (va, vb) = (m.cell_volumes(), g.cell_volumes());
    let n_cv = if va.len() != vb.len() {
        va.len().max(vb.len())
    } else {
        va.iter().zip(vb).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
    };
    [
        first_diff(m.face_centres(), g.face_centres()),
        first_diff(m.face_area_vectors(), g.face_area_vectors()),
        first_diff(m.cell_centres(), g.cell_centres()),
        n_cv,
    ]
}

/// E2: the derived geometry bit for bit, by this test's own loop.
#[test]
fn e2_derived_geometry_bit_for_bit() {
    let inv = built_inventory("e2");
    let mut bad = 0;
    for (src, _, g0, file) in &inv {
        let d = geometry_diffs(&read_back(file), g0);
        let good = d.iter().sum::<usize>() == 0;
        bad += usize::from(!good);
        println!(
            "E2 {src}: differing values: face centres {}, face area vectors {}, cell centres {}, cell volumes {}: {}",
            d[0],
            d[1],
            d[2],
            d[3],
            met(good)
        );
    }
    println!(
        "E2: {} cases, {bad} with a differing value: {}",
        inv.len(),
        met(bad == 0)
    );
    assert_eq!((bad, inv.len()), (0, N_CASES));
}

/// FNV-1a over the little-endian bytes of the bit pattern of every value (as `baseline_hashes.rs`).
fn fnv1a(values: &[f64], acc: &mut u64) {
    for x in values {
        for b in x.to_bits().to_le_bytes() {
            *acc ^= u64::from(b);
            *acc = acc.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// 60 iterations and the hash of `baseline_hashes.rs`.
fn run(sim: &mut Simulation) -> (usize, u64) {
    let n = sim.run(60);
    let mut acc = 0xcbf2_9ce4_8422_2325_u64;
    for f in ["ux", "uy", "p", "T"] {
        if let Ok(v) = sim.field(f) {
            fnv1a(&v, &mut acc);
        }
    }
    fnv1a(sim.flux(), &mut acc);
    (n, acc)
}

/// E3 on the cases that `take` accepts by their cell count: (runs compared, bad, cases in the set, registered values met).
fn e3(tag: &str, take: impl Fn(usize) -> bool) -> (usize, usize, Vec<String>, usize) {
    let t = std::time::Instant::now();
    let inv = built_inventory(tag);
    let (mut n, mut bad, mut reg_ok) = (0, 0, 0);
    let mut in_set = Vec::new();
    for (src, k, g0, file) in inv.iter().filter(|x| take(x.2.n_cells())) {
        let mut sim_g = match Simulation::new(k) {
            Ok(s) => s,
            Err(d) => {
                println!("E3 {src}: the generator case does not start ({d:?}); not in the E3 set");
                continue;
            }
        };
        in_set.push(src.clone());
        let mut sim_f = match k_file(k, file).and_then(|c| Simulation::new(&c)) {
            Ok(s) => s,
            Err(d) => {
                let scope = out_of_scope(&d);
                bad += usize::from(!scope);
                println!("E3 {src}: the K_file case refused, out of scope {scope}: {d:?}");
                continue;
            }
        };
        n += 1;
        let (a, b) = (run(&mut sim_g), run(&mut sim_f));
        let good = a == b;
        bad += usize::from(!good);
        let reg = REGISTERED.iter().find(|r| r.0 == src).map(|r| (r.1, r.2) == b);
        reg_ok += usize::from(reg == Some(true));
        println!(
            "E3 {src} ({}, {} cells): generator ({}, {:016x}), built file ({}, {:016x}): {}{}",
            generator(k),
            g0.n_cells(),
            a.0,
            a.1,
            b.0,
            b.1,
            met(good),
            reg.map(|x| format!("; the registered value: {}", met(x)))
                .unwrap_or_default()
        );
    }
    println!(
        "E3: {n} runs compared, {bad} differ or refused: {}; registered values met {reg_ok} ({:.1} s)",
        met(bad == 0),
        t.elapsed().as_secs_f64()
    );
    (n, bad, in_set, reg_ok)
}

/// The largest case of the fast E3, in cells (ADR 0999).
const FAST: usize = 2000;

/// E3: runs on the built file give the generator path's bits, on every case of at most 2000 cells.
#[test]
fn e3_runs_on_the_built_file_give_the_generator_bits() {
    let (_, bad, in_set, reg_ok) = e3("e3", |cells| cells <= FAST);
    let missing: Vec<String> = (1..=N_REG)
        .map(|i| format!("R{i}"))
        .filter(|r| !in_set.contains(r))
        .collect();
    println!(
        "E3: registered cases not in the set {missing:?}; registered values {reg_ok} of 7: {}",
        met(missing.is_empty() && reg_ok == 7)
    );
    assert!(bad == 0 && missing.is_empty() && reg_ok == 7);
}

/// E3h: the same on the cases above 2000 cells.
#[test]
#[ignore = "heavy record (ADR 1257, E3h): the two wind-tunnel step cases of 8000 cells; e3_runs_on_the_built_file_give_the_generator_bits covers the path"]
fn e3_heavy_runs_on_the_built_file_give_the_generator_bits_record() {
    let (n, bad, _, _) = e3("e3h", |cells| cells > FAST);
    assert!(bad == 0 && n > 0);
}
