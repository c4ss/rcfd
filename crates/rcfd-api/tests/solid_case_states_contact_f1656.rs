//! F-1656 (ADR 1737): `[fatigue.states]` in a case with contacts and preloads, without friction. States against static cases
//! (A), closed forms with a gap (B), a locked section (C) and heat (F), the refusals (G), names and lines (H), the estimate
//! (I), a part of two materials with all of it at once (K), and both measures of the mean (L). Every value is printed.
//! Friction and the way to a state (D, E) have a file of their own.

use rcfd_api::solid_case::{cost::Cost, run_solid_case_any, watching, CaseRun, SolidCase, SolidOutcome, SolveLine};
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const E: f64 = 2e11;
const B: f64 = -0.09;
const DESIGN: f64 = 1e6;
const STRENGTH: f64 = 9e8;
const ULTIMATE: f64 = 1.2e9;

fn body(name: &str, origin: [f64; 3], lengths: [f64; 3], divisions: [usize; 3]) -> String {
    format!("[bodies.{name}]\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n")
}

fn material(name: &str, set: &str, e: f64, nu: f64, expansion: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\nexpansion = \
         {expansion:?}\n\n"
    )
}

fn held(sets: &[(&str, &str)]) -> String {
    let one = |(i, (set, k)): (usize, &(&str, &str))| {
        format!("[constraints.c{i:02}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n")
    };
    sets.iter().enumerate().map(one).collect()
}

fn traction(name: &str, set: &str, t: [f64; 3]) -> String {
    format!("[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = {t:?}\n\n")
}

const NUMBERS: &str = "fatigue_strength = 9.0e8\nultimate_strength = 1.2e9\n";
const FILES: &str = "[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n\n";

fn fatigue(keys: &str, states: &str) -> String {
    format!(
        "[fatigue]\nfrequency = 1.0\nfatigue_exponent = {B:?}\ndesign_life = {DESIGN:?}\nfields = true\n{keys}\n\
         [fatigue.states]\n{states}\n\n"
    )
}

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1656").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

type Arrays = Vec<(String, Vec<f64>)>;

struct Done {
    report: Value,
    arrays: Arrays,
    nodes: Vec<[f64; 3]>,
    lines: Vec<SolveLine>,
}

/// The run of a case of `[fatigue.states]` in `dir`.
fn run(dir: &Path, text: &str) -> Result<Done, String> {
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(&case, text).unwrap();
    let lines: Rc<RefCell<Vec<SolveLine>>> = Rc::default();
    let kept = lines.clone();
    let done = watching(
        move |l: &SolveLine| kept.borrow_mut().push(l.clone()),
        || run_solid_case_any(&case, Some(&out)),
    );
    let r = match done {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("not a run of [fatigue]"),
        Err(d) => return Err(d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect()),
    };
    let vtu = std::fs::read_to_string(out.join("r.vtu")).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
        (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
    };
    let mut report = r.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    Ok(Done {
        report,
        arrays: block.split("<DataArray").skip(1).map(array).collect(),
        nodes: r.setup.model.mesh().nodes().to_vec(),
        lines: lines.take(),
    })
}

fn ok(tag: &str, text: &str) -> Done {
    let d = run(&scratch(tag), text).unwrap_or_else(|d| panic!("{tag}: {d}\n{text}"));
    println!("{tag} {:#}", d.report);
    d
}

impl Done {
    fn array(&self, name: &str) -> &[f64] {
        let found = self.arrays.iter().find(|a| a.0 == name);
        &found.unwrap_or_else(|| panic!("no array {name}")).1
    }

    /// The values of the array `name` at the nodes that `wanted` takes.
    fn at(&self, name: &str, wanted: impl Fn(&[f64; 3]) -> bool) -> Vec<f64> {
        let v = self.array(name).iter().zip(&self.nodes);
        v.filter(|(_, p)| wanted(p)).map(|(v, _)| *v).collect()
    }
}

/// Every value of `got` is `want` within `limit`, relative.
fn all(name: &str, got: &[f64], want: f64, limit: f64) {
    assert!(!got.is_empty(), "{name}: no value");
    each(name, got, &vec![want; got.len()], limit);
}

