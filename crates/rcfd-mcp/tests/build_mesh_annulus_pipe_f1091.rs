//! ADR 1008 (F-1091): the build families of the annulus and pipe generators in the project tool `build_mesh`
//! (`cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`, `annulus_3d_sector`, `pipe_sweep`).
//! Checks A1 to A5, E1 to E3 (E1 to E3 of ADR 0942 on the cases of the inventory that use the six generators and the
//! registered cases R1 to R8) and NC1 of the registration. The inventory walk and the helpers are those of
//! `build_mesh_f1088.rs`, written again here (that file is an existing test and is not edited); the family parameter
//! names are written again from the registration's table D1, independently of `rcfd_workspace::build`.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_workspace::project::Project;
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

/// The families of ADR 1008 D1: (name, parameters, counts).
const FAMS: [(&str, &[&str], &[&str]); 6] = [
    (
        "cylinder_ogrid",
        &["depth", "grading", "nx", "ny", "r_in", "r_out"],
        &["nx", "ny"],
    ),
    (
        "annulus_3d",
        &["grading", "lz", "nx", "ny", "nz", "r_in", "r_out"],
        &["nx", "ny", "nz"],
    ),
    (
        "annulus_3d_interface",
        &[
            "grading", "lz", "nx", "ny", "ny_right", "nz", "nz_right", "r_in", "r_out",
        ],
        &["nx", "ny", "nz", "ny_right", "nz_right"],
    ),
    (
        "annulus_3d_stage",
        &[
            "grading", "lz", "nx", "nx_right", "ny", "ny_right", "nz", "nz_right", "r_in", "r_out",
        ],
        &["nx", "ny", "nz", "nx_right", "ny_right", "nz_right"],
    ),
    (
        "annulus_3d_sector",
        &["grading", "lz", "nx", "ny", "nz", "r_in", "r_out", "sector_angle"],
        &["nx", "ny", "nz"],
    ),
    (
        "pipe_sweep",
        &[
            "core_fraction",
            "grading",
            "lz",
            "nx",
            "ny",
            "nz",
            "periodic_z",
            "r_out",
        ],
        &["nx", "ny", "nz"],
    ),
];

fn fam(name: &str) -> (&'static [&'static str], &'static [&'static str]) {
    let f = FAMS.iter().find(|f| f.0 == name).expect("a family of ADR 1008");
    (f.1, f.2)
}

/// A fresh project; its canonical root.
fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1091{name}"));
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

/// The legacy path's messages at `path` for the case naming `family` with `lines` under `[mesh]`.
fn legacy_messages(family: &str, lines: &str, path: &str) -> Vec<String> {
    let pick = |d: Vec<rcfd_api::case::Diagnostic>| -> Vec<String> {
        d.into_iter().filter(|d| d.path == path).map(|d| d.message).collect()
    };
    match Case::parse_toml(&format!("[mesh]\ngenerator = \"{family}\"\n{lines}\n")) {
        Err(d) => pick(d),
        Ok(c) => rcfd_api::sim::build_mesh(&c).err().map(pick).unwrap_or_default(),
    }
}

const ANNULAR: &str = "[physics]\nnu = 0.01\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

const STAGE: &str = "[physics]\nnu = 0.1\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.plane_out]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.plane_in]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n";

const MIXING: &str =
    "[mixing_plane]\nenabled = true\nupstream_patch = \"plane_out\"\ndownstream_patch = \"plane_in\"\nbands = 4\n";

