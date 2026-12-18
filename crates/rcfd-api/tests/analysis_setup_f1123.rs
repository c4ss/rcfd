//! ADR 1079 (F-1123): the analysis set-up file `cases/<name>.setup.toml`, its schema, reader and checks. T1 the file and
//! its schema; T2 the clean set-ups pass and both case schemas read their cases; T3 a mode whose case is absent; T4 a case
//! that does not name a mesh of the set-up; T5 a region name missing from its mesh; T6 every seed refused with located
//! diagnostics; T7 the same region names serve the three modes; T8 nothing runs and nothing is written. Every set-up is
//! checked once (the reports are shared by the tests).

use rcfd_api::analysis_setup::{self, Input, Pair, Report, Setup};
use rcfd_api::solid_case::SolidCase;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

const CLEAN: [&str; 3] = ["k1", "k2", "k3"];

/// The seeds of ADR 1079 with their expected code, file and path (`setup` for the set-up file itself).
const SEEDS: [(&str, &str, &str, &str); 15] = [
    ("e01", "SU130", "setup", "solid.case"),
    ("e02", "SU130", "setup", "solid.case"),
    ("e03", "SU130", "setup", "flow.case"),
    ("e04", "SU130", "setup", "coupling.pairs"),
    ("e05", "SU140", "cases/flow.toml", "mesh.file"),
    ("e06", "SU140", "cases/flow_gen.toml", "mesh.source"),
    ("e07", "SU150", "setup", "coupling.pairs.p.flow_patch"),
    ("e08", "SU150", "setup", "coupling.pairs.p.solid_set"),
    ("e09", "SU150", "cases/flow_hubb.toml", "boundaries.hubb"),
    ("e10", "SU150", "cases/solid_roots.toml", "constraints.root.set"),
    ("e11", "SU100", "setup", "analysis.mode"),
    ("e12", "SU110", "setup", "meshes.2"),
    ("e13", "SU120", "setup", "flow.case"),
    ("e14", "SU100", "setup", "analysis.mode"),
    ("e15", "SU100", "setup", "coupling.pairs.p.quantities.0"),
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

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            std::fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

/// Every file under `dir` with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// The run: every set-up checked once.
struct Run {
    project: PathBuf,
    reports: BTreeMap<String, Report>,
    modes: Vec<(String, Report)>,
    control: Report,
    written: (usize, usize, usize),
}

fn check_text(root: &Path, text: &str, file: &str) -> Report {
    let confine = |key: &str, rel: &str| {
        let p = Path::new(rel);
        if p.components().all(|c| matches!(c, Component::Normal(_))) {
            Ok(())
        } else {
            Err(format!("{key}: {rel} is outside the project"))
        }
    };
    analysis_setup::check(&Input {
        text,
        file,
        root,
        confine: &confine,
    })
}

fn setup_text(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(format!("cases/{name}.setup.toml"))).unwrap()
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        // ADR 1234: a folder per process; the gate starts one process per test, several at once
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("f1123")
            .join(format!("proj_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let roles = here().join("../rcfd-io/tests/data/region_roles");
        let meshes = dir.join("meshes");
        for m in ["rotor_stator_360", "rotor_sector"] {
            copy_dir(&roles.join(m), &meshes.join(m));
        }
        std::fs::copy(roles.join("solid_blade.msh"), meshes.join("solid_blade.msh")).unwrap();
        copy_dir(&here().join("tests/analysis_setup_f1123/cases"), &dir.join("cases"));
        let before = snapshot(&dir);
        let mut reports = BTreeMap::new();
        for n in CLEAN.iter().chain(SEEDS.iter().map(|s| &s.0)) {
            let file = format!("cases/{n}.setup.toml");
            reports.insert(n.to_string(), check_text(&dir, &setup_text(&dir, n), &file));
        }
        let k1 = setup_text(&dir, "k1");
        let modes = ["cfd", "fea", "coupled"]
            .iter()
            .map(|m| {
                let t = k1.replace("mode = \"coupled\"", &format!("mode = \"{m}\""));
                assert_eq!(t.lines().count(), k1.lines().count());
                (m.to_string(), check_text(&dir, &t, "cases/k1.setup.toml"))
            })
            .collect();
        let control = check_text(
            &dir,
            &setup_text(&dir, "k2").replace("mode = \"cfd\"", "mode = \"coupled\""),
            "cases/k2.setup.toml",
        );
        let after = snapshot(&dir);
        let changed = before
            .iter()
            .filter(|(p, b)| after.get(*p).is_some_and(|a| a != *b))
            .count();
        let removed = before.keys().filter(|p| !after.contains_key(*p)).count();
        let added = after.keys().filter(|p| !before.contains_key(*p)).count();
        Run {
            project: dir,
            reports,
            modes,
            control,
            written: (changed, added, removed),
        }
    })
}