fn each(name: &str, got: &[f64], want: &[f64], limit: f64) {
    assert_eq!(got.len(), want.len(), "{name}");
    let far = |(g, w): (&f64, &f64)| if g == w { 0.0 } else { ((g - w) / w).abs() };
    let worst = got.iter().zip(want).map(far);
    let worst = worst.fold(0.0, |m: f64, d| if d.is_nan() { f64::INFINITY } else { m.max(d) });
    println!("{name}: {worst:e} off (limit {limit:e}), {} values", got.len());
    assert!(worst <= limit, "{name}: {worst:e} above {limit:e}");
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

/// The factor on amplitude and mean together at the design life with Goodman, by hand.
fn goodman(a: f64, m: f64, strength: f64, ultimate: f64) -> f64 {
    let s = strength * (2.0 * DESIGN).powf(B);
    s / (a + s * m.max(0.0) / ultimate)
}

/// The life by hand of an amplitude and a mean.
fn life(a: f64, m: f64) -> f64 {
    0.5 * (a / (1.0 - m.max(0.0) / ULTIMATE) / STRENGTH).powf(1.0 / B)
}

// --------------------------------------------------------------------------------------------- B, F: a gap between two bars

const L1: f64 = 1.0;
const L2: f64 = 0.5;
const GAP: f64 = 2e-4;

/// Two bars in a row along x, held at their outer ends, with a gap between them.
fn bars(materials: &str) -> String {
    body("a", [0.0; 3], [L1, 0.1, 0.1], [4, 1, 1])
        + &body("b", [L1, 0.0, 0.0], [L2, 0.1, 0.1], [3, 1, 1])
        + materials
        + &held(&[
            ("a.xmin", "x"),
            ("b.xmax", "x"),
            ("a.ymin", "y"),
            ("a.zmin", "z"),
            ("b.ymin", "y"),
            ("b.zmin", "z"),
        ])
        + &format!("[contacts.gap]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\ngap = {GAP:?}\n\n")
        + "[contact_solver]\ntolerance = 1.0e-12\n\n"
        + FILES
}

const LOW: f64 = 2e7;
const HIGH: f64 = 8e7;

fn pulled() -> String {
    bars(&material("metal", "all", E, 0.0, 0.0))
        + &traction("high", "a.xmax", [HIGH, 0.0, 0.0])
        + &traction("low", "a.xmax", [LOW, 0.0, 0.0])
}

#[test]
fn b_a_gap_that_closes_in_one_state() {
    let text = pulled() + &fatigue(NUMBERS, "loaded = [\"high\", \"low\"]\nlight = [\"low\"]");
    let d = ok("b", &text);
    let s = LOW + HIGH;
    let p = (s - E * GAP / L1) / (1.0 + L2 / L1);
    let (light, loaded) = (LOW, s - p);
    let (a, m) = (0.5 * (loaded - light), 0.5 * (loaded + light));
    let first = |x: &[f64; 3]| x[0] < 0.9 * L1;
    let found = number(&d.report["largest_damage"]["amplitude"]);
    all("B amplitude", &[found], a, 1e-6);
    all("B mean", &[number(&d.report["largest_damage"]["mean"])], m, 1e-6);
    all("B life", &d.at("life", first), life(a, m), 1e-5);
    all(
        "B safety",
        &d.at("safety_factor", first),
        goodman(a, m, STRENGTH, ULTIMATE),
        1e-6,
    );
    // B2: the state as the sum of two linear solves without the contact
    let added = 0.5 * HIGH;
    println!("B2 amplitude of the sum {added:e}, with the contact {a:e}");
    assert!((added / a - 1.0).abs() > 0.1);
    // I
    let c = cost(&text);
    assert_eq!(c.factorisations.len(), 1);
    assert_eq!(c.factorisations[0].usual, Some([10 * 2, 40 * 2]));
}

#[test]
fn f_a_gap_closed_by_heat_with_strengths_over_temperature() {
    let (expansion, rise) = (1e-5, 100.0);
    // both bars grow alike: beside a bar that keeps its width the end of a wider one is pressed unevenly (amendment 3)
    let materials = material("warm", "a.all", E, 0.0, expansion) + &material("still", "b.all", E, 0.0, expansion);
    let columns = "temperatures = [300.0, 500.0]\nfatigue_strength = [9.0e8, 5.0e8]\n\
                   ultimate_strength = [1.2e9, 8.0e8]\nyield_strength = [6.0e8, 3.0e8]\n\n";
    let d = ok(
        "f",
        &(bars(&materials)
            + &fatigue("", "warm = [\"temperature\"]\ncold = []")
            + &format!("[temperature]\nreference = 300.0\nuniform = {:?}\n\n", 300.0 + rise)
            + "[temperature.materials.warm]\n"
            + columns
            + "[temperature.materials.still]\n"
            + columns),
    );
    let p = E * (expansion * rise * (L1 + L2) - GAP) / (L1 + L2);
    // half way in the tables; the mean is a push, which gives no credit and takes nothing
    let (strength, yielding) = (7e8, 4.5e8);
    all(
        "F safety against fatigue",
        d.array("safety_factor"),
        goodman(0.5 * p, 0.0, strength, 1e9),
        1e-6,
    );
    all(
        "F safety against yield",
        d.array("yield_safety_factor"),
        yielding / p,
        1e-6,
    );
}

// -------------------------------------------------------------------------------------------------- C: a locked section

#[test]
fn c_a_locked_section_and_a_force_beside_it() {
    const SIDE: f64 = 0.1;
    let (area, preload, q) = (SIDE * SIDE, 1e8, 4e7);
    let text = body("a", [0.0; 3], [0.5, SIDE, SIDE], [4, 1, 1])
        + &body("b", [0.5, 0.0, 0.0], [0.5, SIDE, SIDE], [4, 1, 1])
        + &material("metal", "all", E, 0.0, 0.0)
        + &held(&[
            ("a.xmin", "x"),
            ("b.xmax", "x"),
            ("a.ymin", "y"),
            ("a.zmin", "z"),
            ("b.ymin", "y"),
            ("b.zmin", "z"),
        ])
        + "[ties.middle]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\n\n"
        + &format!(
            "[preloads.p]\nelement_set = \"a.all\"\norigin = [0.25, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\nforce = {:?}\n\n",
            preload * area
        )
        + &traction("q", "a.xmax", [q, 0.0, 0.0])
        + FILES
        + &fatigue(NUMBERS, "loaded = [\"q\"]\nrest = []");
    let d = ok("c", &text);
    // the half before the force gets half of it as pull, the other as push
    for (name, sign, wanted) in [("before", 1.0, [0.0, 0.45]), ("behind", -1.0, [0.55, 1.0])] {
        let (a, m) = (0.25 * q, preload + sign * 0.25 * q);
        let here = |x: &[f64; 3]| x[0] >= wanted[0] && x[0] <= wanted[1];
        all(
            &format!("C safety {name}"),
            &d.at("safety_factor", here),
            goodman(a, m, STRENGTH, ULTIMATE),
            1e-6,
        );
        all(&format!("C life {name}"), &d.at("life", here), life(a, m), 1e-5);
    }
    for (k, want) in [(0, preload + 0.5 * q), (1, preload)] {
        let p = &d.report["states"][k]["preloads"]["p"];
        all("C force in the section", &[number(&p["force"])], want * area, 1e-6);
        all("C preload", &[number(&p["preload"])], preload * area, 1e-6);
    }
    let c = cost(&text);
    assert_eq!(c.factorisations[0].times, Some(2));
}

// ------------------------------------------------------------------------- A, H, K: a bolt, two sleeves, a cap and a stop

const REFERENCE: f64 = 300.0;
/// Of the bodies in the order of their names: whether it is of steel.
const BODIES: [(&str, bool); 5] = [
    ("bolt", true),
    ("cap", true),
    ("left", false),
    ("right", false),
    ("stop", false),
];
/// Sigma_f and ultimate strength of steel and of the light metal at the ends of the table, and the yield strengths.
const TABLE: [[[f64; 2]; 3]; 2] = [
    [[5e8, 3e8], [4e8, 3e8], [3e8, 2e8]],
    [[9e8, 6e8], [1.2e9, 9e8], [9e8, 7e8]],
];
const HOTTEST: f64 = 500.0;

/// A bolt that pulls a cap on two sleeves, with a stop over the cap at a small distance.
fn joint(loads: &str) -> String {
    let mut s = body("bolt", [0.03, 0.0, 0.0], [0.02, 0.02, 0.1], [2, 2, 6])
        + &body("cap", [0.0, 0.0, 0.1], [0.08, 0.02, 0.02], [8, 2, 2])
        + &body("left", [0.0; 3], [0.02, 0.02, 0.1], [3, 3, 5])
        + &body("right", [0.06, 0.0, 0.0], [0.02, 0.02, 0.1], [3, 3, 5])
        + &body("stop", [-0.01, -0.01, 0.12], [0.1, 0.04, 0.02], [5, 2, 2]);
    for (name, steel) in BODIES {
        let (e, expansion) = if steel { (2e11, 1.2e-5) } else { (7e10, 2.3e-5) };
        s += &material(name, &format!("{name}.all"), e, 0.3, expansion);
    }
    let ends = ["bolt.zmin", "left.zmin", "right.zmin", "stop.zmax"];
    let ends: Vec<(&str, &str)> = ends.iter().flat_map(|e| ["x", "y", "z"].map(|k| (*e, k))).collect();
    s += &held(&ends);
    s += loads;
    s += "[ties.head]\nsurfaces = [\"bolt.zmax\", \"cap.zmin\"]\n\n";
    for side in ["left", "right"] {
        s += &format!("[contacts.{side}]\nsurfaces = [\"{side}.zmax\", \"cap.zmin\"]\ninterference = 1.0e-6\n\n");
    }
    s + "[contacts.stop]\nsurfaces = [\"cap.zmax\", \"stop.zmin\"]\ngap = 5.0e-5\n\n[contact_solver]\ntolerance = 1.0e-12\n\n\
         [preloads.pull]\nelement_set = \"bolt.all\"\norigin = [0.0, 0.0, 0.05]\nnormal = [0.0, 0.0, 1.0]\nforce = 4.0e4\n\n"
        + FILES
}

fn push() -> String {
    traction("push", "cap.zmin", [0.0, 0.0, 1e7])
}

fn field(source: &str) -> String {
    format!("[temperature]\nreference = {REFERENCE:?}\n{source}\n\n")
}

/// The temperature of a place.
fn warm(x: &[f64; 3]) -> f64 {
    320.0 + 800.0 * x[2] + 200.0 * x[0]
}

/// The displacement of a static case and its stress at the nodes.
fn solved(tag: &str, dir: &Path, text: &str) -> (Vec<f64>, Vec<[f64; 6]>) {
    let case = dir.join(format!("{tag}.toml"));
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("{tag}: not a static run"),
        Err(d) => panic!("{tag}: {d:?}\n{text}"),
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("{tag}: not static")
    };
    let model = &r.setup.model;
    let points = IntegrationPointField::from_result(model, result).unwrap();
    let stress = nodal_average(model, &points, points.stress(), None).unwrap();
    // the values of all three directions at each node, as the .vtu has them
    let dofs = model.dof_map();
    let u = result.displacement_values();
    let at = |n: usize| (0..3).map(move |c| (n, c));
    let nodes = model.mesh().nodes().len();
    let all = (0..nodes).flat_map(at);
    let u = all.map(|(n, c)| dofs.equation(n, c).map_or(0.0, |e| u[e])).collect();
    (u, stress.into_iter().map(|s| s.unwrap()).collect())
}

