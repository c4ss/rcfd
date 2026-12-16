//! ADR 0965, F-1112: the solid analyses in the feature registry (group 4). Their requirements and conflicts, taken from the
//! checks the solid case makes today (the one-analysis-per-case rule and the tables refused together among them), against
//! those checks on seeded solid case texts (Z2); the solid case files of the repository at each feature's default (Z3a),
//! accepted with no violation (Z3c); each feature turned on and off in each solid case file (Z4); negative controls (N1s).
//! Helpers copied from `feature_registry_f1110.rs` (ADR 0963), which stays as it is. Each test prints its numbers and
//! `met` or `MISSED` before its one assertion.

use rcfd_api::features::{
    solid_settings, switch_restore, switch_set, table_switch_restore, table_switch_set, Condition, Feature,
    FeatureRegistry, Off, BUILTIN_REGISTRY,
};
use rcfd_api::solid_case::SolidCase;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const GROUP: &str = "F-1112";
const LIST: &str = "conditions_f1112";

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

const I: [&str; 3] = ["buckling", "prestressed_modal", "rotating"];
const D: [&str; 3] = ["cyclic_modal", "harmonic", "transient"];
const P: [&str; 3] = ["time_stepping", "fatigue", "random_vibration"];
/// `ALL_ANALYSES` of `solid_case.rs`.
const ALL: [&str; 11] = [
    "buckling",
    "prestressed_modal",
    "rotating",
    "cyclic_modal",
    "harmonic",
    "transient",
    "nonlinear",
    "direct_harmonic",
    "time_stepping",
    "fatigue",
    "random_vibration",
];

fn prefix(table: &str) -> &'static str {
    match table {
        "buckling" => "bk",
        "prestressed_modal" => "pm",
        "rotating" => "rt",
        "cyclic_modal" => "cy",
        "harmonic" => "hm",
        "transient" => "tr",
        "nonlinear" => "nl",
        "direct_harmonic" => "dh",
        "time_stepping" => "ts",
        "fatigue" => "fa",
        "random_vibration" => "rv",
        other => panic!("no prefix for {other}"),
    }
}

const BASE: &str = "title = \"f1112\"\n\n[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n\n\
                    [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7800.0\n";

/// The TOML text of a snippet of ADR 0965 D5.
fn snippet(key: &str) -> &'static str {
    match key {
        "buckling" => "[buckling]\nfactors = 2\n",
        "prestressed_modal" => "[prestressed_modal]\nmodes = 2\n",
        "rotating" => "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 10.0]\n",
        "cyclic_modal" => "[cyclic_modal]\nharmonics = [0]\n",
        "harmonic" => "[harmonic]\nfrequencies = [1.0]\n",
        "transient" => "[transient]\ntime_step = 0.1\nsteps = 1\n",
        "nonlinear" => "[nonlinear]\nsteps = 1\n",
        "direct_harmonic" => "[direct_harmonic]\nfrequencies = [1.0]\n",
        "time_stepping" => "[time_stepping]\ntime_step = 1.0\nsteps = 1\n",
        "fatigue" => "[fatigue]\nfrequency = 1.0\n",
        "random_vibration" => "[random_vibration]\ndamping_ratio = 0.02\n",
        "radiated_sound" => "[radiated_sound]\nset = \"xmax\"\ndensity = 1.2\nsound_speed = 340.0\n",
        "reduction" => "[reduction]\ninterface = \"xmin\"\n",
        "superelements" => "[superelements.p]\nfile = \"p.cms\"\nset = \"xmin\"\n",
        "modal" => "[analysis]\ntype = \"modal\"\n",
        "analysis" => "[analysis]\ntype = \"static\"\n",
        "solver" => "[solver]\nmethod = \"direct\"\n",
        "solver_cg" => "[solver]\nmethod = \"cg\"\n",
        "vtu" => "[output]\nvtu = \"r.vtu\"\n",
        "load" => "[loads.p]\nkind = \"pressure\"\nset = \"xmax\"\npressure = 1.0\n",
        "cyclic" => "[cyclic]\nsectors = 4\n",
        "harmonic_mode" => "[harmonic]\nfrequencies = [1.0]\nload = \"mode\"\n",
        "rv_base" => "[random_vibration]\ndamping_ratio = 0.02\nexcitation = \"base\"\ndirection = [0.0, 0.0, 1.0]\n",
        "nl_incompatible" => "[nonlinear]\nsteps = 1\nformulation = \"incompatible\"\n",
        "bbar" => "[materials.gum]\nkind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e8\nformulation = \"bbar\"\n",
        other => panic!("no snippet {other}"),
    }
}

