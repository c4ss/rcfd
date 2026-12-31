//! F-1661 (ADR 1743): a contact solve that is stopped and continued. K1 to K3: in each phase of a joint with preload,
//! friction and two stages; K5: files that are not whole; K6: another case; K7, K8: other loads without friction; K9: with
//! friction; K10: a run that saves has the bytes of one that does not. Every value is printed.

#[path = "f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use rcfd_api::cancel::{self, Token};
use rcfd_api::solid_case::{
    run_solid_case_any, watching, with_checkpoint, CaseRun, Checkpoint, SolidOutcome, SolidRun, SolveLine,
};
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// K1: the acceptance.
const SAME: f64 = 1e-10;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1661").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// How a run ended: solved, refused or failed with its message, or stopped.
enum End {
    Solved(Box<SolidRun>),
    Refused(String),
    Stopped,
}

/// Runs `text` in `dir` as `keep` says, and stops it when it has told so many iterations.
fn run(dir: &Path, text: &str, keep: &Checkpoint, stop: Option<usize>) -> (End, Vec<String>) {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let token = Token::new();
    let lines: Rc<RefCell<Vec<String>>> = Rc::default();
    let (kept, own) = (lines.clone(), token.clone());
    let say = move |l: &SolveLine| {
        if l.value.get("iteration").is_none() {
            return;
        }
        kept.borrow_mut().push(l.text.clone());
        if stop == Some(kept.borrow().len()) {
            own.cancel();
        }
    };
    let work = || with_checkpoint(keep, || run_solid_case_any(&file, None));
    let end = match cancel::run(&token, || watching(say, work)) {
        None => End::Stopped,
        Some(Ok(Ok(CaseRun::Solid(r)))) => End::Solved(r),
        Some(Ok(Ok(_))) => panic!("not a plain run"),
        Some(Ok(Err(d)) | Err(d)) => End::Refused(d.iter().map(|d| format!("{}: {}", d.path, d.message)).collect()),
    };
    (end, lines.take())
}

fn solved(end: End) -> Box<SolidRun> {
    match end {
        End::Solved(r) => r,
        End::Refused(m) => panic!("refused: {m}"),
        End::Stopped => panic!("stopped"),
    }
}

fn save(file: &Path) -> Checkpoint {
    Checkpoint {
        file: Some(file.to_path_buf()),
        ..Checkpoint::default()
    }
}

fn from(file: &Path) -> Checkpoint {
    Checkpoint {
        from: Some(file.to_path_buf()),
        ..Checkpoint::default()
    }
}

fn displacement(r: &SolidRun) -> Vec<f64> {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    result.displacement_values().to_vec()
}

/// The largest difference over the largest value.
fn far(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let size = a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let most = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    if most == 0.0 {
        0.0
    } else {
        most / size
    }
}

fn numbers(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(a) => a.iter().flat_map(numbers).collect(),
        v => vec![v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))],
    }
}

/// The joint with friction and two stages, each in two load steps.
fn joint(condense: &str) -> String {
    case("F", cells("1"), &format!("condense = \"{condense}\"\nsteps = 2"))
}

/// The iterations to stop at, by what is going on there.
fn phases(lines: &[String]) -> Vec<(&'static str, usize)> {
    let at = |from: usize, parts: &[&str]| {
        let found = lines[from..].iter().position(|l| parts.iter().all(|p| l.contains(p)));
        from + found.unwrap_or_else(|| panic!("no iteration with {parts:?}"))
    };
    let loads = at(0, &["under load"]);
    vec![
        ("first iteration", 0),
        ("tightening, within a solve", at(0, &["tightening", "iteration 2:"])),
        (
            "tightening, after an update",
            at(0, &["tightening", "augmentation 1, iteration 0:"]),
        ),
        ("tightening, last iteration", loads - 1),
        ("loads, first iteration", loads),
        (
            "first stage, within its first step",
            at(loads, &["step 1 of 4", "iteration 1:"]),
        ),
        (
            "first stage, second step begins",
            at(loads, &["step 2 of 4", "iteration 0:"]),
        ),
        (
            "first stage, after two updates",
            at(loads, &["step 2 of 4", "augmentation 2, iteration 1:"]),
        ),
        ("second stage begins", at(loads, &["step 3 of 4", "iteration 0:"])),
        (
            "second stage, within an update",
            at(loads, &["step 4 of 4", "augmentation 1, iteration 1:"]),
        ),
        ("last iteration", lines.len() - 1),
    ]
}