fn same_bits(name: &str, a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len(), "{name}");
    // a zero has no sign in the text
    let other = a.iter().zip(b).filter(|(x, y)| x != y).count();
    println!("{name}: {other} of {} values differ", a.len());
    assert_eq!(other, 0, "{name}");
}

#[test]
fn a_h_each_state_is_a_static_case() {
    let dir = scratch("a");
    let text = joint(&push()) + &fatigue(NUMBERS, "rest = []\npushed = [\"push\"]");
    let d = run(&dir, &text).unwrap_or_else(|d| panic!("{d}\n{text}"));
    println!("A {:#}", d.report);
    for (name, loads) in [("pushed", push()), ("rest", String::new())] {
        let (u, _) = solved(name, &dir, &joint(&loads));
        same_bits(&format!("A {name}"), d.array(&format!("displacement_{name}")), &u);
    }
    // H: nine nodes of the section are there twice
    let nodes = d.nodes.len();
    assert_eq!(nodes, 3 * 3 * 7 + 9 * 3 * 3 + 2 * (4 * 4 * 6) + 6 * 3 * 3 + 9);
    for state in ["pushed", "rest"] {
        for what in ["contact_pressure", "contact_status"] {
            assert_eq!(d.array(&format!("{what}_{state}")).len(), nodes);
        }
    }
    let states = d.report["states"].as_array().unwrap();
    let names: Vec<&str> = states.iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["pushed", "rest"]);
    for s in states {
        for contact in ["left", "right", "stop"] {
            assert!(s["contacts"][contact]["normal_force"].is_number());
        }
        assert!(s["contact_steps"].is_array() && s["preloads"]["pull"]["force"].is_number());
    }
    assert!(d.report["ties"]["head"]["rows"].is_number() && d.report["passes"].is_null());
    let mut stages: Vec<&str> = d.lines.iter().filter_map(|l| l.value["stage"].as_str()).collect();
    stages.dedup();
    println!("H {stages:?}");
    assert_eq!(stages, ["tightening", "state 'pushed'", "state 'rest'"]);
    let c = cost(&text);
    assert_eq!(c.factorisations[0].usual, Some([10 * 3, 40 * 3]));
}

