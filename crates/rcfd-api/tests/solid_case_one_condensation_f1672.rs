//! F-1672 (ADR 1754): the tightening of a preload, the loads and the states of `[fatigue.states]` share one condensation. N1 and
//! N5: joints with one, two and a tilted section against the way without condensation; N2: friction in two stages; N3:
//! states; N4: how often the bodies are condensed; N6: the bits by threads; N7: when they are condensed again, and why. Every
//! value is printed.

#[path = "f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidCase, SolidOutcome, SolveLine};
use rcfd_fem::contact::condense::take_work;
use rcfd_fem::contact::{solve, ContactOptions, ContactPair};
use rcfd_fem::SolidModel;
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const SAME: f64 = 1e-8;
const SAME_WITH_FRICTION: f64 = 1e-6;
const SAME_FIELDS: f64 = 1e-7;
const RESIDUAL: f64 = 1e-10;
const ORIGIN: &str = "origin = [0.02, 0.0, 0.0]\nnormal = [0.0, 0.0, 1.0]\n";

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

/// `J` of one thousand nodes whose section has a normal tilted over the same layer of faces.
fn tilted(solver: &str) -> String {
    let text = case("J", cells("1"), solver);
    assert!(text.contains(ORIGIN));
    text.replace(ORIGIN, "origin = [0.02, 0.0, 0.0]\nnormal = [0.1, 0.0, 1.0]\n")
}

/// `J` of one thousand nodes with a second nut, bolt and head at `y = 20 mm`.
fn two_bolts(solver: &str) -> String {
    let mut s = case("J", cells("1"), solver);
    for (name, z, height) in [
        ("nut2", -0.013, 0.008),
        ("bolt2", -0.005, 0.01),
        ("head2", 0.005, 0.008),
    ] {
        s += &format!(
            "\n[bodies.{name}]\nelement = \"tet10\"\norigin = [0.004, 0.02, {z:?}]\nlengths = [0.012, 0.008, \
             {height:?}]\ndivisions = [2, 2, 2]\n"
        );
    }
    for (name, a, b) in [
        ("nut2", "nut2.ymin", "base.ymax"),
        ("head2", "head2.ymin", "cover.ymax"),
        ("low2", "bolt2.zmin", "nut2.zmax"),
        ("high2", "bolt2.zmax", "head2.zmin"),
    ] {
        s += &format!("\n[ties.{name}]\nsurfaces = [\"{a}\", \"{b}\"]\n");
    }
    s + "\n[preloads.bolt2]\nelement_set = \"bolt2.all\"\norigin = [0.0, 0.02, 0.0]\nnormal = [0.0, 0.0, 1.0]\nforce = 4000.0\n"
}

/// `J` of one thousand nodes in three states: without load, with half and with the whole lift.
fn states(solver: &str) -> String {
    let text = case("J", cells("1"), solver);
    let (before, load) = text.split_once("[loads.push]\n").expect("one load");
    let (load, after) = load.split_once("\n\n").expect("a table");
    let load = load.replace("5000000.0", "2500000.0");
    format!(
        "{before}[loads.push]\n{load}\n\n[loads.more]\n{load}\n\n{after}\n[fatigue]\nfrequency = 1.0\nfatigue_strength = \
         9.0e8\nfatigue_exponent = -0.09\ndesign_life = 1.0e6\nmean_stress = \"none\"\nfields = true\n\n[fatigue.states]\nrest \
         = []\nhalf = [\"push\"]\nwhole = [\"push\", \"more\"]\n"
    )
}

struct Done {
    report: Value,
    /// The displacement, or every array of the result file of a run with states.
    fields: Vec<(String, Vec<f64>)>,
    lines: Vec<SolveLine>,
    condensations: usize,
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1672").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(name: &str, text: &str) -> Done {
    let dir = scratch(name);
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let lines: Rc<RefCell<Vec<SolveLine>>> = Rc::default();
    let kept = lines.clone();
    take_work();
    let r = watching(
        move |l: &SolveLine| kept.borrow_mut().push(l.clone()),
        || run_solid_case_any(&file, Some(&dir)),
    );
    let condensations = take_work().condensations;
    let (report, fields) = match r {
        Ok(CaseRun::Solid(r)) => {
            let SolidOutcome::Static { result, .. } = &r.outcome else {
                panic!("not static")
            };
            let moved = result.displacement_values().to_vec();
            (r.report.clone(), vec![("displacement".into(), moved)])
        }
        Ok(CaseRun::Part2(r)) => (r.report.clone(), arrays(&dir.join("case.vtu"))),
        Ok(_) => panic!("{name}: another run"),
        Err(d) => panic!("{name}: {d:?}"),
    };
    Done {
        report,
        fields,
        lines: lines.take(),
        condensations,
    }
}

/// The nodal arrays of a result file.
fn arrays(file: &Path) -> Vec<(String, Vec<f64>)> {
    let vtu = std::fs::read_to_string(file).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
        (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
    };
    block.split("<DataArray").skip(1).map(array).collect()
}

