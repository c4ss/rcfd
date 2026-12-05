//! ADR 1055 (F-1114): the project tool `list_features` returns every feature of the feature registry, each with the
//! fields of F-1026 (ADR 0989) and the registry's switch, default and conflicts. R1 every registry feature in the reply,
//! in order, with and without `case`; N2 R1's comparison names a feature removed from the reply, for each feature; R2 the
//! fields of every entry (the registry's, and the paths and enumerations against an independent walk of the schemas'
//! JSON Schema form); R3 `default` and `conflicts`; S1 prints every entry without the two new keys, for the comparison
//! with the base.

mod common;

use common::*;
use rcfd_api::features::{FeatureRegistry, Off};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// Every entry of `list_features` with `args`, following `next_offset`.
fn pages(s: &McpServer, args: Value) -> Vec<Value> {
    let mut out = Vec::new();
    let mut offset = 0u64;
    for _ in 0..1000 {
        let mut a = args.clone();
        a["offset"] = json!(offset);
        let r = call(s, "list_features", a);
        let v = ok(&r);
        let f = v["features"].as_array().expect("features").clone();
        assert!(!f.is_empty(), "an empty page: {v}");
        out.extend(f);
        match v["next_offset"].as_u64() {
            Some(n) => offset = n,
            None => return out,
        }
    }
    panic!("too many pages");
}

/// The JSON Schema form of the schemas of a case kind (independent of the module's walk over `Kind`).
fn json_roots(case: &str) -> Vec<Value> {
    match case {
        "flow" => vec![rcfd_api::schema::case_schema().to_json_schema()],
        "solid" => vec![
            rcfd_api::solid_case::schema().to_json_schema(),
            rcfd_api::solid_case::intermediate_schema().to_json_schema(),
            rcfd_api::solid_case::nonlinear_schema().to_json_schema(),
        ],
        _ => Vec::new(),
    }
}

fn is_named(n: &Value) -> bool {
    n.get("x-rcfd-named-objects") == Some(&json!(true))
}

/// The JSON Schema node at a dotted path; a segment steps into a named collection's item.
fn jnode<'a>(roots: &'a [Value], path: &str) -> Option<&'a Value> {
    let segs: Vec<&str> = path.split('.').collect();
    let root = roots.iter().find(|r| r["properties"].get(segs[0]).is_some())?;
    let mut n = root;
    for seg in segs {
        n = if is_named(n) {
            n.get("additionalProperties")?
        } else {
            n.get("properties")?.get(seg)?
        };
    }
    Some(n)
}

/// The names of the registry's features of a case kind (all with `None`), in registry order.
fn registry_names(case: Option<&str>) -> Vec<String> {
    FeatureRegistry::builtin()
        .features
        .iter()
        .filter(|f| case.is_none_or(|c| f.case == c))
        .map(|f| f.name.clone())
        .collect()
}

fn names_of(entries: &[Value]) -> Vec<String> {
    entries
        .iter()
        .map(|e| e["name"].as_str().unwrap_or("?").to_string())
        .collect()
}

/// R1's comparison: every registry feature missing from the reply is named, then any extra entry, then an order that
/// differs.
fn registry_problems(entries: &[Value], case: Option<&str>) -> Vec<String> {
    let want = registry_names(case);
    let got = names_of(entries);
    let mut out = Vec::new();
    for w in &want {
        if !got.contains(w) {
            out.push(format!("missing {w}"));
        }
    }
    for g in &got {
        if !want.contains(g) {
            out.push(format!("not a registry feature {g}"));
        }
    }
    if out.is_empty() && got != want {
        out.push("not in registry order".to_string());
    }
    out
}

#[test]
fn r1_every_registry_feature_is_in_the_reply() {
    let dir = project("r1-list-features-f1114");
    let s = server(&dir, Policy::default());
    let mut rows = Vec::new();
    for case in [None, Some("flow"), Some("solid")] {
        let args = case.map_or(json!({}), |c| json!({"case": c}));
        let all = pages(&s, args);
        let p = registry_problems(&all, case);
        for q in &p {
            println!("R1 {case:?} {q}");
        }
        println!(
            "R1 case {case:?}: {} entries, registry {}: problems {}",
            all.len(),
            registry_names(case).len(),
            p.len()
        );
        rows.push(p.is_empty() && !all.is_empty());
    }
    let n = rows.iter().filter(|r| **r).count();
    let okk = n == 3;
    println!(
        "R1: {n} of 3 calls equal to the registry in order (limit 3 of 3): {}",
        verdict(okk)
    );
    assert!(okk);
}