/// Two parts of a stress by the formulas of the test: the von Mises stress and the sum of the normal stresses.
fn von_mises(s: &[f64; 6]) -> f64 {
    let normal = (s[0] - s[1]).powi(2) + (s[1] - s[2]).powi(2) + (s[2] - s[0]).powi(2);
    (0.5 * normal + 3.0 * (s[3] * s[3] + s[4] * s[4] + s[5] * s[5])).sqrt()
}

fn sum(s: &[f64; 6]) -> f64 {
    s[0] + s[1] + s[2]
}

#[test]
fn k_a_part_with_everything_at_once() {
    let dir = scratch("k");
    let bare = SolidCase::parse_toml_in(&joint(""), &dir).unwrap().build().unwrap();
    let mut rows = String::from("node,temperature\n");
    for (n, x) in bare.model.mesh().nodes().iter().enumerate() {
        rows += &format!("{n},{:?}\n", warm(x));
    }
    std::fs::write(dir.join("field.csv"), rows).unwrap();
    let file = "file = \"field.csv\"";
    let mut text = joint(&push())
        + &fatigue(
            "equivalent = \"sines\"\n",
            "cold = []\nhot = [\"temperature\"]\nloaded = [\"temperature\", \"push\"]",
        )
        + &field(file);
    for (name, steel) in BODIES {
        let [f, u, y] = TABLE[steel as usize];
        text += &format!(
            "[temperature.materials.{name}]\ntemperatures = [{REFERENCE:?}, {HOTTEST:?}]\nfatigue_strength = {f:?}\n\
             ultimate_strength = {u:?}\nyield_strength = {y:?}\n\n"
        );
    }
    let d = run(&dir, &text).unwrap_or_else(|d| panic!("{d}\n{text}"));
    println!("K {:#}", d.report);
    let closed = |k: usize| number(&d.report["states"][k]["contacts"]["stop"]["closed_nodes"]);
    assert!(closed(0) == 0.0 && closed(1) > 0.0, "the gap closes by the heat");

    let cold = field(&format!("uniform = {REFERENCE:?}"));
    let mut stress = Vec::new();
    for (name, loads, field) in [
        ("cold", String::new(), cold),
        ("hot", String::new(), field(file)),
        ("loaded", push(), field(file)),
    ] {
        let (u, s) = solved(name, &dir, &(joint(&loads) + &field));
        same_bits(&format!("K {name}"), d.array(&format!("displacement_{name}")), &u);
        stress.push(s);
    }

    // which body a node is of: they stand one after the other, the doubled nodes of the bolt behind them
    let ends: Vec<usize> = [3 * 3 * 7, 9 * 3 * 3, 4 * 4 * 6, 4 * 4 * 6, 6 * 3 * 3]
        .iter()
        .scan(0, |at, n| {
            *at += n;
            Some(*at)
        })
        .collect();
    let of = |n: usize| ends.iter().position(|e| n < *e).unwrap_or(0);
    let (mut by_sum, mut by_signed, mut lower, mut yielding) = (vec![], vec![], vec![], vec![]);
    for (n, x) in d.nodes.iter().enumerate() {
        let table = TABLE[BODIES[of(n)].1 as usize];
        let at = |t: f64, c: usize| table[c][0] + (table[c][1] - table[c][0]) * (t - REFERENCE) / (HOTTEST - REFERENCE);
        let temperature = [REFERENCE, warm(x), warm(x)];
        let mut least = [f64::INFINITY; 2];
        for i in 0..3 {
            for j in i + 1..3 {
                // the strengths fall with the temperature
                let t = temperature[i].max(temperature[j]);
                let (a, b) = (&stress[i][n], &stress[j][n]);
                let half: [f64; 6] = std::array::from_fn(|c| 0.5 * (a[c] - b[c]));
                let mean: [f64; 6] = std::array::from_fn(|c| 0.5 * (a[c] + b[c]));
                let signed = von_mises(&mean).copysign(sum(&mean));
                for (k, m) in [sum(&mean), signed].into_iter().enumerate() {
                    least[k] = least[k].min(goodman(von_mises(&half), m, at(t, 0), at(t, 1)));
                }
            }
        }
        by_sum.push(least[0]);
        by_signed.push(least[1]);
        lower.push(least[0].min(least[1]));
        let own = (0..3).map(|k| at(temperature[k], 2) / von_mises(&stress[k][n]));
        yielding.push(own.fold(f64::INFINITY, f64::min));
    }
    each("K safety by the sum", d.array("safety_factor"), &by_sum, 1e-9);
    each(
        "K safety by von Mises",
        d.array("safety_factor_von_mises"),
        &by_signed,
        1e-9,
    );
    each("K lower safety", d.array("safety_factor_lower"), &lower, 1e-9);
    each(
        "K safety against yield",
        d.array("yield_safety_factor"),
        &yielding,
        1e-9,
    );
    let signed = by_signed.iter().zip(&by_sum).filter(|(v, s)| v < s).count();
    println!("K {signed} of {} nodes have the lower safety by von Mises", lower.len());
    assert!(signed > 0 && signed < lower.len(), "both measures count");
    let least = lower.iter().copied().fold(f64::INFINITY, f64::min);
    let entry = &d.report["smallest_safety_factor_of_both"];
    all("K least", &[number(&entry["safety_factor"])], least, 1e-9);
    let node = entry["node"].as_u64().unwrap() as usize;
    let steel = BODIES[of(node)].1;
    let t = number(&entry["temperature"]);
    let row = TABLE[steel as usize][0];
    let strength = row[0] + (row[1] - row[0]) * (t - REFERENCE) / (HOTTEST - REFERENCE);
    all(
        "K strength of the worst node",
        &[number(&entry["sigma_f"])],
        strength,
        1e-9,
    );
}

