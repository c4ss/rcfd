//! F-1799 (ADR 1855): a run whose mean stress reaches the strength at some nodes ends well, with all its files, and says where.
//! A plate under a pressed block with a sharp edge and friction (V1); bars, whose loads times the safety factor lead to a
//! factor of 1 (V4, V7), with `[damage]` (V5) and with strengths over temperature (V6); random vibration (V8); what is refused
//! before the solve (V9). Every value is printed.

#[allow(dead_code)]
mod random_f565;

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, Part2Run, SolidCase};
use rcfd_fem::fatigue::signed_von_mises;
use serde_json::Value;
use std::path::{Path, PathBuf};

const ULTIMATE: f64 = 1.2e9;
const FILES: &str = "[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n\n";

/// Runs the text; the result, the report as it was written and the folder.
fn run(tag: &str, text: &str) -> (Box<Part2Run>, Value, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1799").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    let r = match run_solid_case_any(dir.join("case.toml"), Some(&dir)) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("{tag}: not a run of ADR 0872"),
        Err(d) => panic!("{tag}: {d:?}\n{text}"),
    };
    let report = serde_json::from_str(&std::fs::read_to_string(dir.join("r.json")).unwrap()).unwrap();
    println!("{tag}: {report:#}");
    (r, report, dir)
}

