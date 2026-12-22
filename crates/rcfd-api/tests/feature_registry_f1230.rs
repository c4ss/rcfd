//! ADR 1238, F-1230: the transient/coupled interface keys of ADR 1109 (`sources.<n>.transient_coupled`,
//! `mixing_plane.transient_coupled`) in the registry conditions `mr_alg`, `mr_steady` and in the feature `mixing_plane`.
//! The registry against the checks it cites on every algorithm and time advance (K1, K2), the three entries against
//! their text of the base for cases without the key (K3, K5), the keys named (K4), negative controls (N1). No mesh is
//! built. Each test prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_api::case::Case;
use rcfd_api::features::{eval, Condition, Feature, FeatureRegistry, BUILTIN_REGISTRY};
use rcfd_core::settings::{Kind, SettingsTree};
use serde_json::{json, Value};
use std::path::PathBuf;

const ALGS: [&str; 6] = ["simple", "simplec", "coupled", "piso", "pimple", "compressible"];
const ADVANCES: [&str; 2] = ["iterative", "fractional_step"];
/// The fragments of the two messages of `sources::check` (ADR 1238, fact 3: S2 and S1).
const IDS: [(&str, &str); 2] = [
    (
        "mr_alg",
        "momentum sources are available with the algorithms simple, simplec, piso and pimple",
    ),
    (
        "mr_steady",
        "sources are available with the steady algorithms (simple, simplec) only",
    ),
];
const MP_KEY: &str = "mixing_plane.transient_coupled";

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// The two conditions as the base 10d5f7591 has them.
fn base_when(id: &str) -> Value {
    match id {
        "mr_alg" => json!({"path": "solver.algorithm", "op": "in", "value": ["simple", "simplec", "piso", "pimple"]}),
        _ => json!({"path": "solver.algorithm", "op": "not_in", "value": ["piso", "pimple"]}),
    }
}

fn case_of(seed: &Value) -> Case {
    let tree = SettingsTree::from_json(rcfd_api::schema::case_schema(), seed)
        .unwrap_or_else(|e| panic!("seed {seed} is not valid settings: {e}"));
    Case {
        tree,
        base_dir: PathBuf::from("."),
        sandbox: None,
    }
}

/// The 12 solver points.
fn solvers() -> Vec<Value> {
    let mut v = Vec::new();
    for a in ALGS {
        for t in ADVANCES {
            v.push(json!({"algorithm": a, "time_advance": t}));
        }
    }
    v
}

/// The seven source sets of ADR 1238: (name, the `sources` table, whether an `mrf` source holds the key `true`).
fn source_sets() -> Vec<(&'static str, Value, bool)> {
    let mrf = |k: bool| json!({"type": "mrf", "transient_coupled": k});
    let porous = json!({"type": "porous", "transient_coupled": true});
    vec![
        ("A", json!({"a": {"type": "mrf"}}), false),
        ("B", json!({"a": mrf(false)}), false),
        ("C", json!({"a": mrf(true)}), true),
        ("D", json!({"a": mrf(true), "b": mrf(false)}), true),
        ("E", json!({"a": mrf(true), "b": mrf(true)}), true),
        ("F", json!({"a": mrf(true), "p": porous}), true),
        ("G", json!({"a": mrf(false), "p": porous}), false),
    ]
}

/// The feature and the condition (with its kind) of an id.
fn condition<'a>(reg: &'a FeatureRegistry, id: &str) -> (&'a Feature, &'static str, &'a Condition) {
    for f in &reg.features {
        for (kind, list) in [("requires", &f.requires), ("conflicts", &f.conflicts)] {
            if let Some(c) = list.iter().find(|c| c.id.as_deref() == Some(id)) {
                return (f, kind, c);
            }
        }
    }
    panic!("{id}: not in the registry")
}

/// F-1230's own condition of `mixing_plane`: the conflict that names the key (ADR 1306, decision 8 of 2026-12-22).
fn mixing_conflict(f: &Feature) -> (&'static str, &Condition) {
    let names_key = |c: &&Condition| {
        let mut all = Vec::new();
        nodes(&c.when, &mut all);
        all.iter().any(|o| o["path"] == MP_KEY)
    };
    ("conflicts", f.conflicts.iter().find(names_key).expect("the conflict"))
}

