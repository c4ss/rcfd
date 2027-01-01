//! F-1643 (ADR 1724): a contact solve with the bodies condensed against the one that factors them in every iteration. S2: a
//! bolted joint, one with a tied block, a pressed pair and a press fit; S3: friction in two stages; S4: the residuals on the
//! whole model; S5: a second load; S6: the ways back, with the reason. Every value is printed.

#[path = "f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidCase, SolidOutcome, SolidRun, SolveLine};
use rcfd_fem::contact::condense::{take_work, Condense};
use rcfd_fem::contact::{solve, ContactOptions, ContactPair, ContactResult, Kinematics};
use rcfd_fem::SolidModel;
use serde_json::Value;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// S2 and S5: the same discrete problem by two routes.
const SAME: f64 = 1e-8;
/// S3: the accepted miss of a point that sticks.
const SAME_WITH_FRICTION: f64 = 1e-6;
/// S4.
const RESIDUAL: f64 = 1e-10;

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

fn run(name: &str, text: &str) -> (Box<SolidRun>, Vec<SolveLine>) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1643").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let lines: Rc<RefCell<Vec<SolveLine>>> = Rc::default();
    let kept = lines.clone();
    let r = watching(
        move |l: &SolveLine| kept.borrow_mut().push(l.clone()),
        || run_solid_case_any(&file, None),
    );
    match r {
        Ok(CaseRun::Solid(r)) => (r, lines.take()),
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{name}: {d:?}"),
    }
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

fn displacement(r: &SolidRun) -> Vec<f64> {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    result.displacement_values().to_vec()
}

fn numbers(v: &Value) -> Vec<f64> {
    let list = v.as_array().map_or(std::slice::from_ref(v), Vec::as_slice);
    list.iter().map(|x| x.as_f64().expect("a number")).collect()
}

/// The residual with which each solve of `lines` ended.
fn ends(lines: &[SolveLine]) -> Vec<f64> {
    let own: Vec<&Value> = lines.iter().map(|l| &l.value).filter(|v| v["note"].is_null()).collect();
    let last = |i: &usize| own.get(i + 1).is_none_or(|next| next["iteration"] == 0);
    (0..own.len())
        .filter(last)
        .map(|i| own[i]["residual"].as_f64().unwrap())
        .collect()
}

/// `kind` with the bodies condensed against today's way.
fn compare(c: &mut Checks, id: &str, kind: &str, size: &str, limit: f64) {
    let [(off, _), (on, lines)] = ["off", "on"].map(|w| {
        run(
            &format!("{kind}{size}-{w}"),
            &case(kind, cells(size), &format!("condense = \"{w}\"")),
        )
    });
    let name = |what: &str| format!("{id} {kind}{size}, {what}");
    let told = &on.report["contact_condensation"];
    println!("{} {told}", name("told"));
    c.holds(&name("condensed"), told["condensed"] == true, "said");
    c.holds(
        &name("off says nothing"),
        off.report["contact_condensation"].is_null(),
        "no entry",
    );
    c.at_most(
        &name("displacement"),
        far(&displacement(&off), &displacement(&on)),
        limit,
    );
    let of = |r: &SolidRun, k: &str| numbers(&r.report["contacts"]["split"][k]);
    c.at_most(&name("force"), far(&of(&off, "force"), &of(&on, "force")), limit);
    if kind == "F" {
        for k in ["friction_force", "largest_slip"] {
            c.at_most(&name(k), far(&of(&off, k), &of(&on, k)), limit);
        }
    }
    let bolt = |r: &SolidRun| r.report["preloads"]["bolt"]["force"].as_f64();
    if let (Some(a), Some(b)) = (bolt(&off), bolt(&on)) {
        c.at_most(&name("bolt"), (a / b - 1.0).abs(), limit);
    }
    if id == "S2" {
        let worst = ends(&lines).into_iter().fold(0.0, f64::max);
        c.at_most(&format!("S4 {kind}{size}, residual"), worst, RESIDUAL);
    }
}