/// K1 to K3 with the factor of `condense`.
fn stopped_and_continued(condense: &str) {
    let mut c = Checks(Vec::new());
    let dir = folder(&format!("phases-{condense}"));
    let text = joint(condense);
    let (whole, all) = run(&dir, &text, &Checkpoint::default(), None);
    let whole = solved(whole);
    let u = displacement(&whole);
    println!("{condense}: {} iterations without a stop", all.len());
    for (phase, at) in phases(&all) {
        let name = format!("K1 {condense}, {phase} ({at})");
        let file = dir.join("state");
        let _ = std::fs::remove_file(&file);
        let (end, before) = run(&dir, &text, &save(&file), Some(at + 1));
        c.holds(&name, matches!(end, End::Stopped), "stopped");
        c.holds(&name, before.len() <= at + 2, "stopped there or an iteration on");
        let (end, after) = run(&dir, &text, &from(&file), None);
        let r = solved(end);
        let v = displacement(&r);
        c.at_most(&format!("{name}, displacement"), far(&u, &v), SAME);
        let of = |r: &SolidRun, k: &str| numbers(&r.report["contacts"]["split"][k]);
        for k in ["force", "normal_force", "friction_force", "largest_slip", "dissipated"] {
            c.at_most(&format!("{name}, {k}"), far(&of(&whole, k), &of(&r, k)), SAME);
        }
        let bolt = |r: &SolidRun| numbers(&r.report["preloads"]["bolt"]["force"]);
        c.at_most(&format!("{name}, bolt"), far(&bolt(&whole), &bolt(&r)), SAME);
        // the iteration at which it was stopped is told again
        c.holds(
            &name.replace("K1", "K3"),
            all.len() - after.len() <= at + 1 && all.len() - after.len() >= at,
            &format!("{} iterations told after the stop", after.len()),
        );
        let made = r.report["continued"]["iterations_before"].as_u64();
        c.holds(
            &name.replace("K1", "K3"),
            made.is_some_and(|m| m <= at as u64 + 1),
            &format!("the report says {made:?} iterations before"),
        );
        if condense == "off" {
            let equal = u.iter().zip(&v).all(|(a, b)| a.to_bits() == b.to_bits());
            c.holds(&name.replace("K1", "K2"), equal, "bits of the displacement");
            c.holds(&name.replace("K1", "K3"), all.ends_with(&after), "the same lines");
        }
    }
    c.finish();
}

#[test]
fn k1_k2_k3_stopped_in_each_phase_and_continued() {
    stopped_and_continued("off");
}

#[test]
fn k1_k3_stopped_in_each_phase_and_continued_with_condensed_bodies() {
    stopped_and_continued("on");
}

/// The bytes of a run stopped under load, in `file`.
fn stopped_under_load(dir: &Path, file: &Path) -> Vec<u8> {
    let (_, all) = run(dir, &joint("on"), &Checkpoint::default(), None);
    let at = all.iter().position(|l| l.contains("step 2 of 4")).unwrap();
    let (end, _) = run(dir, &joint("on"), &save(file), Some(at + 2));
    assert!(matches!(end, End::Stopped));
    std::fs::read(file).unwrap()
}

#[test]
fn k5_a_file_that_is_not_whole_is_refused() {
    let mut c = Checks(Vec::new());
    let dir = folder("broken");
    let file = dir.join("state");
    let good = stopped_under_load(&dir, &file);
    let refused = |c: &mut Checks, name: String, bytes: &[u8]| {
        std::fs::write(&file, bytes).unwrap();
        let (end, lines) = run(&dir, &joint("on"), &from(&file), None);
        let said = match end {
            End::Refused(m) => m,
            _ => "not refused".to_string(),
        };
        let ok = said.contains("--continue-from") && lines.is_empty();
        c.holds(&format!("K5 {name}"), ok, &said);
    };
    let n = good.len();
    println!("K5 the file has {n} bytes");
    for cut in [0, 1, 10, 24, 30, 32, 40, 1000, n / 3, n / 2, n - 9, n - 8, n - 1] {
        refused(&mut c, format!("cut at {cut}"), &good[..cut]);
    }
    for k in 0..24 {
        let at = k * (n - 1) / 23;
        let mut bad = good.clone();
        bad[at] ^= 0x10;
        refused(&mut c, format!("byte {at} changed"), &bad);
    }
    let mut long = good.clone();
    long.push(0);
    refused(&mut c, "one byte more".into(), &long);
    // a half file beside the whole one is what a kill leaves
    std::fs::write(&file, &good).unwrap();
    std::fs::write(dir.join("state.part"), &good[..n / 2]).unwrap();
    let (end, _) = run(&dir, &joint("on"), &from(&file), None);
    c.holds("K5 a half file beside it", matches!(end, End::Solved(_)), "continued");
    c.finish();
}