fn text_of(keys: &[&str]) -> String {
    let mut t = BASE.to_string();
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

fn sd(id: &str, keys: &[&str], violating: bool, paths: &[&str], fragment: &str) -> Seed {
    Seed {
        id: id.to_string(),
        text: text_of(keys),
        violating,
        paths: paths.iter().map(|p| p.to_string()).collect(),
        fragment: fragment.to_string(),
    }
}

/// The conditions of the one-analysis-per-case rule (ADR 0965 D2): id, feature table, partner tables.
fn one_conditions() -> Vec<(String, &'static str, Vec<&'static str>)> {
    let but = |s: &[&'static str], f: &str| s.iter().copied().filter(|x| *x != f).collect::<Vec<_>>();
    let mut v = Vec::new();
    for f in I {
        let p = prefix(f);
        v.push((format!("{p}_one_intermediate"), f, but(&I, f)));
        v.push((format!("{p}_one_dynamic"), f, D.to_vec()));
        v.push((format!("{p}_one_nonlinear"), f, vec!["nonlinear"]));
        v.push((format!("{p}_one_advanced"), f, vec!["direct_harmonic"]));
        v.push((format!("{p}_one_part2"), f, P.to_vec()));
    }
    for f in D {
        let p = prefix(f);
        let mut partners = I.to_vec();
        partners.extend(but(&D, f));
        partners.push("nonlinear");
        v.push((format!("{p}_one_dynamic"), f, partners));
        v.push((format!("{p}_one_advanced"), f, vec!["direct_harmonic"]));
        v.push((format!("{p}_one_part2"), f, P.to_vec()));
    }
    v.push(("nl_one_nonlinear".into(), "nonlinear", I.to_vec()));
    v.push(("nl_one_dynamic".into(), "nonlinear", D.to_vec()));
    v.push(("nl_one_advanced".into(), "nonlinear", vec!["direct_harmonic"]));
    v.push(("nl_one_part2".into(), "nonlinear", P.to_vec()));
    let mut dh = I.to_vec();
    dh.extend(D);
    dh.push("nonlinear");
    v.push(("dh_one_advanced".into(), "direct_harmonic", dh));
    v.push(("dh_one_part2".into(), "direct_harmonic", P.to_vec()));
    for f in P {
        v.push((format!("{}_one_part2", prefix(f)), f, but(&ALL, f)));
    }
    v
}

/// The 312 seeds of ADR 0965 D5.
fn seeds() -> Vec<Seed> {
    let mut v = Vec::new();
    let one = "one analysis per case";
    for (id, f, partners) in one_conditions() {
        for p in &partners {
            v.push(sd(&id, &[f, p], true, &[f, p], one));
        }
        v.push(sd(&id, &[f], false, &[f], one));
    }
    let nl_frag = "does not apply with [nonlinear]";
    for f in ALL {
        let p = prefix(f);
        let id = format!("{p}_analysis");
        let frag = if f == "nonlinear" {
            nl_frag.to_string()
        } else {
            format!("does not apply: the analysis is [{f}]")
        };
        v.push(sd(&id, &[f, "analysis"], true, &["analysis"], &frag));
        v.push(sd(&id, &[f], false, &["analysis"], &frag));
        if D.contains(&f) {
            v.push(sd(&id, &[f, "analysis", "buckling"], false, &["analysis"], &frag));
        }
        let id = format!("{p}_reduction");
        if f == "nonlinear" {
            v.push(sd(&id, &[f, "reduction"], true, &["reduction"], nl_frag));
            v.push(sd(&id, &[f], false, &["reduction"], nl_frag));
        } else {
            let frag = "does not apply with [reduction]";
            v.push(sd(&id, &[f, "reduction"], true, &[f], frag));
            v.push(sd(&id, &[f], false, &[f], frag));
        }
        let id = format!("{p}_superelements");
        if f == "nonlinear" {
            v.push(sd(&id, &[f, "superelements"], true, &["superelements"], nl_frag));
            v.push(sd(&id, &[f], false, &["superelements"], nl_frag));
        } else {
            let frag = "does not apply with [superelements.<name>]";
            v.push(sd(&id, &[f, "superelements"], true, &[f], frag));
            v.push(sd(&id, &[f], false, &[f], frag));
        }
    }
    // modal
    let st = "applies to type = static";
    v.push(sd("md_solver", &["modal", "solver_cg"], true, &["solver.method"], st));
    v.push(sd("md_solver", &["modal"], false, &["solver.method"], st));
    let red = "does not apply to a reduction";
    v.push(sd("md_reduction", &["modal", "reduction"], true, &["analysis"], red));
    v.push(sd("md_reduction", &["modal"], false, &["analysis"], red));
    for (id, set) in [
        ("md_intermediate", I.to_vec()),
        ("md_dynamic", D.to_vec()),
        ("md_part2", P.to_vec()),
    ] {
        for p in &set {
            let frag = format!("does not apply: the analysis is [{p}]");
            v.push(sd(id, &["modal", p], true, &["analysis"], &frag));
        }
        let frag = format!("does not apply: the analysis is [{}]", set[0]);
        v.push(sd(id, &["modal"], false, &["analysis"], &frag));
    }
    v.push(sd(
        "md_dynamic",
        &["modal", "cyclic_modal", "buckling"],
        false,
        &["analysis"],
        "does not apply: the analysis is [cyclic_modal]",
    ));
    v.push(sd(
        "md_nonlinear",
        &["modal", "nonlinear"],
        true,
        &["analysis"],
        nl_frag,
    ));
    v.push(sd("md_nonlinear", &["modal"], false, &["analysis"], nl_frag));
    let dh = "does not apply: the analysis is [direct_harmonic]";
    v.push(sd(
        "md_advanced",
        &["modal", "direct_harmonic"],
        true,
        &["analysis"],
        dh,
    ));
    v.push(sd("md_advanced", &["modal"], false, &["analysis"], dh));
    // reduction
    let r = "reduction";
    for (id, other, path) in [
        ("rd_analysis", "analysis", "analysis"),
        ("rd_solver", "solver", "solver"),
        ("rd_superelements", "superelements", "superelements"),
    ] {
        v.push(sd(id, &[r, other], true, &[path], red));
        v.push(sd(id, &[r], false, &[path], red));
    }
    let novtu = "does not apply to a reduction (no .vtu";
    v.push(sd("rd_vtu", &[r, "vtu"], true, &["output.vtu"], novtu));
    v.push(sd("rd_vtu", &[r], false, &["output.vtu"], novtu));
    let wr = "does not apply with [reduction]";
    for (id, set) in [
        ("rd_intermediate", I.to_vec()),
        ("rd_dynamic", D.to_vec()),
        ("rd_advanced", vec!["direct_harmonic"]),
        ("rd_part2", P.to_vec()),
    ] {
        for p in &set {
            v.push(sd(id, &[r, p], true, &[p], wr));
        }
        v.push(sd(id, &[r], false, &[set[0]], wr));
    }
    v.push(sd("rd_nonlinear", &[r, "nonlinear"], true, &["reduction"], nl_frag));
    v.push(sd("rd_nonlinear", &[r], false, &["reduction"], nl_frag));
    // superelements
    let s = "superelements";
    v.push(sd("se_reduction", &[s, "reduction"], true, &["superelements"], red));
    v.push(sd("se_reduction", &[s], false, &["superelements"], red));
    let direct = "with superelements the static solve is direct";
    v.push(sd("se_solver", &[s, "solver_cg"], true, &["solver.method"], direct));
    v.push(sd("se_solver", &[s], false, &["solver.method"], direct));
    v.push(sd(
        "se_solver",
        &[s, "solver_cg", "reduction"],
        false,
        &["solver.method"],
        direct,
    ));
    v.push(sd(
        "se_solver",
        &[s, "solver_cg", "modal"],
        false,
        &["solver.method"],
        direct,
    ));
    let ws = "does not apply with [superelements.<name>]";
    for (id, set) in [
        ("se_intermediate", I.to_vec()),
        ("se_dynamic", D.to_vec()),
        ("se_advanced", vec!["direct_harmonic"]),
        ("se_part2", P.to_vec()),
    ] {
        for p in &set {
            v.push(sd(id, &[s, p], true, &[p], ws));
        }
        v.push(sd(id, &[s], false, &[set[0]], ws));
    }
    v.push(sd("se_nonlinear", &[s, "nonlinear"], true, &["superelements"], nl_frag));
    v.push(sd("se_nonlinear", &[s], false, &["superelements"], nl_frag));
    // the others
    let pre = "requires the pre-stress load";
    for (id, f) in [("bk_loads", "buckling"), ("pm_loads", "prestressed_modal")] {
        v.push(sd(id, &[f], true, &["loads"], pre));
        v.push(sd(id, &[f, "load"], false, &["loads"], pre));
    }
    let rot = "the pre-stress of a rotating part";
    v.push(sd("rt_loads", &["rotating", "load"], true, &["loads.p"], rot));
    v.push(sd("rt_loads", &["rotating"], false, &["loads.p"], rot));
    let rv = "does not apply to [rotating]";
    v.push(sd("rt_vtu", &["rotating", "vtu"], true, &["output.vtu"], rv));
    v.push(sd("rt_vtu", &["rotating"], false, &["output.vtu"], rv));
    let cyc = "[cyclic_modal] requires the cyclic constraint";
    v.push(sd("cy_cyclic", &["cyclic_modal"], true, &["cyclic"], cyc));
    v.push(sd("cy_cyclic", &["cyclic_modal", "cyclic"], false, &["cyclic"], cyc));
    let cv = "does not apply to [cyclic_modal]";
    v.push(sd("cy_vtu", &["cyclic_modal", "vtu"], true, &["output.vtu"], cv));
    v.push(sd("cy_vtu", &["cyclic_modal"], false, &["output.vtu"], cv));
    let hmode = "the load of [harmonic] is M phi_mode";
    v.push(sd(
        "hm_mode_loads",
        &["harmonic_mode", "load"],
        true,
        &["loads.p"],
        hmode,
    ));
    v.push(sd("hm_mode_loads", &["harmonic_mode"], false, &["loads.p"], hmode));
    v.push(sd("hm_mode_loads", &["harmonic", "load"], false, &["loads.p"], hmode));
    let hmodel = "with load = \"model\" requires";
    v.push(sd("hm_model_loads", &["harmonic"], true, &["loads"], hmodel));
    v.push(sd("hm_model_loads", &["harmonic", "load"], false, &["loads"], hmodel));
    v.push(sd("hm_model_loads", &["harmonic_mode"], false, &["loads"], hmodel));
    let dhl = "[direct_harmonic] requires at least one";
    v.push(sd("dh_loads", &["direct_harmonic"], true, &["loads"], dhl));
    v.push(sd("dh_loads", &["direct_harmonic", "load"], false, &["loads"], dhl));
    let rsd = "requires [direct_harmonic]";
    v.push(sd("rs_direct", &["radiated_sound"], true, &["radiated_sound"], rsd));
    v.push(sd(
        "rs_direct",
        &["radiated_sound", "direct_harmonic"],
        false,
        &["radiated_sound"],
        rsd,
    ));
    let base = "does not apply with excitation = base";
    v.push(sd("rv_base_loads", &["rv_base", "load"], true, &["loads"], base));
    v.push(sd("rv_base_loads", &["rv_base"], false, &["loads"], base));
    v.push(sd(
        "rv_base_loads",
        &["random_vibration", "load"],
        false,
        &["loads"],
        base,
    ));
    let force = "with excitation = force requires";
    v.push(sd("rv_force_loads", &["random_vibration"], true, &["loads"], force));
    v.push(sd(
        "rv_force_loads",
        &["random_vibration", "load"],
        false,
        &["loads"],
        force,
    ));
    v.push(sd("rv_force_loads", &["rv_base"], false, &["loads"], force));
    let drv = "does not apply with [nonlinear] (the driver";
    v.push(sd("nl_solver", &["nonlinear", "solver"], true, &["solver"], drv));
    v.push(sd("nl_solver", &["nonlinear"], false, &["solver"], drv));
    let blk = "a block has one formulation";
    v.push(sd(
        "nl_bbar",
        &["nl_incompatible", "bbar"],
        true,
        &["nonlinear.formulation"],
        blk,
    ));
    v.push(sd(
        "nl_bbar",
        &["nl_incompatible"],
        false,
        &["nonlinear.formulation"],
        blk,
    ));
    v.push(sd(
        "nl_bbar",
        &["nonlinear", "bbar"],
        false,
        &["nonlinear.formulation"],
        blk,
    ));
    v
}

/// The registered ids of ADR 0965 D2.
fn registered_ids() -> Vec<String> {
    let mut v: Vec<String> = one_conditions().into_iter().map(|c| c.0).collect();
    for f in ALL {
        for s in ["analysis", "reduction", "superelements"] {
            v.push(format!("{}_{s}", prefix(f)));
        }
    }
    for id in [
        "md_solver",
        "md_reduction",
        "md_intermediate",
        "md_dynamic",
        "md_nonlinear",
        "md_advanced",
        "md_part2",
        "rd_analysis",
        "rd_solver",
        "rd_superelements",
        "rd_vtu",
        "rd_intermediate",
        "rd_dynamic",
        "rd_nonlinear",
        "rd_advanced",
        "rd_part2",
        "se_reduction",
        "se_solver",
        "se_intermediate",
        "se_dynamic",
        "se_nonlinear",
        "se_advanced",
        "se_part2",
        "bk_loads",
        "pm_loads",
        "rt_loads",
        "rt_vtu",
        "cy_cyclic",
        "cy_vtu",
        "hm_mode_loads",
        "hm_model_loads",
        "dh_loads",
        "rs_direct",
        "rv_base_loads",
        "rv_force_loads",
        "nl_solver",
        "nl_bbar",
    ] {
        v.push(id.to_string());
    }
    v
}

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
    let registered: BTreeSet<String> = registered_ids().into_iter().collect();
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
    let seeded: BTreeSet<String> = seeds().iter().map(|s| s.id.clone()).collect();
    for i in registered.symmetric_difference(&seeded) {
        problems.push(format!("condition {i} is not both registered and seeded"));
    }
    problems.extend(reg.schema_problems());
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("Z1 problem: {p}");
    }
    let ok = g.len() == 15 && listed.len() == 103 && registered.len() == 103 && problems.is_empty();
    println!(
        "Z1: {} group features (limit 15), {} conditions listed (limit 103), problems {} (limit 0): {}",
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
    let ok = agree == total && total == 312 && per.len() == 103 && per.values().all(|n| *n >= 2);
    println!(
        "Z2: {agree} of {total} seeds agree over {} conditions (limit 312 of 312, at least 2 per condition): {}",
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
    let ok = met == 15 && g.len() == 15 && settings.len() == files.len();
    println!(
        "Z3a: {met} of {} features at their default in at least one of {} files (limit 15 of 15): {}",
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

/// The probe of ADR 0965 D4.
fn probe(f: &Feature) -> Value {
    match f.name.as_str() {
        "modal" => json!("modal"),
        "superelements" => json!({"f1112_probe": {"set": "probe"}}),
        "buckling" => json!({"factors": 2}),
        "prestressed_modal" | "rotating" | "cyclic_modal" | "harmonic" => json!({"modes": 2}),
        "transient" | "time_stepping" | "nonlinear" => json!({"steps": 1}),
        "direct_harmonic" => json!({"loss_factor": 0.0}),
        "radiated_sound" => json!({"density": 1.2}),
        "fatigue" => json!({"frequency": 1.0}),
        "random_vibration" => json!({"damping_ratio": 0.02}),
        "reduction" => json!({"modes": 0}),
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

/// One round trip of ADR 0965 D4 on a TOML case text: the probe set, the toggle comparison, then the restore.
fn round_trip(text: &str, f: &Feature, set: SetFn, restore: RestoreFn) -> Result<(), String> {
    let before = solid_settings(text)?;
    let pr = probe(f);
    let middle = set(text, f, &pr).ok_or("on edit not placed")?;
    let mid = solid_settings(&middle).map_err(|e| format!("middle text {e}"))?;
    let path = &f.switch.path;
    let toggled = FeatureRegistry::is_on(f, &mid)
        && match f.switch.off {
            Off::Empty => {
                walk_value(&mid, &format!("{path}.f1112_probe")).is_some()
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
    let ok = failed == 0 && per_feature.iter().all(|n| *n >= 1) && g.len() == 15;
    println!(
        "Z4: {} solid case files, {done} round trips byte-equal, {skipped} pairs with the feature already on (not tried), \
         {failed} failures (limit 0, at least 1 per feature): {}",
        files.len(),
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
    let rt: Vec<Seed> = seeds().into_iter().filter(|s| s.id == "rt_loads").collect();
    let r = FeatureRegistry::parse(&edited(
        r#""id": "rt_loads", "feature": "rotating", "kind": "conflicts""#,
        r#""id": "rt_loads", "feature": "rotating", "kind": "requires""#,
    ))
    .expect("parses");
    let base = FeatureRegistry::builtin();
    let n0 = rt.iter().filter(|s| compare(&base, s).0).count();
    let n = rt.iter().filter(|s| compare(&r, s).0).count();
    println!(
        "N1s baseline: rt_loads on the built-in registry, {n0} of {} seeds agree",
        rt.len()
    );
    results.push((
        "a rt_loads as a requirement",
        n == 0 && rt.len() == 2,
        format!("{n} of {} agree", rt.len()),
    ));

    for (name, from, to, needle) in [
        (
            "b feature of group F-1110",
            r#""id": "rt_vtu", "feature": "rotating""#,
            r#""id": "rt_vtu", "feature": "porous""#,
            "is of group F-1110",
        ),
        (
            "c id of conditions_f1110",
            r#""id": "rt_vtu""#,
            r#""id": "po_alg""#,
            "duplicate id po_alg",
        ),
        (
            "d unknown key",
            r#""id": "rt_vtu", "feature""#,
            r#""id": "rt_vtu", "colour": 1, "feature""#,
            "colour",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e.clone()));
    }

    let buckling = base.feature("buckling").expect("buckling");
    let same = |t: &str, _: &Feature, _: &Value| Some(t.to_string());
    let e = round_trip(BASE, buckling, &same, &restore_any)
        .err()
        .unwrap_or_default();
    results.push(("e on edit that changes nothing", e.contains("not toggled"), e.clone()));
    let keep = |t: &str, _: &str, _: &Feature| Some(t.to_string());
    let e = round_trip(BASE, buckling, &set_any, &keep).err().unwrap_or_default();
    results.push((
        "f restore that keeps the probe",
        e.contains("not byte-equal"),
        e.clone(),
    ));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1s {name}: {} ({msg})",
            if *ok { "refused as stated" } else { "NOT REFUSED" }
        );
    }
    let ok = n == 6 && results.len() == 6;
    println!(
        "N1s: {n} of {} refused as stated (limit 6 of 6): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
