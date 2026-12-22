//! ADR 1012 (F-1097): the solid families `box` and `fan_blade` of the project tool `build_mesh`, which write the solid
//! case's meshes as `.rcfdmesh` files. Checks S1 to S5 of the registration and the negative controls NC1 and NC2; S2 and
//! S3 are E1 and E3 of ADR 0942 on the solid cases of the inventory (every solid case file of the repository on the
//! generator, and the four fan blade texts of `crates/rcfd-api/tests/solid_case_fan_blade_f593.rs`, written again here
//! from that file, which is not edited). Every row prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, SolidCase};
use rcfd_fem::builders::{computer_fan_blade_tet10, hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::SolidMesh;
use rcfd_io::native_mesh::{read_file, solid_differences};
use rcfd_mesh::fan_design::{BladeDeviation, ComputerFan, Deviation};
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A point.
type Vec3 = [f64; 3];

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// A fresh empty folder under the temporary area.
fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1097-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A fresh project; its canonical root and its workspace.
fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = scratch(tag).join("proj");
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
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

fn changed(a: &BTreeMap<String, Vec<u8>>, b: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).cloned().collect()
}

fn call(ws: &Workspace, args: Value) -> Result<Value, RpcError> {
    ws.build_mesh(&args)
}

/// A refused call: (code, the first diagnostic's path, its message, the error message).
fn refusal(ws: &Workspace, args: Value) -> (i64, Value, String, String) {
    match call(ws, args) {
        Ok(v) => (0, Value::Null, String::new(), format!("not refused: {v}")),
        Err(e) => {
            let d = e.data.clone().unwrap_or(Value::Null);
            (
                e.code,
                d["diagnostics"][0]["path"].clone(),
                d["diagnostics"][0]["message"].as_str().unwrap_or_default().to_string(),
                e.message,
            )
        }
    }
}

// ------------------------------------------------------------------ the fan blade texts of solid_case_fan_blade_f593.rs

const B_E: f64 = 2.5e9;
const B_NU: f64 = 0.38;
const B_RHO: f64 = 1300.0;
const RPM: f64 = 2000.0;
const PRESSURE: f64 = 50.0;

fn omega_blade() -> f64 {
    RPM * 2.0 * std::f64::consts::PI / 60.0
}

fn blade_spin() -> String {
    format!(
        "[loads.spin]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = {:?}\n",
        omega_blade()
    )
}

fn blade_text(mesh_keys: &str, tail: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"fan_blade\"\n{mesh_keys}\n[materials.pa]\nyoungs_modulus = {B_E:?}\npoisson_ratio = {B_NU:?}\n\
         density = {B_RHO:?}\n\n[constraints.hub]\nset = \"hub\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{tail}"
    )
}

fn fan_table(cf: &ComputerFan) -> String {
    let mut mesh = toml::Table::new();
    mesh.insert("fan".into(), toml::Value::try_from(cf).unwrap());
    let mut root = toml::Table::new();
    root.insert("mesh".into(), toml::Value::Table(mesh));
    let text = toml::to_string(&root).unwrap();
    let kept: Vec<&str> = text.lines().filter(|l| l.trim() != "[mesh]").collect();
    format!("\n{}\n", kept.join("\n"))
}

fn deviated_fan() -> ComputerFan {
    let mut cf = ComputerFan::default();
    let mut blades = vec![BladeDeviation::default(); cf.n_blades];
    blades[1].chord_rel = 0.05;
    cf.deviation = Some(Deviation {
        blades,
        ..Deviation::default()
    });
    cf
}

const FB_SPIN: &str = "solid_case_fan_blade_f593 FB1 blade, centrifugal";

fn fan_texts() -> Vec<(String, String)> {
    vec![
        (FB_SPIN.to_string(), blade_text("", &blade_spin())),
        (
            "solid_case_fan_blade_f593 FB2 blade, pressure".to_string(),
            blade_text(
                "",
                &format!("[loads.p]\nkind = \"pressure\"\nset = \"pressure\"\npressure = {PRESSURE:?}\n"),
            ),
        ),
        (
            "solid_case_fan_blade_f593 FB3 blade, modal".to_string(),
            blade_text(
                "",
                "[analysis]\ntype = \"modal\"\nmodes = 4\ntolerance = 1e-12\nresidual_test = \"backward\"\n",
            ),
        ),
        (
            "solid_case_fan_blade_f593 FB4 blade 1 of the deviated fan".to_string(),
            blade_text("blade = 1\ndivisions = [12, 2, 8]\n", &blade_spin()) + &fan_table(&deviated_fan()),
        ),
    ]
}

// ------------------------------------------------------------------------------------------------------ the inventory

/// A solid case of the inventory: its source, text and folder.
struct K {
    src: String,
    text: String,
    base: PathBuf,
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if !["target", "runs", "node_modules", "reference"].contains(&name.as_str()) {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") {
            out.push(p);
        }
    }
}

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