/// The registered case Ri (i = 1 to 8): (family, the mesh parameters given, the rest of the case text).
fn reg(i: usize) -> (&'static str, Value, String) {
    match i {
        1 => (
            "cylinder_ogrid",
            json!({"nx": 24, "ny": 10, "r_in": 0.5, "r_out": 5.0, "grading": 4.0, "depth": 0.2}),
            "[physics]\nnu = 0.05\n[boundaries.cylinder]\nvelocity = \"fixed\"\n[boundaries.farfield]\nvelocity = \"freestream\"\nvelocity_value = [1.0, 0.0, 0.0]\npressure = \"freestream\"\n[solver]\nalgorithm = \"simple\"\nconvection = \"linear_upwind\"\n".into(),
        ),
        2 => (
            "annulus_3d",
            json!({"nx": 16, "ny": 4, "nz": 4, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 2.0}),
            ANNULAR.into(),
        ),
        3 => (
            "annulus_3d_interface",
            json!({"nx": 16, "ny": 4, "nz": 2, "ny_right": 6, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 2.0}),
            ANNULAR.into(),
        ),
        4 => (
            "annulus_3d_stage",
            json!({"nx": 16, "ny": 4, "nz": 2, "nx_right": 24, "ny_right": 4, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5}),
            format!("{STAGE}{MIXING}"),
        ),
        5 => (
            "annulus_3d_stage",
            json!({"nx": 16, "ny": 4, "nz": 2, "nx_right": 24, "ny_right": 4, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 1.5}),
            STAGE.into(),
        ),
        6 => (
            "annulus_3d_sector",
            json!({"nx": 6, "ny": 4, "nz": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "sector_angle": 40.0, "grading": 1.5}),
            ANNULAR.into(),
        ),
        7 => (
            "pipe_sweep",
            json!({"nx": 5, "ny": 3, "nz": 4, "r_out": 0.5, "lz": 1.0, "core_fraction": 0.4, "grading": 1.5, "periodic_z": true}),
            "[physics]\nnu = 0.1\nrho = 1.0\nbody_force = [0.0, 0.0, 1.0]\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n[boundaries.wall]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n".into(),
        ),
        8 => (
            "pipe_sweep",
            json!({"nx": 5, "ny": 3, "nz": 3, "r_out": 0.5, "lz": 1.0}),
            "[physics]\nnu = 0.1\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.wall]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n".into(),
        ),
        _ => unreachable!(),
    }
}

fn reg_case(i: usize) -> Case {
    let (f, p, rest) = reg(i);
    Case::parse_toml(&format!("{}{rest}", mesh_text(f, &p))).expect("registered case parses")
}

/// The generator's mesh of `family` with `params` (the mesh section alone).
fn legacy(family: &str, params: &Value) -> Mesh {
    let c = Case::parse_toml(&mesh_text(family, params)).expect("legacy case parses");
    rcfd_api::sim::build_mesh(&c).expect("legacy mesh builds")
}

fn read_back(file: &Path) -> Mesh {
    rcfd_io::native_mesh::read_file(file)
        .expect("built file reads")
        .mesh
        .expect("a mesh")
}

/// The families of A1 and A5: R1, R2, R3, R4, R6, R7.
const A1_CASES: [usize; 6] = [1, 2, 3, 4, 6, 7];