/// A registry holding only this feature, with only this condition when one is given.
fn alone(f: &Feature, one: Option<(&str, &Condition)>) -> FeatureRegistry {
    let mut f = f.clone();
    if let Some((kind, c)) = one {
        f.requires.clear();
        f.conflicts.clear();
        if kind == "requires" {
            f.requires.push(c.clone());
        } else {
            f.conflicts.push(c.clone());
        }
    }
    FeatureRegistry {
        features: vec![f],
        not_features: Vec::new(),
    }
}

/// K1 on a registry: (comparisons where the registry fires exactly where the check refuses, cases with `mrf` on,
/// comparisons).
fn mrf_agreement(reg: &FeatureRegistry) -> (usize, usize, usize) {
    let (mut agree, mut on_cases, mut total) = (0, 0, 0);
    for (set, sources, _) in source_sets() {
        for solver in solvers() {
            let case = case_of(&json!({"solver": solver, "sources": sources}));
            let settings = case.tree.to_json();
            let diags = rcfd_api::sources::check(&case);
            let mrf_paths: Vec<String> = sources
                .as_object()
                .unwrap()
                .iter()
                .filter(|(_, s)| s["type"] == "mrf")
                .map(|(n, _)| format!("sources.{n}.type"))
                .collect();
            on_cases += usize::from(FeatureRegistry::is_on(condition(reg, "mr_alg").0, &settings));
            for (id, fragment) in IDS {
                let (f, kind, c) = condition(reg, id);
                let fires = !alone(f, Some((kind, c))).violations(&settings, None).is_empty();
                let refuses = diags
                    .iter()
                    .any(|d| mrf_paths.contains(&d.path) && d.message.contains(fragment));
                total += 1;
                if fires == refuses {
                    agree += 1;
                } else {
                    println!("  {id}, set {set}, {solver}: registry {fires}, check {refuses} DIFFER");
                }
            }
        }
    }
    (agree, on_cases, total)
}

/// The 36 mixing-plane cases: (whether the key is `true`, the case).
fn mixing_cases() -> Vec<(bool, Case)> {
    let mut v = Vec::new();
    for key in [None, Some(false), Some(true)] {
        for solver in solvers() {
            let mut mp = json!({"enabled": true});
            if let Some(k) = key {
                mp["transient_coupled"] = json!(k);
            }
            v.push((
                key == Some(true),
                case_of(&json!({"solver": solver, "mixing_plane": mp})),
            ));
        }
    }
    v
}

/// K2 on a registry: (cases where the feature's conditions fire exactly where the check refuses at the key, cases with
/// the feature on, cases where they fire, cases).
fn mixing_agreement(reg: &FeatureRegistry) -> (usize, usize, usize, usize) {
    let f = reg.feature("mixing_plane").expect("mixing_plane");
    let (mut agree, mut on, mut fired, mut total) = (0, 0, 0, 0);
    for (_, case) in mixing_cases() {
        let settings = case.tree.to_json();
        on += usize::from(FeatureRegistry::is_on(f, &settings));
        let fires = !alone(f, Some(mixing_conflict(f)))
            .violations(&settings, None)
            .is_empty();
        let refuses = rcfd_api::mixing_run::check(&case).iter().any(|d| d.path == MP_KEY);
        fired += usize::from(fires);
        total += 1;
        if fires == refuses {
            agree += 1;
        } else {
            let s = &settings["solver"];
            println!(
                "  mixing_plane, {} {}: registry {fires}, check {refuses} DIFFER",
                s["algorithm"], s["time_advance"]
            );
        }
    }
    (agree, on, fired, total)
}

/// The built-in text with one edit, which must be found exactly once.
fn edited(from: &str, to: &str) -> FeatureRegistry {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    FeatureRegistry::parse(&BUILTIN_REGISTRY.replace(from, to)).expect("the edited registry parses")
}

