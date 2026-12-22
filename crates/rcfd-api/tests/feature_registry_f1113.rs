//! ADR 0966, F-1113: the solid model data in the feature registry (group 5). The requirements and conflicts of the material
//! tables and the model-data tables of ADR 0866, taken from the checks the solid case makes today (the tables refused
//! together among them), against those checks on seeded solid case texts (Z2); the solid case files of the repository at
//! each feature's default (Z3a), accepted with no violation (Z3c); each feature turned on and off in each solid case file
//! (Z4); the set kind each attachment takes against the kind `SolidCase::build` looks the name up as (Z5); negative controls
//! (N1m). Helpers copied from `feature_registry_f1112.rs` (ADR 0965), which stays as it is. Each test prints its numbers
//! and `met` or `MISSED` before its one assertion.

use rcfd_api::features::{
    solid_settings, switch_restore, switch_set, table_switch_restore, table_switch_set, Condition, Feature,
    FeatureRegistry, Off, BUILTIN_REGISTRY,
};
use rcfd_api::solid_case::SolidCase;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const GROUP: &str = "F-1113";
const LIST: &str = "conditions_f1113";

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

/// The group's features.
fn group(reg: &FeatureRegistry) -> Vec<&Feature> {
    reg.features
        .iter()
        .filter(|f| f.group.as_deref() == Some(GROUP))
        .collect()
}

const BASE: &str = "title = \"f1113\"\n\n[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n\n\
                    [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7800.0\n";

/// The TOML text of a snippet of ADR 0966 D5.
fn snippet(key: &str) -> &'static str {
    match key {
        "load" => "[loads.p]\nkind = \"pressure\"\nset = \"xmax\"\npressure = 1.0\n",
        "rotating" => "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 10.0]\n",
        "buckling" => "[buckling]\nfactors = 2\n",
        "harmonic" => "[harmonic]\nfrequencies = [1.0]\n",
        "harmonic_mode" => "[harmonic]\nfrequencies = [1.0]\nload = \"mode\"\n",
        "random_vibration" => "[random_vibration]\ndamping_ratio = 0.02\n",
        "rv_base" => "[random_vibration]\ndamping_ratio = 0.02\nexcitation = \"base\"\ndirection = [0.0, 0.0, 1.0]\n",
        "time_stepping" => "[time_stepping]\ntime_step = 1.0\nsteps = 1\n",
        "nonlinear" => "[nonlinear]\nsteps = 1\n",
        "nl_incompatible" => "[nonlinear]\nsteps = 1\nformulation = \"incompatible\"\n",
        "bbar" => "[materials.gum]\nkind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e8\nformulation = \"bbar\"\n",
        "hyper" => "[materials.gum]\nkind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e8\n",
        "visco" => {
            "[viscoelastic_materials.v]\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\nshear_weights = [0.5]\n\
                    bulk_weights = [0.0]\nrelaxation_times = [1.0]\n"
        }
        "creep" => {
            "[creep_materials.c]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ncoefficient = 1.0e-20\n\
                    stress_exponent = 3.0\n"
        }
        "cyclic" => "[cyclic]\nsectors = 4\n",
        "cyclic_modal" => "[cyclic_modal]\nharmonics = [0]\n",
        "map" => "[mesh_map]\nkind = \"rotate_z\"\nangle = 10.0\n",
        "map_hex20" => "[mesh_map]\nkind = \"rotate_z\"\nangle = 10.0\nhex20 = true\n",
        "split_campbell" => {
            "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 10.0]\ncoriolis = true\n\
                             campbell = \"split\"\n"
        }
        other => panic!("no snippet {other}"),
    }
}

/// The base with `mesh_keys` added under `[mesh]` and the snippets appended.
fn text_with(mesh_keys: &str, keys: &[&str]) -> String {
    let mut t = BASE.replacen("[mesh]\n", &format!("[mesh]\n{mesh_keys}"), 1);
    for k in keys {
        t.push('\n');
        t.push_str(snippet(k));
    }
    t
}

/// A seed: the condition id, the case text, whether the condition is violated in it, the diagnostic paths and the fragment
/// of the code's message that identify the refusal.
struct Seed {
    id: String,
    text: String,
    violating: bool,
    paths: Vec<String>,
    fragment: String,
}

fn sdm(id: &str, mesh_keys: &str, keys: &[&str], violating: bool, paths: &[&str], fragment: &str) -> Seed {
    Seed {
        id: id.to_string(),
        text: text_with(mesh_keys, keys),
        violating,
        paths: paths.iter().map(|p| p.to_string()).collect(),
        fragment: fragment.to_string(),
    }
}