fn on_generator(text: &str, base: &Path) -> bool {
    SolidCase::parse_toml_in(text, base).is_ok_and(|c| c.tree.to_json()["mesh"]["source"] == "generator")
}

fn inventory() -> Vec<K> {
    let r = repo();
    let mut files = Vec::new();
    for d in ["cases", "example-projects", "bench", "crates"] {
        walk(&r.join(d), &mut files);
    }
    let rel = |p: &Path| {
        p.strip_prefix(&r)
            .map(|q| q.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.display().to_string())
    };
    let mut out = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        let base = f.parent().unwrap().to_path_buf();
        if on_generator(&text, &base) {
            out.push(K {
                src: rel(&f),
                text,
                base,
            });
        }
    }
    for (i, (f, text)) in doc_blocks().into_iter().enumerate() {
        let base = f.parent().unwrap().to_path_buf();
        if on_generator(&text, &base) {
            out.push(K {
                src: format!("{} block {i}", rel(&f)),
                text,
                base,
            });
        }
    }
    for (src, text) in fan_texts() {
        out.push(K {
            src,
            text,
            base: PathBuf::from("."),
        });
    }
    out
}

const SI: [&str; 26] = [
    "buckling_column",
    "coriolis_block",
    "creep_arrhenius_cube",
    "creep_rotating_bar",
    "cyclic_ring",
    "direct_harmonic_bar",
    "fatigue_cantilever",
    "harmonic_bar_mode",
    "harmonic_bar_tip",
    "incompatible_cantilever",
    "nonlinear_block16",
    "nonlinear_block8",
    "nonlinear_tolerances",
    "ortho_off_axis_30",
    "prestressed_beam_compression",
    "prestressed_beam_rest",
    "prestressed_beam_tension",
    "random_bar_force",
    "rigid_end",
    "rotating_bar",
    "rotating_bar_full",
    "skew_roller",
    "spring_bar",
    "transient_bar",
    "transient_bar_fine",
    "visco_relaxation_cube",
];

const SB: [&str; 7] = [
    "bar_hex8",
    "box_exact_bounds",
    "cantilever_f381_hex8",
    "cantilever_hex8",
    "cantilever_tet10",
    "cantilever_tet10_amg",
    "cantilever_tet10_amg_1e8",
];

/// The 40 named cases of the registration.
fn named() -> Vec<String> {
    let mut v: Vec<String> = ["s1_static_hex8", "s2_static_tet10_amg", "s3_modal_hex8"]
        .iter()
        .map(|n| format!("bench/speed/{n}.toml"))
        .collect();
    v.extend(SB.iter().map(|n| format!("crates/rcfd-api/tests/solid_cases/{n}.toml")));
    v.extend(
        SI.iter()
            .map(|n| format!("crates/rcfd-api/tests/solid_cases_si/{n}.toml")),
    );
    v.extend(fan_texts().into_iter().map(|(s, _)| s));
    v
}

// ------------------------------------------------------------------------------------ the call, K_file and the library

fn raw_of(k: &K) -> toml::Table {
    toml::from_str(&k.text).expect("a case of the inventory is TOML")
}

fn mesh_table(raw: &toml::Table) -> toml::Table {
    raw.get("mesh").and_then(|v| v.as_table()).cloned().unwrap_or_default()
}

fn family_of(raw: &toml::Table) -> String {
    mesh_table(raw)
        .get("generator")
        .and_then(|v| v.as_str())
        .unwrap_or("box")
        .to_string()
}

/// The call's params from K's raw TOML (ADR 1012, "Checks").
fn params_of(raw: &toml::Table) -> Map<String, Value> {
    let fam = family_of(raw);
    let mesh = mesh_table(raw);
    let keys: &[&str] = if fam == "fan_blade" {
        &["blade", "divisions", "fan"]
    } else {
        &["divisions", "element", "lengths", "origin"]
    };
    let mut p = Map::new();
    for k in keys {
        if let Some(v) = mesh.get(*k) {
            p.insert(k.to_string(), serde_json::to_value(v).unwrap());
        }
    }
    if fam == "box" {
        if let Some(v) = raw.get("mesh_map") {
            p.insert("mesh_map".into(), serde_json::to_value(v).unwrap());
        }
    }
    p
}

/// K_file's text: `[mesh]` names the built file, `[mesh_map]` removed.
fn k_file_text(raw: &toml::Table, file: &Path) -> String {
    let mut t = raw.clone();
    let mut mesh = toml::Table::new();
    mesh.insert("source".into(), toml::Value::String("file".into()));
    mesh.insert(
        "file".into(),
        toml::Value::String(file.to_string_lossy().replace('\\', "/")),
    );
    t.insert("mesh".into(), toml::Value::Table(mesh));
    t.remove("mesh_map");
    toml::to_string(&t).unwrap()
}