/// The warnings of the fatigue check.
fn told(report: &Value) -> Vec<String> {
    let all = report["warnings"].as_array().cloned().unwrap_or_default();
    let all = all.iter().map(|w| w.as_str().unwrap().to_string());
    all.filter(|w| w.contains("the mean stress reaches the strength"))
        .collect()
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn near(name: &str, got: f64, want: f64, limit: f64) {
    let off = (got / want - 1.0).abs();
    println!("{name}: {got:e} for {want:e}, {off:e} off (limit {limit:e})");
    assert!(off <= limit, "{name}: {got:e} for {want:e}");
}

/// A plate pulled along x in both states, with a shorter block pressed on it that is pushed in one of them.
fn plate_and_block(ultimate: f64) -> String {
    let mut s = String::from(
        "[bodies.plate]\nlengths = [4.0, 1.0, 1.0]\ndivisions = [12, 2, 3]\n\n\
         [bodies.block]\norigin = [1.0, 0.0, 1.0]\nlengths = [2.0, 1.0, 1.0]\ndivisions = [8, 2, 3]\n\n",
    );
    for body in ["plate", "block"] {
        s += &format!(
            "[materials.{body}_metal]\nelement_set = \"{body}.all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n"
        );
    }
    let held = [
        ("plate.xmin", "x"),
        ("plate.ymin", "y"),
        ("plate.zmin", "z"),
        ("block.ymin", "y"),
        ("block.zmax", "z"),
    ];
    for (i, (set, k)) in held.into_iter().enumerate() {
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    for (name, set, t) in [("pull", "plate.xmax", 1.5e8), ("push", "block.xmin", 1e7)] {
        s += &format!("[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [{t:?}, 0.0, 0.0]\n\n");
    }
    s + &format!(
        "[contacts.seat]\nsurfaces = [\"block.zmin\", \"plate.zmax\"]\nfriction = 0.3\ninterference = 1.0e-3\n\n\
         [contact_solver]\nsteps = 4\nstate_path = \"cycle\"\ncycle = [\"pushed\", \"free\"]\n\n\
         [fatigue]\nfrequency = 1.0\nfields = true\ndesign_life = 1.0e6\nfatigue_strength = 9.0e8\n\
         fatigue_exponent = -0.09\nultimate_strength = {ultimate:?}\n\n\
         [fatigue.states]\npushed = [\"pull\", \"push\"]\nfree = [\"pull\"]\n\n{FILES}"
    )
}

#[test]
fn v1_the_edge_of_a_pressed_block() {
    const LIMIT: f64 = 1.7e8;
    let (r, report, dir) = run("press", &plate_and_block(LIMIT));
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    // the count by hand, from the stresses of the two states
    let (a, b) = (&states[0].stress, &states[1].stress);
    let mean = |n: usize| signed_von_mises(&std::array::from_fn(|k| 0.5 * (a[n][k] + b[n][k])));
    let mesh = r.setup.model.mesh();
    let nodes = mesh.nodes().len();
    let beyond: Vec<usize> = (0..nodes).filter(|&n| mean(n) >= LIMIT).collect();
    let most = (0..nodes).max_by(|&x, &y| mean(x).total_cmp(&mean(y))).unwrap();
    println!(
        "{} of {nodes} nodes beyond, most at {most}: {:e}",
        beyond.len(),
        mean(most)
    );
    assert!(!beyond.is_empty() && beyond.len() < nodes / 2);
    let e = &report["beyond_strength"];
    assert_eq!(e["nodes"], beyond.len());
    assert_eq!(e["node"], most);
    near("mean", number(&e["mean"]), mean(most), 1e-12);
    assert_eq!(number(&e["strength"]), LIMIT);
    let factor = number(&e["safety_factor"]);
    assert!(factor > 0.0 && factor < 1.0);
    let plate = (0..mesh.n_elements())
        .any(|i| mesh.element_nodes(i).contains(&most) && mesh.element_set("plate.all").unwrap().contains(&i));
    let body = if plate { "plate" } else { "block" };
    assert_eq!(e["body"], body);
    assert_eq!(e["material"], format!("{body}_metal"));
    let mut of: Vec<&str> = e["states"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    of.sort();
    assert_eq!(of, ["free", "pushed"]);
    let told = told(&report);
    assert_eq!(told.len(), 1, "{told:?}");
    let words = [
        format!("at {} nodes", beyond.len()),
        format!("at node {most} "),
        format!("body '{body}'"),
        format!("material '{body}_metal'"),
        "'free'".into(),
        "'pushed'".into(),
        "(Goodman)".into(),
        format!("safety factor {factor:.3}"),
    ];
    for w in words {
        assert!(told[0].contains(&w), "{w}: {}", told[0]);
    }
    assert_eq!(report["largest_damage"]["node"], most);
    assert_eq!(report["largest_damage"]["life"], 0.0);
    let vtu = std::fs::read_to_string(dir.join("r.vtu")).unwrap();
    for name in [
        "displacement_pushed",
        "displacement_free",
        "contact_pressure_pushed",
        "contact_pressure_free",
        "life",
        "safety_factor",
    ] {
        assert!(vtu.contains(&format!("Name=\"{name}\"")), "no array {name}");
    }
    assert!(!vtu.contains("NaN"));
    // enough strength: nothing is told
    let (_, report, _) = run("press-strong", &plate_and_block(ULTIMATE));
    assert!(report.get("beyond_strength").is_none() && told_nothing(&report));
}

fn told_nothing(report: &Value) -> bool {
    told(report).is_empty()
}

/// A bar of the length 1 along x, pulled by the loads `(name, stress)`.
fn bar(loads: &[(&str, f64)]) -> String {
    let mut s = String::from(
        "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n\
         [materials.metal]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 1.0\n\n",
    );
    for (set, k) in [("xmin", "x"), ("ymin", "y"), ("zmin", "z")] {
        s += &format!("[constraints.{set}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    for (name, x) in loads {
        s += &format!("[loads.{name}]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{x:?}, 0.0, 0.0]\n\n");
    }
    s + FILES
}

fn fatigue(more: &str) -> String {
    format!("[fatigue]\nfrequency = 1.0\nfields = true\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n{more}\n")
}

const STATES: &str =
    "ultimate_strength = 1.2e9\ndesign_life = 1.0e6\n\n[fatigue.states]\none = [\"a\"]\ntwo = [\"b\"]\n";
const CASES: &str =
    "ultimate_strength = 1.2e9\ndesign_life = 1.0e6\nmean_loads = [\"a\"]\nalternating_loads = [\"b\"]\n";

/// The loads times the factor of the worst node lead to a factor of 1.
fn back_to_the_line(tag: &str, loads: [f64; 2], keys: &str, mean: f64) {
    let text = |f: f64| bar(&[("a", f * loads[0]), ("b", f * loads[1])]) + &fatigue(keys);
    let (r, report, _) = run(tag, &text(1.0));
    let e = &report["beyond_strength"];
    assert_eq!(e["nodes"], r.setup.model.mesh().nodes().len());
    assert_eq!(e["material"], "metal");
    near("mean", number(&e["mean"]), mean, 1e-9);
    assert_eq!(told(&report).len(), 1);
    assert_eq!(report["largest_damage"]["safety_factor"], e["safety_factor"]);
    let (_, report, _) = run(&format!("{tag}-back"), &text(number(&e["safety_factor"])));
    assert!(report.get("beyond_strength").is_none() && told_nothing(&report));
    near("factor", number(&report["largest_damage"]["safety_factor"]), 1.0, 1e-9);
}

#[test]
fn v4_two_states_times_the_factor() {
    back_to_the_line("states", [1.5e9, 1.2e9], STATES, 1.35e9);
}

#[test]
fn v7_mean_and_alternating_loads_times_the_factor() {
    back_to_the_line("cases", [1.3e9, 1e8], CASES, 1.3e9);
}

#[test]
fn v5_damage_has_no_end_and_still_a_factor() {
    let text = |f: f64| {
        bar(&[("a", f * 1.5e9), ("b", f * 1.2e9)])
            + &fatigue(STATES)
            + "\n[damage.blocks.all]\nstates = [\"one\", \"two\"]\ncycles = 1.0e5\n"
    };
    let (_, report, dir) = run("damage", &text(1.0));
    let d = &report["damage"];
    assert_eq!(d["per_pass"], "infinite");
    assert_eq!(number(&d["passes"]), 0.0);
    assert_eq!(told(&report).len(), 1);
    let factor = number(&d["factor_on_loads"]);
    assert!(factor > 0.0 && factor < 1.0);
    assert!(std::fs::read_to_string(dir.join("r.vtu"))
        .unwrap()
        .contains("damage_per_pass"));
    let (_, report, _) = run("damage-back", &text(factor));
    near(
        "sum",
        number(&report["damage"]["per_pass"]),
        number(&d["allowed_sum"]),
        1e-6,
    );
}

#[test]
fn v6_beyond_only_where_it_is_hot() {
    let text = |field: f64| {
        bar(&[("a", 7e8), ("b", 6e8)])
            + &fatigue(
                "design_life = 1.0e6\n\n[fatigue.states]\none = [\"a\", \"temperature\"]\ntwo = [\"b\", \"temperature\"]\n",
            )
            + &format!(
                "\n[temperature]\nreference = 300.0\nuniform = {field:?}\n\n[temperature.materials.metal]\n\
                 temperatures = [300.0, 500.0]\nultimate_strength = [1.2e9, 5.0e8]\n"
            )
    };
    let (_, report, _) = run("hot", &text(500.0));
    near("strength", number(&report["beyond_strength"]["strength"]), 5e8, 1e-12);
    assert!(told(&report)[0].contains("strength 5.0000e8 Pa"), "{:?}", told(&report));
    let (_, report, _) = run("cold", &text(300.0));
    assert!(report.get("beyond_strength").is_none() && told_nothing(&report));
}

#[test]
fn v8_random_vibration_keeps_its_tables() {
    let text = random_f565::force_text()
        + "\n[fatigue]\nmethod = \"dirlik\"\nstress = \"xx\"\nfatigue_strength = 1.0\nfatigue_exponent = -0.01\n";
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1799").join("random");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), &text).unwrap();
    run_solid_case_any(dir.join("case.toml"), Some(&dir)).unwrap_or_else(|d| panic!("{d:?}"));
    let report: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap();
    println!("{report:#}");
    let why = report["fatigue"]["not_judged"].as_str().unwrap();
    assert!(why.starts_with("integration point "), "{why}");
    let warnings = report["warnings"].to_string();
    assert!(warnings.contains("no fatigue result"), "{warnings}");
    assert!(number(&report["stress"]["rms_von_mises"]) > 0.0);
    assert!(!dir.join("fatigue.csv").exists());
}

#[test]
fn v9_what_is_known_before_the_solve() {
    for (from, key) in [
        ("ultimate_strength = 1.2e9", "ultimate_strength"),
        ("design_life = 1.0e6", "design_life"),
    ] {
        for bad in ["0.0", "-1.0"] {
            let text = bar(&[("a", 1e8), ("b", 0.0)]) + &fatigue(&STATES.replace(from, &format!("{key} = {bad}")));
            let d = SolidCase::parse_toml_in(&text, Path::new("."))
                .and_then(|c| c.build())
                .err()
                .unwrap_or_else(|| panic!("{key} = {bad} is taken"));
            println!("{d:?}");
            assert!(d.iter().any(|d| d.path == format!("fatigue.{key}")), "{d:?}");
        }
    }
}
