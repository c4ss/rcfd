//! F-1810 (ADR 1866): `condensed_factor = "file"` in a case file. B2: a joint with friction, a preload and states as a cycle has
//! the same report and the same `.vtu`; F1: no file stays; F3: refused without `condense`; S1: the default leaves no trace;
//! D5: the report and the estimate say the sizes.

#[path = "f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use rcfd_api::solid_case::cost::{say, Cost};
use rcfd_api::solid_case::memory::free_disk;
use rcfd_api::solid_case::{bodies_schema, run_solid_case_any, CaseRun, SolidCase};
use rcfd_core::settings::SettingsTree;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const FILE: &str = "condense = \"on\"\ncondensed_factor = \"file\"\n";
const MEMORY: &str = "condense = \"on\"\n";

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1810").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Friction in two stages with a preload; or with `states` the same joint in a cycle of two states.
fn joint(solver: &str, states: bool) -> String {
    if !states {
        return case("F", cells("1"), solver);
    }
    let cycle = "state_path = \"cycle\"\ncycle = [\"loaded\", \"rest\"]\nrepeat_tolerance = 0.05\n";
    let text = case("J", cells("1"), &format!("{solver}{cycle}"));
    let smooth = "interference = 1e-7\n";
    assert!(text.contains(smooth));
    text.replace(smooth, "interference = 1e-7\nfriction = 0.15\n")
        + "\n[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\ndesign_life = 1.0e6\n\
           mean_stress = \"none\"\nfields = true\n\n[fatigue.states]\nloaded = [\"push\"]\nrest = []\n"
}

/// The report, and the bytes of the `.vtu`, of `text` in `dir`.
fn run(dir: &Path, text: &str) -> (Value, Vec<u8>) {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let report = match run_solid_case_any(&file, Some(dir)) {
        Ok(CaseRun::Solid(r)) => r.report.clone(),
        Ok(CaseRun::Part2(r)) => r.report.clone(),
        Ok(_) => panic!("another run"),
        Err(d) => panic!("{d:?}"),
    };
    (report, std::fs::read(dir.join("case.vtu")).unwrap())
}

/// Takes the sizes of the file out of `v`, into `found`.
fn take(v: &mut Value, found: &mut Vec<Value>) {
    match v {
        Value::Object(m) => {
            found.extend(m.remove("factor_file"));
            m.values_mut().for_each(|v| take(v, found));
        }
        Value::Array(a) => a.iter_mut().for_each(|v| take(v, found)),
        _ => {}
    }
}

fn names(dir: &Path) -> Vec<String> {
    let all = std::fs::read_dir(dir).unwrap();
    let mut all: Vec<String> = all
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    all.sort();
    all
}

#[test]
fn b2_f1_the_same_results_with_the_factor_in_a_file() {
    for states in [false, true] {
        let dir = folder(&format!("b2-{states}"));
        let (memory, fields) = run(&dir, &joint(MEMORY, states));
        let before = names(&dir);
        let (mut file, same) = run(&dir, &joint(FILE, states));
        let mut found = Vec::new();
        take(&mut file, &mut found);
        println!(
            "B2 states {states}: {found:?}, files {before:?}, {} bytes of fields",
            same.len()
        );
        assert!(!found.is_empty(), "D5: the report says the file");
        for f in &found {
            assert!(
                f["bytes"].as_u64() > Some(0) && f["read_seconds"].as_f64() >= Some(0.0),
                "{f}"
            );
        }
        assert!(!memory.to_string().contains("factor_file"));
        assert_eq!(memory, file, "B2 report, states {states}");
        assert!(fields == same, "B2 fields, states {states}");
        assert_eq!(before, names(&dir), "F1");
    }
}

#[test]
fn f1_f3_an_error_leaves_no_file_and_the_key_needs_condense() {
    let dir = folder("f1");
    let file = dir.join("case.toml");
    let refused = |solver: &str| {
        std::fs::write(&file, joint(solver, false)).unwrap();
        let e = run_solid_case_any(&file, Some(&dir)).err().unwrap();
        println!("{e:?}");
        // a contact solve without a solution leaves its last state (ADR 1720 D4), with the factor in the memory too
        let mut left = names(&dir);
        left.retain(|n| n != "case.not-a-solution.vtu");
        assert_eq!(left, ["case.toml"]);
        e
    };
    let e = refused(&format!("{FILE}max_iterations = 1\n"));
    assert!(
        e.iter().all(|d| !d.message.contains("factor")),
        "ended by the iterations"
    );
    let e = refused("condensed_factor = \"file\"\n");
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].path, "contact_solver.condensed_factor");
    assert!(e[0].line.is_some() && e[0].message.contains("condense"), "{e:?}");
}

#[test]
fn s1_the_default_leaves_no_trace() {
    // the tables of the contacts have a tree of their own, which `SolidCase::tree` does not hold
    let of = |solver: Value| SettingsTree::from_json(bodies_schema(), &json!({"contact_solver": solver})).unwrap();
    let without = of(json!({"condense": "on"}));
    let given = of(json!({"condense": "on", "condensed_factor": "memory"}));
    let file = of(json!({"condense": "on", "condensed_factor": "file"}));
    assert!(!without.to_json_string().contains("condensed_factor"));
    assert_eq!(without.to_json_string(), given.to_json_string());
    assert_eq!(without.content_hash(), given.content_hash());
    assert!(
        file.to_json_string().contains("\"condensed_factor\": \"file\""),
        "{}",
        file.to_json_string()
    );
    assert_ne!(without.content_hash(), file.content_hash());
}

#[test]
fn d5_the_estimate_says_both_numbers() {
    let of = |solver: &str| {
        let case = SolidCase::parse_toml_in(&case("J", cells("5"), solver), Path::new(".")).unwrap();
        Cost::of(&case.build().unwrap()).unwrap()
    };
    let (memory, file) = (of(MEMORY), of(FILE));
    let [a, b] = [
        memory.with_file_and_without().unwrap(),
        file.with_file_and_without().unwrap(),
    ];
    println!("D5 {} and {}: {a:?}, {b:?}", memory.memory_bytes, file.memory_bytes);
    println!("{}\n{}", say(&memory.to_json(None)), say(&file.to_json(None)));
    assert_eq!([b[0], a[1]], [file.memory_bytes, memory.memory_bytes]);
    // the same by both ways, but for the rounding of what Linux keeps
    assert!(a[0].abs_diff(b[0]) <= 2 && a[1].abs_diff(b[1]) <= 2, "{a:?} {b:?}");
    assert!(b[0] < b[1]);
    for (c, place, word) in [
        (&memory, "memory", "with condensed_factor"),
        (&file, "file", "in memory"),
    ] {
        let v = c.to_json(None);
        assert_eq!(v["condensed_factor"]["in"], place);
        assert!(v["condensed_factor"]["file_bytes"].as_u64() > Some(0));
        assert!(say(&v).contains(word), "{}", say(&v));
    }
    assert!(of("condense = \"off\"").with_file_and_without().is_none());
}

#[test]
fn d4_the_system_says_the_free_space_of_a_folder() {
    let free = free_disk(Path::new(env!("CARGO_TARGET_TMPDIR")));
    println!("D4 {free:?}");
    assert!(free > Some(1_000_000));
}