fn floats(v: Option<&toml::Value>) -> Vec<f64> {
    v.and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64)))
                .collect()
        })
        .unwrap_or_default()
}

fn ints(v: Option<&toml::Value>) -> Vec<usize> {
    v.and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_integer()).map(|i| i as usize).collect())
        .unwrap_or_default()
}

/// `remapped` of `solid_case.rs` lines 3571 to 3586, written again.
fn remapped(mesh: &SolidMesh, map: impl Fn(Vec3) -> Vec3) -> SolidMesh {
    let mut out = SolidMesh::new(mesh.nodes().iter().map(|&p| map(p)).collect()).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for n in mesh.node_set_names() {
        out.add_node_set(n, mesh.node_set(n).unwrap_or_default().to_vec())
            .unwrap();
    }
    for n in mesh.element_set_names() {
        out.add_element_set(n, mesh.element_set(n).unwrap_or_default().to_vec())
            .unwrap();
    }
    for n in mesh.surface_set_names() {
        out.add_surface_set(n, mesh.surface_set(n).unwrap_or_default().to_vec())
            .unwrap();
    }
    out
}

/// L: the library's mesh of K, by `rcfd_fem` directly (ADR 1012, "Checks").
fn library(raw: &toml::Table) -> SolidMesh {
    let mesh = mesh_table(raw);
    if family_of(raw) == "fan_blade" {
        let cf: ComputerFan = match mesh.get("fan") {
            Some(v) => serde_json::from_value(serde_json::to_value(v).unwrap()).unwrap(),
            None => ComputerFan::default(),
        };
        let blade = mesh.get("blade").and_then(|v| v.as_integer()).unwrap_or(0) as usize;
        let d = ints(mesh.get("divisions"));
        let d = if d.len() == 3 { [d[0], d[1], d[2]] } else { [12, 2, 8] };
        return computer_fan_blade_tet10(&cf, blade, d).unwrap();
    }
    let o = floats(mesh.get("origin"));
    let o = if o.is_empty() { [0.0; 3] } else { [o[0], o[1], o[2]] };
    let l = floats(mesh.get("lengths"));
    let d = ints(mesh.get("divisions"));
    let (l, d) = ([l[0], l[1], l[2]], [d[0], d[1], d[2]]);
    let base = match mesh.get("element").and_then(|v| v.as_str()).unwrap_or("hex8") {
        "tet4" => tet_box(o, l, d).unwrap(),
        "tet10" => upgrade_to_tet10(&tet_box(o, l, d).unwrap()).unwrap().0,
        _ => hex_box(o, l, d).unwrap(),
    };
    let Some(mm) = raw.get("mesh_map").and_then(|v| v.as_table()) else {
        return base;
    };
    let hex20 = mm.get("hex20").and_then(|v| v.as_bool()).unwrap_or(false);
    if mm.get("kind").and_then(|v| v.as_str()) == Some("rotate_z") {
        let a = floats(Some(&toml::Value::Array(vec![mm["angle"].clone()])))[0].to_radians();
        let (c, s) = (a.cos(), a.sin());
        let map = move |p: Vec3| [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
        if hex20 {
            upgrade_to_hex20_mapped(&base, map).unwrap().0
        } else {
            remapped(&base, map)
        }
    } else {
        let map = |p: Vec3| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]];
        if hex20 {
            upgrade_to_hex20_mapped(&base, map).unwrap().0
        } else {
            remapped(&base, map)
        }
    }
}

fn model_mesh(text: &str, base: &Path) -> Result<SolidMesh, Vec<Diagnostic>> {
    let c = SolidCase::parse_toml_in(text, base)?;
    Ok(c.build()?.model.mesh().clone())
}

/// The inventory built through the tool: (K, its raw TOML, B's file), and the cases left out with the reason.
fn built_inventory(tag: &str) -> (Vec<(K, toml::Table, PathBuf)>, Vec<String>) {
    let (root, ws) = setup(tag);
    let (mut out, mut left) = (Vec::new(), Vec::new());
    for (i, k) in inventory().into_iter().enumerate() {
        if let Err(d) = model_mesh(&k.text, &k.base) {
            left.push(format!("{}: the generator build is refused: {d:?}", k.src));
            continue;
        }
        let raw = raw_of(&k);
        let name = format!("k{i}");
        let r = call(
            &ws,
            json!({"family": family_of(&raw), "params": Value::Object(params_of(&raw)), "name": name}),
        );
        if let Err(e) = r {
            left.push(format!("{}: build_mesh refused: {} {:?}", k.src, e.message, e.data));
            out.push((k, raw, PathBuf::new()));
            continue;
        }
        out.push((k, raw, root.join(format!("meshes/{name}.rcfdmesh"))));
    }
    (out, left)
}

// -------------------------------------------------------------------------------------------------------- E3

