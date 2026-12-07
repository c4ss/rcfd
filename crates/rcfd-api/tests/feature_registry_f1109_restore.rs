//! ADR 0960, F-1109: the switch of each flow model of the feature registry turned on and off in each TOML case file of
//! the inventory with the restoring clear `switch_restore` (G4r), the toggle compared before the off edit, and ADR 0956's
//! negative controls in that form (N1r). Helpers copied from `feature_registry_f1109.rs` (ADR 0956), which stays as it is.
//! Each test prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{Feature, FeatureRegistry, Off, BUILTIN_REGISTRY};
mod registry_switch;
use rcfd_core::settings::{Kind, SettingsTree};
use registry_switch::{switch_restore, switch_set};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const GROUP: &str = "F-1109";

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

/// `b` merged into `a` (objects key by key, anything else replaced).
fn merge(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut o = x.clone();
            for (k, v) in y {
                let m = match o.get(k) {
                    Some(old) => merge(old, v),
                    None => v.clone(),
                };
                o.insert(k.clone(), m);
            }
            Value::Object(o)
        }
        _ => b.clone(),
    }
}

fn case_of(seed: &Value) -> Case {
    let tree = SettingsTree::from_json(rcfd_api::schema::case_schema(), seed)
        .unwrap_or_else(|e| panic!("seed {seed} is not valid settings: {e}"));
    Case::with_tree(tree).expect("the seed reads")
}

/// The group's features.
fn group(reg: &FeatureRegistry) -> Vec<&Feature> {
    reg.features
        .iter()
        .filter(|f| f.group.as_deref() == Some(GROUP))
        .collect()
}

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

/// The case files `case_hashes_w48u.rs` reads.
fn inventory() -> Vec<PathBuf> {
    let r = repo_root();
    let mut out = Vec::new();
    walk(&r.join("cases"), &mut out);
    for p in ["quick-start", "wind-tunnel"] {
        walk(&r.join("example-projects").join(p).join("cases"), &mut out);
        walk(&r.join("example-projects").join(p).join("meshes"), &mut out);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests").join("fixtures"), &mut out);
    }
    out
}

/// The inventory's TOML files that parse as flow cases: (path, text).
fn toml_flow_cases() -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    for p in inventory() {
        if p.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let dir = p.parent().unwrap_or(Path::new(".")).to_path_buf();
        if Case::parse_toml_in(&text, &dir).is_ok() {
            out.push((p, text));
        }
    }
    out
}

fn walk_value<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut v = v;
    for s in path.split('.') {
        v = v.get(s)?;
    }
    Some(v)
}

/// The value that turns the feature on (ADR 0956 G4).
fn on_value(f: &Feature) -> Value {
    if let Some(on) = &f.switch.on {
        return on.clone();
    }
    match &f.switch.off {
        Off::Empty => json!({"f1109_probe": {"diffusivity": 0.001}}),
        Off::Value(off) => {
            let tree = SettingsTree::new(rcfd_api::schema::case_schema());
            match &tree.schema_at(&f.switch.path).expect("switch in schema").kind {
                Kind::Bool { .. } => json!(true),
                Kind::Enum { allowed, .. } => json!(allowed.iter().find(|a| json!(a) != *off).expect("an on value")),
                k => panic!("{}: switch of kind {k:?}", f.name),
            }
        }
        Off::Absent => panic!("{}: absent switch in group 1", f.name),
    }
}

type SetFn<'a> = &'a dyn Fn(&str, &Feature, &Value) -> Option<String>;
type RestoreFn<'a> = &'a dyn Fn(&str, &str, &Feature) -> Option<String>;

fn settings_of_text(text: &str) -> Result<Value, String> {
    let v: Value = toml::from_str(text).map_err(|e| format!("does not parse: {e}"))?;
    SettingsTree::from_json(rcfd_api::schema::case_schema(), &v)
        .map(|t| t.to_json())
        .map_err(|e| format!("not valid settings: {e}"))
}