fn sd(id: &str, keys: &[&str], violating: bool, paths: &[&str], fragment: &str) -> Seed {
    sdm(id, "", keys, violating, paths, fragment)
}

const FILE: &str = "source = \"file\"\nfile = \"m.msh\"\n";
const BLADE: &str = "generator = \"fan_blade\"\n";
const TET4: &str = "element = \"tet4\"\n";

/// The 23 seeds of ADR 0966 D5.
fn seeds() -> Vec<Seed> {
    let rot = "the pre-stress of a rotating part";
    let hm = "the load of [harmonic] is M phi_mode";
    let rv = "does not apply with excitation = base";
    let blk = "a block has one formulation";
    let ts = "runs only on [time_stepping]";
    let cy = "requires [cyclic_modal]";
    let bx = "applies to the box generator only";
    let hx = "upgrades a hex8 box";
    vec![
        sd("ld_rotating", &["load", "rotating"], true, &["loads.p"], rot),
        sd("ld_rotating", &["load"], false, &["loads.p"], rot),
        sd(
            "ld_rotating",
            &["load", "buckling", "rotating"],
            false,
            &["loads.p"],
            rot,
        ),
        sd("ld_harmonic_mode", &["load", "harmonic_mode"], true, &["loads.p"], hm),
        sd("ld_harmonic_mode", &["load", "harmonic"], false, &["loads.p"], hm),
        sd("ld_random_base", &["load", "rv_base"], true, &["loads"], rv),
        sd("ld_random_base", &["load", "random_vibration"], false, &["loads"], rv),
        sd(
            "ld_random_base",
            &["load", "rv_base", "time_stepping"],
            false,
            &["loads"],
            rv,
        ),
        sd(
            "hy_bbar",
            &["bbar", "nl_incompatible"],
            true,
            &["nonlinear.formulation"],
            blk,
        ),
        sd(
            "hy_bbar",
            &["bbar", "nonlinear"],
            false,
            &["nonlinear.formulation"],
            blk,
        ),
        sd(
            "hy_bbar",
            &["hyper", "nl_incompatible"],
            false,
            &["nonlinear.formulation"],
            blk,
        ),
        sd("vm_time_stepping", &["visco"], true, &["viscoelastic_materials.v"], ts),
        sd(
            "vm_time_stepping",
            &["visco", "time_stepping"],
            false,
            &["viscoelastic_materials.v"],
            ts,
        ),
        sd("cm_time_stepping", &["creep"], true, &["creep_materials.c"], ts),
        sd(
            "cm_time_stepping",
            &["creep", "time_stepping"],
            false,
            &["creep_materials.c"],
            ts,
        ),
        sd("cc_modal", &["cyclic"], true, &["cyclic"], cy),
        sd("cc_modal", &["cyclic", "cyclic_modal"], false, &["cyclic"], cy),
        sdm("mm_box_only", FILE, &["map"], true, &["mesh_map"], bx),
        sdm("mm_box_only", BLADE, &["map"], true, &["mesh_map"], bx),
        sd("mm_box_only", &["map"], false, &["mesh_map"], bx),
        sdm("mm_hex20", TET4, &["map_hex20"], true, &["mesh_map.hex20"], hx),
        sd("mm_hex20", &["map_hex20"], false, &["mesh_map.hex20"], hx),
        sdm(
            "mm_hex20",
            &format!("{FILE}{TET4}"),
            &["map_hex20"],
            false,
            &["mesh_map.hex20"],
            hx,
        ),
    ]
}

/// The registered ids of ADR 0966 D2, with the function that enforces each.
const REGISTERED: [(&str, &str); 9] = [
    ("ld_rotating", "intermediate_errors"),
    ("ld_harmonic_mode", "dynamic_errors"),
    ("ld_random_base", "part2_errors"),
    ("hy_bbar", "nonlinear_errors"),
    ("vm_time_stepping", "part2_errors"),
    ("cm_time_stepping", "part2_errors"),
    ("cc_modal", "dynamic_errors"),
    ("mm_box_only", "dynamic_errors"),
    ("mm_hex20", "dynamic_errors"),
];

/// The feature and the condition (with its kind) of an id.
fn condition<'a>(reg: &'a FeatureRegistry, id: &str) -> Option<(&'a Feature, &'static str, &'a Condition)> {
    for f in &reg.features {
        for (kind, list) in [("requires", &f.requires), ("conflicts", &f.conflicts)] {
            if let Some(c) = list.iter().find(|c| c.id.as_deref() == Some(id)) {
                return Some((f, kind, c));
            }
        }
    }
    None
}

