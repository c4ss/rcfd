//! ADR 1360 (F-1115): switching the registry's features on and off in a case text, over all 74 of them (70 in the ignored records, ADR 1360 amendment 3). L1 on, then off by
//! the recorded undo gives the bytes back; L2 the off form without it, every other line kept; L3c no feature is named in
//! the sources of `set_feature`. The arguments are made from the registry and the schemas alone.

use rcfd_api::feature_toggle::{apply, at, document, off_form, plan_on, undo_of, undone};
use rcfd_api::features::{Feature, FeatureRegistry, Off};
use rcfd_api::{schema::case_schema, solid_case};
use rcfd_core::settings::{Kind, Schema, SettingsTree};
use serde_json::{json, Map, Value};

const FLOW: &str =
    "# head\ntitle = \"t\"\n\n[physics]\nnu = 0.01 # viscosity\n\n[solver]\nmax_iterations = 7\n\n# last words\n";
const SOLID: &str =
    "# head\n[mesh]\nsource = \"file\"\nfile = \"m.msh\" # the mesh\n\n[output]\nreport = \"r.json\"\n\n# last words\n";

fn schemas(case: &str) -> Vec<Schema> {
    match case {
        "flow" => vec![case_schema()],
        _ => vec![
            solid_case::schema(),
            solid_case::intermediate_schema(),
            solid_case::nonlinear_schema(),
        ],
    }
}

/// The schema at a dotted path; any segment names an entry of a collection.
fn node<'a>(roots: &'a [Schema], path: &str) -> Option<&'a Schema> {
    roots.iter().find_map(|r| {
        path.split('.').try_fold(r, |s, seg| match &s.kind {
            Kind::Named(item) => Some(&**item),
            Kind::Object(f) => f.iter().find(|f| f.name == seg).map(|f| &f.schema),
            _ => None,
        })
    })
}

/// `b` laid over `a`.
fn over(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut out = x.clone();
            for (k, v) in y {
                let v = x.get(k).map_or_else(|| v.clone(), |w| over(w, v));
                out.insert(k.clone(), v);
            }
            Value::Object(out)
        }
        _ => b.clone(),
    }
}

/// The settings of a text: the schema's defaults with the document over them.
fn settings(case: &str, raw: &Value) -> Value {
    let root = schemas(case).remove(0);
    let defaults = SettingsTree::from_json(root, &json!({})).unwrap().to_json();
    over(&defaults, raw)
}

/// The text a feature is switched on in; for one variant of a collection with an entry of another variant.
fn text_for(reg: &FeatureRegistry, f: &Feature) -> String {
    let base = if f.case == "flow" { FLOW } else { SOLID };
    let Some((key, value)) = &f.switch.variant else {
        return base.to_string();
    };
    let other = reg
        .features
        .iter()
        .filter(|g| g.case == f.case && g.switch.path == f.switch.path)
        .find_map(|g| g.switch.variant.as_ref().map(|v| &v.1).filter(|v| *v != value))
        .unwrap_or_else(|| panic!("{}: no other variant", f.name));
    format!("{base}\n[{}.keep]\n{key} = {other} # another's\n", f.switch.path)
}

/// A call that switches the feature on: a region for every attachment, and the value or the entry the switch needs.
fn arguments(f: &Feature) -> (Value, Map<String, Value>) {
    let roots = schemas(&f.case);
    let mut params = Map::new();
    let mut regions = Map::new();
    for (i, a) in f.attachments.iter().enumerate() {
        regions.insert(a.path.clone(), json!(format!("region{i}")));
    }
    match &f.switch.off {
        Off::Value(off) if f.switch.on.is_none() && *off != json!(false) => {
            let Some(Kind::Enum { allowed, .. }) = node(&roots, &f.switch.path).map(|s| &s.kind) else {
                panic!("{}: the switch is no enumeration", f.name)
            };
            let v = allowed.iter().find(|v| json!(v) != *off).unwrap();
            params.insert(f.switch.path.clone(), json!(v));
        }
        Off::Empty if regions.is_empty() => {
            let entry = format!("{}.e1", f.switch.path);
            let Some(Kind::Object(fields)) = node(&roots, &entry).map(|s| &s.kind) else {
                panic!("{}: the entries are no objects", f.name)
            };
            let (k, v) = fields
                .iter()
                .find_map(|x| {
                    let v = match &x.schema.kind {
                        Kind::Bool { default } => json!(default),
                        Kind::Float { default, .. } => json!(default),
                        Kind::Str { .. } => json!("s"),
                        Kind::Enum { default, .. } => json!(default),
                        _ => return None,
                    };
                    Some((x.name.clone(), v))
                })
                .unwrap_or_else(|| panic!("{}: no plain field", f.name));
            params.insert(format!("{entry}.{k}"), v);
        }
        _ => {}
    }
    let regions = if regions.is_empty() {
        Value::Null
    } else {
        Value::Object(regions)
    };
    (regions, params)
}

