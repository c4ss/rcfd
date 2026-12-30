//! ADR 1084 and ADR 1252 (F-1080): diagnostic SD of `validate_case`, the free rigid-body motions of a solid model found
//! before the solve, and the key `analysis.free_free`. C1 to C11 the seeds of `solid_rigid_modes_f1080/` and the cantilever
//! of F-386; G1 the solid schema less the new key is the base's. Every test prints its numbers and `met` or `MISSED`.

use rcfd_api::solid_case::{intermediate_schema, schema, SolidCase};
use rcfd_api::validate_case::{validate, Input};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{FemError, SolidModel};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The digests of `schema()` and `intermediate_schema()` before the key (R0 of ADR 1084).
const R0: [u64; 2] = [0x7c9181ed8d0aedfa, 0xd92cff4d23a33f34]; // with `surface_force` (ADR 1700)

fn tests() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn seeds() -> PathBuf {
    tests().join("solid_rigid_modes_f1080")
}

fn seed(name: &str) -> PathBuf {
    seeds().join(format!("{name}.toml"))
}

fn cantilever() -> PathBuf {
    tests().join("solid_cases/cantilever_hex8.toml")
}

fn all(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap();
    let dir = path.parent().unwrap();
    validate(&Input {
        text: &text,
        is_json: false,
        solid: true,
        base_dir: dir,
        root: dir,
        confine: &|_, _| Ok(()),
    })
    .diagnostics
}

fn sd_of(diagnostics: &[Value]) -> Vec<Value> {
    diagnostics
        .iter()
        .filter(|d| d["code"].as_str().unwrap().starts_with("SD"))
        .cloned()
        .collect()
}

fn sd(path: &Path) -> Vec<Value> {
    sd_of(&all(path))
}

/// (code, severity, part_node, part_nodes, free_motions; 0 where the code has none).
type Row = (String, String, u64, u64, u64);

fn rows(d: &[Value]) -> Vec<Row> {
    let n = |v: &Value, k: &str| v[k].as_u64().unwrap_or(0);
    let s = |v: &Value, k: &str| v[k].as_str().unwrap().to_string();
    d.iter()
        .map(|v| {
            (
                s(v, "code"),
                s(v, "severity"),
                n(v, "part_node"),
                n(v, "part_nodes"),
                n(v, "free_motions"),
            )
        })
        .collect()
}

fn row(code: &str, severity: &str, node: u64, nodes: u64, free: u64) -> Row {
    (code.into(), severity.into(), node, nodes, free)
}

/// Prints one row of the table of checks; true when it is met.
fn held(id: &str, ok: bool, detail: &str) -> bool {
    println!("{id}: {detail}: {}", if ok { "met" } else { "MISSED" });
    ok
}

fn exactly(id: &str, name: &str, want: &[Row]) -> bool {
    let got = rows(&sd(&seed(name)));
    held(id, got == want, &format!("{name} {got:?} (limit {want:?})"))
}

fn model(path: &Path) -> SolidModel {
    let case = SolidCase::load(path).unwrap_or_else(|e| panic!("{e:?}"));
    case.build().unwrap_or_else(|e| panic!("{e:?}")).model
}

#[test]
fn c1_bar_without_support() {
    assert!(exactly("C1", "sd01", &[row("SD001", "error", 0, 44, 6)]));
}

#[test]
fn c2_bar_pinned_at_one_node() {
    assert!(exactly("C2", "sd02", &[row("SD001", "error", 0, 44, 3)]));
}

#[test]
fn c3_two_parts_one_supported() {
    let got = rows(&sd(&seed("sd03")));
    let m = model(&seed("sd03"));
    let on_b = got.len() == 1 && m.mesh().nodes()[got[0].2 as usize][0] >= 2.0;
    let ok = on_b && got[0] == row("SD001", "error", got[0].2, 8, 6);
    assert!(held(
        "C3",
        ok,
        &format!("sd03 {got:?}, its node on B: {on_b} (limit one SD001 on B, 8 nodes, 6)")
    ));
}

#[test]
fn c4_cantilever_gives_nothing() {
    let d = all(&cantilever());
    let errors = d.iter().filter(|v| v["severity"] == "error").count();
    let n = sd_of(&d).len();
    assert!(held(
        "C4",
        n == 0 && errors == 0,
        &format!("cantilever {n} SD codes, {errors} errors (limit 0 and 0)")
    ));
}

#[test]
fn c5_transient_and_harmonic() {
    let want = [row("SD001", "error", 0, 44, 6)];
    let ok = [exactly("C5", "sd07", &want), exactly("C5", "sd08", &want)];
    assert!(ok.iter().all(|&x| x));
}

#[test]
fn c6_modal_declared_or_not() {
    let got = rows(&sd(&seed("sd05")));
    let modes: Vec<&Row> = got.iter().filter(|r| r.0 != "SD102").collect();
    let a = held(
        "C6",
        modes == [&row("SD101", "warning", 0, 44, 6)],
        &format!("sd05 {modes:?} besides SD102 (limit one SD101 warning 0, 44, 6)"),
    );
    let b = exactly("C6", "sd06", &[]);
    assert!(a && b);
}

