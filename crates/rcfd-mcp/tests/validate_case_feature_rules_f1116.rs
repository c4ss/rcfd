//! ADR 1078 (F-1116): the project tool `validate_case` evaluates the feature registry's requirements and conflicts.
//! R1 a switched-on feature whose requirement fails is VC240; R2 two conflicting features are VC250; R3 an attachment to a
//! region the mesh lacks or of another kind is VC200 or VC220; R4 the seeded broken cases; R5 the controls, the form and the
//! order of the new diagnostics; R6 the shipped examples raise none; R7 the tool agrees with the registry's own
//! evaluation. Every case is called once (the calls are made once and shared by the tests).

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::features::{mesh_properties, solid_settings, FeatureRegistry};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

const SEEDED: [&str; 14] = [
    "f01", "f02", "f03", "f04", "f05", "f06", "f07", "s11", "s12", "s13", "a01", "a02", "s14", "s15",
];
const CLEAN: [&str; 2] = ["n01", "n00"];
const NEW: [&str; 2] = ["VC240", "VC250"];

/// The expected (case, code, path) of each seeded case (ADR 1078, "The seeded cases").
const EXPECTED: [(&str, &str, &str); 14] = [
    ("f01", "VC240", "turbulence.model"),
    ("f02", "VC240", "radiation.model"),
    ("f03", "VC240", "multiphase.enabled"),
    ("f04", "VC240", "electric.enabled"),
    ("f05", "VC250", "solids"),
    ("f06", "VC250", "statistics.enabled"),
    ("f07", "VC250", "sources"),
    ("s11", "VC250", "analysis.type"),
    ("s12", "VC240", "cyclic_modal"),
    ("s13", "VC240", "viscoelastic_materials"),
    ("a01", "VC200", "mixing_plane.upstream_patch"),
    ("a02", "VC220", "dynamic_mesh.moving_patches"),
    ("s14", "VC200", "loads.p.set"),
    ("s15", "VC220", "loads.p.set"),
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

/// One case as the tool answered it: every page followed.
#[derive(Debug, Clone)]
struct Answer {
    name: String,
    file: PathBuf,
    first: Value,
    pages: usize,
}

impl Answer {
    fn diags(&self) -> Vec<Value> {
        self.first["diagnostics"].as_array().cloned().unwrap_or_default()
    }
    fn new_diags(&self) -> Vec<Value> {
        self.diags()
            .into_iter()
            .filter(|d| NEW.iter().any(|c| d["code"] == *c))
            .collect()
    }
    fn find(&self, code: &str, path: &str) -> Option<Value> {
        self.diags()
            .into_iter()
            .find(|d| d["code"] == code && d["path"] == path)
    }
}

fn fetch(s: &McpServer, name: &str, rel: &str, file: &Path) -> Answer {
    let mut first = Value::Null;
    let mut offset = 0u64;
    let mut pages = 0;
    loop {
        let r = call(s, "validate_case", json!({"case": rel, "offset": offset}));
        let v = ok(&r);
        pages += 1;
        if first.is_null() {
            first = v.clone();
        }
        match v["next_offset"].as_u64() {
            Some(n) => offset = n,
            None => break,
        }
        assert!(pages < 10_000, "too many pages");
    }
    Answer {
        name: name.to_string(),
        file: file.to_path_buf(),
        first,
        pages,
    }
}

/// The calls of the run, made once.
struct Run {
    answers: Vec<Answer>,
    examples: Vec<Answer>,
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let dir = scratch("f1116").join("proj");
        rcfd_workspace::project::Project::create(&dir, "f1116", "test").unwrap();
        let roles = here().join("../rcfd-io/tests/data/region_roles");
        let meshes = dir.join("meshes");
        std::fs::create_dir_all(&meshes).unwrap();
        copy_dir(&roles.join("rotor_stator_360"), &meshes.join("rotor_stator_360"), &[]);
        std::fs::copy(roles.join("solid_blade.msh"), meshes.join("solid_blade.msh")).unwrap();
        for n in CLEAN.iter().chain(SEEDED.iter()) {
            std::fs::copy(
                here().join(format!("tests/validate_case_feature_rules_f1116/{n}.toml")),
                dir.join(format!("cases/{n}.toml")),
            )
            .unwrap();
        }
        let s = server(&dir, Policy::default());
        let mut answers = Vec::new();
        for n in CLEAN.iter().chain(SEEDED.iter()) {
            let rel = format!("cases/{n}.toml");
            answers.push(fetch(&s, n, &rel, &dir.join(&rel)));
        }
        drop(s);
        // the shipped examples, each project copied without its runs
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
            let copy = scratch(&format!("f1116-ex-{pname}")).join("proj");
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
                examples.push(fetch(&s, &format!("{pname}/{rel}"), &rel, &c));
            }
        }
        Run { answers, examples }
    })
}