#[test]
fn n2_a_missing_feature_is_named() {
    let dir = project("n2-list-features-f1114");
    let s = server(&dir, Policy::default());
    let all = pages(&s, json!({}));
    let base = registry_problems(&all, None);
    let mut named = 0;
    for i in 0..all.len() {
        let name = all[i]["name"].as_str().unwrap_or("?").to_string();
        let mut cut = all.clone();
        cut.remove(i);
        let p = registry_problems(&cut, None);
        let okk = p == vec![format!("missing {name}")];
        if !okk {
            println!("N2 {name} removed: NOT NAMED ({p:?})");
        }
        named += usize::from(okk);
    }
    let want = registry_names(None).len();
    let okk = base.is_empty() && named == want && all.len() == want;
    println!(
        "N2: baseline problems {}, {named} of {want} removed features named (limit {want} of {want}): {}",
        base.len(),
        verdict(okk)
    );
    assert!(okk);
}

/// The variant paths of a registry feature by ADR 0989 D5, through the independent walk.
fn expected_variant_paths(f: &rcfd_api::features::Feature) -> BTreeSet<String> {
    let roots = json_roots(&f.case);
    let mut out = BTreeSet::new();
    let sw = &f.switch;
    if matches!(sw.off, Off::Value(_)) && jnode(&roots, &sw.path).is_some_and(|n| n.get("enum").is_some()) {
        out.insert(sw.path.clone());
    }
    if let Some((key, _)) = &sw.variant {
        let p = format!("{}.{{name}}.{key}", sw.path);
        if jnode(&roots, &p).is_some_and(|n| n.get("enum").is_some()) {
            out.insert(p);
        }
    }
    for t in &f.settings {
        let Some(n) = jnode(&roots, t) else { continue };
        let (base, item) = if is_named(n) {
            (format!("{t}.{{name}}"), &n["additionalProperties"])
        } else {
            (t.clone(), n)
        };
        for (k, v) in item.get("properties").and_then(Value::as_object).into_iter().flatten() {
            if v.get("enum").is_some() {
                out.insert(format!("{base}.{k}"));
            }
        }
    }
    out
}

const FIELDS: [&str; 8] = [
    "name",
    "case",
    "case_path",
    "switch",
    "attachments",
    "mesh_needs",
    "variants",
    "validation",
];