fn errors(r: &Report) -> Vec<&Value> {
    r.diagnostics.iter().filter(|d| d["severity"] == "error").collect()
}

fn has(r: &Report, code: &str, file: &str, path: &str) -> bool {
    r.diagnostics
        .iter()
        .any(|d| d["code"] == code && d["file"] == file && d["path"] == path)
}

fn file_of(name: &str, file: &str) -> String {
    if file == "setup" {
        format!("cases/{name}.setup.toml")
    } else {
        file.to_string()
    }
}

fn print(r: &Report) {
    for d in &r.diagnostics {
        println!("    {d}");
    }
}

#[test]
fn t1_the_setup_file_names_meshes_cases_mode_and_pairs() {
    let root = &run().project;
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let expected = [
        Setup {
            meshes: s(&["rotor_stator_360", "solid_blade.msh"]),
            mode: "coupled".into(),
            flow_case: Some("flow.toml".into()),
            solid_case: Some("solid.toml".into()),
            pairs: vec![Pair {
                name: "p".into(),
                flow_patch: "hub".into(),
                solid_set: "wetted".into(),
                quantities: s(&["force", "displacement"]),
            }],
        },
        Setup {
            meshes: s(&["rotor_stator_360"]),
            mode: "cfd".into(),
            flow_case: Some("flow.toml".into()),
            solid_case: None,
            pairs: vec![],
        },
        Setup {
            meshes: s(&["solid_blade.msh"]),
            mode: "fea".into(),
            flow_case: None,
            solid_case: Some("solid.toml".into()),
            pairs: vec![],
        },
    ];
    let mut read_ok = 0;
    for (n, want) in CLEAN.iter().zip(&expected) {
        let got = analysis_setup::read(&setup_text(root, n));
        let ok = matches!(&got, Ok(s) if s == want);
        println!("T1 {n}: {got:?} {}", verdict(ok));
        read_ok += usize::from(ok);
    }
    let js = analysis_setup::schema().to_json_schema();
    let keys =
        |v: &Value| -> BTreeSet<String> { v.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default() };
    let top = keys(&js["properties"]);
    let modes = js["properties"]["analysis"]["properties"]["mode"]["enum"].clone();
    let pair = keys(&js["properties"]["coupling"]["properties"]["pairs"]["additionalProperties"]["properties"]);
    let s_set = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<BTreeSet<_>>();
    let schema_ok = top == s_set(&["meshes", "analysis", "flow", "solid", "coupling"])
        && modes == serde_json::json!(["cfd", "fea", "coupled"])
        && pair == s_set(&["flow_patch", "solid_set", "quantities"]);
    println!("T1 schema: top {top:?}, modes {modes}, pair {pair:?}");
    let pass = read_ok == 3 && schema_ok;
    println!(
        "T1 limit 3 of 3 read as written, schema keys equal: measured {read_ok} of 3, schema {}; {}",
        schema_ok,
        verdict(pass)
    );
    assert!(pass);
}

#[test]
fn t2_clean_setups_pass_and_both_case_schemas_read_their_cases() {
    let r = run();
    let mut errs = 0;
    for n in CLEAN {
        let rep = &r.reports[n];
        println!(
            "T2 {n}: {} errors, {} diagnostics",
            errors(rep).len(),
            rep.diagnostics.len()
        );
        print(rep);
        errs += errors(rep).len();
    }
    let cases = r.project.join("cases");
    let flow = std::fs::read_to_string(cases.join("flow.toml")).unwrap();
    let solid = std::fs::read_to_string(cases.join("solid.toml")).unwrap();
    let fd = rcfd_api::validate_case::read_flow(&flow, false, &cases, Some(&r.project))
        .err()
        .map_or(0, |d| d.len());
    let sd = SolidCase::parse_toml_in(&solid, &cases).err().map_or(0, |d| d.len());
    let pass = errs == 0 && fd == 0 && sd == 0;
    println!(
        "T2 limit 0 errors over 3 set-ups, 0 read diagnostics: measured {errs} errors, flow read {fd}, solid read {sd}; {}",
        verdict(pass)
    );
    assert!(pass);
}

fn seeds_row(id: &str, which: &[&str]) -> bool {
    let r = run();
    let mut met = 0;
    for (n, code, file, path) in SEEDS.iter().filter(|s| which.contains(&s.0)) {
        let rep = &r.reports[*n];
        let ok = has(rep, code, &file_of(n, file), path) && !rep.ok();
        println!("{id} {n}: {code} at {} {path}: {}", file_of(n, file), verdict(ok));
        print(rep);
        met += usize::from(ok);
    }
    let pass = met == which.len();
    println!(
        "{id} limit {} of {}: measured {met} of {}; {}",
        which.len(),
        which.len(),
        which.len(),
        verdict(pass)
    );
    pass
}