// ------------------------------------------------------------------------------------------ L: both measures of the mean

/// A block under two stresses, MPa, with the strengths 900 and 600 MPa.
fn block(x: f64, y: f64, equivalent: &str) -> String {
    let mut s = String::from("[mesh]\nelement = \"hex8\"\nlengths = [1.0, 1.0, 1.0]\ndivisions = [2, 2, 2]\n\n");
    s += "[materials.metal]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n";
    s += &held(&[("xmin", "x"), ("ymin", "y"), ("zmin", "z")]);
    s += &traction("along", "xmax", [x * 1e6, 0.0, 0.0]);
    s += &traction("across", "ymax", [0.0, y * 1e6, 0.0]);
    let numbers = format!("fatigue_strength = 9.0e8\nultimate_strength = 6.0e8\nequivalent = \"{equivalent}\"\n");
    s + FILES + &fatigue(&numbers, "loaded = [\"along\", \"across\"]\nrest = []")
}

#[test]
fn l_both_measures_from_one_run() {
    const SUM: &str = "sum of the normal stresses";
    const SIGNED: &str = "signed von Mises";
    for (tag, x, y, measure) in [
        ("l_mixed", 100.0, -60.0, SIGNED),
        ("l_two_pulls", 100.0, 60.0, SUM),
        ("l_more_push", -100.0, 60.0, SUM),
        ("l_above_the_strength", 800.0, -640.0, SIGNED),
    ] {
        let d = ok(tag, &block(x, y, "sines"));
        let a = 0.5e6 * (x * x - x * y + y * y).sqrt();
        let m = 0.5e6 * (x + y);
        let by = [m, a.copysign(m)].map(|m| goodman(a, m, 9e8, 6e8));
        all(&format!("{tag} by the sum"), d.array("safety_factor"), by[0], 1e-8);
        all(
            &format!("{tag} by von Mises"),
            d.array("safety_factor_von_mises"),
            by[1],
            1e-8,
        );
        let lower = by[0].min(by[1]);
        all(&format!("{tag} lower"), d.array("safety_factor_lower"), lower, 1e-8);
        let entry = &d.report["smallest_safety_factor_of_both"];
        all(
            &format!("{tag} report"),
            &[number(&entry["safety_factor"])],
            lower,
            1e-8,
        );
        assert_eq!(entry["mean_measure"], measure, "{tag}");
        let old = run(&scratch(&format!("{tag}_old")), &block(x, y, "von_mises"));
        if a < 6e8 {
            let old = old.unwrap_or_else(|d| panic!("{d}"));
            let want = old.array("safety_factor");
            each(
                &format!("{tag} against von_mises"),
                d.array("safety_factor_von_mises"),
                want,
                1e-8,
            );
            assert!(old.report["smallest_safety_factor_of_both"].is_null());
            assert!(old.arrays.iter().all(|a| a.0 != "safety_factor_lower"));
        } else {
            let said = old.err().unwrap();
            println!("{tag}: {said}");
            assert!(said.contains("strength") && by[1] < 1.0);
        }
    }
}