/// Whether a registry holding only this feature with only this condition reports a violation.
fn registry_fires(f: &Feature, kind: &str, c: &Condition, settings: &Value) -> bool {
    let mut one = f.clone();
    one.requires.clear();
    one.conflicts.clear();
    if kind == "requires" {
        one.requires.push(c.clone());
    } else {
        one.conflicts.push(c.clone());
    }
    let reg = FeatureRegistry {
        features: vec![one],
        not_features: Vec::new(),
    };
    !reg.violations(settings, None).is_empty()
}

/// Whether `parse_toml_in` refuses the seed's text with the seed's diagnostic, and the paths of what it returned.
fn check_refuses(s: &Seed) -> (bool, String) {
    match SolidCase::parse_toml_in(&s.text, Path::new(".")) {
        Ok(_) => (false, "accepted".into()),
        Err(d) => {
            let hit = d
                .iter()
                .any(|x| s.paths.contains(&x.path) && x.message.contains(&s.fragment));
            let paths: Vec<&str> = d.iter().map(|x| x.path.as_str()).collect();
            (hit, paths.join(","))
        }
    }
}

/// Whether the registry and the check agree on a seed as the seed expects, with the detail.
fn compare(reg: &FeatureRegistry, s: &Seed) -> (bool, String) {
    let Some((f, kind, c)) = condition(reg, &s.id) else {
        return (false, format!("{}: not in the registry", s.id));
    };
    let settings = match solid_settings(&s.text) {
        Ok(v) => v,
        Err(e) => return (false, e),
    };
    let on = FeatureRegistry::is_on(f, &settings);
    let reg_fires = on && registry_fires(f, kind, c, &settings);
    let (refuses, got) = check_refuses(s);
    let ok = on && reg_fires == refuses && refuses == s.violating;
    let name = if s.violating { "violating" } else { "holding" };
    (
        ok,
        format!(
            "{name}: on {on}, registry {reg_fires}, check {refuses} [{got}]{}",
            if ok { "" } else { " DIFFER" }
        ),
    )
}

#[test]
fn z1_group_entries_and_conditions() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let mut problems = Vec::new();
    for f in &g {
        if f.checked_by.is_empty() {
            problems.push(format!("{}: no checked_by", f.name));
        }
        if f.switch.path.is_empty() {
            problems.push(format!("{}: no switch", f.name));
        }
        if f.name.contains("shell") || f.settings.iter().any(|s| s.contains("shell")) {
            problems.push(format!("{}: a shell section (F-1040's)", f.name));
        }
        for c in f.requires.iter().chain(&f.conflicts) {
            if c.id.is_some() && !c.enforced_by.starts_with("solid_case.rs::") {
                problems.push(format!(
                    "{}: {} is not a function of solid_case.rs",
                    f.name, c.enforced_by
                ));
            }
        }
    }
    let raw: Value = serde_json::from_str(BUILTIN_REGISTRY).expect("registry JSON");
    let listed: Vec<String> = raw[LIST]
        .as_array()
        .map(|l| l.iter().filter_map(|c| c["id"].as_str().map(String::from)).collect())
        .unwrap_or_default();
    let listed_set: BTreeSet<String> = listed.iter().cloned().collect();
    let registered: BTreeSet<String> = REGISTERED.iter().map(|(i, _)| i.to_string()).collect();
    for i in listed_set.symmetric_difference(&registered) {
        problems.push(format!("condition {i} is not both listed and registered"));
    }
    let merged: BTreeSet<String> = g
        .iter()
        .flat_map(|f| f.requires.iter().chain(&f.conflicts))
        .filter_map(|c| c.id.clone())
        .collect();
    for i in &listed_set {
        if !merged.contains(i) {
            problems.push(format!("condition {i} is not merged into a feature of the group"));
        }
    }
    for (id, func) in REGISTERED {
        if let Some((_, _, c)) = condition(&reg, id) {
            if c.enforced_by != format!("solid_case.rs::{func}") {
                problems.push(format!(
                    "condition {id}: enforced by {}, registered {func}",
                    c.enforced_by
                ));
            }
        }
    }
    let seeded: BTreeSet<String> = seeds().iter().map(|s| s.id.clone()).collect();
    for i in registered.symmetric_difference(&seeded) {
        problems.push(format!("condition {i} is not both registered and seeded"));
    }
    problems.extend(reg.schema_problems());
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("Z1 problem: {p}");
    }
    let ok = g.len() == 13 && listed.len() == 9 && registered.len() == 9 && problems.is_empty();
    println!(
        "Z1: {} group features (limit 13), {} conditions listed (limit 9), problems {} (limit 0): {}",
        g.len(),
        listed.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn z2_registry_fires_exactly_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let all = seeds();
    let mut agree = 0;
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    for s in &all {
        let (ok, detail) = compare(&reg, s);
        agree += usize::from(ok);
        *per.entry(s.id.clone()).or_default() += 1;
        println!("Z2 {}: {}", s.id, detail);
    }
    let total = all.len();
    let ok = agree == total && total == 23 && per.len() == 9 && per.values().all(|n| *n >= 2);
    println!(
        "Z2: {agree} of {total} seeds agree over {} conditions (limit 23 of 23, at least 2 per condition): {}",
        per.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "runs" && name != "target" {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") {
            out.push(p);
        }
    }
}