/// How a round trip ended.
enum Trip {
    /// Byte-equal; whether the original held the switch key (a restore of the held line, or a clear).
    Done { held: bool },
    /// Not applicable (on in the original by an `empty` switch or by a value the file does not hold).
    Skipped,
}

/// One round trip of ADR 0960 D2 on a TOML case text: the on (or off) edit, the toggle comparison, then the restore.
fn round_trip(text: &str, f: &Feature, set: SetFn, restore: RestoreFn) -> Result<Trip, String> {
    let raw: Value = toml::from_str(text).map_err(|e| format!("original does not parse: {e}"))?;
    let before = settings_of_text(text)?;
    let was_on = FeatureRegistry::is_on(f, &before);
    let held = walk_value(&raw, &f.switch.path).is_some();
    let middle = if !was_on {
        set(text, f, &on_value(f)).ok_or("on edit not placed")?
    } else {
        match (&f.switch.off, held) {
            (Off::Value(off), true) => set(text, f, off).ok_or("off edit not placed")?,
            _ => return Ok(Trip::Skipped),
        }
    };
    let mid = settings_of_text(&middle).map_err(|e| format!("middle text {e}"))?;
    if FeatureRegistry::is_on(f, &mid) == was_on {
        return Err("not toggled: the middle text has the original state".into());
    }
    let last = restore(&middle, text, f).ok_or("restore not placed")?;
    if last != text {
        return Err("not byte-equal to the original".into());
    }
    Ok(Trip::Done { held })
}

