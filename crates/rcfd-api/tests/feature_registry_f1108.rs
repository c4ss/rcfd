//! ADR 0947, F-1108: the feature registry (`crates/rcfd-api/rules/feature_registry.json`) against the flow and solid
//! schemas. Checks A1 to A5 and the negative controls N1 of the registration; each test prints its numbers and `met` or
//! `MISSED` before its one assertion.

use rcfd_api::features::{FeatureRegistry, Off, BUILTIN_REGISTRY};
use rcfd_api::rules::RuleSet;
use rcfd_core::settings::SettingsTree;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn flow_settings(data: Value) -> Value {
    SettingsTree::from_json(rcfd_api::schema::case_schema(), &data)
        .expect("seeded settings are valid")
        .to_json()
}

#[test]
fn a1_switches_and_attachments_match_the_schemas() {
    let reg = FeatureRegistry::builtin();
    let flow = reg.features.iter().filter(|f| f.case == "flow").count();
    let solid = reg.features.iter().filter(|f| f.case == "solid").count();
    let problems = reg.schema_problems();
    for p in &problems {
        println!("A1 problem: {p}");
    }
    let ok = problems.is_empty() && flow >= 1 && solid >= 1;
    println!(
        "A1: {} features ({flow} flow, {solid} solid), {} not-features; schema problems {} (limit 0): {}",
        reg.features.len(),
        reg.not_features.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn a2_every_table_is_a_feature_or_not_a_feature() {
    let reg = FeatureRegistry::builtin();
    let flow = rcfd_api::features::schema_tables("flow").len();
    let solid = rcfd_api::features::schema_tables("solid").len();
    let problems = reg.coverage_problems();
    for p in &problems {
        println!("A2 problem: {p}");
    }
    let ok = problems.is_empty();
    println!(
        "A2: tables {flow} flow, {solid} solid; uncovered {} (limit 0): {}",
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
#[ignore = "ADR 0947 amendment 1: record of a set-up defect (read the roadmap root as an object); A3b is the corrected check"]
fn a3_every_feature_has_its_fields_and_existing_references() {
    let reg = FeatureRegistry::builtin();
    let text = std::fs::read_to_string(repo_root().join("docs/roadmap.json")).expect("docs/roadmap.json");
    let doc: Value = serde_json::from_str(&text).expect("roadmap JSON");
    let ids: BTreeSet<String> = doc["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|i| i["id"].as_str().map(String::from))
        .collect();
    let mut problems = Vec::new();
    for f in &reg.features {
        if f.items.is_empty() {
            problems.push(format!("{}: no validation item", f.name));
        }
        for i in f.items.iter().chain(f.group.iter()) {
            if !ids.contains(i) {
                problems.push(format!("{}: {i} is not a roadmap id", f.name));
            }
        }
        for c in f.requires.iter().chain(&f.conflicts) {
            if c.enforced_by.is_empty() {
                problems.push(format!("{}: a condition without enforced_by", f.name));
            }
        }
    }
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("A3 problem: {p}");
    }
    let conditions: usize = reg.features.iter().map(|f| f.requires.len() + f.conflicts.len()).sum();
    let refs: usize = reg.features.iter().map(|f| f.checked_by.len()).sum::<usize>() + conditions;
    let attached = reg.features.iter().filter(|f| !f.attachments.is_empty()).count();
    let ok = problems.is_empty();
    println!(
        "A3: {} features, {attached} with attachments, {conditions} conditions, {refs} references checked; problems {} (limit 0): {}",
        reg.features.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn a3b_every_feature_has_its_fields_and_existing_references() {
    let reg = FeatureRegistry::builtin();
    let text = std::fs::read_to_string(repo_root().join("docs/roadmap.json")).expect("docs/roadmap.json");
    let doc: Value = serde_json::from_str(&text).expect("roadmap JSON");
    let ids: BTreeSet<String> = doc
        .as_array()
        .expect("the root of docs/roadmap.json is a list of items")
        .iter()
        .filter_map(|i| i["id"].as_str().map(String::from))
        .collect();
    let mut problems = Vec::new();
    for f in &reg.features {
        if f.items.is_empty() {
            problems.push(format!("{}: no validation item", f.name));
        }
        for i in f.items.iter().chain(f.group.iter()) {
            if !ids.contains(i) {
                problems.push(format!("{}: {i} is not a roadmap id", f.name));
            }
        }
        for c in f.requires.iter().chain(&f.conflicts) {
            if c.enforced_by.is_empty() {
                problems.push(format!("{}: a condition without enforced_by", f.name));
            }
        }
    }
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("A3b problem: {p}");
    }
    let conditions: usize = reg.features.iter().map(|f| f.requires.len() + f.conflicts.len()).sum();
    let refs: usize = reg.features.iter().map(|f| f.checked_by.len()).sum::<usize>() + conditions;
    let attached = reg.features.iter().filter(|f| !f.attachments.is_empty()).count();
    let ok = problems.is_empty();
    println!(
        "A3b: {} features, {attached} with attachments, {conditions} conditions, {refs} references checked; problems {} (limit 0): {}",
        reg.features.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn a4_cited_rules_fire_where_the_registry_rules_fire() {
    let reg = FeatureRegistry::builtin();
    let rules = RuleSet::builtin();
    let cited = ["SV001", "SV002", "SV010"];
    let seeds = [
        ("default", json!({})),
        (
            "solid, flow not frozen",
            json!({"solids": {"s": {}}, "solver": {"frozen_flow": false}, "energy": {"enabled": true}}),
        ),
        (
            "solid, energy off",
            json!({"solids": {"s": {}}, "solver": {"frozen_flow": true}, "energy": {"enabled": false}}),
        ),
        (
            "solid, both set",
            json!({"solids": {"s": {}}, "solver": {"frozen_flow": true}, "energy": {"enabled": true}}),
        ),
        (
            "statistics, simple",
            json!({"statistics": {"enabled": true}, "solver": {"algorithm": "simple"}}),
        ),
        (
            "statistics, pimple",
            json!({"statistics": {"enabled": true}, "solver": {"algorithm": "pimple"}}),
        ),
    ];
    let mut agree = 0;
    for (name, data) in &seeds {
        let s = flow_settings(data.clone());
        let by_rules: BTreeSet<String> = rules
            .evaluate(&s, None)
            .into_iter()
            .map(|d| d.id)
            .filter(|id| cited.contains(&id.as_str()))
            .collect();
        let by_registry: BTreeSet<String> = reg.violations(&s, None).into_iter().map(|v| v.enforced_by).collect();
        let same = by_rules == by_registry;
        agree += usize::from(same);
        println!(
            "A4 seed '{name}': rules {by_rules:?}, registry {by_registry:?}: {}",
            if same { "agree" } else { "DIFFER" }
        );
    }
    let ok = agree == seeds.len();
    println!(
        "A4: {agree} of {} seeds agree (limit {} of {}): {}",
        seeds.len(),
        seeds.len(),
        seeds.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn a5_no_feature_is_on_at_the_defaults() {
    let reg = FeatureRegistry::builtin();
    let flow = flow_settings(json!({}));
    let solid = SettingsTree::new(rcfd_api::solid_case::schema()).to_json();
    let on: Vec<&str> = reg
        .features
        .iter()
        .filter(|f| FeatureRegistry::is_on(f, if f.case == "solid" { &solid } else { &flow }))
        .map(|f| f.name.as_str())
        .collect();
    let violations = reg.violations(&flow, None);
    let ok = on.is_empty() && violations.is_empty();
    println!(
        "A5: features on at the defaults {} {on:?} (limit 0), violations {} (limit 0): {}",
        on.len(),
        violations.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn with<F: FnOnce(&mut FeatureRegistry)>(f: F) -> FeatureRegistry {
    let mut r = FeatureRegistry::builtin();
    f(&mut r);
    r
}

fn idx(r: &FeatureRegistry, name: &str) -> usize {
    r.features.iter().position(|f| f.name == name).expect(name)
}

fn edited(from: &str, to: &str) -> String {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    BUILTIN_REGISTRY.replace(from, to)
}

#[test]
fn n1_each_wrong_registry_is_refused_naming_its_cause() {
    let root = repo_root();
    let mut results: Vec<(&str, bool, String)> = Vec::new();
    let has = |l: &[String], needles: &[&str]| l.iter().any(|p| needles.iter().all(|n| p.contains(n)));

    let r = with(|r| {
        let i = idx(r, "energy");
        r.features[i].switch.off = Off::Value(json!(true));
    });
    let p = r.schema_problems();
    results.push((
        "a off value true",
        has(&p, &["energy.enabled", "off value"]),
        p.join("; "),
    ));

    let r = with(|r| {
        let i = idx(r, "energy");
        r.features[i].switch.path = "energy.enable".into();
    });
    let p = r.schema_problems();
    results.push((
        "b switch path",
        has(&p, &["energy.enable:", "switch path not in the schema"]),
        p.join("; "),
    ));

    let r = with(|r| {
        let i = idx(r, "porous");
        r.features[i].attachments[0].path = "sources.{name}.cell_zon".into();
    });
    let p = r.schema_problems();
    results.push((
        "c attachment path",
        has(&p, &["sources.{name}.cell_zon", "attachment path"]),
        p.join("; "),
    ));

    let r = with(|r| r.not_features.retain(|n| !(n.case == "flow" && n.path == "study")));
    let p = r.coverage_problems();
    let d = p.len() == 2 && has(&p, &["flow table study "]) && has(&p, &["flow table study.parameters "]);
    results.push(("d not-feature study removed", d, p.join("; ")));

    let r = with(|r| {
        let i = idx(r, "cht_solids");
        r.features[i].requires[0].enforced_by = "SV999".into();
    });
    let p = r.reference_problems(&root);
    results.push(("e rule SV999", has(&p, &["cht_solids", "SV999"]), p.join("; ")));

    let r = with(|r| {
        let i = idx(r, "cht_solids");
        r.features[i].checked_by.push("cht.rs::no_such_check".into());
    });
    let p = r.reference_problems(&root);
    results.push(("f function", has(&p, &["cht_solids", "no_such_check"]), p.join("; ")));

    let e = FeatureRegistry::parse(&edited(
        r#""op": "eq", "value": true}]}, "enforced_by": "SV001""#,
        r#""op": "eqq", "value": true}]}, "enforced_by": "SV001""#,
    ))
    .err()
    .unwrap_or_default();
    results.push((
        "g operator eqq",
        e.contains("cht_solids") && e.contains("eqq"),
        e.clone(),
    ));

    let e = FeatureRegistry::parse(&edited(
        r#"{"name": "udf", "case": "flow","#,
        r#"{"name": "udf", "colour": 1, "case": "flow","#,
    ))
    .err()
    .unwrap_or_default();
    results.push(("h unknown key", e.contains("udf") && e.contains("colour"), e.clone()));

    let r = with(|r| {
        let i = idx(r, "mrf");
        r.features[i].switch.variant.as_mut().expect("variant").1 = json!("mrf2");
    });
    let p = r.schema_problems();
    results.push((
        "i variant mrf2",
        has(&p, &["mrf", "sources.{name}.type", "mrf2"]),
        p.join("; "),
    ));

    let r = with(|r| {
        let mut f = r.features[idx(r, "buckling")].clone();
        f.name = "analysis_table".into();
        f.switch.path = "analysis".into();
        f.settings = vec!["analysis".into()];
        r.features.push(f);
    });
    let p = r.schema_problems();
    results.push((
        "j solid analysis absent",
        has(&p, &["analysis_table", "off value absent"]),
        p.join("; "),
    ));

    let e = FeatureRegistry::parse(&edited(r#"{"name": "periodic_y""#, r#"{"name": "periodic_x""#))
        .err()
        .unwrap_or_default();
    results.push(("k duplicate name", e.contains("duplicate name periodic_x"), e.clone()));

    let e = FeatureRegistry::parse(&edited(
        r#""kinds": ["patch"]}], "settings": ["boundaries"]"#,
        r#""kinds": ["cell_set"]}], "settings": ["boundaries"]"#,
    ))
    .err()
    .unwrap_or_default();
    results.push((
        "l region kind",
        e.contains("boundary_conditions") && e.contains("cell_set"),
        e.clone(),
    ));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1 {name}: {} ({msg})",
            if *ok { "refused as stated" } else { "NOT REFUSED" }
        );
    }
    let ok = n == results.len();
    println!(
        "N1: {n} of {} refused as stated (limit 12 of 12): {}",
        results.len(),
        verdict(ok && n == 12)
    );
    assert!(ok && n == 12);
}