/// The built-in registry with the base's texts of `mr_alg` and `mr_steady` put back.
fn with_base_texts() -> FeatureRegistry {
    let mut doc: Value = serde_json::from_str(BUILTIN_REGISTRY).expect("registry JSON");
    let mut put = 0;
    for c in doc["conditions_f1110"].as_array_mut().expect("conditions_f1110") {
        if let Some(id) = c["id"].as_str().filter(|i| IDS.iter().any(|(k, _)| k == i)) {
            c["when"] = base_when(id);
            put += 1;
        }
    }
    assert_eq!(put, 2);
    FeatureRegistry::parse(&doc.to_string()).expect("the registry with the base's texts parses")
}

/// Every object of a condition.
fn nodes<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(o) => {
            out.push(v);
            o.values().for_each(|x| nodes(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| nodes(x, out)),
        _ => {}
    }
}

#[test]
fn k1_mrf_conditions_fire_exactly_where_the_check_refuses() {
    let (agree, on, total) = mrf_agreement(&FeatureRegistry::builtin());
    let ok = agree == 168 && total == 168 && on == 84;
    println!(
        "K1: {agree} of {total} comparisons agree (limit 168 of 168), mrf on in {on} cases (limit 84): {}",
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn k2_mixing_plane_conflict_fires_exactly_where_the_check_refuses() {
    let (agree, on, fired, total) = mixing_agreement(&FeatureRegistry::builtin());
    let ok = agree == 36 && total == 36 && on == 36 && fired == 2;
    println!(
        "K2: {agree} of {total} cases agree (limit 36 of 36), on in {on} (limit 36), fires in {fired} (limit 2): {}",
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn k3_without_the_key_the_three_entries_evaluate_as_at_the_base() {
    let reg = FeatureRegistry::builtin();
    let (mut equal, mut total) = (0, 0);
    for (set, sources, key) in source_sets() {
        if key {
            continue;
        }
        for solver in solvers() {
            let settings = case_of(&json!({"solver": solver, "sources": sources})).tree.to_json();
            for (id, _) in IDS {
                let new = eval(&condition(&reg, id).2.when, &settings, None);
                let base = eval(&base_when(id), &settings, None);
                total += 1;
                if new == base && new.is_some() {
                    equal += 1;
                } else {
                    println!("  {id}, set {set}, {solver}: now {new:?}, base {base:?} DIFFER");
                }
            }
        }
    }
    let f = reg.feature("mixing_plane").expect("mixing_plane");
    let (mut violations, mut cases) = (0, 0);
    for (key, case) in mixing_cases() {
        if !key {
            cases += 1;
            violations += alone(f, Some(mixing_conflict(f)))
                .violations(&case.tree.to_json(), None)
                .len();
        }
    }
    let ok = equal == 72 && total == 72 && violations == 0 && cases == 24;
    println!(
        "K3: {equal} of {total} values equal to the base's (limit 72 of 72); {violations} mixing-plane violations in \
         {cases} cases without the key (limit 0 in 24): {}",
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn k4_the_three_entries_name_the_keys() {
    let reg = FeatureRegistry::builtin();
    let mut named = 0;
    for (id, _) in IDS {
        let mut all = Vec::new();
        nodes(&condition(&reg, id).2.when, &mut all);
        let ok = all.iter().any(|o| {
            let mut inner = Vec::new();
            nodes(&o["where"], &mut inner);
            o["count"] == "sources" && inner.iter().any(|w| w["path"] == "@.transient_coupled")
        });
        println!("K4 {id}: sources.<n>.transient_coupled named: {ok}");
        named += usize::from(ok);
    }
    let f = reg.feature("mixing_plane").expect("mixing_plane");
    let mut all = Vec::new();
    for c in f.requires.iter().chain(&f.conflicts) {
        nodes(&c.when, &mut all);
    }
    let ok = all.iter().any(|o| o["path"] == MP_KEY);
    println!("K4 mixing_plane: {MP_KEY} named: {ok}");
    named += usize::from(ok);
    let mut problems = reg.schema_problems();
    problems.extend(reg.reference_problems(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")));
    for p in &problems {
        println!("K4 problem: {p}");
    }
    let algs = match &rcfd_api::schema::case_schema().kind {
        Kind::Object(top) => top
            .iter()
            .find(|f| f.name == "solver")
            .and_then(|s| match &s.schema.kind {
                Kind::Object(fields) => fields.iter().find(|f| f.name == "algorithm"),
                _ => None,
            })
            .and_then(|a| match &a.schema.kind {
                Kind::Enum { allowed, .. } => Some(allowed.len()),
                _ => None,
            }),
        _ => None,
    };
    let ok = named == 3 && problems.is_empty() && algs == Some(ALGS.len());
    println!(
        "K4: {named} of 3 entries name their key (limit 3), {} problems (limit 0), the schema has {algs:?} algorithms \
         (the grid has {}): {}",
        problems.len(),
        ALGS.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn k5_validate_case_keeps_the_diagnostics_without_the_key() {
    let now = FeatureRegistry::builtin();
    let base = with_base_texts();
    let of = |reg: &FeatureRegistry, settings: &Value| -> Vec<(String, &'static str, String)> {
        reg.violations(settings, None)
            .into_iter()
            .filter(|v| v.feature == "mrf")
            .map(|v| (v.feature, v.kind, v.enforced_by))
            .collect()
    };
    let (mut equal, mut total, mut some) = (0, 0, 0);
    for (set, sources, key) in source_sets() {
        if key {
            continue;
        }
        for solver in solvers() {
            let settings = case_of(&json!({"solver": solver, "sources": sources})).tree.to_json();
            let (a, b) = (of(&now, &settings), of(&base, &settings));
            total += 1;
            some += usize::from(!a.is_empty());
            if a == b {
                equal += 1;
            } else {
                println!("  set {set}, {solver}: now {a:?}, base {b:?} DIFFER");
            }
        }
    }
    let ok = equal == 36 && total == 36 && some > 0;
    println!(
        "K5: {equal} of {total} lists of mrf violations equal to the base's (limit 36 of 36), {some} not empty: {}",
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn n1_wrong_registries_are_caught() {
    let a = mrf_agreement(&edited(
        r#"{"path": "solver.algorithm", "op": "eq", "value": "coupled"}, {"count": "sources", "op": "eq""#,
        r#"{"path": "solver.algorithm", "op": "eq", "value": "compressible"}, {"count": "sources", "op": "eq""#,
    ))
    .0;
    let b = mrf_agreement(&edited(
        r#""op": "not_in", "value": ["piso", "pimple"]}, {"count": "sources", "op": "eq""#,
        r#""op": "not_in", "value": ["piso", "pimple"]}, {"count": "sources", "op": "gt""#,
    ))
    .0;
    let c = mixing_agreement(&edited(
        r#"{"path": "mixing_plane.transient_coupled", "op": "eq", "value": true}, {"path": "solver.algorithm", "op": "in", "value": ["piso", "pimple"]}, {"path": "solver.time_advance", "op": "eq", "value": "fractional_step"}"#,
        r#"{"path": "mixing_plane.transient_coupled", "op": "eq", "value": true}, {"path": "solver.algorithm", "op": "in", "value": ["piso", "pimple"]}, {"path": "solver.time_advance", "op": "eq", "value": "iterative"}"#,
    ))
    .0;
    let d = mrf_agreement(&with_base_texts()).0;
    let results = [
        ("a mr_alg on compressible", a, 168),
        ("b mr_steady counting gt", b, 168),
        ("c mixing plane on iterative", c, 36),
        ("d the base's texts", d, 168),
    ];
    let caught = results.iter().filter(|r| r.1 < r.2).count();
    for (name, n, full) in results {
        println!("N1 {name}: {n} of {full} agree");
    }
    let ok = caught == 4;
    println!("N1: {caught} of 4 caught (limit 4 of 4): {}", verdict(ok));
    assert!(ok);
}
