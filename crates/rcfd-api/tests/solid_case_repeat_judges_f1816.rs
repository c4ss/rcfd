//! F-1816 (ADR 1872): `contact_solver.repeat_judges`, by which a cycle of states repeats only when little is still missing.
//! Checks A to E, G and I; F is beside the rule.

mod creeping_bar;

use creeping_bar::bar;
use rcfd_api::solid_case::cost::Cost;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, Part2Run, SolidCase};
use std::path::Path;

const CELLS: usize = 22;
const BOTH: &str = "repeat_judges = \"change_and_missing\"";

type Stress = Vec<Vec<[f64; 6]>>;

/// The run of the case `text` and its `.vtu`.
fn run(tag: &str, text: &str) -> (Box<Part2Run>, String) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1816").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    let Ok(CaseRun::Part2(r)) = run_solid_case_any(dir.join("case.toml"), None) else {
        panic!("{tag}: no result of [fatigue.states]")
    };
    println!("{tag} {}", r.report["passes"]);
    (r, std::fs::read_to_string(dir.join("r.vtu")).unwrap())
}

fn stress(r: &Part2Run) -> Stress {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    states.iter().map(|s| s.stress.clone()).collect()
}

fn von_mises(s: [f64; 6]) -> f64 {
    let [x, y, z, a, b, c] = s;
    (0.5 * ((x - y).powi(2) + (y - z).powi(2) + (z - x).powi(2)) + 3.0 * (a * a + b * b + c * c)).sqrt()
}

/// The largest von Mises stress of the difference of two states.
fn apart(a: &[[f64; 6]], b: &[[f64; 6]]) -> f64 {
    let of = |(x, y): (&[f64; 6], &[f64; 6])| von_mises(std::array::from_fn(|c| x[c] - y[c]));
    a.iter().zip(b).map(of).fold(0.0, f64::max)
}

/// A: the default by its name has the bits of a case without the key.
#[test]
fn a_the_default_by_its_name_changes_nothing() {
    let (a, vtu_a) = run("a_without", &bar(CELLS, ""));
    let (b, vtu_b) = run("a_named", &bar(CELLS, "repeat_judges = \"change\""));
    let (Part2Outcome::FatigueStates { states: x, .. }, Part2Outcome::FatigueStates { states: y, .. }) =
        (&a.outcome, &b.outcome)
    else {
        panic!("not states")
    };
    for (x, y) in x.iter().zip(y) {
        assert!(
            x.displacement == y.displacement && x.stress == y.stress,
            "A: state '{}'",
            x.name
        );
    }
    assert!(vtu_a == vtu_b, "A: the .vtu files differ");
    assert_eq!(a.report["passes"], b.report["passes"]);
    assert_eq!(b.report["passes"].get("judged"), None);
    assert_eq!(b.report["passes"].get("missing"), None);
}

/// B: the pass in which the bar repeats, and what is missing worked out from the changes.
#[test]
fn b_the_bar_repeats_when_little_is_missing() {
    let (one, _) = run("b_change", &bar(CELLS, ""));
    assert_eq!(one.report["passes"]["number"], 2);
    let (both, _) = run("b_both", &bar(CELLS, BOTH));
    let p = &both.report["passes"];
    assert_eq!((&p["verdict"], &p["number"]), (&"repeated".into(), &4.into()));
    assert_eq!(p["judged"], "change_and_missing");
    let c: Vec<f64> = p["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let r = (c[1] / c[0]).max(c[2] / c[1]);
    assert!(r < 1.0);
    let (got, want) = (p["missing"].as_f64().unwrap(), c[2] * r / (1.0 - r));
    println!("B missing {got:e}, by hand {want:e}");
    assert!((got / want - 1.0).abs() <= 1e-12 && got <= 1e-3);
}

/// C and D: how far the states are from those after 200 passes, with the key and with the rule of today.
#[test]
fn c_d_the_states_against_those_after_200_passes() {
    let narrow = "repeat_tolerance = 2.0e-4";
    let (end, _) = run("c_end", &bar(CELLS, "max_passes = 200\nrepeat_tolerance = 1.0e-300"));
    let (both, _) = run("c_both", &bar(CELLS, &format!("{narrow}\nmax_passes = 100\n{BOTH}")));
    let (one, _) = run("c_change", &bar(CELLS, narrow));
    assert_eq!(both.report["passes"]["verdict"], "repeated");
    assert_eq!(one.report["passes"]["verdict"], "repeated");
    let e = stress(&end);
    let range = apart(&e[0], &e[1]);
    let off = |r: &Part2Run| {
        let s = stress(r);
        s.iter().zip(&e).map(|(a, b)| apart(a, b)).fold(0.0, f64::max) / range
    };
    let (c, d) = (off(&both), off(&one));
    println!("C {c:e} (limit 4e-4); D {d:e} (above 4e-4)");
    assert!(c <= 4e-4, "C: {c:e}");
    assert!(d > 4e-4, "D: {d:e}");
}

/// E: a cycle in which nothing slides repeats in the first pass that can be judged.
#[test]
fn e_a_bar_that_is_held_repeats_in_pass_4() {
    let text = bar(CELLS, BOTH).replace("friction = 0.02", "friction = 10.0");
    assert!(text.contains("friction = 10.0"));
    let (r, _) = run("e", &text);
    let p = &r.report["passes"];
    assert_eq!((&p["verdict"], &p["number"]), (&"repeated".into(), &4.into()));
}

fn built(text: &str) -> Result<rcfd_api::solid_case::SolidSetup, String> {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    built.map_err(|d| d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect())
}

/// G: what is refused, with the key named.
#[test]
fn g_refused() {
    let separate = bar(CELLS, BOTH).replace(
        "state_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]",
        "state_path = \"separate\"",
    );
    for (what, text) in [
        ("without a cycle", separate),
        ("unknown value", bar(CELLS, "repeat_judges = \"both\"")),
        ("three passes", bar(CELLS, &format!("max_passes = 3\n{BOTH}"))),
    ] {
        let Err(m) = built(&text) else {
            panic!("G: {what} is not refused")
        };
        println!("G {what}: {m}");
        assert!(m.contains("contact_solver.repeat_judges"), "G: {what}: {m}");
    }
}

/// I: the cost before the start counts 4 to 8 passes in place of 2 to 4.
#[test]
fn i_the_cost_counts_the_passes() {
    let times = |keys: &str| {
        let setup = built(&bar(CELLS, keys)).unwrap();
        let c = Cost::of(&setup).unwrap();
        c.factorisations.iter().find_map(|f| f.usual).unwrap()
    };
    let (one, both) = (times(""), times(BOTH));
    println!("I {one:?} and {both:?}");
    assert_eq!(both, one.map(|n| 2 * n));
}
