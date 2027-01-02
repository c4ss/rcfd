//! F-1826 (ADR 1882): each pass of a cycle tells what the swing between the states and their mean do, and with
//! `contact_solver.repeat_on = "swing"` the swing judges. Checks A, B, E to I; C, D and a part of H are beside the rule.

mod creeping_bar;

use creeping_bar::{bar, never};
use rcfd_api::solid_case::{run_solid_case_any, with_checkpoint, CaseRun, Checkpoint};
use rcfd_api::solid_case::{watching, Part2Outcome, Part2Run, SolidCase, SolveLine};
use rcfd_fem::contact::keep::cycle::Cycle;
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const SWING: &str = "repeat_on = \"swing\"";
const BOTH: &str = "repeat_judges = \"change_and_missing\"";
const SETS: &str = "\n[node_sets.tip]\nby = \"surface\"\nsurface = \"bar.xmax\"\n\n\
                    [node_sets.middle]\nbox_min = [39.0, -0.1, -1e-4]\nbox_max = [61.0, 1.1, 1.1]\nbody = \"bar\"\n";

type Stress = Vec<Vec<[f64; 6]>>;

fn place(tag: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1826").join(tag)
}

/// The run of the bar with `keys` and its `.vtu`, from the file `from` if there is one.
fn run_from(tag: &str, keys: &str, from: Option<PathBuf>) -> (Box<Part2Run>, String) {
    let dir = place(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), bar(22, keys) + SETS).unwrap();
    let keep = Checkpoint {
        from,
        ..Checkpoint::default()
    };
    let done = with_checkpoint(&keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r);
    let Ok(CaseRun::Part2(r)) = done else {
        panic!("{tag}: no result of [fatigue.states]")
    };
    println!("{tag} {}", r.report["passes"]);
    (r, std::fs::read_to_string(dir.join("r.vtu")).unwrap())
}

fn run(tag: &str, keys: &str) -> (Box<Part2Run>, String) {
    run_from(tag, keys, None)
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

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

/// The swing of the two states at the node `n` and their mean.
fn swing(s: &Stress, n: usize) -> [f64; 6] {
    std::array::from_fn(|c| s[1][n][c] - s[0][n][c])
}

fn mean(s: &Stress, n: usize) -> [f64; 6] {
    std::array::from_fn(|c| 0.5 * (s[1][n][c] + s[0][n][c]))
}

fn warnings(r: &Part2Run, part: &str) -> Vec<String> {
    let list = r.report["warnings"].as_array().into_iter().flatten();
    let all = list.filter_map(Value::as_str).filter(|w| w.contains(part));
    all.map(String::from).collect()
}

const OF_THE_MEAN: &str = "contact_solver.repeat_on: the swing between the states judged";

/// A: the default by its name has the bits of a case without the key, and says nothing of the mean at its end.
#[test]
fn a_f_the_default_by_its_name_changes_nothing() {
    let (without, vtu_a) = run("a_without", "");
    let (named, vtu_b) = run("a_named", "repeat_on = \"states\"");
    assert!(vtu_a == vtu_b && stress(&without) == stress(&named));
    assert_eq!(without.report["passes"], named.report["passes"]);
    assert!(warnings(&without, OF_THE_MEAN).is_empty());
}

/// B: what pass 3 says of the swing and the mean, from the states after two and after three passes.
#[test]
fn b_the_change_of_the_swing_and_of_the_mean() {
    let keys = |n: usize| format!("{}\nchange_at = [\"tip\", \"middle\"]", never(n));
    let (two, three) = (run("b_two", &keys(2)).0, run("b_three", &keys(3)).0);
    let (a, b) = (stress(&two), stress(&three));
    let p = &three.report["passes"];
    let mesh = three.setup.model.mesh();
    for name in ["", "tip", "middle"] {
        let all: Vec<usize> = (0..a[0].len()).collect();
        let (nodes, at) = match name {
            "" => (&all[..], p),
            _ => (mesh.node_set(name).unwrap(), &p["at"][name]),
        };
        let most = |f: &dyn Fn(usize) -> f64| nodes.iter().map(|&n| f(n)).fold(0.0, f64::max);
        let change = |of: fn(&Stress, usize) -> [f64; 6], n: usize| -> [f64; 6] {
            let (x, y) = (of(&b, n), of(&a, n));
            std::array::from_fn(|c| x[c] - y[c])
        };
        let largest = most(&|n| von_mises(swing(&b, n)));
        let whole = if name.is_empty() { largest } else { largest.max(1e6) };
        let want = [
            most(&|n| von_mises(change(swing, n))),
            most(&|n| von_mises(change(mean, n))),
            most(&|n| change(mean, n)[..3].iter().sum::<f64>().abs()),
        ];
        let got = [
            &at["swing_of_states"]["change"],
            &at["mean_of_states"]["change"],
            &at["mean_of_states"]["change_of_sum"],
        ];
        for (got, want) in got.into_iter().zip(want) {
            println!("B '{name}': {got}, by hand {:e}", want / whole);
            // the stress itself has 16 digits, and the change is a small difference of it
            let off = (number(got) - want / whole).abs();
            assert!(off <= 1e-12 * (want / whole), "B '{name}': {off:e} off");
        }
        assert_eq!(at["swing_of_states"]["nodes"], nodes.len());
    }
}

/// E and F: the swing ends the bar before the states do, little of it is then still to come, and the end tells of the mean.
#[test]
fn e_f_the_swing_judges() {
    let keys = |more: &str| format!("max_passes = 199\nrepeat_tolerance = 2.0e-4\n{BOTH}\n{more}");
    let (by_states, _) = run("e_states", &keys(""));
    let (by_swing, _) = run("e_swing", &keys(SWING));
    let end = stress(&run("e_end", &never(200)).0);
    let s = stress(&by_swing);
    let p = &by_swing.report["passes"];
    assert_eq!(p["verdict"], "repeated");
    assert_eq!(p["judged"]["on"], "swing");
    let (n, by) = (number(&p["number"]), number(&by_states.report["passes"]["number"]));
    let all = || 0..s[0].len();
    let largest = all().map(|n| von_mises(swing(&end, n))).fold(0.0, f64::max);
    let off = |n: usize| {
        let (x, y) = (swing(&s, n), swing(&end, n));
        von_mises(std::array::from_fn(|c| x[c] - y[c]))
    };
    let left = all().map(off).fold(0.0, f64::max) / largest;
    println!("E pass {n} by the swing, {by} by the states; {left:e} of the swing to come (limit 4e-4)");
    assert!(n < by && left <= 4e-4);
    let said = warnings(&by_swing, OF_THE_MEAN);
    assert_eq!(said.len(), 1, "F: {said:?}");
    let m = &p["mean_of_states"];
    for key in ["change", "change_of_sum"] {
        assert!(
            said[0].contains(&format!("{:.3e}", number(&m[key]))),
            "F: {key} in {}",
            said[0]
        );
    }
    for key in ["missing", "missing_of_sum"] {
        assert!(
            said[0].contains(&format!("{:.1e}", number(&m[key]))),
            "F: {key} in {}",
            said[0]
        );
    }
}

/// X: each line of a pass says what holds the cycle up, and the last one nothing.
#[test]
fn x_each_line_says_why_it_goes_on() {
    let dir = place("x");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), bar(22, BOTH) + SETS).unwrap();
    let lines: Rc<RefCell<Vec<Value>>> = Rc::default();
    let kept = lines.clone();
    let note = move |l: &SolveLine| {
        if l.value.get("pass").is_some() {
            kept.borrow_mut().push(l.value.clone());
        }
    };
    let done = watching(note, || run_solid_case_any(dir.join("case.toml"), None));
    assert!(matches!(done, Ok(CaseRun::Part2(_))), "X: no result");
    let lines = lines.take();
    for (k, l) in lines.iter().enumerate() {
        println!("X {}", l["note"]);
        let (held, note) = (l["held_up"].as_array().unwrap(), l["note"].as_str().unwrap());
        assert_eq!(held.is_empty(), k + 1 == lines.len(), "X: line {k}");
        assert_eq!(note.contains("does not count as repeated yet"), !held.is_empty());
        for h in held {
            assert_eq!(h["at"], "in the whole model");
            assert!(note.contains(h["why"].as_str().unwrap()));
        }
    }
}