#[test]
fn s2_s4_the_condensed_bodies_give_the_same_answer() {
    let mut c = Checks(Vec::new());
    for (kind, size) in [("J", "1"), ("T", "1"), ("P", "1"), ("B", "5")] {
        compare(&mut c, "S2", kind, size, SAME);
    }
    c.finish();
}

#[test]
fn s3_with_friction() {
    let mut c = Checks(Vec::new());
    compare(&mut c, "S3", "F", "1", SAME_WITH_FRICTION);
    c.finish();
}

/// The model, the contacts and the options of a case file.
fn setup(text: &str) -> (SolidModel, Vec<ContactPair>, ContactOptions) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let setup = SolidCase::parse_toml_in(text, dir).unwrap().build().unwrap();
    let bodies = setup.bodies.unwrap();
    let pairs = bodies.contacts.iter().map(|(_, p)| p.clone()).collect();
    (setup.model, pairs, bodies.options)
}

#[test]
fn s5_a_second_load_does_not_condense_again() {
    let mut c = Checks(Vec::new());
    let first = case("B", cells("1"), "condense = \"on\"");
    let second = first.replace("-20000000.0", "-35000000.0");
    assert_ne!(first, second);
    let (model, pairs, options) = setup(&first);
    solve(&model, &[], &[], &pairs, &options).unwrap();
    let made = take_work().condensations;
    c.holds("S5 the first load", made == 1, &format!("{made} condensations"));
    let (model, _, _) = setup(&second);
    let kept = solve(&model, &[], &[], &pairs, &options).unwrap();
    let made = take_work().condensations;
    c.holds("S5 the second load", made == 0, &format!("{made} condensations"));
    let told = kept.condensation.as_ref().is_some_and(|c| c.reused);
    c.holds("S5 the second load", told, "told as used again");
    let (_, _, own) = setup(&second);
    let fresh = solve(&model, &[], &[], &pairs, &own).unwrap();
    c.at_most(
        "S5 displacement against a fresh solve",
        far(fresh.result.displacement_values(), kept.result.displacement_values()),
        SAME,
    );
    // another matrix does not take the kept bodies
    take_work();
    let (model, _, _) = setup(&second.replace("poisson_ratio = 0.3", "poisson_ratio = 0.25"));
    solve(&model, &[], &[], &pairs, &options).unwrap();
    let made = take_work().condensations;
    c.holds("S5 another material", made == 1, &format!("{made} condensations"));
    c.finish();
}

#[test]
fn s6_the_ways_back_have_the_bits_of_today_and_say_why() {
    let mut c = Checks(Vec::new());
    let bits = |r: &ContactResult| -> Vec<u64> { r.result.displacement_values().iter().map(|v| v.to_bits()).collect() };
    let mut back =
        |name: &str, text: &str, way: Condense, change: &dyn Fn(ContactOptions) -> ContactOptions, why: &str| {
            let (model, mut pairs, options) = setup(text);
            if name == "coupled friction" {
                pairs = pairs.into_iter().map(|p| p.friction(0.1)).collect();
            }
            let options = change(options);
            let with = |w: Condense| solve(&model, &[], &[], &pairs, &options.clone().condense(w)).unwrap();
            let (off, on) = (with(Condense::Off), with(way));
            c.holds(&format!("S6 {name}, bits"), bits(&off) == bits(&on), "equal");
            let said = on.condensation.and_then(|c| c.refused).unwrap_or_default();
            c.holds(&format!("S6 {name}, reason"), said.contains(why), &said);
        };
    let pressed = case("P", cells("1"), "");
    let flat = case("P", cells("flat"), "");
    back("auto on thin plates", &flat, Condense::Auto, &|o| o, "multiply-adds");
    back(
        "coupled friction",
        &pressed,
        Condense::On,
        &|o| o.coupled_friction(true).max_augmentations(400).max_cycles(200),
        "not symmetric",
    );
    back(
        "total Lagrangian",
        &pressed,
        Condense::On,
        &|o| o.kinematics(Kinematics::TotalLagrangian),
        "not linear",
    );
    c.finish();
}