/// The text with the feature on.
fn on(f: &Feature, text: &str) -> Result<String, String> {
    let raw = document(text, false).ok_or("the text does not parse")?;
    let s = settings(&f.case, &raw);
    if FeatureRegistry::is_on(f, &s) {
        return Err("on before".into());
    }
    let (regions, params) = arguments(f);
    let plan = plan_on(f, &s, &raw, &regions, &params).map_err(|r| format!("{}: {}", r.path, r.message))?;
    if plan.named.len() != f.attachments.len() {
        return Err(format!("{} regions named", plan.named.len()));
    }
    let (new, doc) = apply(text, false, &plan).ok_or("not placed in the lines")?;
    if !FeatureRegistry::is_on(f, &settings(&f.case, &doc)) {
        return Err(format!("not on after:\n{new}"));
    }
    if new == text {
        return Err("no byte changed".into());
    }
    Ok(new)
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn every_feature(id: &str, count: usize, check: impl Fn(&FeatureRegistry, &Feature) -> Result<(), String>) {
    let reg = FeatureRegistry::builtin();
    let mut good = 0;
    for f in &reg.features {
        match check(&reg, f) {
            Ok(()) => good += 1,
            Err(e) => println!("{id} {}: {e}", f.name),
        }
    }
    let ok = good == count && reg.features.len() == count;
    println!(
        "{id}: {good} of {} features (limit {count} of {count}): {}",
        reg.features.len(),
        verdict(ok)
    );
    assert!(ok);
}

/// L1: on, then off by the undo.
fn l1(id: &str, count: usize) {
    every_feature(id, count, |reg, f| {
        let text = text_for(reg, f);
        let new = on(f, &text)?;
        let undo = undo_of(&text, &new).ok_or("no undo")?;
        match undone(&new, &undo) {
            Some(t) if t == text => Ok(()),
            t => Err(format!("other bytes: {t:?}")),
        }
    });
}

/// L2: on, then the registry's off form.
fn l2(id: &str, count: usize) {
    every_feature(id, count, |reg, f| {
        let text = text_for(reg, f);
        let new = on(f, &text)?;
        let raw = document(&new, false).ok_or("the text does not parse")?;
        let (off, doc) = off_form(&new, false, f, &settings(&f.case, &raw)).ok_or("no off form")?;
        if FeatureRegistry::is_on(f, &settings(&f.case, &doc)) {
            return Err(format!("still on:\n{off}"));
        }
        if let Off::Value(v) = &f.switch.off {
            if at(&doc, &f.switch.path) != Some(v) {
                return Err(format!("not the off value:\n{off}"));
            }
        }
        // the lines of the text are all there, in their order
        let mut left = off.lines();
        match text.lines().find(|l| !left.any(|x| x == *l)) {
            None => Ok(()),
            Some(l) => Err(format!("lost the line {l:?}:\n{off}")),
        }
    });
}

/// L3b (ADR 1360 amendment 1): the sources of the tool name no feature.
fn l3(id: &str, count: usize) {
    let args = [
        "case",
        "feature",
        "enabled",
        "regions",
        "params",
        "base_hash",
        "dry_run",
        "reason",
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let project = read("rcfd-mcp/src/project.rs");
    let start = project.find("name: \"set_feature\"").unwrap();
    let entry = &project[start..start + project[start..].find("\n        },\n").unwrap()];
    let sources = [
        read("rcfd-api/src/feature_toggle.rs"),
        read("rcfd-workspace/src/set_feature.rs"),
        entry.to_string(),
    ];
    let reg = FeatureRegistry::builtin();
    let names: Vec<&str> = reg
        .features
        .iter()
        .map(|f| f.name.as_str())
        .filter(|n| !args.contains(n))
        .collect();
    let found: Vec<&&str> = names
        .iter()
        .filter(|n| sources.iter().any(|s| s.contains(&format!("\"{n}\""))))
        .collect();
    let compared = sources
        .iter()
        .map(|s| s.matches("name == \"regions\"").count() + s.matches("feature(\"regions\")").count())
        .sum::<usize>();
    let ok = names.len() == count && found.is_empty() && compared == 0;
    println!(
        "{id}: {} of {} names found {found:?} (limit 0 of {count}); compared with \"regions\" {compared} times (limit 0): {}",
        found.len(),
        names.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; l1b is the corrected check"]
fn l1_every_feature_on_and_back_to_the_same_bytes() {
    l1("L1", 70);
}

#[test]
fn l1b_every_feature_on_and_back_to_the_same_bytes() {
    l1("L1b", 74);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; l2b is the corrected check"]
fn l2_every_feature_off_without_the_undo_keeps_the_other_lines() {
    l2("L2", 70);
}

#[test]
fn l2b_every_feature_off_without_the_undo_keeps_the_other_lines() {
    l2("L2b", 74);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; l3c is the corrected check"]
fn l3b_the_tool_names_no_feature() {
    l3("L3b", 69);
}

#[test]
fn l3c_the_tool_names_no_feature() {
    l3("L3c", 73);
}