/// G and H: on from the file of pass 3, and from the same file in the form before, which has no rows of the swing.
#[test]
fn g_h_it_goes_on_from_both_forms() {
    let (six, vtu) = run("g_six", &never(6));
    run("g_three", &never(3));
    let file = place("g_three").join("restart.rcfd");
    let (more, vtu_more) = run_from("g_more", &never(6), Some(file.clone()));
    assert!(vtu == vtu_more && stress(&six) == stress(&more));
    assert_eq!(six.report["passes"], more.report["passes"]);

    let bytes = std::fs::read(&file).unwrap();
    let first = b"rcfd solid cycle checkpoint 2\n";
    // what the form before does not have is the end of the body: two lists, whose length alone is left when they are
    // empty, and a byte for no tightening
    let mut state = Cycle::read(&bytes).unwrap();
    (state.swings, state.moves, state.tightened) = (Vec::new(), Vec::new(), None);
    let bytes = state.bytes();
    let body = &bytes[first.len() + 8..bytes.len() - 8 - 17];
    let sum = rcfd_core::hash::fnv64(body).to_le_bytes();
    let length = (body.len() as u64).to_le_bytes();
    let old = [&first[..], &length[..], body, &sum[..]].concat();
    let state = Cycle::read(&old).expect("H: the form before is read");
    assert!(state.swings.is_empty() && state.pass == 3);
    let of_before = file.with_file_name("form2.rcfd");
    std::fs::write(&of_before, old).unwrap();
    let (more, vtu_more) = run_from("h_more", &never(6), Some(of_before.clone()));
    assert!(vtu == vtu_more && stress(&six) == stress(&more), "H: other bits");
    let (s, t) = (
        &six.report["passes"]["swing_of_states"],
        &more.report["passes"]["swing_of_states"],
    );
    assert_eq!(s["change"], t["change"]);
    // passes 2 and 3 are not in the file; 4, 5 and 6 give the first estimate
    assert_eq!(t["changes"].as_array().unwrap()[..2], [Value::Null, Value::Null]);
    assert!(t["missing"].is_f64());
    let (five, _) = run_from("h_five", &never(5), Some(of_before));
    assert!(five.report["passes"]["swing_of_states"]["missing"].is_null());
}

/// I: what is refused, with the key named.
#[test]
fn i_refused() {
    let separate = bar(22, SWING).replace(
        "state_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]",
        "state_path = \"separate\"",
    );
    for (what, text) in [
        ("without a cycle", separate),
        ("unknown value", bar(22, "repeat_on = \"mean\"")),
    ] {
        let built = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build());
        let Err(d) = built else {
            panic!("I: {what} is not refused")
        };
        let m: String = d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect();
        println!("I {what}: {m}");
        assert!(m.contains("contact_solver.repeat_on"), "I: {what}: {m}");
    }
}