/// The files of `dir`, each with the bytes compared (a JSON object without its top-level `outputs`).
fn outputs(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let bytes = std::fs::read(e.path()).unwrap_or_default();
        let cmp = match serde_json::from_slice::<Value>(&bytes) {
            Ok(Value::Object(mut m)) if m.contains_key("outputs") => {
                m.remove("outputs");
                serde_json::to_string(&Value::Object(m)).unwrap().into_bytes()
            }
            _ => bytes,
        };
        out.insert(name, cmp);
    }
    out
}

/// The tables that name the analysis of a case, as printed.
fn analysis_of(raw: &toml::Table) -> String {
    let tables = [
        "analysis",
        "buckling",
        "prestressed_modal",
        "rotating",
        "cyclic_modal",
        "harmonic",
        "transient",
        "nonlinear",
        "direct_harmonic",
        "time_stepping",
        "fatigue",
        "random_vibration",
        "reduction",
        "superelements",
    ];
    let mut v: Vec<String> = tables
        .iter()
        .filter(|t| raw.contains_key(**t))
        .map(|t| {
            if *t == "analysis" {
                format!(
                    "analysis {}",
                    raw[*t].get("type").and_then(|x| x.as_str()).unwrap_or("static")
                )
            } else {
                t.to_string()
            }
        })
        .collect();
    if v.is_empty() {
        v.push("static".into());
    }
    v.join(", ")
}

/// The E3 comparison: `Ok(Some((equal, files)))`, `Ok(None)` when the generator case does not run, `Err` when only the
/// K_file case is refused.
#[allow(clippy::type_complexity)]
fn e3(gen_text: &str, file_text: &str, dir: &Path) -> Result<Option<(bool, Vec<String>)>, String> {
    let (a, b) = (dir.join("A"), dir.join("B"));
    for d in [&a, &b] {
        std::fs::create_dir_all(d.join("out")).unwrap();
    }
    std::fs::write(a.join("k.toml"), gen_text).unwrap();
    std::fs::write(b.join("k.toml"), file_text).unwrap();
    let ra = run_solid_case_any(a.join("k.toml"), Some(&a.join("out")));
    let rb = run_solid_case_any(b.join("k.toml"), Some(&b.join("out")));
    match (ra, rb) {
        (Err(_), _) => Ok(None),
        (Ok(_), Err(d)) => Err(format!("{d:?}")),
        (Ok(_), Ok(_)) => {
            let (oa, ob) = (outputs(&a.join("out")), outputs(&b.join("out")));
            let names: Vec<String> = oa.keys().cloned().collect();
            Ok(Some((!oa.is_empty() && oa == ob, names)))
        }
    }
}

fn e3_over(tag: &str, only: Option<&[&str]>) -> (usize, usize, Vec<String>) {
    let t = std::time::Instant::now();
    let (inv, left) = built_inventory(tag);
    for l in &left {
        println!("S3 left out: {l}");
    }
    let dir = scratch(&format!("{tag}-runs"));
    let (mut n, mut bad, mut seen) = (0, 0, Vec::new());
    for (i, (k, raw, file)) in inv.iter().enumerate() {
        if only.is_some_and(|o| !o.contains(&k.src.as_str())) {
            continue;
        }
        if file.as_os_str().is_empty() {
            n += 1;
            bad += 1;
            println!("S3 {}: no built file: MISSED", k.src);
            continue;
        }
        seen.push(k.src.clone());
        let r = e3(&k.text, &k_file_text(raw, file), &dir.join(format!("c{i}")));
        match r {
            Ok(None) => println!("S3 {}: the generator case does not run; not in the E3 set", k.src),
            Ok(Some((eq, files))) => {
                n += 1;
                bad += usize::from(!eq);
                println!(
                    "S3 {} ({}): files {files:?} equal on the built file: {}",
                    k.src,
                    analysis_of(raw),
                    met(eq)
                );
            }
            Err(d) => {
                n += 1;
                bad += 1;
                println!("S3 {}: the K_file case refused: {d}: MISSED", k.src);
            }
        }
    }
    println!(
        "S3: {n} compared, {bad} differ or refused ({:.1} s)",
        t.elapsed().as_secs_f64()
    );
    (n, bad, seen)
}

// ------------------------------------------------------------------------------------------------------------ rows

fn box_p1() -> Value {
    json!({"family": "box", "params": {"element": "hex8", "lengths": [2.0, 0.1, 0.1], "divisions": [8, 2, 2]}, "name": "p1"})
}