// ----------------------------------------------------------------------------------------------------- G: the refusals

fn cost(text: &str) -> Cost {
    let setup = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    Cost::of(&setup.unwrap_or_else(|d| panic!("{d:?}\n{text}"))).unwrap()
}

/// The refusals of the build: the key and the message.
fn refused(text: &str) -> Vec<(String, String)> {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    let d = built.err().unwrap_or_default();
    d.into_iter().map(|d| (d.path, d.message)).collect()
}

#[test]
fn g_what_is_not_clear_is_refused() {
    let states = fatigue(NUMBERS, "loaded = [\"high\", \"low\"]\nlight = [\"low\"]");
    let rough = |keys: &str| {
        let text = pulled().replace("tolerance = 1.0e-12\n", &format!("tolerance = 1.0e-12\n{keys}"));
        text.replace("gap = 0.0002\n", "gap = 0.0002\nfriction = 0.1\n") + &states
    };
    assert!(rough("").contains("friction = 0.1"));
    let cycle = |list: &str| format!("state_path = \"cycle\"\ncycle = {list}\n");
    let full = cycle("[\"light\", \"loaded\"]");
    let smooth = pulled().replace(
        "tolerance = 1.0e-12\n",
        "tolerance = 1.0e-12\nstate_path = \"separate\"\n",
    );
    let alone = pulled().replace("tolerance = 1.0e-12\n", "tolerance = 1.0e-12\nmax_passes = 5\n");
    let staged = "tolerance = 1.0e-12\nstages = [[\"high\", \"low\"]]\n";
    for (what, text, key, parts) in [
        (
            "no meaning",
            rough(""),
            "contact_solver",
            vec!["\"separate\"", "\"cycle\""],
        ),
        (
            "no friction",
            smooth + &states,
            "contact_solver.state_path",
            vec!["friction"],
        ),
        (
            "no states",
            alone,
            "contact_solver.max_passes",
            vec!["[fatigue.states]"],
        ),
        (
            "stages",
            pulled().replace("tolerance = 1.0e-12\n", staged) + &states,
            "contact_solver.stages",
            vec!["the states"],
        ),
        (
            "no order",
            rough("state_path = \"cycle\"\n"),
            "contact_solver.cycle",
            vec!["required"],
        ),
        (
            "a state left out",
            rough(&cycle("[\"light\"]")),
            "contact_solver.cycle",
            vec!["'loaded' is missing"],
        ),
        (
            "a state twice",
            rough(&cycle("[\"light\", \"loaded\", \"light\"]")),
            "contact_solver.cycle",
            vec!["'light' is there twice"],
        ),
        (
            "an unknown state",
            rough(&cycle("[\"light\", \"loaded\", \"other\"]")),
            "contact_solver.cycle",
            vec!["'other' does not exist", "light, loaded"],
        ),
        (
            "an order for separate states",
            rough("state_path = \"separate\"\ncycle = [\"light\", \"loaded\"]\n"),
            "contact_solver.cycle",
            vec!["cycle"],
        ),
        (
            "a share of 0",
            rough(&(full.clone() + "repeat_tolerance = 0.0\n")),
            "contact_solver.repeat_tolerance",
            vec!["above 0"],
        ),
    ] {
        let d = refused(&text);
        println!("G {what}: {d:?}");
        let own = d.iter().find(|(path, _)| path == key);
        let (_, message) = own.unwrap_or_else(|| panic!("{what}: {d:?}"));
        assert!(parts.iter().all(|p| message.contains(p)), "{what}: {message}");
    }
    assert_eq!(refused(&rough(&full)), []);
}