/// The solid inventory of ADR 0965 D5: (path, text).
fn solid_files() -> Vec<(PathBuf, String)> {
    let r = repo_root();
    let mut files = Vec::new();
    for d in ["bench", "cases", "example-projects"] {
        walk(&r.join(d), &mut files);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests"), &mut files);
    }
    // ADR 1113: F-1116 (ADR 1078) keeps its seeded, deliberately invalid solid cases in this folder; they are not
    // solid case files of the repository, so the sweep leaves the folder out by name.
    files.retain(|p| {
        !p.components()
            .any(|c| c.as_os_str() == "validate_case_feature_rules_f1116")
    });
    let opens = [
        "[materials.",
        "[orthotropic_materials.",
        "[viscoelastic_materials.",
        "[creep_materials.",
    ];
    files
        .into_iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(&p).ok()?;
            text.lines()
                .any(|l| opens.iter().any(|o| l.trim_start().starts_with(o)))
                .then_some((p, text))
        })
        .collect()
}

fn rel(p: &Path) -> String {
    let root = repo_root();
    p.strip_prefix(&root).unwrap_or(p).display().to_string()
}

#[test]
fn z3_features_at_their_default_in_the_solid_files() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let files = solid_files();
    let settings: Vec<Value> = files.iter().filter_map(|(_, t)| solid_settings(t).ok()).collect();
    let mut met = 0;
    for f in &g {
        let n = settings.iter().filter(|s| !FeatureRegistry::is_on(f, s)).count();
        met += usize::from(n >= 1);
        println!(
            "Z3a {}: at its default in {n} of {} solid case files (on in {})",
            f.name,
            settings.len(),
            settings.len() - n
        );
    }
    let ok = met == 13 && g.len() == 13 && settings.len() == files.len();
    println!(
        "Z3a: {met} of {} features at their default in at least one of {} files (limit 13 of 13): {}",
        g.len(),
        files.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn z3c_solid_files_accepted_and_no_violation() {
    let reg = FeatureRegistry::builtin();
    let only = FeatureRegistry {
        features: group(&reg).into_iter().cloned().collect(),
        not_features: Vec::new(),
    };
    let files = solid_files();
    let (mut accepted, mut violations) = (0usize, 0usize);
    for (p, text) in &files {
        let dir = p.parent().unwrap_or(Path::new(".")).to_path_buf();
        let verdict_of = match SolidCase::parse_toml_in(text, &dir) {
            Ok(_) => {
                accepted += 1;
                "accepted".to_string()
            }
            Err(d) => format!(
                "REFUSED: {}",
                d.iter()
                    .map(|x| format!("{}: {}", x.path, x.message))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        };
        let v = match solid_settings(text) {
            Ok(s) => only.violations(&s, None),
            Err(e) => panic!("{}: {e}", rel(p)),
        };
        violations += v.len();
        let on: Vec<&str> = only
            .features
            .iter()
            .filter(|f| solid_settings(text).is_ok_and(|s| FeatureRegistry::is_on(f, &s)))
            .map(|f| f.name.as_str())
            .collect();
        println!(
            "Z3c {}: {verdict_of}; on {on:?}; violations {}{}",
            rel(p),
            v.len(),
            v.iter()
                .map(|x| format!(" {} {} {}", x.feature, x.kind, x.enforced_by))
                .collect::<String>()
        );
    }
    let ok = files.len() >= 38 && accepted == files.len() && violations == 0;
    println!(
        "Z3c: {} solid case files (limit at least 38), {accepted} accepted (limit all), {violations} violations (limit 0): {}",
        files.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn walk_value<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut v = v;
    for s in path.split('.') {
        v = v.get(s)?;
    }
    Some(v)
}

const PROBE: &str = "f1113_probe";

/// The probe of ADR 0966 D4: the keys of the entry `f1113_probe` for an `empty` switch, the table for an `absent` one.
fn probe(f: &Feature) -> Value {
    let entry = |keys: Value| json!({ PROBE: keys });
    match f.name.as_str() {
        "elastic_material" => entry(json!({"kind": "elastic"})),
        "hyperelastic_material" => entry(json!({"kind": "hyperelastic"})),
        "orthotropic_materials" | "viscoelastic_materials" | "creep_materials" | "solid_properties" => {
            entry(json!({"element_set": "all"}))
        }
        "constraints" | "loads" | "rigid_sets" | "supports" | "linear_constraints" => entry(json!({"set": "probe"})),
        "cyclic" => json!({"sectors": 4}),
        "mesh_map" => json!({"kind": "rotate_z"}),
        other => panic!("no probe for {other}"),
    }
}

fn entries(settings: &Value, path: &str) -> usize {
    walk_value(settings, path)
        .and_then(Value::as_object)
        .map_or(0, |o| o.len())
}

type SetFn<'a> = &'a dyn Fn(&str, &Feature, &Value) -> Option<String>;
type RestoreFn<'a> = &'a dyn Fn(&str, &str, &Feature) -> Option<String>;

/// The on edit of a switch form: `table_switch_set` for `absent`, `switch_set` otherwise.
fn set_any(text: &str, f: &Feature, v: &Value) -> Option<String> {
    if f.switch.off == Off::Absent {
        table_switch_set(text, f, v)
    } else {
        switch_set(text, f, v)
    }
}

/// The restore of a switch form: `table_switch_restore` for `absent`, `switch_restore` otherwise.
fn restore_any(text: &str, original: &str, f: &Feature) -> Option<String> {
    if f.switch.off == Off::Absent {
        table_switch_restore(text, original, f)
    } else {
        switch_restore(text, original, f)
    }
}

/// One round trip of ADR 0966 D4 on a TOML case text: the probe set, the toggle comparison, then the restore.
fn round_trip(text: &str, f: &Feature, set: SetFn, restore: RestoreFn) -> Result<(), String> {
    let before = solid_settings(text)?;
    let pr = probe(f);
    let middle = set(text, f, &pr).ok_or("on edit not placed")?;
    let mid = solid_settings(&middle).map_err(|e| format!("middle text {e}"))?;
    let path = &f.switch.path;
    let toggled = FeatureRegistry::is_on(f, &mid)
        && match f.switch.off {
            Off::Empty => {
                walk_value(&mid, &format!("{path}.{PROBE}")).is_some()
                    && entries(&mid, path) == entries(&before, path) + 1
            }
            _ => walk_value(&mid, path) == Some(&pr),
        };
    if !toggled {
        return Err("not toggled: the middle text does not hold the probe turned on".into());
    }
    let last = restore(&middle, text, f).ok_or("restore not placed")?;
    if last != text {
        return Err("not byte-equal to the original".into());
    }
    Ok(())
}

#[test]
fn z4_on_and_off_restores_the_case_text() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let files = solid_files();
    let (mut done, mut failed, mut skipped) = (0usize, 0usize, 0usize);
    let mut per_feature = vec![0usize; g.len()];
    for (path, text) in &files {
        let before = solid_settings(text).unwrap_or_else(|e| panic!("{}: {e}", rel(path)));
        for (k, f) in g.iter().enumerate() {
            if f.switch.off != Off::Empty && FeatureRegistry::is_on(f, &before) {
                skipped += 1;
                continue;
            }
            match round_trip(text, f, &set_any, &restore_any) {
                Ok(()) => {
                    done += 1;
                    per_feature[k] += 1;
                }
                Err(why) => {
                    failed += 1;
                    println!("Z4 failure: {}, {}: {why}", rel(path), f.name);
                }
            }
        }
    }
    for (k, f) in g.iter().enumerate() {
        println!("Z4 {}: {} round trips", f.name, per_feature[k]);
    }
    let ok = failed == 0 && per_feature.iter().all(|n| *n >= 1) && g.len() == 13;
    println!(
        "Z4: {} solid case files, {done} round trips byte-equal, {skipped} pairs with the feature already on (not tried), \
         {failed} failures (limit 0, at least 1 per feature): {}",
        files.len(),
        verdict(ok)
    );
    assert!(ok);
}

/// The node set of the whole box that the seeds of D6 add, a node set of no other kind.
const PICKED: &str = "[node_sets.picked]\nbox_min = [0.0, 0.0, 0.0]\nbox_max = [1.0, 1.0, 1.0]\n";

/// The variants of D6 of an attachment (feature, attachment path): (label, the attachment's path with its entry, the
/// snippet with `{S}` for the set's name).
fn variants(feature: &str, path: &str) -> Vec<(&'static str, &'static str, String)> {
    let ts = snippet("time_stepping");
    let cm = snippet("cyclic_modal");
    let v = |label: &'static str, at: &'static str, s: String| (label, at, s);
    match (feature, path) {
        ("elastic_material", "materials.{name}.element_set") => vec![v(
            "elastic",
            "materials.m.element_set",
            "[materials.m]\nkind = \"elastic\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nelement_set = \"{S}\"\n"
                .into(),
        )],
        ("hyperelastic_material", "materials.{name}.element_set") => vec![v(
            "hyperelastic",
            "materials.m.element_set",
            "[materials.m]\nkind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e8\nelement_set = \"{S}\"\n".into(),
        )],
        ("orthotropic_materials", "orthotropic_materials.{name}.element_set") => vec![v(
            "orthotropic",
            "orthotropic_materials.o.element_set",
            "[orthotropic_materials.o]\nelement_set = \"{S}\"\nyoungs_moduli = [1.0e11, 1.0e10, 1.0e10]\n\
             poisson_ratios = [0.3, 0.3, 0.3]\nshear_moduli = [5.0e9, 5.0e9, 5.0e9]\n"
                .into(),
        )],
        ("viscoelastic_materials", "viscoelastic_materials.{name}.element_set") => vec![v(
            "viscoelastic",
            "viscoelastic_materials.v.element_set",
            format!("{}element_set = \"{{S}}\"\n\n{ts}", snippet("visco")),
        )],
        ("creep_materials", "creep_materials.{name}.element_set") => vec![v(
            "creep",
            "creep_materials.c.element_set",
            format!("{}element_set = \"{{S}}\"\n\n{ts}", snippet("creep")),
        )],
        ("constraints", "constraints.{name}.set") => vec![v(
            "displacement",
            "constraints.c.set",
            "[constraints.c]\nset = \"{S}\"\ncomponents = [\"x\"]\n".into(),
        )],
        ("loads", "loads.{name}.set") => vec![
            v(
                "traction",
                "loads.p.set",
                "[loads.p]\nkind = \"traction\"\nset = \"{S}\"\ntraction = [1.0, 0.0, 0.0]\n".into(),
            ),
            v(
                "pressure",
                "loads.p.set",
                "[loads.p]\nkind = \"pressure\"\nset = \"{S}\"\npressure = 1.0\n".into(),
            ),
            v(
                "nodal_force",
                "loads.p.set",
                "[loads.p]\nkind = \"nodal_force\"\nset = \"{S}\"\nforce = [1.0, 0.0, 0.0]\n".into(),
            ),
        ],
        ("rigid_sets", "rigid_sets.{name}.set") => vec![v(
            "rigid",
            "rigid_sets.r.set",
            "[rigid_sets.r]\nset = \"{S}\"\nreference = [0.0, 0.0, 0.0]\n".into(),
        )],
        ("rigid_sets", "rigid_sets.{name}.element_set") => vec![v(
            "rigid region",
            "rigid_sets.r.element_set",
            "[rigid_sets.r]\nelement_set = \"{S}\"\nreference = [0.0, 0.0, 0.0]\n".into(),
        )],
        ("supports", "supports.{name}.set") => vec![
            v(
                "spring",
                "supports.s.set",
                "[supports.s]\nkind = \"spring\"\nset = \"{S}\"\ncomponent = \"x\"\nstiffness = 1.0e6\n".into(),
            ),
            v(
                "foundation",
                "supports.s.set",
                "[supports.s]\nkind = \"foundation\"\nset = \"{S}\"\nstiffness = 1.0e6\n".into(),
            ),
        ],
        ("linear_constraints", "linear_constraints.{name}.set") => vec![v(
            "linear",
            "linear_constraints.l.set",
            "[linear_constraints.l]\nset = \"{S}\"\ndirection = [1.0, 0.0, 0.0]\n".into(),
        )],
        ("solid_properties", "properties.{name}.element_set") => vec![v(
            "property",
            "properties.q.element_set",
            "[properties.q]\nelement_set = \"{S}\"\n".into(),
        )],
        ("cyclic", "cyclic.low") => vec![v(
            "low",
            "cyclic.low",
            format!("[cyclic]\nsectors = 4\nlow = \"{{S}}\"\n\n{cm}"),
        )],
        ("cyclic", "cyclic.high") => vec![v(
            "high",
            "cyclic.high",
            format!("[cyclic]\nsectors = 4\nhigh = \"{{S}}\"\n\n{cm}"),
        )],
        _ => Vec::new(),
    }
}

/// A set of this kind on the box.
fn existing(kind: &str) -> &'static str {
    match kind {
        "node_set" => "picked",
        "surface_set" => "xmax",
        _ => "all",
    }
}

/// The diagnostics `build` gives at `at` (none when it builds), or why the text is not built.
fn build_diags(text: &str, at: &str) -> Result<Vec<String>, String> {
    let case = SolidCase::parse_toml_in(text, Path::new(".")).map_err(|d| {
        format!(
            "not accepted: {}",
            d.iter()
                .map(|x| format!("{}: {}", x.path, x.message))
                .collect::<Vec<_>>()
                .join("; ")
        )
    })?;
    Ok(match case.build() {
        Ok(_) => Vec::new(),
        Err(d) => d.into_iter().filter(|x| x.path == at).map(|x| x.message).collect(),
    })
}

/// The region kind a "does not exist" message names.
fn kind_named(message: &str) -> Option<&'static str> {
    if !message.contains("'nosuch' does not exist") {
        return None;
    }
    [
        ("node set '", "node_set"),
        ("surface set '", "surface_set"),
        ("element set '", "element_set"),
    ]
    .into_iter()
    .find(|(w, _)| message.starts_with(w))
    .map(|(_, k)| k)
}