fn answer(name: &str) -> &'static Answer {
    run().answers.iter().find(|a| a.name == name).expect(name)
}

fn all_answers() -> Vec<&'static Answer> {
    let r = run();
    r.answers.iter().chain(r.examples.iter()).collect()
}

/// The settings the registry is evaluated on, loaded by the test (ADR 1078 D2), and the case of a flow file.
fn settings_of(a: &Answer) -> Option<(Value, Option<Case>)> {
    let text = std::fs::read_to_string(&a.file).ok()?;
    if a.first["kind"] == "solid" {
        return solid_settings(&text).ok().map(|s| (s, None));
    }
    let json = a.file.extension().is_some_and(|x| x == "json");
    let c = rcfd_api::validate_case::read_flow(&text, json, a.file.parent()?, None).ok()?;
    Some((c.tree().to_json(), Some(c)))
}

/// R1: a switched-on feature whose requirement fails is VC240 at its switch path.
#[test]
fn r1_a_failing_requirement_is_vc240() {
    let want = [
        ("f01", "turbulence.model", "turbulence", "tu_rsm"),
        ("f02", "radiation.model", "radiation", "ra_energy"),
        ("f03", "multiphase.enabled", "multiphase", "mp_alg"),
        ("f04", "electric.enabled", "electric", "el_frozen"),
        ("s12", "cyclic_modal", "cyclic_modal", "cy_cyclic"),
        (
            "s13",
            "viscoelastic_materials",
            "viscoelastic_materials",
            "vm_time_stepping",
        ),
    ];
    let mut hit = 0;
    for (n, path, feature, cond) in want {
        let a = answer(n);
        let found = a.diags().into_iter().any(|d| {
            d["code"] == "VC240"
                && d["path"] == path
                && d["feature"] == feature
                && d["condition"] == cond
                && d["severity"] == "error"
        });
        println!("R1 {n}: VC240 at {path} ({feature}, {cond}): {}", verdict(found));
        if !found {
            println!("   new diagnostics of {n}: {}", Value::Array(a.new_diags()));
        }
        hit += usize::from(found);
    }
    println!("R1: {hit} of {}: {}", want.len(), verdict(hit == want.len()));
    assert_eq!(hit, want.len());
}

/// R2: two conflicting features are VC250 at the switch path, `with` naming the other.
#[test]
fn r2_two_conflicting_features_are_vc250() {
    let want = [
        ("f05", "solids", "cht_solids", json!("cs_turbulence"), "turbulence"),
        (
            "f06",
            "statistics.enabled",
            "statistics",
            Value::Null,
            "compressible_density_based",
        ),
        ("f07", "sources", "lorentz", json!("lo_electric"), "electric"),
        ("s11", "analysis.type", "modal", json!("md_nonlinear"), "nonlinear"),
    ];
    let mut hit = 0;
    for (n, path, feature, cond, other) in &want {
        let a = answer(n);
        let found = a.diags().into_iter().any(|d| {
            d["code"] == "VC250"
                && d["path"] == *path
                && d["feature"] == *feature
                && d["condition"] == *cond
                && d["severity"] == "error"
                && d["with"].as_array().is_some_and(|w| w.iter().any(|x| x == *other))
        });
        println!(
            "R2 {n}: VC250 at {path} ({feature}, {cond}, with {other}): {}",
            verdict(found)
        );
        if !found {
            println!("   new diagnostics of {n}: {}", Value::Array(a.new_diags()));
        }
        hit += usize::from(found);
    }
    println!("R2: {hit} of {}: {}", want.len(), verdict(hit == want.len()));
    assert_eq!(hit, want.len());
}