/// A1: each family builds and records its parameters.
#[test]
fn a1_each_family_builds_and_records_its_parameters() {
    let root = setup("a1");
    let s = server(&root, Policy::default());
    let mut n = 0;
    for i in A1_CASES {
        let (f, given, _) = reg(i);
        let (names, counts) = fam(f);
        let name = format!("r{i}");
        let r = call(&s, "build_mesh", json!({"family": f, "params": given, "name": name}));
        let is_result = r["isError"] == false;
        let v = r["structuredContent"].clone();
        let text = std::fs::read_to_string(root.join(format!("meshes/{name}.recipe.json"))).unwrap_or_default();
        let rec: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let params = rec["steps"][0]["params"].as_object().cloned().unwrap_or_default();
        let keys: Vec<&str> = params.keys().map(String::as_str).collect();
        let defaults = Case::parse_toml(&format!("[mesh]\ngenerator = \"{f}\"\n")).expect("default case");
        let ok_values = names.iter().all(|p| {
            let want = match given.get(*p) {
                Some(g) => json!({"value": g, "default": false}),
                None => json!({"value": defaults.get(&format!("mesh.{p}")).unwrap(), "default": true}),
            };
            params.get(*p) == Some(&want)
        });
        let ok_params = keys == names && ok_values && rec["steps"][0]["family"] == f;
        let want_counts: BTreeMap<String, u64> = counts
            .iter()
            .map(|c| {
                let n = params.get(*c).and_then(|x| x["value"].as_u64()).unwrap_or(u64::MAX);
                (c.to_string(), n)
            })
            .collect();
        let nm = rcfd_io::native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh")));
        let ok_native = nm
            .as_ref()
            .is_ok_and(|nm| nm.recipe.as_ref() == Some(&rec) && nm.provided.recipe_counts == want_counts);
        let reply_counts: Map<String, Value> = want_counts.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
        let ok_reply_counts = v["provided"]["recipe_counts"] == Value::Object(reply_counts);
        let g = legacy(f, &given);
        let ok_mesh = v["cells"] == g.n_cells()
            && v["faces"] == g.n_faces()
            && v["content_hash"] == format!("{:016x}", g.content_hash());
        let good = is_result && ok_params && ok_native && ok_reply_counts && ok_mesh;
        n += usize::from(good);
        println!(
            "A1 R{i} {f}: a result {is_result}; params {}: {}; native recipe and recipe_counts {want_counts:?}: {}; reply recipe_counts {}: {}; cells {} faces {} hash {} against {} {} {:016x}: {}",
            Value::Object(params.clone()),
            met(ok_params),
            met(ok_native),
            v["provided"]["recipe_counts"],
            met(ok_reply_counts),
            v["cells"],
            v["faces"],
            v["content_hash"],
            g.n_cells(),
            g.n_faces(),
            g.content_hash(),
            met(ok_mesh)
        );
    }
    println!(
        "A1: {n} of {} families as stated: {}",
        A1_CASES.len(),
        met(n == A1_CASES.len())
    );
    assert_eq!(n, A1_CASES.len());
}

/// A2: refusals are located, keep today's messages, and write nothing.
#[test]
fn a2_refusals_are_located_and_write_nothing() {
    let root = setup("a2");
    let s = server(&root, Policy::default());
    let first = |v: Vec<String>| v.into_iter().next().unwrap_or_else(|| "(no legacy message)".into());
    let sector = first(legacy_messages("annulus_3d_sector", "", "mesh.sector_angle"));
    let core = first(legacy_messages(
        "pipe_sweep",
        "core_fraction = 0.9",
        "mesh.core_fraction",
    ));
    let periodic = first(legacy_messages("annulus_3d", "periodic_z = true", "mesh.periodic_z"));
    let radii = first(legacy_messages("cylinder_ogrid", "r_in = 1.0\nr_out = 0.5", "mesh"));
    println!("A2: today's messages: sector {sector:?}; core {core:?}; periodic {periodic:?}; radii {radii:?}");
    let names = |f: &str| {
        let (n, _) = fam(f);
        move |m: &str| n.iter().all(|p| m.contains(p))
    };
    type Want = Box<dyn Fn(&str) -> bool>;
    let cases: Vec<(&str, Value, &str, Want)> = vec![
        (
            "(a)",
            json!({"family": "annulus_3d_sector", "params": {"nx": 6}, "name": "a"}),
            "/params/sector_angle",
            {
                let g = sector.clone();
                Box::new(move |m: &str| m.contains(&g))
            },
        ),
        (
            "(b)",
            json!({"family": "pipe_sweep", "params": {"core_fraction": 0.9}, "name": "b"}),
            "/params/core_fraction",
            {
                let g = core.clone();
                Box::new(move |m: &str| m.contains(&g))
            },
        ),
        (
            "(c)",
            json!({"family": "annulus_3d", "params": {"periodic_z": true}, "name": "c"}),
            "/params/periodic_z",
            {
                let g = periodic.clone();
                let has = names("annulus_3d");
                Box::new(move |m: &str| m.contains(&g) && has(m))
            },
        ),
        (
            "(d)",
            json!({"family": "annulus_3d_interface", "params": {"nx_right": 8}, "name": "d"}),
            "/params/nx_right",
            Box::new(names("annulus_3d_interface")),
        ),
        (
            "(e)",
            json!({"family": "cylinder_ogrid", "params": {"r_in": 1.0, "r_out": 0.5}, "name": "e"}),
            "/params",
            {
                let g = radii.clone();
                Box::new(move |m: &str| m.contains(&g))
            },
        ),
    ];
    let mut n = 0;
    for (label, args, at, want) in &cases {
        let before = snapshot(&root);
        let (code, path, dmsg) = refusal(&s, args.clone());
        let diff = changed(&before, &snapshot(&root));
        let good = code == Some(1003) && path == *at && want(&dmsg) && diff.is_empty();
        n += usize::from(good);
        println!(
            "A2 {label}: code {code:?} at {path} (want {at}); message {dmsg:?}; files changed {diff:?}: {}",
            met(good)
        );
    }
    println!(
        "A2: {n} of {} refused as stated: {}",
        cases.len(),
        met(n == cases.len())
    );
    assert_eq!(n, cases.len());
}