/// R2's check of one entry against the registry feature of its name and the schemas.
fn entry_problems(e: &Value) -> Vec<String> {
    let reg = FeatureRegistry::builtin();
    let name = e["name"].as_str().unwrap_or("?");
    let mut bad = Vec::new();
    for k in FIELDS {
        if e.get(k).is_none() {
            bad.push(format!("{name}: no {k}"));
        }
    }
    if e.get("patch_kinds").is_some() != (name == "boundary_conditions") {
        bad.push(format!(
            "{name}: patch_kinds present {}",
            e.get("patch_kinds").is_some()
        ));
    }
    let Some(f) = reg.feature(name) else {
        bad.push(format!("{name}: not a registry feature"));
        return bad;
    };
    if e["case"] != json!(f.case) {
        bad.push(format!("{name}: case {} not {}", e["case"], f.case));
    }
    let sw = &f.switch;
    let cp = if sw.off == Off::Empty {
        format!("{}.{{name}}", sw.path)
    } else {
        sw.path.clone()
    };
    if e["case_path"] != json!(cp) {
        bad.push(format!("{name}: case_path {} not {cp}", e["case_path"]));
    }
    let off = match &sw.off {
        Off::Absent => json!("absent"),
        Off::Empty => json!("empty"),
        Off::Value(v) => v.clone(),
    };
    let want_sw = json!({
        "path": sw.path, "off": off, "on": sw.on.clone().unwrap_or(Value::Null),
        "variant": sw.variant.as_ref().map_or(Value::Null, |(k, v)| json!({"key": k, "value": v}))
    });
    if e["switch"] != want_sw {
        bad.push(format!("{name}: switch {} not {want_sw}", e["switch"]));
    }
    let want_att: Vec<Value> = f
        .attachments
        .iter()
        .map(|a| json!({"path": a.path, "region_kinds": a.kinds}))
        .collect();
    if e["attachments"] != json!(want_att) {
        bad.push(format!("{name}: attachments differ from the registry's"));
    }
    if e["validation"] != json!({"status": f.status, "items": f.items}) {
        bad.push(format!(
            "{name}: validation {} differs from the registry's",
            e["validation"]
        ));
    }
    // The paths and enumerations against the JSON Schema form (as L4 of list_features_f1026.rs).
    let roots = json_roots(&f.case);
    if jnode(&roots, &cp).is_none() {
        bad.push(format!("{name}: case path {cp} not in the schema"));
    }
    for a in e["attachments"].as_array().into_iter().flatten() {
        let p = a["path"].as_str().unwrap_or("");
        if jnode(&roots, p).is_none() {
            bad.push(format!("{name}: attachment path {p} not in the schema"));
        }
    }
    let mut got_paths = BTreeSet::new();
    for v in e["variants"].as_array().into_iter().flatten() {
        let p = v["path"].as_str().unwrap_or("");
        got_paths.insert(p.to_string());
        match jnode(&roots, p) {
            None => bad.push(format!("{name}: variant path {p} not in the schema")),
            Some(n) if n.get("enum") != Some(&v["values"]) => bad.push(format!(
                "{name}: variant {p} lists {} but the schema's enumeration is {}",
                v["values"],
                n.get("enum").unwrap_or(&Value::Null)
            )),
            _ => {}
        }
    }
    let want_paths = expected_variant_paths(f);
    if got_paths != want_paths {
        bad.push(format!("{name}: variants {got_paths:?}, expected {want_paths:?}"));
    }
    // The mesh needs of mrf, sliding, the periodic pairs and the patch kinds of boundaries (as L3).
    let needs = e["mesh_needs"].as_array().cloned().unwrap_or_default();
    let need_text = |s: &str| needs.iter().any(|n| n["need"].as_str().is_some_and(|t| t.contains(s)));
    match name {
        "mrf" => {
            let cond = f
                .requires
                .iter()
                .find(|c| c.id.as_deref() == Some("mr_revolution"))
                .expect("mr_revolution");
            let okk = needs.iter().any(|n| {
                json!(format!("$mesh.{}", n["property"].as_str().unwrap_or(""))) == cond.when["path"]
                    && n["limit"].as_f64() == cond.when["value"].as_f64()
                    && n["limit"].as_f64() == Some(1e-6)
            }) && need_text("surface of revolution");
            if !okk {
                bad.push(format!(
                    "mrf: mesh needs {needs:?} do not state the surface of revolution of mr_revolution"
                ));
            }
        }
        "sliding" if !need_text("interface pair") => bad.push("sliding: no interface pair".into()),
        "periodic_x" if !need_text("xmin and xmax") => bad.push("periodic_x: no pair".into()),
        "periodic_y" if !need_text("ymin and ymax") => bad.push("periodic_y: no pair".into()),
        "periodic_z" if !need_text("zmin and zmax") => bad.push("periodic_z: no pair".into()),
        "boundary_conditions" => {
            use rcfd_mesh::PatchKind as K;
            let all_kinds: BTreeSet<String> = [
                K::Generic,
                K::Wall,
                K::Inlet,
                K::Outlet,
                K::Symmetry,
                K::Empty,
                K::Cyclic,
            ]
            .iter()
            .map(|k| serde_json::to_value(k).unwrap().as_str().unwrap().to_lowercase())
            .collect();
            let set = |k: &str| -> BTreeSet<String> {
                e["patch_kinds"][k]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            };
            let (need, none) = (set("needs_entry"), set("no_entry"));
            let okk = need.len() == 5
                && none == ["cyclic", "empty"].iter().map(|s| s.to_string()).collect()
                && need.is_disjoint(&none)
                && need.union(&none).cloned().collect::<BTreeSet<_>>() == all_kinds;
            if !okk {
                bad.push(format!(
                    "boundary_conditions: patch kinds {need:?} and {none:?} against {all_kinds:?}"
                ));
            }
        }
        _ => {}
    }
    bad
}