/// One attachment's result of D6: (its label, builds as stated, builds made, the kinds the code named, equal to the
/// registered kinds).
struct Attached {
    label: String,
    stated: usize,
    builds: usize,
    named: BTreeSet<String>,
    equal: bool,
}

/// The builds of D6 for every attachment of the group's features named in `only` (all when empty).
fn attachment_kinds(reg: &FeatureRegistry, only: &[&str]) -> Vec<Attached> {
    let mut out = Vec::new();
    for f in group(reg) {
        if !only.is_empty() && !only.contains(&f.name.as_str()) {
            continue;
        }
        for a in &f.attachments {
            let label = format!("{} {}", f.name, a.path);
            let vs = variants(&f.name, &a.path);
            let (mut stated, mut builds) = (0usize, 0usize);
            let mut named = BTreeSet::new();
            for (vl, at, s) in &vs {
                let text_for = |set: &str| format!("{}\n{PICKED}\n{}", BASE, s.replace("{S}", set));
                builds += 1;
                let missing = build_diags(&text_for("nosuch"), at);
                let kind = match &missing {
                    Ok(d) => d.iter().find_map(|m| kind_named(m)),
                    Err(_) => None,
                };
                let in_registered = kind.is_some_and(|k| a.kinds.iter().any(|r| r == k));
                stated += usize::from(in_registered);
                println!(
                    "Z5 {label} ({vl}) nosuch: {missing:?}: kind {kind:?}, registered {:?}",
                    a.kinds
                );
                builds += 1;
                if let Some(k) = kind {
                    named.insert(k.to_string());
                    let present = build_diags(&text_for(existing(k)), at);
                    let clean = present
                        .as_ref()
                        .is_ok_and(|d| !d.iter().any(|m| m.contains("does not exist")));
                    stated += usize::from(clean);
                    println!("Z5 {label} ({vl}) {}: {present:?}", existing(k));
                } else {
                    println!("Z5 {label} ({vl}): no kind named, the present build not made");
                }
            }
            let registered: BTreeSet<String> = a.kinds.iter().cloned().collect();
            let equal = !vs.is_empty() && named == registered;
            out.push(Attached {
                label,
                stated,
                builds,
                named,
                equal,
            });
        }
    }
    out
}