/// Build the registered case Ri in the project of `s`; the path of its file.
fn build_reg(s: &McpServer, root: &Path, i: usize) -> PathBuf {
    let (f, given, _) = reg(i);
    let r = call(
        s,
        "build_mesh",
        json!({"family": f, "params": given, "name": format!("r{i}")}),
    );
    assert_eq!(r["isError"], false, "R{i}: {r}");
    root.join(format!("meshes/r{i}.rcfdmesh"))
}

/// Does `v` hold a key whose name contains `word`, at any depth?
fn has_key(v: &Value, word: &str) -> bool {
    match v {
        Value::Object(m) => m.iter().any(|(k, x)| k.contains(word) || has_key(x, word)),
        Value::Array(a) => a.iter().any(|x| has_key(x, word)),
        _ => false,
    }
}

/// A3: the rotational and the translational pair are carried in the file and need no case key.
#[test]
#[ignore = "ADR 1008 amendment 1: defective set-up (the case data holds every schema default), kept as the record of the registered run"]
fn a3_pairs_are_carried_in_the_file() {
    let root = setup("a3");
    let s = server(&root, Policy::default());
    let mut good_all = true;
    for (i, a, b, rotated) in [(6, "theta_min", "theta_max", true), (7, "zmin", "zmax", false)] {
        let file = build_reg(&s, &root, i);
        let m = read_back(&file);
        let (f, given, _) = reg(i);
        let g = legacy(f, &given);
        let find = |mesh: &Mesh, n: &str| mesh.patches().iter().find(|p| p.name == n).cloned();
        let mut ok_pair = true;
        for (me, other) in [(a, b), (b, a)] {
            let (p, q) = (find(&m, me), find(&g, me));
            let good = match (&p, &q) {
                (Some(p), Some(q)) => {
                    let rot_ok = match (p.rotation, q.rotation) {
                        (None, None) => !rotated,
                        (Some(x), Some(y)) => {
                            rotated
                                && x.angle.to_bits() == y.angle.to_bits()
                                && x.axis[0] == 0.0
                                && x.axis[1] == 0.0
                                && x.axis[2].abs() == 1.0
                                && x.axis.iter().zip(y.axis).all(|(u, w)| u.to_bits() == w.to_bits())
                                && x.origin.iter().zip(y.origin).all(|(u, w)| u.to_bits() == w.to_bits())
                        }
                        _ => false,
                    };
                    p.kind == PatchKind::Cyclic && p.periodic_with.as_deref() == Some(other) && rot_ok
                }
                _ => false,
            };
            println!(
                "A3 R{i} {me}: file {:?}: {}",
                p.map(|p| (p.kind, p.periodic_with, p.rotation)),
                met(good)
            );
            ok_pair &= good;
        }
        let kf = k_file(&reg_case(i), &file);
        let no_key = !has_key(&kf.tree().to_json(), "periodic");
        let starts = Simulation::new(&kf).is_ok();
        println!(
            "A3 R{i}: the K_file case holds no periodic key: {}; Simulation::new is a result: {}",
            met(no_key),
            met(starts)
        );
        good_all &= ok_pair && no_key && starts;
    }
    println!("A3: {}", met(good_all));
    assert!(good_all);
}