#[test]
fn k6_k9_a_file_of_another_case_is_refused_by_name() {
    let mut c = Checks(Vec::new());
    let dir = folder("other");
    let file = dir.join("state");
    stopped_under_load(&dir, &file);
    let text = joint("on");
    let with = |a: &str, b: &str| {
        assert!(text.contains(a), "{a}");
        text.replace(a, b)
    };
    let rows = [
        (
            "mesh",
            case("F", [[3, 4, 2], [2, 4, 2]], "condense = \"on\"\nsteps = 2"),
            "mesh",
        ),
        ("material", with("2.0e11", "2.1e11"), "material"),
        (
            "constraint",
            with("components = [\"z\"]", "components = [\"z\", \"y\"]"),
            "constraint",
        ),
        (
            "tie",
            with("[ties.low]", "[ties.low]\nmethod = \"node_to_surface\""),
            "tie",
        ),
        ("friction", with("friction = 0.15", "friction = 0.2"), "contact"),
        (
            "penalty",
            with("friction = 0.15", "friction = 0.15\npenalty = 1.0e16"),
            "contact",
        ),
        (
            "section",
            with("normal = [0.0, 0.0, 1.0]", "normal = [0.0, 0.0, -1.0]"),
            "section of a preload",
        ),
        ("loads", with("5000000.0", "4000000.0"), "friction"),
        ("preload", with("force = 5000.0", "force = 4000.0"), "friction"),
        (
            "stages",
            with("stages = [[\"push\"], []]", "stages = [[\"push\"]]"),
            "friction",
        ),
    ];
    for (what, other, named) in rows {
        let (end, lines) = run(&dir, &other, &from(&file), None);
        let said = match end {
            End::Refused(m) => m,
            _ => "not refused".to_string(),
        };
        let ok = said.contains("checkpoint") && said.contains(named) && lines.is_empty();
        c.holds(&format!("K6 another {what}"), ok, &said);
    }
    // the iterations allowed and the choice to condense may change
    let free = with("condense = \"on\"", "condense = \"off\"\nmax_iterations = 150");
    let (end, _) = run(&dir, &free, &from(&file), None);
    c.holds(
        "K6 without condensing, fewer iterations",
        matches!(end, End::Solved(_)),
        "continued",
    );
    c.finish();
}

/// A miss of the first run on Linux: the normal force of J was 9.3e-5 off (limit 1e-8), as the overlap tolerance leaves it
/// open in a joint with a preload. By the decision rule other loads are refused, so this can not run.
#[test]
#[ignore = "known miss of ADR 1743 K7; other loads are refused"]
fn k7_k8_other_loads_start_from_the_end_of_the_first_known_miss() {
    let mut c = Checks(Vec::new());
    for (kind, full, less) in [("J", "5000000.0", "3750000.0"), ("B", "-20000000.0", "-15000000.0")] {
        let dir = folder(&format!("loads-{kind}"));
        let file = dir.join("state");
        let first = case(kind, cells("1"), "condense = \"on\"");
        assert!(first.contains(full));
        let second = first.replace(full, less);
        let (end, _) = run(&dir, &first, &save(&file), None);
        solved(end);
        let (end, anew) = run(&dir, &second, &Checkpoint::default(), None);
        let fresh = solved(end);
        let (end, lines) = run(&dir, &second, &from(&file), None);
        let r = solved(end);
        println!(
            "{kind}: {} iterations anew, {} from the other load",
            anew.len(),
            lines.len()
        );
        let force = |r: &SolidRun| numbers(&r.report["contacts"]["split"]["normal_force"]);
        c.at_most(
            &format!("K7 {kind}, normal force"),
            far(&force(&fresh), &force(&r)),
            1e-8,
        );
        let tolerance = fresh.setup.bodies.as_ref().unwrap().options.penetration_tolerance;
        let (a, b) = (displacement(&fresh), displacement(&r));
        let most = a.iter().zip(&b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
        c.at_most(
            &format!("K8 {kind}, displacement in tolerances"),
            most / tolerance,
            10.0,
        );
        let said = &r.report["continued"];
        c.holds(
            &format!("K7 {kind}"),
            said["other_loads"] == true,
            &format!("said: {said}"),
        );
    }
    c.finish();
}

/// The decision rule after the miss of K7: without friction other loads are refused too.
#[test]
fn other_loads_and_other_steps_are_refused_without_friction() {
    let mut c = Checks(Vec::new());
    let dir = folder("loads-refused");
    let file = dir.join("state");
    let first = case("J", cells("1"), "condense = \"on\"");
    let (end, _) = run(&dir, &first, &save(&file), None);
    solved(end);
    let less = first.replace("5000000.0", "3750000.0");
    let steps = first.replace("condense = \"on\"", "condense = \"on\"\nsteps = 2");
    for (what, text) in [("loads", less), ("steps", steps)] {
        assert_ne!(text, first);
        let (end, lines) = run(&dir, &text, &from(&file), None);
        let said = match end {
            End::Refused(m) => m,
            _ => "not refused".to_string(),
        };
        c.holds(
            &format!("other {what}"),
            said.contains("it is of other loads") && lines.is_empty(),
            &said,
        );
    }
    c.finish();
}

#[test]
fn k10_a_run_that_saves_has_the_bytes_of_one_that_does_not() {
    let mut c = Checks(Vec::new());
    let dir = folder("bytes");
    let files = || ["case.vtu", "case.json"].map(|f| std::fs::read(dir.join(f)).unwrap());
    let (end, _) = run(&dir, &joint("off"), &Checkpoint::default(), None);
    solved(end);
    let plain = files();
    let every = Checkpoint {
        every: Some(3),
        ..save(&dir.join("state"))
    };
    let (end, _) = run(&dir, &joint("off"), &every, None);
    solved(end);
    c.holds("K10", files() == plain, "the bytes of the .vtu and of the report");
    c.holds("K10", !dir.join("state.part").exists(), "no half file left");
    c.finish();
}
