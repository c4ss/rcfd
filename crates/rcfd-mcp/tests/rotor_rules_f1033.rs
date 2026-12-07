//! ADR 1083 (F-1033): the plausibility rules for rotor set-ups (RP101 to RP105), reported by the project tool
//! `validate_case`. R1 the length unit of a mesh's import sidecar; R2 a rotor's axis and sign not written; R3 an angular
//! velocity plausible as rpm and implausible as rad/s; R4 a periodic sector with gravity or inflow off its axis; R5 a
//! transient rotor step over 5 degrees; R6 the shipped examples fire no error rule. Every case is called once (the calls
//! are made once and shared by the tests).

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The seeds of ADR 1083, "Checks".
const SEEDS: [&str; 17] = [
    "l1", "l2", "l3", "l4", "l5", "a0", "a1", "a2", "a3", "t1", "t2", "t3", "s0", "s1", "s2", "d0", "d1",
];

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(from: &Path, to: &Path, skip: &[&str]) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if skip.contains(&name.as_str()) {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(&name), &[]);
        } else {
            std::fs::copy(&p, to.join(&name)).unwrap();
        }
    }
}

/// The diagnostics of one case (the first page carries all of them).
fn diagnostics(s: &rcfd_mcp::McpServer, rel: &str) -> Vec<Value> {
    let r = call(s, "validate_case", json!({"case": rel}));
    ok(&r)["diagnostics"].as_array().cloned().unwrap_or_default()
}

struct Run {
    seeds: Vec<(String, Vec<Value>)>,
    examples: Vec<(String, Vec<Value>)>,
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let dir = scratch("f1033").join("proj");
        rcfd_workspace::project::Project::create(&dir, "f1033", "test").unwrap();
        let mesh = here().join("../rcfd-io/tests/data/region_roles/rotor_stator_360");
        let meshes = dir.join("meshes");
        let seeds = here().join("tests/rotor_rules_f1033");
        for m in ["rotor_stator_360", "rs_unknown", "rs_mm", "rs_m"] {
            copy_dir(&mesh, &meshes.join(m), &[]);
        }
        for u in ["unknown", "mm", "m"] {
            let n = format!("rs_{u}.import.json");
            std::fs::copy(seeds.join(&n), meshes.join(&n)).unwrap();
        }
        for n in SEEDS {
            std::fs::copy(seeds.join(format!("{n}.toml")), dir.join(format!("cases/{n}.toml"))).unwrap();
        }
        // ADR 1089: seed T4, the rate written in rad/s
        std::fs::copy(seeds.join("t4.toml"), dir.join("cases/t4.toml")).unwrap();
        let s = server(&dir, Policy::default());
        let seeds = SEEDS
            .iter()
            .map(|n| (n.to_string(), diagnostics(&s, &format!("cases/{n}.toml"))))
            .collect();
        let mut seeds: Vec<(String, Vec<Value>)> = seeds;
        seeds.push(("t4".into(), diagnostics(&s, "cases/t4.toml")));
        drop(s);
        // the shipped examples, each project copied without its runs (as ADR 1018's V7)
        let mut examples = Vec::new();
        let ex_root = here().join("../../example-projects");
        let mut projects: Vec<PathBuf> = std::fs::read_dir(&ex_root)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("rcfd-project.json").is_file())
            .collect();
        projects.sort();
        for p in projects {
            let pname = p.file_name().unwrap().to_string_lossy().into_owned();
            let copy = scratch(&format!("f1033-ex-{pname}")).join("proj");
            copy_dir(&p, &copy, &["runs"]);
            std::fs::create_dir_all(copy.join("runs")).unwrap();
            let s = server(&copy, Policy::default());
            let mut cases: Vec<PathBuf> = std::fs::read_dir(copy.join("cases"))
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .filter(|c| c.extension().is_some_and(|x| x == "toml" || x == "json"))
                .collect();
            cases.sort();
            for c in cases {
                let rel = format!("cases/{}", c.file_name().unwrap().to_string_lossy());
                examples.push((format!("{pname}/{rel}"), diagnostics(&s, &rel)));
            }
        }
        Run { seeds, examples }
    })
}

fn diags(name: &str) -> &'static [Value] {
    &run().seeds.iter().find(|(n, _)| n == name).expect(name).1
}