/// `v` without every key whose name contains `word`, at any depth.
fn strip_keys(v: &Value, word: &str) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(k, _)| !k.contains(word))
                .map(|(k, x)| (k.clone(), strip_keys(x, word)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(|x| strip_keys(x, word)).collect()),
        x => x.clone(),
    }
}

/// ADR 1008 amendment 1: the case's data equals that of the same case with every `periodic` key deleted and read again.
fn sets_no_periodic(k: &Case) -> bool {
    let v = k.tree().to_json();
    Case::from_json_in(&strip_keys(&v, "periodic"), &k.base_dir).is_ok_and(|c| c.tree().to_json() == v)
}

/// A3b (ADR 1008 amendment 1): A3 with the key part corrected.
#[test]
fn a3b_pairs_are_carried_in_the_file_no_periodic_setting() {
    let root = setup("a3");
    let s = server(&root, Policy::default());
    let mut good_all = true;
    for (i, a, b, rotated) in [(6, "theta_min", "theta_max", true), (7, "zmin", "zmax", false)] {
        let file = build_reg(&s, &root, i);
        let m = read_back(&file);
        let (f, given, _) = reg(i);
        let g = legacy(f, &given);
        let find = |mesh: &Mesh, n: &str| mesh.patches().iter().find(|p| p.name == n).cloned();
        let mut ok_pair = true;
        for (me, other) in [(a, b), (b, a)] {
            let (p, q) = (find(&m, me), find(&g, me));
            let good = match (&p, &q) {
                (Some(p), Some(q)) => {
                    let rot_ok = match (p.rotation, q.rotation) {
                        (None, None) => !rotated,
                        (Some(x), Some(y)) => {
                            rotated
                                && x.angle.to_bits() == y.angle.to_bits()
                                && x.axis[0] == 0.0
                                && x.axis[1] == 0.0
                                && x.axis[2].abs() == 1.0
                                && x.axis.iter().zip(y.axis).all(|(u, w)| u.to_bits() == w.to_bits())
                                && x.origin.iter().zip(y.origin).all(|(u, w)| u.to_bits() == w.to_bits())
                        }
                        _ => false,
                    };
                    p.kind == PatchKind::Cyclic && p.periodic_with.as_deref() == Some(other) && rot_ok
                }
                _ => false,
            };
            println!(
                "A3b R{i} {me}: file {:?}: {}",
                p.map(|p| (p.kind, p.periodic_with, p.rotation)),
                met(good)
            );
            ok_pair &= good;
        }
        let kf = k_file(&reg_case(i), &file);
        let no_key = sets_no_periodic(&kf);
        let starts = Simulation::new(&kf).is_ok();
        println!(
            "A3b R{i}: the K_file case sets no periodic key but to its default: {}; Simulation::new is a result: {}",
            met(no_key),
            met(starts)
        );
        good_all &= ok_pair && no_key && starts;
    }
    println!("A3b: {}", met(good_all));
    assert!(good_all);
}

/// A4: a mixing_plane case on the built annulus_3d_stage mesh names the same patches.
#[test]
fn a4_mixing_plane_on_the_built_stage_mesh() {
    let root = setup("a4");
    let s = server(&root, Policy::default());
    let file = build_reg(&s, &root, 4);
    let m = read_back(&file);
    let (f, given, _) = reg(4);
    let g = legacy(f, &given);
    let mut good = true;
    for n in ["plane_out", "plane_in"] {
        let p = m.patches().iter().find(|p| p.name == n).cloned();
        let q = g.patches().iter().find(|p| p.name == n).cloned();
        let same = matches!((&p, &q), (Some(p), Some(q)) if p.start == q.start && p.size == q.size && p.kind == q.kind);
        println!(
            "A4 {n}: file {:?}, generator {:?}: {}",
            p.map(|p| (p.start, p.size, p.kind)),
            q.map(|q| (q.start, q.size, q.kind)),
            met(same)
        );
        good &= same;
    }
    let kf = k_file(&reg_case(4), &file);
    let started = Simulation::new(&kf);
    let starts = started.is_ok();
    println!(
        "A4: Simulation::new of R4's K_file (mixing_plane {}): {}{}",
        kf.tree().to_json()["mixing_plane"],
        met(starts),
        started.err().map(|d| format!(" {d:?}")).unwrap_or_default()
    );
    assert!(good && starts);
}