/// The largest difference over the largest value; without bound for a value that is no number on one side alone.
fn far(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let size = a.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    let apart = |(x, y): (&f64, &f64)| {
        let same = x == y || (x.is_nan() && y.is_nan());
        let d = if same { 0.0 } else { (x - y).abs() };
        if d.is_nan() {
            f64::INFINITY
        } else {
            d
        }
    };
    let most = a.iter().zip(b).map(apart).fold(0.0, f64::max);
    if most == 0.0 {
        0.0
    } else {
        most / size
    }
}

fn numbers(v: &Value) -> Vec<f64> {
    let list = v.as_array().map_or(std::slice::from_ref(v), Vec::as_slice);
    list.iter().map(|x| x.as_f64().expect("a number")).collect()
}

/// The largest residual with which a solve of `lines` ended.
fn worst_end(lines: &[SolveLine]) -> f64 {
    let own: Vec<&Value> = lines.iter().map(|l| &l.value).filter(|v| v["note"].is_null()).collect();
    let last = |i: &usize| own.get(i + 1).is_none_or(|next| next["iteration"] == 0);
    let ends = (0..own.len())
        .filter(last)
        .map(|i| own[i]["residual"].as_f64().unwrap());
    ends.fold(0.0, f64::max)
}

/// The case `text` of a way of solving, with the bodies condensed against without.
fn compare(c: &mut Checks, name: &str, text: &dyn Fn(&str) -> String, limit: f64) {
    let [off, on] = ["off", "on"].map(|w| run(&format!("{name}-{w}"), &text(&format!("condense = \"{w}\""))));
    let told = &on.report["contact_condensation"];
    println!("{name} told {told}");
    c.holds(
        &format!("N4 {name}"),
        on.condensations == 1,
        &format!("{} condensations", on.condensations),
    );
    let reused = told["condensed"] == true && told["reused"] == true && told["again"].is_null();
    c.holds(&format!("N4 {name}, told"), reused, "used again");
    let none = off.condensations == 0 && off.report["contact_condensation"].is_null();
    c.holds(&format!("{name}, off"), none, "nothing condensed and nothing told");
    c.at_most(
        &format!("{name}, displacement"),
        far(&off.fields[0].1, &on.fields[0].1),
        limit,
    );
    for key in ["force", "friction_force", "largest_slip"] {
        let of = |d: &Done| d.report["contacts"]["split"][key].clone();
        if !of(&off).is_null() {
            c.at_most(
                &format!("{name}, {key}"),
                far(&numbers(&of(&off)), &numbers(&of(&on))),
                limit,
            );
        }
    }
    for (bolt, entry) in off.report["preloads"].as_object().unwrap() {
        let force = |v: &Value| v["force"].as_f64().unwrap();
        let apart = force(&on.report["preloads"][bolt]) / force(entry) - 1.0;
        c.at_most(&format!("{name}, {bolt}"), apart.abs(), limit);
    }
    if limit == SAME {
        c.at_most(&format!("N5 {name}, residual"), worst_end(&on.lines), RESIDUAL);
    }
}

#[test]
fn n1_n4_n5_a_joint_condenses_once_and_gives_the_same_answer() {
    let mut c = Checks(Vec::new());
    compare(&mut c, "J1", &|s| case("J", cells("1"), s), SAME);
    compare(&mut c, "O1", &tilted, SAME);
    compare(&mut c, "D1", &two_bolts, SAME);
    c.finish();
}

#[test]
fn n1_n4_n5_a_joint_of_five_thousand_nodes() {
    let mut c = Checks(Vec::new());
    compare(&mut c, "J5", &|s| case("J", cells("5"), s), SAME);
    c.finish();
}

#[test]
fn n2_n4_with_friction_in_two_stages() {
    let mut c = Checks(Vec::new());
    compare(&mut c, "F1", &|s| case("F", cells("1"), s), SAME_WITH_FRICTION);
    c.finish();
}

#[test]
fn n3_n4_three_states_share_the_condensation_of_the_tightening() {
    let mut c = Checks(Vec::new());
    let [off, on] = ["off", "on"].map(|w| run(&format!("A1-{w}"), &states(&format!("condense = \"{w}\""))));
    c.holds(
        "N4 A1",
        on.condensations == 1,
        &format!("{} condensations", on.condensations),
    );
    assert!(off.fields.len() > 3, "the fields of the states");
    for (a, b) in off.fields.iter().zip(&on.fields) {
        assert_eq!(a.0, b.0);
        c.at_most(&format!("N3 A1, {}", a.0), far(&a.1, &b.1), SAME_FIELDS);
    }
    let all = on.report["states"].as_array().unwrap();
    assert_eq!(all.len(), 3);
    for s in all {
        let told = &s["contact_condensation"];
        c.holds(
            &format!("N4 A1, {}", s["name"]),
            told["reused"] == true,
            &told.to_string(),
        );
    }
    c.finish();
}