#[test]
fn t3_a_mode_whose_case_is_absent_is_refused() {
    assert!(seeds_row("T3", &["e01", "e02", "e03", "e04"]));
}

#[test]
fn t4_a_case_not_naming_a_mesh_of_the_setup_is_refused() {
    assert!(seeds_row("T4", &["e05", "e06", "e12"]));
}

#[test]
fn t5_a_region_name_missing_from_its_mesh_is_refused() {
    let rows = seeds_row("T5", &["e07", "e08", "e09", "e10"]);
    let r = run();
    let near = |n: &str, path: &str, first: &str| {
        r.reports[n].diagnostics.iter().any(|d| {
            d["path"] == path && d["nearest"][0] == first && d["valid"].as_array().is_some_and(|v| !v.is_empty())
        })
    };
    let e07 = near("e07", "coupling.pairs.p.flow_patch", "hub");
    let e08 = near("e08", "coupling.pairs.p.solid_set", "wetted");
    let pass = rows && e07 && e08;
    println!(
        "T5 limit 4 of 4, nearest hub and wetted: rows {}, e07 nearest {}, e08 nearest {}; {}",
        verdict(rows),
        verdict(e07),
        verdict(e08),
        verdict(pass)
    );
    assert!(pass);
}

#[test]
fn t6_every_seed_is_refused_with_located_diagnostics() {
    let r = run();
    let mut met = 0;
    let mut unlocated = 0;
    for (n, code, file, path) in SEEDS {
        let rep = &r.reports[n];
        let want = (code.to_string(), file_of(n, file), path.to_string());
        let errs: BTreeSet<(String, String, String)> = errors(rep)
            .iter()
            .map(|d| {
                (
                    d["code"].as_str().unwrap_or_default().to_string(),
                    d["file"].as_str().unwrap_or_default().to_string(),
                    d["path"].as_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        let exact = errs.len() == 1 && errs.contains(&want);
        for d in &rep.diagnostics {
            let f = d["file"].as_str().unwrap_or_default();
            let lines = std::fs::read_to_string(r.project.join(f))
                .map(|t| t.lines().count())
                .unwrap_or(0);
            let line = d["line"].as_u64().unwrap_or(0) as usize;
            let located =
                !f.is_empty() && d["path"].as_str().is_some_and(|p| !p.is_empty()) && (1..=lines).contains(&line);
            if !located {
                println!("T6 {n}: unlocated {d}");
                unlocated += 1;
            }
        }
        println!("T6 {n}: errors {errs:?}: {}", verdict(exact));
        met += usize::from(exact);
    }
    let pass = met == 15 && unlocated == 0;
    println!(
        "T6 limit 15 of 15, 0 unlocated: measured {met} of 15, {unlocated} unlocated; {}",
        verdict(pass)
    );
    assert!(pass);
}

#[test]
fn t7_the_same_region_names_serve_the_three_modes() {
    let r = run();
    let mut clean = 0;
    for (m, rep) in &r.modes {
        println!("T7 mode {m}: {} errors, regions {:?}", errors(rep).len(), rep.regions);
        print(rep);
        clean += usize::from(errors(rep).is_empty());
    }
    let first = &r.modes[0].1.regions;
    let differ = r.modes.iter().filter(|(_, rep)| &rep.regions != first).count();
    let lists = |case: &str, kind: &str, name: &str| {
        first
            .iter()
            .any(|v| v["case"] == case && v[kind].as_array().is_some_and(|a| a.iter().any(|x| x == name)))
    };
    let named = lists("flow", "patch", "hub") && lists("solid", "surface_set", "wetted");
    let control = has(&r.control, "SU130", "cases/k2.setup.toml", "solid.case") && !r.control.ok();
    println!("T7 control (k2 under coupled):");
    print(&r.control);
    let pass = clean == 3 && differ == 0 && named && control;
    println!(
        "T7 limit 3 of 3 with 0 errors, 0 differences, hub and wetted listed, control refused: measured {clean} of 3, {differ} differences, listed {named}, control {}; {}",
        verdict(control),
        verdict(pass)
    );
    assert!(pass);
}

#[test]
fn t8_nothing_runs_and_nothing_is_written() {
    let (changed, added, removed) = run().written;
    let pass = (changed, added, removed) == (0, 0, 0);
    println!(
        "T8 limit 0 changed, added or removed: measured {changed} changed, {added} added, {removed} removed; {}",
        verdict(pass)
    );
    assert!(pass);
}