fn set_names(reply: &Value, kind: &str) -> Vec<String> {
    reply["sets"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|s| s["kind"] == kind)
                .map(|s| s["name"].as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn sorted(v: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

/// S1: one call writes the solid file and its recipe; the second is refused.
#[test]
fn s1_one_call_writes_the_solid_file_and_its_recipe() {
    let (root, ws) = setup("s1");
    // (a)
    let before = snapshot(&root);
    let a = call(&ws, box_p1());
    let after = snapshot(&root);
    let diff = changed(&before, &after);
    let ok_files = diff == [".rcfd/edits.jsonl", "meshes/p1.rcfdmesh", "meshes/p1.recipe.json"];
    let old = before.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
    let new = after.get(".rcfd/edits.jsonl").cloned().unwrap_or_default();
    let added: Vec<Value> = String::from_utf8_lossy(&new[old.len().min(new.len())..])
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
        .collect();
    let ok_line = added.len() == 1
        && added[0]["kind"] == "mesh_built"
        && added[0]["path"] == "meshes/p1.rcfdmesh"
        && added[0]["recipe"] == "meshes/p1.recipe.json";
    let rec: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("meshes/p1.recipe.json")).unwrap_or_default())
            .unwrap_or(Value::Null);
    let p = rec["steps"][0]["params"].clone();
    let keys: Vec<String> = p.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    let ok_params = keys == sorted(&["divisions", "element", "lengths", "mesh_map", "origin"])
        && p["element"] == json!({"value": "hex8", "default": false})
        && p["origin"] == json!({"value": [0.0, 0.0, 0.0], "default": true})
        && p["mesh_map"] == json!({"value": null, "default": true})
        && p["lengths"] == json!({"value": [2.0, 0.1, 0.1], "default": false})
        && p["divisions"] == json!({"value": [8, 2, 2], "default": false})
        && rec["steps"][0]["kind"] == "build"
        && rec["steps"][0]["family"] == "box";
    let nm = read_file(root.join("meshes/p1.rcfdmesh"));
    let ok_native = nm
        .as_ref()
        .is_ok_and(|n| n.mesh.is_none() && n.solid.is_some() && n.recipe.as_ref() == Some(&rec));
    let av = a.as_ref().cloned().unwrap_or(Value::Null);
    let faces = ["xmax", "xmin", "ymax", "ymin", "zmax", "zmin"];
    let mut want_nodes = sorted(&faces);
    want_nodes.push("all".into());
    want_nodes.sort();
    let mut got_nodes = set_names(&av, "node");
    got_nodes.sort();
    let mut got_surf = set_names(&av, "surface");
    got_surf.sort();
    let ok_sets = got_nodes == want_nodes && set_names(&av, "element") == ["all"] && got_surf == sorted(&faces);
    println!(
        "S1 (a): a result {}; files changed {diff:?}: {}; journal lines {} {}: {}; params {p}: {}; native file (no fv mesh, a solid, the recipe): {}; sets node {got_nodes:?} element {:?} surface {got_surf:?}: {}",
        a.is_ok(),
        met(ok_files),
        added.len(),
        added.first().cloned().unwrap_or(Value::Null),
        met(ok_line),
        met(ok_params),
        met(ok_native),
        set_names(&av, "element"),
        met(ok_sets)
    );
    let ok_a = a.is_ok() && ok_files && ok_line && ok_params && ok_native && ok_sets;
    // (b)
    let b = call(&ws, json!({"family": "fan_blade", "name": "p2"})).unwrap_or(Value::Null);
    let rec: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("meshes/p2.recipe.json")).unwrap_or_default())
            .unwrap_or(Value::Null);
    let p = rec["steps"][0]["params"].clone();
    let fan = serde_json::to_value(ComputerFan::default()).unwrap();
    let ok_params = p["blade"] == json!({"value": 0, "default": true})
        && p["divisions"] == json!({"value": [12, 2, 8], "default": true})
        && p["fan"] == json!({"value": fan, "default": true})
        && p.as_object().map(|m| m.len()) == Some(3);
    let mut got_nodes = set_names(&b, "node");
    got_nodes.sort();
    let mut got_surf = set_names(&b, "surface");
    got_surf.sort();
    let ok_sets = got_nodes == sorted(&["all", "hub", "tip"])
        && set_names(&b, "element") == ["all"]
        && got_surf == sorted(&["hub", "pressure", "suction", "tip"]);
    let solid = read_file(root.join("meshes/p2.rcfdmesh")).ok().and_then(|n| n.solid);
    let (nodes, corners) = solid
        .as_ref()
        .map(|s| {
            let mut c: Vec<usize> = (0..s.n_elements())
                .flat_map(|e| s.element_nodes(e)[..4].to_vec())
                .collect();
            c.sort_unstable();
            c.dedup();
            (s.nodes().len(), c.len())
        })
        .unwrap_or((0, 0));
    let ok_mid = nodes > corners && corners > 0;
    println!(
        "S1 (b): params {p}: {}; sets node {got_nodes:?} element {:?} surface {got_surf:?}: {}; nodes {nodes}, corner nodes {corners}: {}",
        met(ok_params),
        set_names(&b, "element"),
        met(ok_sets),
        met(ok_mid)
    );
    let ok_b = ok_params && ok_sets && ok_mid;
    // (c)
    let before = snapshot(&root);
    let (code, _, _, msg) = refusal(&ws, box_p1());
    let diff = changed(&before, &snapshot(&root));
    let ok_c = code == 1004 && diff.is_empty();
    println!("S1 (c): code {code} ({msg}); files changed {diff:?}: {}", met(ok_c));
    assert!(ok_a && ok_b && ok_c);
}