#[test]
fn n6_the_bits_do_not_depend_on_the_threads() {
    let mut c = Checks(Vec::new());
    let text = case("J", cells("5"), "condense = \"on\"");
    let bits = |threads: usize, turn: usize| -> Vec<u64> {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        let done = pool.install(|| run(&format!("J5-{threads}-{turn}"), &text));
        done.fields[0].1.iter().map(|v| v.to_bits()).collect()
    };
    let four = bits(4, 0);
    c.holds("N6 J5, one thread", bits(1, 0) == four, "the bits of four");
    c.holds("N6 J5, again", bits(4, 1) == four, "the bits of the first run");
    c.finish();
}

/// The model, the contacts and the options of a case file without preloads.
fn setup(text: &str) -> (SolidModel, Vec<ContactPair>, ContactOptions) {
    let setup = SolidCase::parse_toml_in(text, &scratch("setup"))
        .unwrap()
        .build()
        .unwrap();
    let bodies = setup.bodies.unwrap();
    let pairs = bodies.contacts.iter().map(|(_, p)| p.clone()).collect();
    (setup.model, pairs, bodies.options)
}

#[test]
fn n7_other_bodies_are_condensed_again_with_the_reason() {
    let mut c = Checks(Vec::new());
    let first = case("B", cells("1"), "condense = \"on\"");
    let side = "[constraints.c3]\nset = \"cover.xmin\"\ncomponents = [\"x\"]\n\n";
    assert!(first.contains(side), "{first}");
    // the block tied on the cover holds it along x
    for (name, second, why) in [
        (
            "another material",
            first.replace("poisson_ratio = 0.3", "poisson_ratio = 0.25"),
            "stiffness",
        ),
        ("a side freed", first.replace(side, ""), "held or tied"),
    ] {
        let (model, pairs, options) = setup(&first);
        solve(&model, &[], &[], &pairs, &options).unwrap();
        let (model, pairs, own) = setup(&second);
        take_work();
        let after = solve(&model, &[], &[], &pairs, &options).unwrap();
        let made = take_work().condensations;
        let told = after.condensation.clone().unwrap();
        let said = told.again.unwrap_or_default();
        let again = made == 1 && !told.reused && said.contains(why);
        c.holds(
            &format!("N7 {name}"),
            again,
            &format!("{made} condensations, since {said}"),
        );
        let fresh = solve(&model, &[], &[], &pairs, &own).unwrap();
        let apart = far(fresh.result.displacement_values(), after.result.displacement_values());
        c.at_most(&format!("N7 {name}, displacement"), apart, SAME);
    }
    c.finish();
}

/// `A2` of ADR 1742: a block 30 micrometres from a held one, pressed against it, and beside them a post with a preload.
fn beside(solver: &str) -> String {
    let mut s = format!(
        "[output]\nvtu = \"case.vtu\"\nreport = \"case.json\"\n\n[materials.metal]\nyoungs_modulus = 2.0e11\npoisson_ratio = \
         0.0\n\n[contact_solver]\nopen_start = true\ntolerance = 1.0e-13\n{solver}\n\n[contacts.face]\nsurfaces = \
         [\"block.xmax\", \"held.xmin\"]\n\n[preloads.bolt]\nelement_set = \"post.all\"\norigin = [0.2, 1.0, 0.0]\nnormal = \
         [1.0, 0.0, 0.0]\nforce = 3.0e4\n\n[loads.push]\nkind = \"traction\"\nset = \"block.xmin\"\ntraction = [1.0e8, 0.0, \
         0.0]\n\n"
    );
    let mut held = vec![("held.xmax", "x"), ("post.xmin", "x"), ("post.xmax", "x")];
    for (name, x, y, sides) in [
        ("block", 0.0, 0.0, ["block.ymin", "block.zmin"]),
        ("held", 0.4 + 3.0e-5, 0.0, ["held.ymin", "held.zmin"]),
        ("post", 0.0, 1.0, ["post.ymin", "post.zmin"]),
    ] {
        s += &format!(
            "[bodies.{name}]\norigin = [{x:?}, {y:?}, 0.0]\nlengths = [0.4, 0.1, 0.1]\ndivisions = [4, 3, 3]\n\n"
        );
        held.extend([(sides[0], "y"), (sides[1], "z")]);
    }
    for (i, (set, k)) in held.into_iter().enumerate() {
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    s
}

#[test]
fn n7_an_open_start_condenses_again_with_the_reason() {
    let mut c = Checks(Vec::new());
    let text = |w: &str| beside(&format!("condense = \"{w}\""));
    let [off, on] = ["off", "on"].map(|w| run(&format!("open-{w}"), &text(w)));
    let told = &on.report["contact_condensation"];
    println!("open start: {} condensations, {told}", on.condensations);
    let again = told["again"].as_str().unwrap_or("");
    c.holds("N7 open start", told["reused"] == false, "condensed again");
    c.holds("N7 open start, why", again.contains("stiffness"), again);
    let apart = far(&off.fields[0].1, &on.fields[0].1);
    c.at_most("N7 open start, displacement", apart, SAME);
    c.finish();
}