#[test]
fn c7_untouched_parts() {
    let got = rows(&sd(&seed("sd04")));
    let m = model(&seed("sd04"));
    let on_b = got.iter().all(|r| m.mesh().nodes()[r.2 as usize][0] >= 2.0);
    let codes: Vec<&str> = got.iter().map(|r| r.0.as_str()).collect();
    let mut ok = held(
        "C7",
        codes == ["SD001", "SD102"] && on_b,
        &format!("sd04 {got:?}, all on B: {on_b} (limit SD001 and SD102, both on B)"),
    );
    let of = |p: &Path| -> Vec<Row> { rows(&sd(p)).into_iter().filter(|r| r.0 == "SD102").collect() };
    let five = of(&seed("sd05"));
    ok &= held(
        "C7",
        five == [row("SD102", "warning", 0, 44, 0)],
        &format!("sd05 {five:?} (limit one SD102 0, 44)"),
    );
    for p in [seed("sd01"), seed("sd02"), seed("sd03"), cantilever(), seed("sd06")] {
        let n = of(&p).len();
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        ok &= held("C7", n == 0, &format!("{name} {n} SD102 (limit 0)"));
    }
    assert!(ok);
}

#[test]
fn c8_message_equals_the_solver() {
    let mut equal = 0;
    for name in ["sd01", "sd02", "sd03", "sd04", "sd05", "sd07", "sd08"] {
        let d = sd(&seed(name));
        let v = d.iter().find(|v| v["code"] != "SD102").expect(name);
        let e = solve_static(&model(&seed(name)), &StaticOptions::default()).expect_err(name);
        let FemError::RigidBodyMotionFree {
            part_node,
            part_nodes,
            count,
            ..
        } = &e
        else {
            println!("C8 {name}: the solver gives {e}");
            continue;
        };
        let same = v["part_node"] == *part_node
            && v["part_nodes"] == *part_nodes
            && v["free_motions"] == *count
            && v["message"] == e.to_string();
        println!("C8 {name}: {} | solver: {e}", v["message"]);
        equal += usize::from(same);
    }
    assert!(held("C8", equal == 7, &format!("{equal} of 7 equal (limit 7 of 7)")));
}

#[test]
fn c9_the_key() {
    // refused on purpose, so not named .toml: the sweeps of feature_registry_f1112 and _f1113 expect every solid case file to load
    let d = all(&seeds().join("sd09.toml.refused"));
    let at_key = d
        .iter()
        .any(|v| v["code"] == "VS100" && v["path"] == "analysis.free_free");
    let n = sd_of(&d).len();
    let js = schema().to_json_schema();
    let node = &js["properties"]["analysis"]["properties"]["free_free"];
    let ok = at_key && n == 0 && node["type"] == "boolean" && node["default"] == false;
    assert!(held(
        "C9",
        ok,
        &format!("VS100 at the key: {at_key}; {n} SD codes; schema {node} (limit true, 0, boolean false)")
    ));
}

/// Every file below `dir` and its bytes.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| (p.clone(), std::fs::read(&p).unwrap()))
        .collect()
}

#[test]
fn c10_nothing_is_written() {
    let dir = std::env::temp_dir().join(format!("f1080_c10_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (p, bytes) in files(&seeds()) {
        std::fs::write(dir.join(p.file_name().unwrap()), bytes).unwrap();
    }
    let before = files(&dir);
    let cases: Vec<&PathBuf> = before
        .keys()
        .filter(|p| p.extension().is_some_and(|e| e == "toml" || e == "refused"))
        .collect();
    for p in &cases {
        all(p);
    }
    let after = files(&dir);
    let changed = before.iter().filter(|(p, b)| after.get(*p) != Some(b)).count()
        + after.keys().filter(|p| !before.contains_key(*p)).count();
    let n = cases.len();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(held(
        "C10",
        changed == 0 && n == 10,
        &format!("{n} seeds validated, {changed} files changed, added or removed (limit 0)")
    ));
}

#[test]
fn c11_a_speed_history_touches_every_part() {
    let got = rows(&sd(&seed("sd10")));
    let m = model(&seed("sd10"));
    let on_b = got.len() == 1 && m.mesh().nodes()[got[0].2 as usize][0] >= 2.0;
    let ok = on_b && got[0] == row("SD001", "error", got[0].2, 8, 6);
    assert!(held(
        "C11",
        ok,
        &format!("sd10 {got:?}, its node on B: {on_b} (limit one SD001 on B, 8 nodes, 6)")
    ));
}

fn fnv(v: &Value) -> u64 {
    serde_json::to_string(v)
        .unwrap()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

#[test]
fn g1_schema_gains_only_the_key() {
    let mut v = schema().to_json_schema();
    let whole = fnv(&v);
    let a = &mut v["properties"]["analysis"];
    let removed = a["properties"].as_object_mut().unwrap().remove("free_free").is_some();
    if let Some(r) = a.get_mut("required").and_then(Value::as_array_mut) {
        r.retain(|x| x != "free_free");
    }
    let got = [fnv(&v), fnv(&intermediate_schema().to_json_schema())];
    assert!(held(
        "G1",
        removed && got == R0,
        &format!(
            "less the key {:#018x}, intermediate {:#018x} (limit {:#018x}, {:#018x}); whole schema now {whole:#018x}",
            got[0], got[1], R0[0], R0[1]
        )
    ));
}