/// S2 (E1) and NC1: the built file read back equals the library's mesh, and the case on it the generator case's mesh.
#[test]
fn s2_e1_built_file_equals_the_generator_mesh() {
    let t = std::time::Instant::now();
    let (inv, left) = built_inventory("s2");
    for l in &left {
        println!("S2 left out: {l}");
    }
    let mut bad = 0;
    let mut nc1 = None;
    for (k, raw, file) in &inv {
        let solid = read_file(file).ok().and_then(|n| n.solid);
        let lib = library(raw);
        let d_lib = match &solid {
            Some(s) => solid_differences(s, &lib),
            None => vec!["no solid mesh in the built file".to_string()],
        };
        let kf = k_file_text(raw, file);
        let d_case = match (model_mesh(&kf, &k.base), model_mesh(&k.text, &k.base)) {
            (Ok(a), Ok(b)) => solid_differences(&a, &b),
            (Err(e), _) => vec![format!("K_file refused: {e:?}")],
            (_, Err(e)) => vec![format!("K refused: {e:?}")],
        };
        let good = d_lib.is_empty() && d_case.is_empty();
        bad += usize::from(!good);
        println!(
            "S2 {}: {} nodes, {} elements; against the library {d_lib:?}; K_file against K {d_case:?}: {}",
            k.src,
            lib.nodes().len(),
            lib.n_elements(),
            met(good)
        );
        if k.src.ends_with("solid_cases/bar_hex8.toml") {
            if let Some(s) = &solid {
                let mut nodes = s.nodes().to_vec();
                nodes[0][0] = f64::from_bits(nodes[0][0].to_bits() + 1);
                let moved = remapped(s, |p| if p == s.nodes()[0] { nodes[0] } else { p });
                nc1 = Some(solid_differences(&moved, &lib).len());
            }
        }
    }
    let names: Vec<&str> = inv.iter().map(|x| x.0.src.as_str()).collect();
    let missing: Vec<String> = named().into_iter().filter(|n| !names.contains(&n.as_str())).collect();
    let ok_nc1 = nc1.is_some_and(|n| n >= 1);
    println!(
        "NC1: differences against the library with one coordinate moved one ulp: {nc1:?}: {}",
        met(ok_nc1)
    );
    println!(
        "S2: {} cases, {bad} with a difference, {} left out; named cases missing {missing:?}: {} ({:.1} s)",
        inv.len(),
        left.len(),
        met(bad == 0 && missing.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && missing.is_empty() && ok_nc1);
}

/// S3 (E3): every case of the inventory run on the built file gives the generator path's bits. Heavy record.
#[test]
#[ignore = "ADR 1012 S3: heavy record, every solid case of the inventory run twice; S3f is the fast test"]
fn s3_e3_every_case_heavy() {
    let (n, bad, _) = e3_over("s3", None);
    println!(
        "S3: {n} runs compared, {bad} differ or refused: {}",
        met(bad == 0 && n > 0)
    );
    assert!(bad == 0 && n > 0);
}

const FAST: [&str; 5] = [
    "crates/rcfd-api/tests/solid_cases/bar_hex8.toml",
    "crates/rcfd-api/tests/solid_cases/cantilever_tet10.toml",
    "crates/rcfd-api/tests/solid_cases_si/cyclic_ring.toml",
    "crates/rcfd-api/tests/solid_cases_si/skew_roller.toml",
    FB_SPIN,
];

/// S3f (E3) on five named cases, and NC2.
#[test]
fn s3f_e3_five_named_cases() {
    let (n, bad, seen) = e3_over("s3f", Some(&FAST));
    let ok = n == 5 && bad == 0 && seen.len() == 5;
    println!(
        "S3f: {n} of 5 compared, {bad} differ or refused, cases {seen:?}: {}",
        met(ok)
    );
    // NC2: bar_hex8.toml against a file built with one more division along x.
    let path = repo().join(FAST[0]);
    let text = std::fs::read_to_string(&path).unwrap();
    let raw: toml::Table = toml::from_str(&text).unwrap();
    let (root, ws) = setup("nc2");
    let mut params = params_of(&raw);
    let d = params["divisions"].clone();
    params.insert("divisions".into(), json!([d[0].as_i64().unwrap() + 1, d[1], d[2]]));
    call(
        &ws,
        json!({"family": "box", "params": Value::Object(params), "name": "nc2"}),
    )
    .unwrap();
    let r = e3(
        &text,
        &k_file_text(&raw, &root.join("meshes/nc2.rcfdmesh")),
        &scratch("nc2-runs"),
    );
    let ok_nc2 = !matches!(r, Ok(Some((true, _))));
    println!(
        "NC2: bar_hex8.toml against a file with divisions x + 1: {:?}: {}",
        r.map(|x| x.map(|y| y.0)),
        met(ok_nc2)
    );
    assert!(ok && ok_nc2);
}

/// The messages the case reader gives the legacy text at `key`: of the reading, else of the build.
fn legacy(fam: &str, mesh_lines: &str, tail: &str, key: &str) -> String {
    let text = format!(
        "[mesh]\ngenerator = \"{fam}\"\n{mesh_lines}\n[materials.m]\nyoungs_modulus = 1.0\npoisson_ratio = 0.3\n{tail}"
    );
    let d = match SolidCase::parse_toml_in(&text, Path::new(".")) {
        Err(d) => d,
        Ok(c) => c.build().err().unwrap_or_default(),
    };
    d.into_iter()
        .find(|d| d.path == key)
        .map(|d| d.message)
        .unwrap_or_else(|| "(no legacy message)".into())
}

/// The first name of the `mesh.generator` enumeration that is not a family of `build_mesh` (`listed`: the message of the
/// refusal of an unknown family), or `nope` when every one is a family (ADR 0999 question 1 (b), ADR 1257).
fn not_a_family(listed: &str) -> String {
    let families: Vec<&str> = listed.split("valid: ").nth(1).unwrap_or_default().split(", ").collect();
    let schema = rcfd_api::schema::case_schema().to_json_schema();
    let names = schema["properties"]["mesh"]["properties"]["generator"]["enum"].as_array();
    names
        .expect("the enumeration of mesh.generator")
        .iter()
        .filter_map(Value::as_str)
        .find(|n| !families.contains(n))
        .unwrap_or("nope")
        .to_string()
}

/// S4: refusals carry the generator's messages and write nothing.
#[test]
fn s4_refusals_carry_the_generator_messages() {
    let (root, ws) = setup("s4");
    let fan = serde_json::to_value(ComputerFan::default()).unwrap();
    let fan_toml = fan_table(&ComputerFan::default());
    let not_family = not_a_family(&refusal(&ws, json!({"family": "nope", "name": "j"})).2);
    let has = |names: &'static [&'static str]| move |m: &str| names.iter().all(|n| m.contains(n));
    type Want = Box<dyn Fn(&str) -> bool>;
    let msg = |l: String| -> Want { Box::new(move |m: &str| m.contains(&l)) };
    let both = |l: String, names: &'static [&'static str]| -> Want {
        let h = has(names);
        Box::new(move |m: &str| m.contains(&l) && h(m))
    };
    const BOX: &[&str] = &["divisions", "element", "lengths", "mesh_map", "origin"];
    const BLADE: &[&str] = &["blade", "divisions", "fan"];
    let cases: Vec<(&str, Value, &str, Want)> = vec![
        (
            "(a)",
            json!({"family": "box", "params": {"divisions": [2, 2, 2]}, "name": "a"}),
            "/params/lengths",
            msg(legacy("box", "divisions = [2, 2, 2]", "", "mesh.lengths")),
        ),
        (
            "(b)",
            json!({"family": "box", "params": {"lengths": [1.0, 1.0, 1.0], "divisions": [2, 2]}, "name": "b"}),
            "/params/divisions",
            msg(legacy(
                "box",
                "lengths = [1.0, 1.0, 1.0]\ndivisions = [2, 2]",
                "",
                "mesh.divisions",
            )),
        ),
        (
            "(c)",
            json!({"family": "box", "params": {"lengths": [1.0, 1.0, 1.0], "divisions": [2, 2, 2], "fan": fan}, "name": "c"}),
            "/params/fan",
            both(
                legacy(
                    "box",
                    "lengths = [1.0, 1.0, 1.0]\ndivisions = [2, 2, 2]",
                    &fan_toml,
                    "mesh.fan",
                ),
                BOX,
            ),
        ),
        (
            "(d)",
            json!({"family": "box", "params": {"origin": [0.0, 0.0, 0.0], "lengths": [0.05, 0.5, 0.1], "divisions": [1, 6, 1], "mesh_map": {"kind": "polar"}}, "name": "d"}),
            "/params/mesh_map/kind",
            msg(legacy(
                "box",
                "origin = [0.0, 0.0, 0.0]\nlengths = [0.05, 0.5, 0.1]\ndivisions = [1, 6, 1]",
                "[mesh_map]\nkind = \"polar\"\n",
                "mesh_map.kind",
            )),
        ),
        (
            "(e)",
            json!({"family": "box", "params": {"element": "tet4", "origin": [1.0, 0.0, 0.0], "lengths": [0.05, 0.5, 0.1], "divisions": [1, 6, 1], "mesh_map": {"kind": "polar", "hex20": true}}, "name": "e"}),
            "/params/mesh_map/hex20",
            msg(legacy(
                "box",
                "element = \"tet4\"\norigin = [1.0, 0.0, 0.0]\nlengths = [0.05, 0.5, 0.1]\ndivisions = [1, 6, 1]",
                "[mesh_map]\nkind = \"polar\"\nhex20 = true\n",
                "mesh_map.hex20",
            )),
        ),
        (
            "(f)",
            json!({"family": "fan_blade", "params": {"divisions": [1, 2, 8]}, "name": "f"}),
            "/params/divisions",
            msg(legacy("fan_blade", "divisions = [1, 2, 8]", "", "mesh.divisions")),
        ),
        (
            "(g)",
            json!({"family": "fan_blade", "params": {"blade": 7}, "name": "g"}),
            "/params/blade",
            msg(legacy("fan_blade", "blade = 7", "", "mesh.blade")),
        ),
        (
            "(h)",
            json!({"family": "fan_blade", "params": {"mesh_map": {"kind": "rotate_z", "angle": 30.0}}, "name": "h"}),
            "/params/mesh_map",
            both(
                legacy(
                    "fan_blade",
                    "",
                    "[mesh_map]\nkind = \"rotate_z\"\nangle = 30.0\n",
                    "mesh_map",
                ),
                BLADE,
            ),
        ),
        (
            "(i)",
            json!({"family": "box", "params": {"lengths": [1.0, -1.0, 1.0], "divisions": [2, 2, 2]}, "name": "i"}),
            "/params",
            msg(legacy(
                "box",
                "lengths = [1.0, -1.0, 1.0]\ndivisions = [2, 2, 2]",
                "",
                "mesh",
            )),
        ),
        (
            "(j)",
            json!({"family": not_family, "name": "j"}),
            "/family",
            Box::new(has(&["cavity_2d", "box", "fan_blade"])),
        ),
    ];
    let mut n = 0;
    for (label, args, at, want) in &cases {
        let before = snapshot(&root);
        let (code, path, dmsg, emsg) = refusal(&ws, args.clone());
        let diff = changed(&before, &snapshot(&root));
        let good = code == 1003 && path == *at && want(&dmsg) && diff.is_empty();
        n += usize::from(good);
        println!(
            "S4 {label}: code {code} at {path} (want {at}); message {dmsg:?}; error {emsg:?}; files changed {diff:?}: {}",
            met(good)
        );
    }
    println!(
        "S4: {n} of {} refused as stated: {}",
        cases.len(),
        met(n == cases.len())
    );
    assert_eq!(n, cases.len());
}

