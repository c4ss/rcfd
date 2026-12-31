//! F-1074 (ADR 1307, part A): the keys of the analysis tables of a solid case that were read beside the schema are in it. K1:
//! each is in the JSON schema with its type and a description. G1: the schemas without them are those of the base. D1: a
//! file without them has the settings text and the hash it had. R1: a wrong type or an unknown key is refused at its path
//! with its line. Every test prints its numbers before its assertion.

use rcfd_api::solid_case::{intermediate_schema, nonlinear_schema, schema, SolidCase};
use rcfd_core::settings::SettingsTree;
use serde_json::Value;
use std::path::Path;

/// The keys and their types.
const KEYS: [(&str, &str); 24] = [
    ("fatigue.fields", "boolean"),
    ("nonlinear.indefinite_retry", "boolean"),
    ("rotating.campbell", "string"),
    ("transient.speed_history", "object"),
    ("transient.speed_history.times", "array"),
    ("transient.speed_history.speeds", "array"),
    ("transient.speed_history.axis", "array"),
    ("transient.speed_history.origin", "array"),
    ("transient.speed_history.coriolis", "boolean"),
    ("transient.speed_history.spin_softening", "boolean"),
    ("transient.speed_history.prestress", "boolean"),
    ("transient.speed_history.run", "string"),
    ("transient.speed_history.motion", "string"),
    ("transient.speed_history.file", "string"),
    ("transient.speed_history.flow_case", "string"),
    ("random_vibration.table", "string"),
    ("random_vibration.stress_table", "string"),
    ("random_vibration.patterns", "array"),
    ("random_vibration.correlation", "array"),
    ("rigid_sets.*.element_set", "string"),
    // F-605, ADR 1537
    ("fatigue.method", "string"),
    ("fatigue.stress", "string"),
    ("fatigue.plane_normal", "array"),
    ("fatigue.table", "string"),
];

fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The object schema that holds the last key of `path`, and that key.
fn holder<'a>(root: &'a mut Value, path: &str) -> Option<(&'a mut Value, String)> {
    let mut segs: Vec<&str> = path.split('.').collect();
    let last = segs.pop()?.to_string();
    let mut v = root;
    for s in segs {
        v = if s == "*" {
            v.get_mut("additionalProperties")?
        } else {
            v.get_mut("properties")?.get_mut(s)?
        };
    }
    Some((v, last))
}

#[test]
fn k1_every_key_is_in_the_schema() {
    let mut roots = [intermediate_schema(), nonlinear_schema()].map(|s| s.to_json_schema());
    let mut found = 0;
    for (path, kind) in KEYS {
        let node = roots.iter_mut().find_map(|r| {
            let (h, k) = holder(r, path)?;
            h["properties"].get(&k).cloned()
        });
        let node = node.unwrap_or_default();
        let ok = node["type"] == kind && node["description"].as_str().is_some_and(|d| !d.is_empty());
        println!("K1 {path}: {} {}", node["type"], if ok { "met" } else { "MISSED" });
        found += usize::from(ok);
    }
    println!("K1: {found} of {} keys (limit all)", KEYS.len());
    assert_eq!(found, KEYS.len());
}

/// The digests of `schema()`, `intermediate_schema()` and `nonlinear_schema()` on a9c7aedb8.
const G1: [u64; 3] = [0xbfcd9be18dfa0856, 0xd4988e9c2840ab9e, 0x36e93dbbbab4ed76]; // with `surface_force` (ADR 1700)

#[test]
fn g1_the_schemas_gain_only_the_keys() {
    let got = [schema(), intermediate_schema(), nonlinear_schema()].map(|s| {
        let mut v = s.to_json_schema();
        for (path, _) in KEYS {
            if let Some((h, k)) = holder(&mut v, path) {
                if let Some(p) = h["properties"].as_object_mut() {
                    p.remove(&k);
                }
            }
        }
        fnv(&v.to_string())
    });
    println!("G1 {got:#018x?} (limit {G1:#018x?})");
    assert_eq!(got, G1);
}

/// The digest of the settings text and the hash of the default tree of each schema on a9c7aedb8.
const D1: [[u64; 2]; 3] = [
    [0x689ed6defc6859ed, 0x66e7ff0f316b0335],
    [0x8a43c41f597ce8e9, 0x9a6949ca431f3dfd],
    [0x08f44b07b5901a25, 0x08f44b07b5901a25],
];

#[test]
fn d1_the_defaults_keep_their_text_and_hash() {
    let got = [schema(), intermediate_schema(), nonlinear_schema()].map(|s| {
        let t = SettingsTree::new(s);
        [fnv(&t.to_json_string()), t.content_hash()]
    });
    println!("D1 {got:#018x?}");
    assert_eq!(got, D1);
}

const HEAD: &str = "[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n\n\
                    [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7800.0\n\n";

#[test]
fn r1_wrong_types_and_unknown_keys_at_their_path() {
    let (sh, rv) = ("transient.speed_history", "random_vibration");
    let rows = [
        ("fatigue", "fields = \"yes\""),
        ("fatigue", "field = true"),
        ("nonlinear", "indefinite_retry = 1"),
        ("nonlinear", "retry = true"),
        ("rotating", "campbell = 1"),
        ("rotating", "campbel = \"split\""),
        (sh, "times = 1.0"),
        (sh, "times = [0.0, \"a\"]"),
        (sh, "speeds = [0.0, true]"),
        (sh, "axis = [\"x\", \"y\", 1.0]"),
        (sh, "origin = [false, 0.0, 0.0]"),
        (sh, "coriolis = 1"),
        (sh, "spin_softening = \"on\""),
        (sh, "prestress = 1"),
        (sh, "run = 1"),
        (sh, "motion = 1"),
        (sh, "file = true"),
        (sh, "flow_case = [\"a\"]"),
        (sh, "speed = [0.0, 1.0]"),
        ("transient", "speed_history = 3"),
        (rv, "table = 1"),
        (rv, "stress_table = true"),
        (rv, "patterns = \"a\""),
        (rv, "patterns = [\"a\", 1]"),
        (rv, "correlation = 1.0"),
        (rv, "correlation = [[1.0, true]]"),
        (rv, "correlations = [[1.0]]"),
        ("rigid_sets.r", "element_set = 3"),
        ("rigid_sets.r", "element_sets = \"a\""),
    ];
    let mut met = 0;
    for (table, line) in rows {
        let text = format!("{HEAD}[{table}]\n{line}\n");
        let path = format!("{table}.{}", line.split(' ').next().unwrap());
        let d = SolidCase::parse_toml_in(&text, Path::new("."))
            .err()
            .unwrap_or_default();
        let at: Vec<_> = d.iter().filter(|d| d.path == path).collect();
        let ok = at.len() == 1 && at[0].line == Some(text.lines().count()) && d.len() == 1;
        println!("R1 {path} ({line}): {} {d:?}", if ok { "met" } else { "MISSED" });
        met += usize::from(ok);
    }
    println!("R1: {met} of {} (limit all)", rows.len());
    assert_eq!(met, rows.len());
}
