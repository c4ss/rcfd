//! F-1669 (ADR 1751): cheaper iterations and further loads of a contact solve with condensed bodies. L2 and L3: against the
//! solve that factors the bodies in every iteration; L4: the bits with one and with four threads; L5: a further load
//! through one handle against a fresh solve; L6, a known miss: its iterations; L7: the same with friction. Every value is printed.

#[path = "f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use rcfd_api::solid_case::SolidCase;
use rcfd_fem::contact::condense::{take_work, Condense, KeptBodies};
use rcfd_fem::contact::{solve, ContactOptions, ContactPair, ContactResult};
use rcfd_fem::SolidModel;
use std::path::Path;

/// L2 and L5: the same discrete problem by two routes.
const SAME: f64 = 1e-8;
/// L2 and L7 with friction: the accepted miss of a point that sticks.
const SAME_WITH_FRICTION: f64 = 1e-6;
/// L3.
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

/// `W`: the joint with its head pulled down by a given way in place of the preload, and `load` times the lift.
fn shortened(size: &str, load: f64, friction: bool) -> String {
    let text = case("J", cells(size), "");
    let from = text.find("[preloads.bolt]").unwrap();
    let to = from + text[from..].find("\n\n").unwrap() + 2;
    let mut text = format!(
        "{}[constraints.nut]\nset = \"nut.zmin\"\ncomponents = [\"z\"]\n\n[constraints.head]\nset = \"head.zmax\"\ncomponents = \
         [\"z\"]\nvalue = -1.0e-5\n\n{}",
        &text[..from],
        &text[to..]
    );
    if friction {
        text = text.replace("interference = 1e-7\n", "interference = 1e-7\nfriction = 0.15\n");
        assert!(text.contains("friction"));
    }
    let loaded = text.replace("5000000.0", &format!("{:?}", 5.0e6 * load));
    assert!(load == 1.0 || loaded != text);
    loaded
}

fn pressed(size: &str, load: f64) -> String {
    let text = case("B", cells(size), "");
    text.replace("-20000000.0", &format!("{:?}", -20.0e6 * load))
}

fn setup(text: &str) -> (SolidModel, Vec<ContactPair>, ContactOptions) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let setup = SolidCase::parse_toml_in(text, dir).unwrap().build().unwrap();
    let bodies = setup.bodies.unwrap();
    let pairs = bodies.contacts.iter().map(|(_, p)| p.clone()).collect();
    (setup.model, pairs, bodies.options)
}

fn solved(text: &str, way: Condense, kept: &KeptBodies) -> ContactResult {
    let (model, pairs, options) = setup(text);
    let mut options = options.condense(way);
    options.kept_bodies = kept.clone();
    solve(&model, &[], &[], &pairs, &options).unwrap()
}

/// A case by its name with so many times its load.
fn loaded(name: &str, load: f64) -> String {
    let (kind, size) = name.split_at(1);
    match kind {
        "W" => shortened(size, load, false),
        _ => pressed(size, load),
    }
}