/// The RP diagnostics of a seed as (code, severity, path).
fn rp(name: &str) -> Vec<(String, String, String)> {
    diags(name)
        .iter()
        .filter(|d| d["code"].as_str().is_some_and(|c| c.starts_with("RP")))
        .map(|d| {
            (
                d["code"].as_str().unwrap_or_default().to_string(),
                d["severity"].as_str().unwrap_or_default().to_string(),
                d["path"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

fn fires(name: &str, code: &str, severity: &str, path: &str) -> bool {
    let hit = rp(name).iter().any(|(c, s, p)| c == code && s == severity && p == path);
    println!(
        "  {name}: {code} {severity} at {path}: {hit}; RP of {name}: {:?}",
        rp(name)
    );
    hit
}

fn silent(name: &str, code: &str) -> bool {
    let quiet = !rp(name).iter().any(|(c, _, _)| c == code);
    println!("  {name}: no {code}: {quiet}");
    quiet
}

fn messages(name: &str, code: &str) {
    for d in diags(name).iter().filter(|d| d["code"] == code) {
        println!("  {name} {code}: {} | {}", d["message"], d["suggestion"]);
    }
}

/// R1 (c2): L1 and L2 fire RP101 as error at mesh.file; L3, L4, L5 do not; L5 has no RP code.
#[test]
fn r1_length_unit_unknown_or_out_of_range_is_an_error() {
    let fired = [
        fires("l1", "RP101", "error", "mesh.file"),
        fires("l2", "RP101", "error", "mesh.file"),
    ];
    let controls = [silent("l3", "RP101"), silent("l4", "RP101"), rp("l5").is_empty()];
    messages("l1", "RP101");
    messages("l2", "RP101");
    let (n, c) = (
        fired.iter().filter(|x| **x).count(),
        controls.iter().filter(|x| !**x).count(),
    );
    println!(
        "R1: {n} of 2 fire; {c} of 3 controls fire: {}",
        verdict(n == 2 && c == 0)
    );
    assert!(n == 2 && c == 0);
}

/// R2 (c3): A1, A2, A3 fire RP102 as warning at their paths; A0 and D0 do not.
#[test]
fn r2_axis_and_sign_not_written_is_a_warning() {
    let fired = [
        fires("a1", "RP102", "warning", "sources.spin.rotation_axis"),
        fires("a2", "RP102", "warning", "sources.spin.angular_velocity"),
        fires("a3", "RP102", "warning", "mesh.sliding.angular_velocity"),
    ];
    let controls = [silent("a0", "RP102"), silent("d0", "RP102")];
    messages("a1", "RP102");
    let (n, c) = (
        fired.iter().filter(|x| **x).count(),
        controls.iter().filter(|x| !**x).count(),
    );
    println!(
        "R2: {n} of 3 fire; {c} of 2 controls fire: {}",
        verdict(n == 3 && c == 0)
    );
    assert!(n == 3 && c == 0);
}

/// R3 (c4): T1 fires RP103 as warning at sources.spin.angular_velocity; T2, T3, A0 do not.
#[test]
fn r3_rpm_read_as_rad_s_is_a_warning() {
    let fired = [fires("t1", "RP103", "warning", "sources.spin.angular_velocity")];
    let controls = [silent("t2", "RP103"), silent("t3", "RP103"), silent("a0", "RP103")];
    messages("t1", "RP103");
    let (n, c) = (
        fired.iter().filter(|x| **x).count(),
        controls.iter().filter(|x| !**x).count(),
    );
    println!(
        "R3: {n} of 1 fires; {c} of 3 controls fire: {}",
        verdict(n == 1 && c == 0)
    );
    assert!(n == 1 && c == 0);
}

/// R4 (c5): S1 fires RP104 at physics.gravity only, S2 at boundaries.zmin.velocity_value only; S0 does not.
#[test]
fn r4_sector_with_gravity_or_inflow_off_axis_is_a_warning() {
    let only = |name: &str, path: &str| {
        let hit = fires(name, "RP104", "warning", path);
        let other = rp(name).iter().any(|(c, _, p)| c == "RP104" && p != path);
        hit && !other
    };
    let fired = [
        only("s1", "physics.gravity"),
        only("s2", "boundaries.zmin.velocity_value"),
    ];
    let controls = [silent("s0", "RP104")];
    messages("s1", "RP104");
    messages("s2", "RP104");
    let (n, c) = (
        fired.iter().filter(|x| **x).count(),
        controls.iter().filter(|x| !**x).count(),
    );
    println!(
        "R4: {n} of 2 fire at their path only; {c} of 1 control fires: {}",
        verdict(n == 2 && c == 0)
    );
    assert!(n == 2 && c == 0);
}

/// R5 (c6): D1 fires RP105 as warning at solver.dt; D0 does not.
#[test]
fn r5_degrees_per_step_over_the_limit_is_a_warning() {
    let fired = [fires("d1", "RP105", "warning", "solver.dt")];
    let controls = [silent("d0", "RP105")];
    messages("d1", "RP105");
    let (n, c) = (
        fired.iter().filter(|x| **x).count(),
        controls.iter().filter(|x| !**x).count(),
    );
    println!(
        "R5: {n} of 1 fires; {c} of 1 control fires: {}",
        verdict(n == 1 && c == 0)
    );
    assert!(n == 1 && c == 0);
}

/// R6 (c7): the shipped example cases through the tool give no RP diagnostic of severity error.
#[test]
fn r6_shipped_examples_fire_no_error_rule() {
    let r = run();
    let mut errors = Vec::new();
    for (name, ds) in &r.examples {
        let codes: Vec<String> = ds
            .iter()
            .filter(|d| d["code"].as_str().is_some_and(|c| c.starts_with("RP")))
            .map(|d| format!("{} {} {}", d["code"], d["severity"], d["path"]))
            .collect();
        println!("  {name}: RP diagnostics {codes:?}");
        errors.extend(
            ds.iter()
                .filter(|d| d["code"].as_str().is_some_and(|c| c.starts_with("RP")) && d["severity"] == "error")
                .map(|d| format!("{name}: {d}")),
        );
    }
    println!(
        "R6: {} example cases; RP errors {} {errors:?}: {}",
        r.examples.len(),
        errors.len(),
        verdict(r.examples.len() == 13 && errors.is_empty())
    );
    assert!(r.examples.len() == 13 && errors.is_empty());
}

/// ADR 1089 R3b (c4): T4 (`"3000 rad/s"`, 300 m/s and 31.42 m/s) gives no RP103, its rate being written with its unit;
/// T1 (`3000.0`, the same tip speeds) fires RP103 at sources.spin.angular_velocity in the same run.
#[test]
fn r3b_a_rate_written_with_its_unit_is_not_read_as_rpm() {
    let t4 = silent("t4", "RP103");
    let t1 = fires("t1", "RP103", "warning", "sources.spin.angular_velocity");
    println!(
        "R3b: T4 RP103 {}; T1 fires {}: {}",
        usize::from(!t4),
        usize::from(t1),
        verdict(t4 && t1)
    );
    assert!(t4 && t1);
}
