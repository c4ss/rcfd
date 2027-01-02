//! F-1771 (ADR 1827, amendment 7): `[contact_solver] keep_factor`, in a ring pressed into a ring that yields, with friction.
//! B1, B2, B7: time, results and memory of a large one with and without the key, hosted; B5: `false` changes nothing; B6: the
//! key beside `condense = "on"`. Every value is printed.

#[path = "../../rcfd-api/tests/curved_ring/corners.rs"]
mod corners;
#[path = "../../rcfd-api/tests/curved_ring/mod.rs"]
mod curved_ring;

use corners::corners;
use curved_ring::{rings, Ring};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The case in a folder of its own; `cells`: of each ring through the wall, round the quarter and along the axis.
fn case(tag: &str, cells: [usize; 3], keys: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1771-keep").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ring = |name, radii| Ring {
        name,
        radii,
        high: 0.02,
        cells,
    };
    let text = rings(&[ring("i", [0.025, 0.04]), ring("o", [0.04, 0.055])], true);
    std::fs::write(dir.join("m.msh"), corners(&text)).unwrap();
    let part = |name: &str, young: f64, expansion: f64| {
        let held: String = [("y0", "y"), ("x0", "x"), ("low", "z")]
            .map(|(s, c)| format!("[constraints.{name}_{s}]\nset = \"{name}_{s}\"\ncomponents = [\"{c}\"]\n"))
            .concat();
        format!(
            "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {young:?}\npoisson_ratio = 0.3\n\
             expansion = {expansion:?}\n{held}"
        )
    };
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"m.msh\"\nelement_order = \"file\"\n{}{}[contacts.fit]\n\
         surfaces = [\"o_bore\", \"i_rim\"]\ninterference = 1.5e-4\ndrawn_distance = \"ignore\"\nfriction = 0.1\n\
         [loads.top]\nkind = \"pressure\"\nset = \"i_high\"\npressure = 3.0e7\n\
         [contact_solver]\nsliding = \"small\"\nsteps = 2\nstages = [[], [\"temperature\", \"top\"]]\n{keys}\
         [temperature]\nreference = 293.15\nuniform = 473.15\n[temperature.materials.o]\ntemperatures = [293.15, 473.15]\n\
         yield_strength = [2.0e8, 1.3e8]\n[yielding.materials.o]\nhardening = 1.0e9\nhardening_rule = \"kinematic\"\n\
         [output]\nreport = \"r.json\"\n",
        part("i", 2.0e11, 1.2e-5),
        part("o", 7.0e10, 2.3e-5),
    );
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    file
}

/// The reply of `rcfd solid --json` and the log of the run.
fn run(file: &Path) -> (Value, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("solid")
        .arg(file)
        .arg("--json")
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&o.stderr).into_owned();
    let reply = serde_json::from_slice(&o.stdout);
    (reply.unwrap_or_else(|e| panic!("{e}: {log}")), log)
}

fn number(v: &Value, at: &str) -> f64 {
    v.pointer(at)
        .and_then(Value::as_f64)
        .unwrap_or_else(|| panic!("no {at} in {v}"))
}

/// The settled results of row B2.
fn settled(reply: &Value) -> Vec<(String, f64)> {
    let r = &reply["report"];
    let mut at = vec![
        "/displacement/max_magnitude".to_string(),
        "/contacts/fit/largest_pressure".into(),
        "/stress/von_mises_max".into(),
        "/stress/element_von_mises_max".into(),
        "/yielding/materials/o/largest_plastic_strain".into(),
        "/yielding/materials/o/yielded_share".into(),
    ];
    for stage in 0..2 {
        at.push(format!("/contacts/fit/stages/{stage}/normal_force"));
        at.push(format!("/contacts/fit/stages/{stage}/friction_share"));
    }
    at.into_iter().map(|p| (p.clone(), number(r, &p))).collect()
}

fn told(name: &str, (reply, log): &(Value, String)) -> [f64; 2] {
    let took = [
        number(reply, "/cost/took/seconds"),
        number(reply, "/cost/took/memory_bytes"),
    ];
    println!(
        "{name}: {} unknowns, {:.1} s, {:.2} GB, {} factorisations",
        reply["report"]["unknowns"],
        took[0],
        took[1] / 1e9,
        reply["report"]["yielding"]["factorisations"]
    );
    let lines = log.lines().filter(|l| l.contains(" factor"));
    lines.for_each(|l| println!("  {l}"));
    took
}

#[test]
#[ignore = "hours; the row of ADR 1827"]
fn b1_b2_b7_a_large_ring_with_friction_takes_less_time() {
    let cells = [9, 50, 30];
    let one = |tag: &str, keys: &str| {
        let r = run(&case(tag, cells, keys));
        let took = told(tag, &r);
        (r.0, took)
    };
    let (today, first) = one("before", "");
    let (ours, kept) = one("kept", "keep_factor = true\n");
    let (_, second) = one("before again", "");
    let size = number(&today, "/report/unknowns");
    assert!(
        (80_000.0..=110_000.0).contains(&size),
        "{size} unknowns are not the size of the row"
    );
    let mut missed = Vec::new();
    for ((what, a), (_, b)) in settled(&ours).into_iter().zip(settled(&today)) {
        let off = (a / b - 1.0).abs();
        println!("B2 {what}: {a:?} for {b:?}, off by {off:.2e} (limit 1e-6)");
        // also when it is not a number
        if off.is_nan() || off > 1e-6 {
            missed.push(format!("B2 {what}: {off:e}"));
        }
    }
    let gain = first[0].min(second[0]) / kept[0];
    println!("B7 memory with over without: {:.3}", kept[1] / first[1]);
    println!("B1 time without over with: {gain:.3} (limit 1.5)");
    if gain < 1.5 {
        missed.push(format!("B1: {gain:.3}"));
    }
    assert!(missed.is_empty(), "missed: {missed:#?}");
}

#[test]
fn b5_false_is_the_default() {
    let small = [2, 8, 4];
    let [mut plain, mut off, on] = [
        ("plain", ""),
        ("off", "keep_factor = false\n"),
        ("on", "keep_factor = true\n"),
    ]
    .map(|(tag, key)| run(&case(tag, small, key)));
    println!("B5 {} factorisations", plain.0["report"]["yielding"]["factorisations"]);
    // the paths of the files written name the folder of each case
    for r in [&mut plain.0, &mut off.0] {
        r["report"].as_object_mut().unwrap().remove("outputs").unwrap();
    }
    assert_eq!(plain.0["report"], off.0["report"]);
    assert!(!plain.1.contains("used again") && !off.1.contains("used again"));
    println!(
        "{}",
        on.1.lines()
            .filter(|l| l.contains(" factor"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(on.1.contains("the last factor used again in "));
}

#[test]
fn b6_the_key_is_refused_beside_condense() {
    let file = case("condense", [2, 8, 4], "condense = \"on\"\nkeep_factor = true\n");
    // without the metal, which refuses `condense` itself
    let text = std::fs::read_to_string(&file).unwrap();
    let (before, after) = text.split_once("[yielding.materials.o]").unwrap();
    let before = before.split_once("[temperature.materials.o]").unwrap().0;
    let text = format!("{before}[output]{}", after.split_once("[output]").unwrap().1);
    std::fs::write(&file, text).unwrap();
    let (reply, log) = run(&file);
    println!("B6 {reply}\n{log}");
    assert_eq!(reply["ok"], false);
    assert!(reply.to_string().contains("contact_solver.keep_factor"), "{reply}");
}