fn fresh(text: &str) -> ContactResult {
    solved(text, Condense::On, &KeptBodies::default())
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

fn compare(c: &mut Checks, name: &str, a: &ContactResult, b: &ContactResult, limit: f64) {
    let (u, v) = (a.result.displacement_values(), b.result.displacement_values());
    c.at_most(&format!("{name}, displacement"), far(u, v), limit);
    let force = |r: &ContactResult| r.nodes.iter().map(|n| n.pressure).collect::<Vec<_>>();
    let (p, q) = (force(a), force(b));
    println!(
        "{name}, largest difference of a pressure at a point: {:.3e}",
        far(&p, &q)
    );
    let sum = |r: &ContactResult| r.forces.iter().flatten().copied().collect::<Vec<f64>>();
    c.at_most(&format!("{name}, contact force"), far(&sum(a), &sum(b)), limit);
}

fn iterations(r: &ContactResult) -> usize {
    r.steps
        .iter()
        .flat_map(|s| &s.solves)
        .map(|s| s.residuals.len() - 1)
        .sum()
}

fn last_residual(r: &ContactResult) -> f64 {
    let solves = r.steps.iter().flat_map(|s| &s.solves);
    solves.map(|s| *s.residuals.last().unwrap()).fold(0.0, f64::max)
}

#[test]
fn l2_l3_the_same_answers_as_without_condensing() {
    let mut c = Checks(Vec::new());
    for (name, text) in [
        ("W1", shortened("1", 1.0, false)),
        ("B5", pressed("5", 1.0)),
        ("P1", case("P", cells("1"), "")),
    ] {
        let off = solved(&text, Condense::Off, &KeptBodies::default());
        take_work();
        let on = fresh(&text);
        println!("{name}: {} iterations, {:?}", iterations(&on), take_work());
        compare(&mut c, &format!("L2 {name}"), &off, &on, SAME);
        c.at_most(&format!("L3 {name}, residual"), last_residual(&on), RESIDUAL);
        c.holds(
            &format!("L2 {name}"),
            iterations(&off) == iterations(&on),
            "as many iterations",
        );
    }
    let rough = shortened("1", 1.0, true);
    let off = solved(&rough, Condense::Off, &KeptBodies::default());
    compare(&mut c, "L2 W1 with friction", &off, &fresh(&rough), SAME_WITH_FRICTION);
    c.finish();
}

#[test]
fn l4_the_bits_do_not_depend_on_the_threads() {
    let mut c = Checks(Vec::new());
    let text = shortened("5", 1.0, false);
    let bits = |threads: usize| -> Vec<u64> {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        let r = pool.install(|| {
            let r = fresh(&text);
            let w = take_work();
            println!(
                "{threads} threads: {} factors, {} updates, {} steps",
                w.dense_factors, w.updates, w.steps
            );
            assert!(w.updates > 0 && w.dense_factors > 0 && w.steps > 0);
            r
        });
        r.result.displacement_values().iter().map(|v| v.to_bits()).collect()
    };
    let four = bits(4);
    c.holds("L4 four threads twice", four == bits(4), "equal bits");
    c.holds("L4 one thread and four", four == bits(1), "equal bits");
    c.finish();
}

#[test]
fn l5_a_further_load_through_one_handle() {
    let mut c = Checks(Vec::new());
    for name in ["W1", "W5", "B5"] {
        let text = |load: f64| loaded(name, load);
        let kept = KeptBodies::default();
        solved(&text(1.0), Condense::On, &kept);
        for load in [0.75, 1.25, 0.5] {
            let text = text(load);
            let alone = fresh(&text);
            take_work();
            let further = solved(&text, Condense::On, &kept);
            let w = take_work();
            c.holds(&format!("L5 {name} at {load}"), w.condensations == 0, "no condensation");
            compare(&mut c, &format!("L5 {name} at {load}"), &alone, &further, SAME);
            let (a, b) = (iterations(&alone), iterations(&further));
            println!("{name} at {load}: {b} iterations, {a} alone; {w:?}");
        }
        // the same load again
        let again = solved(&text(0.5), Condense::On, &kept);
        compare(
            &mut c,
            &format!("L5 {name}, the same load again"),
            &fresh(&text(0.5)),
            &again,
            SAME,
        );
    }
    c.finish();
}

/// The start from the displacement of the load before is withdrawn (ADR 1751, addendum 1), so a further load takes as many
/// iterations as a fresh one.
#[test]
#[ignore = "known miss of ADR 1751, L6"]
fn l6_a_further_load_takes_fewer_iterations_known_miss() {
    let mut c = Checks(Vec::new());
    let kept = KeptBodies::default();
    solved(&loaded("W5", 1.0), Condense::On, &kept);
    for load in [0.75, 1.25, 0.5] {
        let text = loaded("W5", load);
        let (a, b) = (
            iterations(&fresh(&text)),
            iterations(&solved(&text, Condense::On, &kept)),
        );
        c.holds(
            &format!("L6 W5 at {load}"),
            b < a,
            &format!("{b} iterations in place of {a}"),
        );
    }
    c.finish();
}

#[test]
fn l7_a_further_load_with_friction() {
    let mut c = Checks(Vec::new());
    let kept = KeptBodies::default();
    solved(&shortened("1", 1.0, true), Condense::On, &kept);
    let text = shortened("1", 0.75, true);
    let further = solved(&text, Condense::On, &kept);
    let told = further.condensation.as_ref().is_some_and(|c| c.reused);
    c.holds("L7", told, "the bodies were used again");
    compare(&mut c, "L7", &fresh(&text), &further, SAME_WITH_FRICTION);
    c.finish();
}
