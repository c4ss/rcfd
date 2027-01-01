//! F-1812 (ADR 1868): the last pass of a cycle that does not repeat. Checks A (its values and verdict), B (what a pass says,
//! worked out again here) and C (a cycle that repeats).

mod creeping_bar;

use creeping_bar::{bar, never};
use rcfd_api::solid_case::{
    not_repeated, run_solid_case_any, watching, CaseRun, Part2Outcome, Part2Run, SolveLine, NOT_REPEATED,
};
use rcfd_io::vtk::field_number;
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const CELLS: usize = 22;

fn folder(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1812").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The run of the bar with `keys`, its `.vtu` and the lines of its passes.
fn run(tag: &str, keys: &str) -> (Box<Part2Run>, String, Vec<Value>) {
    let dir = folder(tag);
    std::fs::write(dir.join("case.toml"), bar(CELLS, keys)).unwrap();
    let lines: Rc<RefCell<Vec<Value>>> = Rc::default();
    let kept = lines.clone();
    let done = watching(
        move |l: &SolveLine| kept.borrow_mut().extend(l.value.get("pass").cloned()),
        || run_solid_case_any(dir.join("case.toml"), None),
    );
    let Ok(CaseRun::Part2(r)) = done else {
        panic!("{tag}: no result of [fatigue.states]")
    };
    println!("{tag} {:#}", r.report["passes"]);
    let vtu = std::fs::read_to_string(dir.join("r.vtu")).unwrap();
    (r, vtu, lines.take())
}

/// The stress of each state at the nodes; one material, so a place is a node.
fn stress(r: &Part2Run) -> Vec<&Vec<[f64; 6]>> {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    states.iter().map(|s| &s.stress).collect()
}

fn warnings(r: &Part2Run) -> Vec<&str> {
    let list = r.report["warnings"].as_array();
    list.into_iter().flatten().filter_map(Value::as_str).collect()
}

/// A: after `max_passes` there is a result with the values of the last pass.
#[test]
fn a_the_last_pass_is_a_result_with_its_verdict() {
    let (r, vtu, _) = run("a_never", &never(2));
    let (same, _, _) = run("a_wide", "repeat_tolerance = 0.999");
    let p = &r.report["passes"];
    assert_eq!(
        (&p["verdict"], &p["ended"], &p["number"]),
        (&"not repeated".into(), &"max_passes".into(), &2.into())
    );
    assert_eq!(not_repeated(&r.report), Some("max_passes"));
    assert_eq!(p["changes"].as_array().unwrap().len(), 1);
    let change = p["change"].as_f64().unwrap();
    assert!(change > 0.0);
    assert_eq!(field_number(&vtu, NOT_REPEATED), Some(change));
    let first = warnings(&r)[0];
    println!("A {first}");
    assert!(first.starts_with("NOT REPEATED") && first.contains("do not repeat after 2 passes"));
    assert_eq!(same.report["passes"]["number"], 2);
    let (Part2Outcome::FatigueStates { states: a, .. }, Part2Outcome::FatigueStates { states: b, .. }) =
        (&r.outcome, &same.outcome)
    else {
        panic!("not states")
    };
    for (a, b) in a.iter().zip(b) {
        assert!(
            a.displacement == b.displacement && a.stress == b.stress,
            "A: state '{}' has other bits",
            a.name
        );
    }
}

fn von_mises(s: [f64; 6]) -> f64 {
    let [x, y, z, a, b, c] = s;
    (0.5 * ((x - y).powi(2) + (y - z).powi(2) + (z - x).powi(2)) + 3.0 * (a * a + b * b + c * c)).sqrt()
}

/// B: the change of the third pass from the states after two and after three passes.
#[test]
fn b_what_a_pass_says_of_its_change() {
    let (two, _, _) = run("b_two", &never(2));
    let (three, _, lines) = run("b_three", &never(3));
    let (a, b) = (stress(&two), stress(&three));
    let apart = |x: &[f64; 6], y: &[f64; 6]| von_mises(std::array::from_fn(|c| x[c] - y[c]));
    let range = b[0].iter().zip(b[1]).map(|(x, y)| apart(x, y)).fold(0.0, f64::max);
    let of = |k: usize| a[k].iter().zip(b[k]).map(|(x, y)| apart(x, y)).collect::<Vec<f64>>();
    let all = [of(0), of(1)];
    let largest = all.iter().flatten().copied().fold(0.0, f64::max);
    let above = (0..all[0].len())
        .filter(|&n| all.iter().any(|d| d[n] > 1e-300 * range))
        .count();
    let p = &three.report["passes"];
    let (got, want) = (p["change"].as_f64().unwrap(), largest / range);
    println!("B change {got:e}, by hand {want:e}; {above} nodes above");
    assert!((got / want - 1.0).abs() <= 1e-12);
    assert_eq!(p["nodes_above"], above);
    let node = p["largest"]["node"].as_u64().unwrap() as usize;
    let k = usize::from(p["largest"]["state"] == "rest");
    assert!(
        all[k][node] >= largest * (1.0 - 1e-12),
        "B: node {node} has {:e}",
        all[k][node]
    );
    assert_eq!(p["largest"]["contact"], "floor");
    assert_eq!(lines.len(), 2);
    assert_eq!((&lines[1]["number"], &lines[1]["change"]), (&3.into(), &p["change"]));
    assert_eq!(p["changes"][0], lines[0]["change"]);
}

/// K: a cycle that repeats while more is missing than its tolerance says so with both numbers.
#[test]
fn k_a_cycle_that_repeats_and_still_creeps() {
    let (r, _, _) = run("k", "repeat_tolerance = 6.0e-5");
    let p = &r.report["passes"];
    assert_eq!(p["verdict"], "repeated");
    let [change, rest] = ["change", "still_missing"].map(|k| p[k].as_f64().unwrap());
    println!("K change {change:e}, still missing {rest:e}");
    assert!(change <= 6e-5 && rest > 6e-5);
    assert_eq!(p.get("no_estimate"), None);
    let said = warnings(&r);
    let said: Vec<_> = said.iter().filter(|w| w.contains("still creep")).collect();
    assert_eq!(said.len(), 1);
    assert!(said[0].contains(&format!("{change:.3e}")) && said[0].contains(&format!("{rest:.1e}")));
}

/// C: a cycle that repeats has the verdict and nothing else of this.
#[test]
fn c_a_cycle_that_repeats_has_no_mark() {
    let (r, vtu, _) = run("c", "");
    assert_eq!(not_repeated(&r.report), None);
    assert_eq!(r.report["passes"]["verdict"], "repeated");
    // it repeats in pass 2, too early for an estimate (amendment 2)
    let why = r.report["passes"]["no_estimate"].as_str().unwrap();
    assert!(why.starts_with("too few passes"));
    assert_eq!(r.report["passes"].get("still_missing"), None);
    assert_eq!(field_number(&vtu, NOT_REPEATED), None);
    assert!(!vtu.contains("<FieldData>") || !vtu.contains(NOT_REPEATED));
    assert!(warnings(&r)
        .iter()
        .all(|w| !w.contains("NOT REPEATED") && !w.contains("still creep")));
}