#[test]
fn r2_every_entry_has_the_fields_of_f1026() {
    let dir = project("r2-list-features-f1114");
    let s = server(&dir, Policy::default());
    let all = pages(&s, json!({}));
    let mut n_bad = 0;
    for e in &all {
        let p = entry_problems(e);
        for q in &p {
            println!("R2 {q}");
        }
        n_bad += usize::from(!p.is_empty());
    }
    let okk = n_bad == 0 && !all.is_empty();
    println!(
        "R2: {} entries, {n_bad} not as stated (limit 0): {}",
        all.len(),
        verdict(okk)
    );
    assert!(okk);
}

#[test]
fn r3_default_and_conflicts_are_the_registry_s() {
    let dir = project("r3-list-features-f1114");
    let s = server(&dir, Policy::default());
    let all = pages(&s, json!({}));
    let reg = FeatureRegistry::builtin();
    let mut bad = Vec::new();
    let mut with_conflicts = 0;
    let mut value_switches = 0;
    for e in &all {
        let name = e["name"].as_str().unwrap_or("?");
        let Some(f) = reg.feature(name) else {
            bad.push(format!("{name}: not a registry feature"));
            continue;
        };
        let want_default = match &f.switch.off {
            Off::Absent => json!("absent"),
            Off::Empty => json!("empty"),
            Off::Value(_) => {
                value_switches += 1;
                let roots = json_roots(&f.case);
                jnode(&roots, &f.switch.path)
                    .and_then(|n| n.get("default"))
                    .cloned()
                    .unwrap_or(json!("NO SCHEMA DEFAULT"))
            }
        };
        if e.get("default") != Some(&want_default) {
            bad.push(format!(
                "{name}: default {} not {want_default}",
                e.get("default").unwrap_or(&json!("MISSING"))
            ));
        }
        let want_conflicts: Vec<Value> = f
            .conflicts
            .iter()
            .map(|c| json!({"id": c.id, "when": c.when, "enforced_by": c.enforced_by}))
            .collect();
        if e.get("conflicts") != Some(&json!(want_conflicts)) {
            bad.push(format!(
                "{name}: conflicts {} not {}",
                e.get("conflicts").unwrap_or(&json!("MISSING")),
                json!(want_conflicts)
            ));
        }
        if e["conflicts"].as_array().is_some_and(|c| !c.is_empty()) {
            with_conflicts += 1;
            println!("R3 {name} conflicts {}", e["conflicts"]);
        }
    }
    for b in &bad {
        println!("R3 {b}");
    }
    let okk = bad.is_empty() && with_conflicts >= 1 && !all.is_empty();
    println!(
        "R3: {} entries ({value_switches} value switches), {} not as stated, {with_conflicts} with conflicts (limit 0; at least 1): {}",
        all.len(),
        bad.len(),
        verdict(okk)
    );
    assert!(okk);
}

/// S1: every entry with only the keys of ADR 0989 D4 (`default` and `conflicts` left out, the order of the rest kept),
/// one line each, for the comparison of the base's lines with the head's (scratch script `s1_compare.py`).
#[test]
fn s1_print_the_entries() {
    let dir = project("s1-list-features-f1114");
    let s = server(&dir, Policy::default());
    let all = pages(&s, json!({}));
    for e in &all {
        let mut m = Map::new();
        for (k, v) in e.as_object().expect("an object") {
            if k != "default" && k != "conflicts" {
                m.insert(k.clone(), v.clone());
            }
        }
        println!("S1 {} {}", e["name"].as_str().unwrap_or("?"), Value::Object(m));
    }
    println!("S1: {} entries printed", all.len());
    assert!(!all.is_empty());
}