/// A5: verify rebuilds the file of each family and finds equal bytes.
#[test]
fn a5_verify_rebuilds_each_family() {
    let root = setup("a5");
    let s = server(&root, Policy::default());
    for i in A1_CASES {
        build_reg(&s, &root, i);
    }
    let mut n = 0;
    for i in A1_CASES {
        let before = snapshot(&root);
        let r = call(&s, "build_mesh", json!({"name": format!("r{i}"), "verify": true}));
        let v = ok(&r);
        let diff = changed(&before, &snapshot(&root));
        let good = v["equal"] == true && diff.is_empty();
        n += usize::from(good);
        println!(
            "A5 R{i}: equal {} (first difference {}); files changed {diff:?}: {}",
            v["equal"],
            v["first_difference"],
            met(good)
        );
    }
    println!("A5: {n} of {} equal: {}", A1_CASES.len(), met(n == A1_CASES.len()));
    assert_eq!(n, A1_CASES.len());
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

/// The cases of the inventory that use the six generators, then R1 to R8: (source, case).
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
            if s("mesh.source") == "generator" && FAMS.iter().any(|f| f.0 == s("mesh.generator")) {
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
    // the inline cases of baseline_hashes.rs are cavity_2d and box_2d (its lines 16 to 60): none of the six
    for i in 1..=8 {
        out.push((format!("R{i}"), reg_case(i)));
    }
    out
}

/// The case's JSON with `edit` applied to its `mesh` table, read again against the case's folder.
fn with_mesh(c: &Case, edit: impl FnOnce(&mut Map<String, Value>)) -> Case {
    let mut v = c.tree().to_json();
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

/// K with `mesh.file` naming the built file and the generator and the family's keys removed.
fn k_file(k: &Case, file: &Path) -> Case {
    let (names, _) = fam(&generator(k));
    with_mesh(k, |m| {
        m.remove("generator");
        for key in names {
            m.remove(*key);
        }
        m.insert("source".into(), json!("file"));
        m.insert("file".into(), json!(file.to_string_lossy()));
    })
}

/// The inventory built through the tool: (source, K, G0, path of the built file).
fn built_inventory(tag: &str) -> Vec<(String, Case, Mesh, PathBuf)> {
    let root = setup(tag);
    let s = server(&root, Policy::default());
    let mut out = Vec::new();
    for (i, (src, k)) in inventory().into_iter().enumerate() {
        let f = generator(&k);
        let (names, _) = fam(&f);
        let params: Map<String, Value> = names
            .iter()
            .map(|p| (p.to_string(), k.get(&format!("mesh.{p}")).unwrap()))
            .collect();
        let name = format!("k{i}");
        let r = call(
            &s,
            "build_mesh",
            json!({"family": f, "params": Value::Object(params), "name": name}),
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

/// The 11 cases E1 names: (source or source prefix, generator).
fn named_present(inv: &[(String, Case, Mesh, PathBuf)]) -> Vec<String> {
    let mut want: Vec<(String, &str)> = vec![
        (
            "example-projects/wind-tunnel/cases/cylinder-re100.toml".into(),
            "cylinder_ogrid",
        ),
        (
            "example-projects/wind-tunnel/cases/cylinder-re200.toml".into(),
            "cylinder_ogrid",
        ),
        ("docs/case-schema.md block ".into(), "pipe_sweep"),
    ];
    for i in 1..=8 {
        want.push((format!("R{i}"), reg(i).0));
    }
    want.into_iter()
        .filter(|(s, g)| {
            !inv.iter()
                .any(|x| (x.0 == *s || (s.ends_with(' ') && x.0.starts_with(s.as_str()))) && generator(&x.1) == *g)
        })
        .map(|(s, _)| s)
        .collect()
}

/// E1: the built file read back equals the generator's mesh, and the case on it has the generator case's hash.
#[test]
fn e1_built_file_equals_the_generator_mesh() {
    let t = std::time::Instant::now();
    let inv = built_inventory("e1");
    let mut bad = 0;
    for (src, k, g0, file) in &inv {
        let m = read_back(file);
        let d = rcfd_io::native_mesh::mesh_differences(&m, g0);
        let via_file = rcfd_api::sim::build_mesh(&k_file(k, file)).map(|x| x.content_hash());
        let via_gen = rcfd_api::sim::build_mesh(k).map(|x| x.content_hash());
        let good = d.is_empty() && via_file.is_ok() && via_file.as_ref().ok() == via_gen.as_ref().ok();
        bad += usize::from(!good);
        println!(
            "E1 {src} ({}): {} cells, differences {d:?}, the K_file case's hash {:?} against the case's {:?}: {}",
            generator(k),
            g0.n_cells(),
            via_file.map(|h| format!("{h:016x}")),
            via_gen.map(|h| format!("{h:016x}")),
            met(good)
        );
    }
    let missing = named_present(&inv);
    println!(
        "E1: {} cases, {bad} with a difference or a refusal; named cases missing {missing:?}: {} ({:.1} s)",
        inv.len(),
        met(bad == 0 && missing.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && missing.is_empty());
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
    assert_eq!(bad, 0);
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

/// E3: runs on the built file give the generator path's bits.
#[test]
fn e3_runs_on_the_built_file_give_the_generator_bits() {
    let t = std::time::Instant::now();
    let inv = built_inventory("e3");
    let (mut n, mut bad) = (0, 0);
    let mut in_set = Vec::new();
    for (src, k, _, file) in &inv {
        let mut sim_g = match Simulation::new(k) {
            Ok(s) => s,
            Err(d) => {
                println!(
                    "E3 {src}: the generator case does not start ({:?}); not in the E3 set",
                    d.iter().map(|x| (&x.path, &x.message)).collect::<Vec<_>>()
                );
                continue;
            }
        };
        n += 1;
        in_set.push(src.clone());
        let mut sim_f = match Simulation::new(&k_file(k, file)) {
            Ok(s) => s,
            Err(d) => {
                bad += 1;
                println!("E3 {src}: the K_file case refused: {d:?}: MISSED");
                continue;
            }
        };
        let a = run(&mut sim_g);
        let b = run(&mut sim_f);
        let good = a == b;
        bad += usize::from(!good);
        println!(
            "E3 {src} ({}): generator ({}, {:016x}), built file ({}, {:016x}): {}",
            generator(k),
            a.0,
            a.1,
            b.0,
            b.1,
            met(good)
        );
    }
    let missing: Vec<String> = (1..=8)
        .map(|i| format!("R{i}"))
        .filter(|r| !in_set.contains(r))
        .collect();
    println!(
        "E3: {n} runs compared, {bad} differ or refused: {}; registered cases not in the set {missing:?}: {} ({:.1} s)",
        met(bad == 0),
        met(missing.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && missing.is_empty());
}

/// NC1: the comparisons of E1 and E2 see a different mesh.
#[test]
fn nc1_the_comparison_sees_a_different_mesh() {
    let root = setup("nc1");
    let s = server(&root, Policy::default());
    let file = build_reg(&s, &root, 2);
    let m = read_back(&file);
    let (f, mut given, _) = reg(2);
    given["grading"] = json!(1.0);
    let g = legacy(f, &given);
    let d = rcfd_io::native_mesh::mesh_differences(&m, &g);
    let e2 = geometry_diffs(&m, &g);
    let good = !d.is_empty() && e2.iter().sum::<usize>() > 0;
    println!(
        "NC1: R2's file against the generator mesh of R2 with grading 1.0: differences {d:?}; E2 differing values {e2:?}: {}",
        met(good)
    );
    assert!(good);
}