#[test]
fn g4_on_and_off_restores_the_case_text() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let cases = toml_flow_cases();
    let root = repo_root();
    let (mut done, mut skipped, mut failed, mut restored, mut cleared) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut per_feature = vec![0usize; g.len()];
    for (path, text) in &cases {
        for (k, f) in g.iter().enumerate() {
            match round_trip(text, f, &switch_set, &switch_restore) {
                Ok(Trip::Done { held }) => {
                    done += 1;
                    per_feature[k] += 1;
                    if held {
                        restored += 1;
                    } else {
                        cleared += 1;
                    }
                }
                Ok(Trip::Skipped) => skipped += 1,
                Err(why) => {
                    failed += 1;
                    let rel = path.strip_prefix(&root).unwrap_or(path).display().to_string();
                    println!("G4r failure: {rel}, {}: {why}", f.name);
                }
            }
        }
    }
    for (k, f) in g.iter().enumerate() {
        println!("G4r {}: {} round trips", f.name, per_feature[k]);
    }
    let ok = failed == 0 && per_feature.iter().all(|n| *n >= 1) && g.len() == 16;
    println!(
        "G4r: {} TOML flow case files, {done} round trips byte-equal ({restored} with the key held, restored; {cleared} \
         with the key absent, cleared), {skipped} not applicable, {failed} failures (limit 0, at least 1 per feature): {}",
        cases.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn edited(from: &str, to: &str) -> String {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    BUILTIN_REGISTRY.replace(from, to)
}

/// ADR 0956's `ra_energy` seeds (radiation rosseland; violating without energy, holding with it), its diagnostic path and
/// the fragment of `radiation.rs::check`'s message.
fn ra_energy_seeds() -> (Value, Value, &'static str, &'static str) {
    let base = json!({"radiation": {"model": "rosseland"}});
    (
        merge(&base, &json!({})),
        merge(&base, &json!({"energy": {"enabled": true}})),
        "radiation.model",
        "coupled through the energy equation",
    )
}

/// ADR 0956 G2's comparison for `ra_energy` on a registry: the seeds on which the registry and `radiation.rs::check`
/// agree, and the detail.
fn compare_ra_energy(reg: &FeatureRegistry) -> (usize, String) {
    let Some(f) = reg.feature("radiation") else {
        return (0, "radiation: not in the registry".into());
    };
    let found = [("requires", &f.requires), ("conflicts", &f.conflicts)]
        .into_iter()
        .find_map(|(kind, l)| {
            l.iter()
                .find(|c| c.id.as_deref() == Some("ra_energy"))
                .map(|c| (kind, c))
        });
    let Some((kind, c)) = found else {
        return (0, "ra_energy: not in the registry".into());
    };
    let (fire, hold, path, fragment) = ra_energy_seeds();
    let mut agree = 0;
    let mut detail = Vec::new();
    for (name, seed) in [("violating", &fire), ("holding", &hold)] {
        let case = case_of(seed);
        let settings = case.tree().to_json();
        let on = FeatureRegistry::is_on(f, &settings);
        let mut one = f.clone();
        one.requires.clear();
        one.conflicts.clear();
        if kind == "requires" {
            one.requires.push(c.clone());
        } else {
            one.conflicts.push(c.clone());
        }
        let single = FeatureRegistry {
            features: vec![one],
            not_features: Vec::new(),
        };
        let reg_fires = on && !single.violations(&settings, None).is_empty();
        let diags: Vec<Diagnostic> = rcfd_api::radiation::check(&case);
        let refuses = diags.iter().any(|d| d.path == path && d.message.contains(fragment));
        let expected = name == "violating";
        let ok = on && reg_fires == refuses && refuses == expected;
        agree += usize::from(ok);
        detail.push(format!(
            "{name}: on {on}, registry {reg_fires}, check {refuses}{}",
            if ok { "" } else { " DIFFER" }
        ));
    }
    (agree, detail.join("; "))
}

#[test]
fn n1_wrong_inputs_are_refused() {
    let mut results: Vec<(&str, bool, String)> = Vec::new();

    let (n0, d0) = compare_ra_energy(&FeatureRegistry::builtin());
    println!("N1r baseline: ra_energy on the built-in registry, {n0} of 2 seeds agree ({d0})");
    let r = FeatureRegistry::parse(&edited(
        r#""id": "ra_energy", "feature": "radiation", "kind": "requires""#,
        r#""id": "ra_energy", "feature": "radiation", "kind": "conflicts""#,
    ))
    .expect("parses");
    let (n, detail) = compare_ra_energy(&r);
    results.push(("a ra_energy as a conflict", n == 0, detail));

    for (name, from, to, needle) in [
        (
            "b feature turbulance",
            r#""id": "tu_energy", "feature": "turbulence""#,
            r#""id": "tu_energy", "feature": "turbulance""#,
            "turbulance",
        ),
        (
            "c kind needs",
            r#""id": "tu_energy", "feature": "turbulence", "kind": "conflicts""#,
            r#""id": "tu_energy", "feature": "turbulence", "kind": "needs""#,
            "needs",
        ),
        (
            "d duplicate id",
            r#""id": "tu_nu""#,
            r#""id": "tu_energy""#,
            "duplicate id tu_energy",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e.clone()));
    }

    let reg = FeatureRegistry::builtin();
    let energy = reg.feature("energy").expect("energy");
    let text = "title = \"n1\"\n\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n";
    let same = |t: &str, _: &Feature, _: &Value| Some(t.to_string());
    let e = round_trip(text, energy, &same, &switch_restore)
        .err()
        .unwrap_or_default();
    results.push(("e on edit that changes nothing", e.contains("not toggled"), e.clone()));
    let keep = |t: &str, _: &str, _: &Feature| Some(t.to_string());
    let e = round_trip(text, energy, &switch_set, &keep).err().unwrap_or_default();
    results.push((
        "f off edit that leaves the line",
        e.contains("not byte-equal"),
        e.clone(),
    ));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1r {name}: {} ({msg})",
            if *ok { "refused as stated" } else { "NOT REFUSED" }
        );
    }
    let ok = n == 6 && results.len() == 6;
    println!(
        "N1r: {n} of {} refused as stated (limit 6 of 6): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