/// R3: an attachment to a region the mesh lacks is VC200, one of another kind VC220, each with valid names and the nearest.
#[test]
fn r3_an_attachment_to_a_missing_or_wrong_region() {
    let want = [
        ("a01", "VC200", "mixing_plane.upstream_patch"),
        ("a02", "VC220", "dynamic_mesh.moving_patches"),
        ("s14", "VC200", "loads.p.set"),
        ("s15", "VC220", "loads.p.set"),
    ];
    let mut hit = 0;
    for (n, code, path) in want {
        let d = answer(n).find(code, path);
        let found = d.as_ref().is_some_and(|d| {
            d["valid"].as_array().is_some_and(|v| !v.is_empty())
                && d["nearest"].as_array().is_some_and(|v| !v.is_empty())
        });
        println!(
            "R3 {n}: {code} at {path}: {}; valid {}, nearest {}",
            verdict(found),
            d.as_ref().map(|d| d["valid"].clone()).unwrap_or_default(),
            d.as_ref().map(|d| d["nearest"].clone()).unwrap_or_default()
        );
        hit += usize::from(found);
    }
    println!("R3: {hit} of {}: {}", want.len(), verdict(hit == want.len()));
    assert_eq!(hit, want.len());
}

/// R4: each seeded case raises its expected code at its expected path.
#[test]
fn r4_seeded_broken_cases_raise_their_codes_at_their_paths() {
    let mut hit = 0;
    for (n, code, path) in EXPECTED {
        let h = answer(n).find(code, path).is_some();
        println!("R4 {n}: {code} at {path}: {}", verdict(h));
        hit += usize::from(h);
    }
    let cases: std::collections::BTreeSet<&str> = EXPECTED.iter().map(|e| e.0).collect();
    let ok_all = hit == EXPECTED.len() && cases.len() >= 10;
    println!(
        "R4: {hit} of {} pairs over {} seeded cases: {}",
        EXPECTED.len(),
        cases.len(),
        verdict(ok_all)
    );
    assert!(ok_all);
}

/// R5: no new diagnostic on the controls; every new diagnostic well formed and after the report's own.
#[test]
fn r5_controls_form_and_order() {
    let reg = FeatureRegistry::builtin();
    let mut on_controls = Vec::new();
    for n in CLEAN {
        let a = answer(n);
        println!(
            "R5 {n}: {} diagnostics, {} VC240 or VC250",
            a.diags().len(),
            a.new_diags().len()
        );
        on_controls.extend(a.new_diags().into_iter().map(|d| format!("{n}: {d}")));
    }
    let mut malformed = Vec::new();
    let mut disorder = Vec::new();
    let mut total = 0;
    for a in all_answers() {
        let settings = settings_of(a).map(|s| s.0);
        let diags = a.diags();
        let first_new = diags.iter().position(|d| NEW.iter().any(|c| d["code"] == *c));
        if let Some(i) = first_new {
            if diags[i..].iter().any(|d| !NEW.iter().any(|c| d["code"] == *c)) {
                disorder.push(a.name.clone());
            }
        }
        for d in a.new_diags() {
            total += 1;
            let f = d["feature"].as_str().and_then(|n| reg.feature(n));
            let on = match (f, &settings) {
                (Some(f), Some(s)) => FeatureRegistry::is_on(f, s),
                _ => false,
            };
            let good = d["severity"] == "error"
                && d["check"] == "features"
                && d["region"].is_null()
                && f.is_some_and(|f| d["path"] == f.switch.path.as_str())
                && on
                && d["message"].as_str().is_some_and(|s| !s.is_empty())
                && d["suggestion"].as_str().is_some_and(|s| !s.is_empty())
                && (d["condition"].is_string() || d["condition"].is_null())
                && d["enforced_by"].as_str().is_some_and(|s| !s.is_empty())
                && d["with"]
                    .as_array()
                    .is_some_and(|w| w.iter().all(|x| x.as_str().is_some_and(|n| reg.feature(n).is_some())));
            if !good {
                malformed.push(format!("{}: {d}", a.name));
            }
        }
    }
    let ok_all = on_controls.is_empty() && malformed.is_empty() && disorder.is_empty();
    println!(
        "R5: on the controls {} {on_controls:?}; {total} new diagnostics in the run, malformed {} {malformed:?}; out of order {} {disorder:?}: {}",
        on_controls.len(),
        malformed.len(),
        disorder.len(),
        verdict(ok_all)
    );
    assert!(ok_all);
}