#[test]
fn z5_attachments_take_the_set_kind_the_code_looks_up() {
    let reg = FeatureRegistry::builtin();
    let res = attachment_kinds(&reg, &[]);
    let (mut stated, mut builds, mut equal) = (0usize, 0usize, 0usize);
    for r in &res {
        stated += r.stated;
        builds += r.builds;
        equal += usize::from(r.equal);
        println!(
            "Z5 {}: {} of {} builds as stated, the code's kinds {:?}: {}",
            r.label,
            r.stated,
            r.builds,
            r.named,
            if r.equal { "equal" } else { "NOT EQUAL" }
        );
    }
    let ok = stated == 34 && builds == 34 && res.len() == 14 && equal == 14;
    println!(
        "Z5: {stated} of {builds} builds as stated (limit 34 of 34), {equal} of {} attachments equal (limit 14 of 14): {}",
        res.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn edited(from: &str, to: &str) -> String {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    BUILTIN_REGISTRY.replace(from, to)
}

#[test]
fn n1_wrong_inputs_are_refused() {
    let mut results: Vec<(&str, bool, String)> = Vec::new();
    let ld: Vec<Seed> = seeds().into_iter().filter(|s| s.id == "ld_rotating").collect();
    let r = FeatureRegistry::parse(&edited(
        r#""id": "ld_rotating", "feature": "loads", "kind": "conflicts""#,
        r#""id": "ld_rotating", "feature": "loads", "kind": "requires""#,
    ))
    .expect("parses");
    let base = FeatureRegistry::builtin();
    let n0 = ld.iter().filter(|s| compare(&base, s).0).count();
    let n = ld.iter().filter(|s| compare(&r, s).0).count();
    println!(
        "N1m baseline: ld_rotating on the built-in registry, {n0} of {} seeds agree",
        ld.len()
    );
    results.push((
        "a ld_rotating as a requirement",
        n == 0 && ld.len() == 3,
        format!("{n} of {} agree", ld.len()),
    ));

    for (name, from, to, needle) in [
        (
            "b feature of group F-1112",
            r#""id": "cc_modal", "feature": "cyclic""#,
            r#""id": "cc_modal", "feature": "buckling""#,
            "is of group F-1112",
        ),
        (
            "c id of conditions_f1112",
            r#""id": "cc_modal""#,
            r#""id": "rt_loads""#,
            "duplicate id rt_loads",
        ),
        (
            "d unknown key",
            r#""id": "cc_modal", "feature""#,
            r#""id": "cc_modal", "colour": 1, "feature""#,
            "colour",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e.clone()));
    }

    let cyclic = base.feature("cyclic").expect("cyclic");
    let same = |t: &str, _: &Feature, _: &Value| Some(t.to_string());
    let e = round_trip(BASE, cyclic, &same, &restore_any).err().unwrap_or_default();
    results.push(("e on edit that changes nothing", e.contains("not toggled"), e.clone()));
    let keep = |t: &str, _: &str, _: &Feature| Some(t.to_string());
    let e = round_trip(BASE, cyclic, &set_any, &keep).err().unwrap_or_default();
    results.push((
        "f restore that keeps the probe",
        e.contains("not byte-equal"),
        e.clone(),
    ));

    let split = text_with("", &["split_campbell", "cyclic"]);
    let accepted = SolidCase::parse_toml_in(&split, Path::new("."));
    let fires = match (condition(&base, "cc_modal"), solid_settings(&split)) {
        (Some((f, kind, c)), Ok(s)) => FeatureRegistry::is_on(f, &s) && registry_fires(f, kind, c, &s),
        _ => false,
    };
    let detail = match &accepted {
        Ok(_) => format!("accepted, cc_modal fires {fires}"),
        Err(d) => format!(
            "refused ({}), cc_modal fires {fires}",
            d.iter()
                .map(|x| format!("{}: {}", x.path, x.message))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    };
    results.push((
        "g split Campbell: accepted and cc_modal fires (the known over-report)",
        accepted.is_ok() && fires,
        detail,
    ));

    let mut wrong = FeatureRegistry::builtin();
    if let Some(f) = wrong.features.iter_mut().find(|f| f.name == "constraints") {
        f.attachments[0].kinds = vec!["surface_set".to_string()];
    }
    let res = attachment_kinds(&wrong, &["constraints"]);
    let unequal = res.len() == 1 && !res[0].equal;
    results.push((
        "h constraints.{name}.set as a surface set",
        unequal,
        res.iter()
            .map(|r| format!("{}: kinds named {:?}, equal {}", r.label, r.named, r.equal))
            .collect::<Vec<_>>()
            .join("; "),
    ));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1m {name}: {} ({msg})",
            if *ok { "as stated" } else { "NOT AS STATED" }
        );
    }
    let ok = n == 8 && results.len() == 8;
    println!(
        "N1m: {n} of {} as stated (limit 8 of 8): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