/// S5: verify rebuilds a solid file from its recipe and compares the bytes.
#[test]
fn s5_verify_rebuilds_the_solid_file() {
    let (root, ws) = setup("s5");
    call(
        &ws,
        json!({"family": "box", "name": "p3", "params": {"element": "hex8", "origin": [0.975, 0.0, -0.05],
            "lengths": [0.05, 0.5235987755982988, 0.1], "divisions": [1, 6, 1], "mesh_map": {"kind": "polar", "hex20": true}}}),
    )
    .unwrap();
    call(&ws, json!({"family": "fan_blade", "name": "p2"})).unwrap();
    // (a)
    let before = snapshot(&root);
    let a = call(&ws, json!({"name": "p3", "verify": true})).unwrap_or(Value::Null);
    let diff = changed(&before, &snapshot(&root));
    let ok_a = a["equal"] == true && diff.is_empty();
    println!("S5 (a): {a}; files changed {diff:?}: {}", met(ok_a));
    // (b)
    let b = call(&ws, json!({"name": "p2", "verify": true})).unwrap_or(Value::Null);
    let ok_b = b["equal"] == true;
    println!("S5 (b): {b}: {}", met(ok_b));
    // (c)
    let mp = root.join("meshes/p3.rcfdmesh");
    let mut bytes = std::fs::read(&mp).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&mp, &bytes).unwrap();
    let c = call(&ws, json!({"name": "p3", "verify": true})).unwrap_or(Value::Null);
    let ok_c = c["equal"] == false && c["first_difference"] == last;
    println!("S5 (c): {c} (the changed byte at {last}): {}", met(ok_c));
    // (d)
    let rp = root.join("meshes/p2.recipe.json");
    let mut rec: Value = serde_json::from_str(&std::fs::read_to_string(&rp).unwrap()).unwrap();
    rec["steps"][0]["params"]["divisions"]["value"] = json!([12, 2, 9]);
    std::fs::write(&rp, format!("{}\n", serde_json::to_string_pretty(&rec).unwrap())).unwrap();
    let d = call(&ws, json!({"name": "p2", "verify": true})).unwrap_or(Value::Null);
    let ok_d = d["equal"] == false;
    println!("S5 (d): {d}: {}", met(ok_d));
    assert!(ok_a && ok_b && ok_c && ok_d);
}