/// R6: the shipped examples raise no VC240 or VC250.
#[test]
fn r6_shipped_examples_raise_no_new_diagnostic() {
    let r = run();
    let mut found = Vec::new();
    for a in &r.examples {
        println!(
            "R6 {}: kind {}, {} pages, counts {}, VC240 or VC250 {}",
            a.name,
            a.first["kind"],
            a.pages,
            a.first["counts"],
            a.new_diags().len()
        );
        found.extend(a.new_diags().into_iter().map(|d| format!("{}: {d}", a.name)));
    }
    println!(
        "R6: {} examples; VC240 or VC250 {} {found:?}: {}",
        r.examples.len(),
        found.len(),
        verdict(found.is_empty())
    );
    assert!(r.examples.len() == 13 && found.is_empty());
}

/// R7: the tool's VC240 and VC250 are the registry's violations on the same settings.
#[test]
fn r7_the_tool_agrees_with_the_registry() {
    let reg = FeatureRegistry::builtin();
    let mut diffs = Vec::new();
    let mut n = 0;
    let mut pairs = 0;
    for a in all_answers() {
        let Some((settings, case)) = settings_of(a) else {
            if !a.new_diags().is_empty() {
                diffs.push(format!(
                    "{}: no settings but {} new diagnostics",
                    a.name,
                    a.new_diags().len()
                ));
            }
            continue;
        };
        n += 1;
        let kind = a.first["kind"].as_str().unwrap_or_default().to_string();
        let mine = FeatureRegistry {
            features: reg.features.iter().filter(|f| f.case == kind).cloned().collect(),
            not_features: Vec::new(),
        };
        let needs_mesh = mine.features.iter().any(|f| {
            FeatureRegistry::is_on(f, &settings)
                && f.requires
                    .iter()
                    .chain(&f.conflicts)
                    .any(|c| c.when.to_string().contains("$mesh."))
        });
        let mesh = match (&case, needs_mesh) {
            (Some(c), true) => rcfd_api::sim::build_mesh(c).ok().and_then(|m| {
                rcfd_fv::FvGeometry::new(Arc::new(m))
                    .ok()
                    .map(|g| mesh_properties(c, &g))
            }),
            _ => None,
        };
        let mut expected: Vec<(String, String, String)> = mine
            .violations(&settings, mesh.as_ref())
            .into_iter()
            .map(|v| (v.feature, v.kind.to_string(), v.enforced_by))
            .collect();
        let mut got: Vec<(String, String, String)> = a
            .new_diags()
            .iter()
            .map(|d| {
                (
                    d["feature"].as_str().unwrap_or_default().to_string(),
                    if d["code"] == "VC240" { "requires" } else { "conflicts" }.to_string(),
                    d["enforced_by"].as_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        expected.sort();
        got.sort();
        pairs += expected.len();
        if expected != got {
            diffs.push(format!("{}: registry {expected:?} against tool {got:?}", a.name));
        }
    }
    println!(
        "R7: {n} cases with settings, {pairs} registry violations; differences {} {diffs:?}: {}",
        diffs.len(),
        verdict(diffs.is_empty())
    );
    assert!(n > 0 && diffs.is_empty());
}
