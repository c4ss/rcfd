//! F-1658 (ADR 1740): `[damage]`, the damage summed over blocks of different loads. Bars in one direction against sums by
//! hand (A, B, C, G, H), the factor on all loads put back into the case (E), one block of one cycle against
//! `[fatigue.states]` (F), refusals (I), names and the estimate (J). Every value is printed.

use rcfd_api::solid_case::{cost::Cost, run_solid_case_any, CaseRun, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

const E: f64 = 2e11;
const B: f64 = -0.09;
const STRENGTH: f64 = 9e8;
const ULTIMATE: f64 = 1.2e9;
const FILES: &str = "[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n\n";
const NUMBERS: &str = "fatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n";

fn material(name: &str, set: &str, expansion: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {E:?}\npoisson_ratio = 0.0\nexpansion = \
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

/// A bar of the length 1 along x.
fn bar(expansion: f64, sets: &[(&str, &str)]) -> String {
    "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n".to_string()
        + &material("metal", "all", expansion)
        + &held(sets)
        + FILES
}

/// The bar pulled at its end by the loads `(name, stress)`.
fn pulled(loads: &[(&str, f64)]) -> String {
    let all: String = loads.iter().map(|(n, s)| traction(n, "xmax", [*s, 0.0, 0.0])).collect();
    bar(0.0, &[("xmin", "x"), ("ymin", "y"), ("zmin", "z")]) + &all
}

fn fatigue(keys: &str, states: &str) -> String {
    format!("[fatigue]\nfrequency = 1.0\nfields = true\n{keys}\n[fatigue.states]\n{states}\n\n")
}

/// A block; `more` holds further keys.
fn block(name: &str, states: &str, cycles: f64, more: &str) -> String {
    format!("[damage.blocks.{name}]\nstates = [{states}]\ncycles = {cycles:?}\n{more}\n\n")
}

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1658").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Done {
    report: Value,
    arrays: Vec<(String, Vec<f64>)>,
    /// The x of the nodes.
    x: Vec<f64>,
}

fn run(dir: &Path, text: &str) -> Result<Done, String> {
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, Some(&out)) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("not a run of [fatigue]"),
        Err(d) => return Err(d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect()),
    };
    let vtu = std::fs::read_to_string(out.join("r.vtu")).unwrap();
    let points = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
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
        arrays: points.split("<DataArray").skip(1).map(array).collect(),
        x: r.setup.model.mesh().nodes().iter().map(|p| p[0]).collect(),
    })
}

fn ok_in(dir: &Path, tag: &str, text: &str) -> Done {
    let d = run(dir, text).unwrap_or_else(|d| panic!("{tag}: {d}\n{text}"));
    println!("{tag} {:#}", d.report["damage"]);
    d
}

fn ok(tag: &str, text: &str) -> Done {
    ok_in(&scratch(tag), tag, text)
}

impl Done {
    fn array(&self, name: &str) -> &[f64] {
        let found = self.arrays.iter().find(|a| a.0 == name);
        &found.unwrap_or_else(|| panic!("no array {name}")).1
    }

    fn of(&self, path: &str) -> f64 {
        number(self.report["damage"].pointer(path).unwrap_or(&Value::Null))
    }
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn off(got: f64, want: f64) -> f64 {
    if got == want {
        0.0
    } else {
        ((got - want) / want).abs()
    }
}

fn near(name: &str, got: f64, want: f64, limit: f64) {
    println!(
        "{name}: {got:e}, by hand {want:e}, {:e} off (limit {limit:e})",
        off(got, want)
    );
    assert!(off(got, want) <= limit, "{name}: {got:e} for {want:e}");
}

/// Every value of `got` is `want` within `limit`, relative.
fn all(name: &str, got: &[f64], want: f64, limit: f64) {
    assert!(!got.is_empty(), "{name}: no value");
    let worst = got.iter().map(|g| off(*g, want));
    let worst = worst.fold(0.0, |m: f64, d| if d.is_nan() { f64::INFINITY } else { m.max(d) });
    println!("{name}: {worst:e} off (limit {limit:e}), {} values", got.len());
    assert!(worst <= limit, "{name}: {worst:e} above {limit:e}");
}

/// The life by hand between two stresses with the numbers of the file.
fn life(s1: f64, s2: f64) -> f64 {
    let (a, m) = (0.5 * (s1 - s2).abs(), 0.5 * (s1 + s2));
    0.5 * (a / (1.0 - m.max(0.0) / ULTIMATE) / STRENGTH).powf(1.0 / B)
}

// ----------------------------------------------------------------------------------------------------- A: two blocks

const HOLD: f64 = 2e7;
const PULL: f64 = 1e8;

fn two_blocks(factors: &str) -> String {
    pulled(&[("hold", HOLD), ("pull", PULL)])
        + &fatigue(NUMBERS, "loaded = [\"hold\", \"pull\"]\nrest = [\"hold\"]")
        + &block("hard", "\"loaded\", \"rest\"", 2e3, factors)
        + &block("soft", "\"loaded\", \"rest\"", 1e6, "")
}

#[test]
fn a_two_blocks_by_hand() {
    let d = ok("a", &two_blocks("factors = { pull = 1.5 }"));
    let lives = [life(HOLD + 1.5 * PULL, HOLD), life(HOLD + PULL, HOLD)];
    let (hard, soft) = (2e3 / lives[0], 1e6 / lives[1]);
    let sum = hard + soft;
    all("A hard", d.array("damage_hard"), hard, 1e-10);
    all("A soft", d.array("damage_soft"), soft, 1e-10);
    all("A sum", d.array("damage_per_pass"), sum, 1e-10);
    all("A passes", d.array("passes"), 1.0 / sum, 1e-10);
    for (path, want) in [
        ("/per_pass", sum),
        ("/passes", 1.0 / sum),
        ("/allowed_sum", 1.0),
        ("/blocks/hard/life", lives[0]),
        ("/blocks/soft/life", lives[1]),
        ("/blocks/hard/share", hard / sum),
        ("/blocks/soft/share", soft / sum),
        ("/blocks/hard/amplitude", 0.75 * PULL),
        ("/blocks/hard/mean", HOLD + 0.75 * PULL),
        ("/blocks/soft/cycles", 1e6),
    ] {
        near(&format!("A {path}"), d.of(path), want, 1e-10);
    }
    assert!(d.report["damage"]["between"].is_null());
    assert!(d.report["damage"]["below_endurance"].is_null());
    // J: the names of the states, in their order, and the pair of a block
    let states = d.report["states"].as_array().unwrap();
    let names: Vec<&str> = states.iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["hard.loaded", "loaded", "rest"]);
    let pair = d.report["damage"]["blocks"]["hard"]["states"].to_string();
    assert_eq!(pair, "[\"hard.loaded\",\"rest\"]");
    d.array("displacement_hard.loaded");
}

// ------------------------------------------------------------------------------------- B: the cycle between two blocks

/// Two blocks of two states each, with these stresses.
fn four_states(s: [f64; 4]) -> String {
    let loads = [("p1", s[0]), ("p2", s[1]), ("p3", s[2]), ("p4", s[3])];
    pulled(&loads)
        + &fatigue(NUMBERS, "s1 = [\"p1\"]\ns2 = [\"p2\"]\ns3 = [\"p3\"]\ns4 = [\"p4\"]")
        + &block("one", "\"s1\", \"s2\"", 3e4, "")
        + &block("two", "\"s3\", \"s4\"", 5e4, "")
}

const OVERLAP: [f64; 4] = [2e8, 1e8, 1.5e8, 0.0];

#[test]
fn b_the_cycle_between_the_blocks_counts_once() {
    let s = OVERLAP;
    let d = ok("b", &four_states(s));
    let blocks = 3e4 / life(s[0], s[1]) + 5e4 / life(s[2], s[3]);
    let between = 1.0 / life(s[0], s[3]);
    all("B sum", d.array("damage_per_pass"), blocks + between, 1e-10);
    near("B life between", d.of("/between/life"), life(s[0], s[3]), 1e-10);
    near(
        "B share between",
        d.of("/between/share"),
        between / (blocks + between),
        1e-10,
    );
    assert_eq!(d.report["damage"]["between"]["states"].to_string(), "[\"s1\",\"s4\"]");
    assert_eq!(d.of("/between/cycles"), 1.0);
    // one block within the other: no larger cycle
    let s = [2e8, 0.0, 1.5e8, 5e7];
    let d = ok("b2", &four_states(s));
    all(
        "B2 sum",
        d.array("damage_per_pass"),
        3e4 / life(s[0], s[1]) + 5e4 / life(s[2], s[3]),
        1e-10,
    );
    assert!(d.report["damage"]["between"].is_null());
}

// ---------------------------------------------------------------- C: strength and slope over temperature, a field a block

const T: [f64; 3] = [300.0, 400.0, 600.0];
const S: [f64; 3] = [1.5e8, 0.9e8, 0.6e8];
const SLOPE: [f64; 3] = [-0.08, -0.13, -0.10];
const U: [f64; 3] = [8e8, 7e8, 4e8];
const AT: f64 = 1e7;

fn linear(column: &[f64; 3], t: f64) -> f64 {
    let i = usize::from(t > T[1]);
    column[i] + (t - T[i]) / (T[i + 1] - T[i]) * (column[i + 1] - column[i])
}

/// The shortest life between two stresses at two temperatures: that of both ends and of each row between them.
fn hot_life(s1: f64, s2: f64, t1: f64, t2: f64) -> f64 {
    let (a, m) = (0.5 * (s1 - s2).abs(), 0.5 * (s1 + s2));
    let at = |t: f64| AT * (a / (1.0 - m.max(0.0) / linear(&U, t)) / linear(&S, t)).powf(1.0 / linear(&SLOPE, t));
    let rows = T.into_iter().filter(|t| (*t - t1) * (*t - t2) < 0.0);
    rows.chain([t1, t2]).map(at).fold(f64::INFINITY, f64::min)
}

#[test]
fn c_strength_and_slope_over_temperature_with_a_field_for_each_block() {
    let dir = scratch("c");
    let warm = |x: f64| 320.0 + 250.0 * x;
    let text = pulled(&[("hold", HOLD), ("pull", PULL)])
        + &fatigue(
            "",
            "cold = [\"hold\"]\nloaded = [\"hold\", \"pull\", \"temperature\"]\nrest = [\"hold\", \"temperature\"]",
        )
        + "[temperature]\nreference = 300.0\nuniform = 350.0\n\n[temperature.materials.metal]\n"
        + &format!(
            "temperatures = {T:?}\nfatigue_strength = {S:?}\nfatigue_strength_cycles = {AT:?}\nfatigue_exponent = \
             {SLOPE:?}\nultimate_strength = {U:?}\n\n"
        )
        + &block("oven", "\"loaded\", \"rest\"", 2e4, "uniform_temperature = 450.0")
        + &block("start", "\"loaded\", \"cold\"", 1e3, "temperature_file = \"warm.csv\"")
        + &block("usual", "\"loaded\", \"rest\"", 1e5, "");
    // the nodes of the bar, before the field can be written
    let plain = ok("c_plain", &two_blocks(""));
    let line = |(n, x): (usize, &f64)| format!("{n},{:?}\n", warm(*x));
    let csv: String = plain.x.iter().enumerate().map(line).collect();
    std::fs::write(dir.join("warm.csv"), format!("node,temperature\n{csv}")).unwrap();
    let d = ok_in(&dir, "c", &text);
    let high = HOLD + PULL;
    let mut worst = 0.0_f64;
    let mut largest = 0.0_f64;
    for (n, x) in d.x.iter().enumerate() {
        let oven = 2e4 / hot_life(high, HOLD, 450.0, 450.0);
        let start = 1e3 / hot_life(high, HOLD, warm(*x), 300.0);
        let usual = 1e5 / hot_life(high, HOLD, 350.0, 350.0);
        // the pairs in no block together: the same stresses, at other temperatures on the way
        let pairs = [
            (450.0, 300.0),
            (450.0, 350.0),
            (450.0, warm(*x)),
            (350.0, 300.0),
            (350.0, warm(*x)),
        ];
        let between = pairs
            .map(|(a, b)| hot_life(high, HOLD, a, b))
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        let blocks = [2e4 / oven, 1e3 / start, 1e5 / usual]
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        let more = if between < blocks * (1.0 - 1e-9) {
            1.0 / between
        } else {
            0.0
        };
        let sum = oven + start + usual + more;
        worst = worst.max(off(d.array("damage_per_pass")[n], sum));
        worst = worst.max(off(d.array("damage_start")[n], start));
        largest = largest.max(sum);
    }
    println!("C {worst:e} off (limit 1e-10)");
    assert!(worst <= 1e-10, "{worst:e}");
    near("C largest", d.of("/per_pass"), largest, 1e-10);
    assert_eq!(d.of("/blocks/oven/temperature"), 450.0);
    // the entries of [fatigue.states] with the numbers of the line that decides
    let entry = &d.report["largest_damage"];
    let t = number(&entry["temperature"]);
    near(
        "C exponent",
        number(&entry["fatigue_exponent"]),
        linear(&SLOPE, t),
        1e-12,
    );
    let sigma_f = linear(&S, t) / (2.0 * AT).powf(linear(&SLOPE, t));
    near("C sigma_f", number(&entry["sigma_f"]), sigma_f, 1e-12);
}

// ------------------------------------------------------------------------------- E: the factor put back into the loads

/// The factor of `case(1)`, and the damage of `case(factor)`.
fn put_back(tag: &str, allowed: f64, case: impl Fn(f64) -> String) -> f64 {
    let first = ok(&format!("{tag}_1"), &case(1.0));
    let f = first.of("/factor_on_loads");
    let again = ok(&format!("{tag}_2"), &case(f));
    near(
        &format!("{tag} with the factor {f}"),
        again.of("/per_pass"),
        allowed,
        1e-6,
    );
    near(&format!("{tag} factor again"), again.of("/factor_on_loads"), 1.0, 1e-6);
    f
}

/// The bar held at both ends and `rise` K warmer in two states, pulled across.
fn warm_bar(factor: f64, expansion: f64) -> String {
    let more = |f: f64| format!("factors = {{ pull = {f:?} }}");
    bar(expansion, &[("xmin", "x"), ("xmax", "x"), ("ymin", "y"), ("zmin", "z")])
        + &traction("pull", "ymax", [0.0, 1.2e8, 0.0])
        + &fatigue(
            NUMBERS,
            "cold = []\nloaded = [\"pull\", \"temperature\"]\nrest = [\"temperature\"]",
        )
        + "[temperature]\nreference = 300.0\nuniform = 350.0\n\n"
        + &block("run", "\"loaded\", \"rest\"", 1e5, &more(factor))
        + &block("start", "\"loaded\", \"cold\"", 1e3, &more(1.2 * factor))
}

/// A bar of two bodies with a locked section, and a force beside it.
fn bolted(factor: f64) -> String {
    let body = |n: &str, x: f64| {
        format!("[bodies.{n}]\norigin = [{x:?}, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n")
    };
    let ends = [
        ("a.xmin", "x"),
        ("b.xmax", "x"),
        ("a.ymin", "y"),
        ("a.zmin", "z"),
        ("b.ymin", "y"),
        ("b.zmin", "z"),
    ];
    body("a", 0.0)
        + &body("b", 0.5)
        + &material("metal", "all", 0.0)
        + &held(&ends)
        + "[ties.middle]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\n\n[preloads.p]\nelement_set = \"a.all\"\norigin = [0.25, \
           0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\nforce = 1.0e6\n\n"
        + &traction("q", "a.xmax", [2e8, 0.0, 0.0])
        + FILES
        + &fatigue(NUMBERS, "loaded = [\"q\"]\nrest = []")
        + &block("hard", "\"loaded\", \"rest\"", 1e3, &format!("factors = {{ q = {:?} }}", 1.5 * factor))
        + &block("soft", "\"loaded\", \"rest\"", 1e6, &format!("factors = {{ q = {factor:?} }}"))
}

#[test]
fn e_the_factor_on_the_loads_gives_the_allowed_sum() {
    put_back("e_plain", 1.0, |f| {
        let more = |x: f64| format!("factors = {{ pull = {:?}, hold = {f:?} }}", x * f);
        pulled(&[("hold", HOLD), ("pull", PULL)])
            + &fatigue(NUMBERS, "loaded = [\"hold\", \"pull\"]\nrest = [\"hold\"]")
            + "[damage]\nallowed_sum = 1.0\n\n"
            + &block("hard", "\"loaded\", \"rest\"", 2e3, &more(1.5))
            + &block("soft", "\"loaded\", \"rest\"", 1e6, &more(1.0))
    });
    // with a cycle between the blocks
    put_back("e_between", 1.0, |f| four_states(OVERLAP.map(|s| s * f)));
    put_back("e_bolted", 0.7, |f| bolted(f) + "[damage]\nallowed_sum = 0.7\n\n");
    let f = put_back("e_warm", 1.0, |f| warm_bar(f, 1e-5));
    // E2: the heat stress multiplied too
    let d = ok("e2", &warm_bar(f, 1e-5 * f));
    println!("E2 {:e} for 1", d.of("/per_pass"));
    assert!(off(d.of("/per_pass"), 1.0) > 0.01);
}

// ------------------------------------------------------------------------------------- F: one block with one cycle

#[test]
fn f_one_block_of_one_cycle_is_the_check_of_the_states() {
    let states = "cold = []\nloaded = [\"pull\", \"temperature\"]\nrest = [\"temperature\"]";
    let table = "[temperature.materials.metal]\ntemperatures = [300.0, 500.0]\nfatigue_strength = [9.0e8, 5.0e8]\n\
                 ultimate_strength = [1.2e9, 8.0e8]\nyield_strength = [6.0e8, 3.0e8]\n\n";
    let one = "\"cold\", \"loaded\", \"rest\"";
    let hot = bar(1e-5, &[("xmin", "x"), ("xmax", "x"), ("ymin", "y"), ("zmin", "z")])
        + &traction("pull", "ymax", [0.0, 1.2e8, 0.0])
        + "[temperature]\nreference = 300.0\nuniform = 350.0\n\n";
    let design = "design_life = 1.0e6\n";
    let cases = [
        (
            "f_plain",
            four_states(OVERLAP).split("[damage").next().unwrap().to_string(),
            "\"s1\", \"s2\", \"s3\", \"s4\"",
        ),
        (
            "f_numbers",
            hot.clone() + &fatigue(&format!("{NUMBERS}{design}"), states),
            one,
        ),
        (
            "f_table",
            hot + table + &fatigue(&format!("fatigue_exponent = {B:?}\n{design}"), states),
            one,
        ),
    ];
    for (tag, text, of) in cases {
        let alone = ok(&format!("{tag}_alone"), &text);
        let mut with = ok(tag, &(text + &block("one", of, 1.0, "")));
        for (d, l) in with.array("damage_per_pass").iter().zip(alone.array("life")) {
            assert_eq!(*d, 1.0 / l, "{tag}");
        }
        for a in &alone.arrays {
            assert_eq!(with.array(&a.0), &a.1[..], "{tag} {}", a.0);
        }
        with.report.as_object_mut().unwrap().remove("damage").unwrap();
        assert_eq!(with.report, alone.report, "{tag}");
    }
}

// ------------------------------------------------------------------------------------------ G: below the endurance limit

#[test]
fn g_cycles_below_the_endurance_limit() {
    let hard = 2e3 / life(HOLD + 1.5 * PULL, HOLD);
    let soft = 1e6 / life(HOLD + PULL, HOLD);
    let base = two_blocks("factors = { pull = 1.5 }").replace(NUMBERS, &format!("{NUMBERS}endurance = 6.0e7\n"));
    for (key, soft) in [("no_damage", 0.0), ("same_slope", soft)] {
        let d = ok(key, &format!("{base}[damage]\nbelow_endurance = \"{key}\"\n\n"));
        near(&format!("G {key}"), d.of("/per_pass"), hard + soft, 1e-10);
        near(
            &format!("G {key} share"),
            d.of("/blocks/soft/share"),
            soft / (hard + soft),
            1e-10,
        );
        assert_eq!(d.report["damage"]["blocks"]["soft"]["life"] == "infinite", soft == 0.0);
        assert_eq!(d.report["damage"]["below_endurance"], *key);
    }
}

// ------------------------------------------------------------------------------- H: a gap that one block closes, J: the cost

const GAP: f64 = 2e-4;
const HIGH: f64 = 1.5e7;
const TIMES: f64 = 6.0;

/// Two bars in a row with a gap between them.
fn gap() -> String {
    let body = |n: &str, x: f64, l: f64, k: usize| {
        format!("[bodies.{n}]\norigin = [{x:?}, 0.0, 0.0]\nlengths = [{l:?}, 0.1, 0.1]\ndivisions = [{k}, 1, 1]\n\n")
    };
    let ends = [
        ("a.xmin", "x"),
        ("b.xmax", "x"),
        ("a.ymin", "y"),
        ("a.zmin", "z"),
        ("b.ymin", "y"),
        ("b.zmin", "z"),
    ];
    body("a", 0.0, 1.0, 4)
        + &body("b", 1.0, 0.5, 3)
        + &material("metal", "all", 0.0)
        + &held(&ends)
        + &format!("[contacts.gap]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\ngap = {GAP:?}\n\n")
        + "[contact_solver]\ntolerance = 1.0e-12\n\n"
        + FILES
        + &traction("high", "a.xmax", [HIGH, 0.0, 0.0])
        + &traction("low", "a.xmax", [HOLD, 0.0, 0.0])
        + &fatigue(NUMBERS, "light = [\"low\"]\nloaded = [\"high\", \"low\"]")
        + &block(
            "hard",
            "\"loaded\", \"light\"",
            1e6,
            &format!("factors = {{ high = {TIMES:?} }}"),
        )
        + &block("soft", "\"loaded\", \"light\"", 1e9, "")
}

#[test]
fn h_a_gap_that_one_block_closes() {
    let d = ok("h", &gap());
    let first: Vec<f64> = d
        .array("damage_per_pass")
        .iter()
        .zip(&d.x)
        .filter(|(_, x)| **x < 0.9)
        .map(|v| *v.0)
        .collect();
    let pull = HOLD + TIMES * HIGH;
    // what the second bar takes once the gap is closed
    let push = (pull - E * GAP) / 1.5;
    assert!(HOLD + HIGH < E * GAP && push > 0.0);
    let soft = 1e9 / life(HOLD + HIGH, HOLD);
    let want = 1e6 / life(pull - push, HOLD) + soft;
    all("H sum", &first, want, 1e-5);
    // H2: the stress of the first block times its factor, as without a contact
    let straight = 1e6 / life(pull, HOLD) + soft;
    println!("H2 {straight:e} for {want:e}");
    assert!(off(straight, want) > 0.1);
    assert!(d.report["damage"]["factor_on_loads"].is_null());
    assert!(d.report["damage"]["factor_note"]
        .as_str()
        .unwrap()
        .contains("[contacts]"));
    // J: three states to solve, of the contact as of a section
    let cost = |text: &str| {
        let setup = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
        Cost::of(&setup.unwrap_or_else(|d| panic!("{d:?}\n{text}"))).unwrap()
    };
    assert_eq!(cost(&gap()).factorisations[0].usual, Some([10 * 3, 40 * 3]));
}

// --------------------------------------------------------------------------------------------- J: a shared node

#[test]
fn j_the_material_at_a_node_that_two_materials_share() {
    use rcfd_fem::builders::hex_box;
    use rcfd_io::native_mesh::{write_file, NativeMesh};
    let mut mesh = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let middle = |e: usize| mesh.element_nodes(e).iter().map(|&n| mesh.nodes()[n][0]).sum::<f64>() / 8.0;
    let (left, right): (Vec<usize>, Vec<usize>) = (0..mesh.n_elements()).partition(|&e| middle(e) < 1.0);
    mesh.add_element_set("left", left).unwrap();
    mesh.add_element_set("right", right).unwrap();
    let dir = scratch("j");
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    // the right half has the lower strength, so it decides at the nodes they share too; its expansion, idle at the reference
    // temperature, makes it another material for the stress, so that these nodes have a place for each
    let table = |n: &str, s: f64| format!("[temperature.materials.{n}]\nfatigue_strength = [{s:?}]\n\n");
    let text = "[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n".to_string()
        + &material("strong", "left", 0.0)
        + &material("weak", "right", 1.2e-5)
        + &held(&[("xmin", "x"), ("ymin", "y"), ("zmin", "z")])
        + FILES
        + &traction("pull", "xmax", [PULL, 0.0, 0.0])
        + "[temperature]\nreference = 300.0\nuniform = 300.0\n\n"
        + &table("strong", 9e8)
        + &table("weak", 6e8)
        + &fatigue(
            "fatigue_exponent = -0.09\nultimate_strength = 1.2e9\n",
            "loaded = [\"pull\", \"temperature\"]\nrest = [\"temperature\"]",
        )
        + &block("only", "\"loaded\", \"rest\"", 1e5, "");
    let d = ok_in(&dir, "j", &text);
    assert_eq!(d.report["damage"]["material"], "weak");
    let ratio = (6e8_f64 / 9e8).powf(1.0 / B);
    for (x, v) in d.x.iter().zip(d.array("damage_per_pass")) {
        let strength = if *x < 0.9 { ratio } else { 1.0 };
        near("J", *v, 1e5 / life(PULL, 0.0) * ratio / strength, 1e-10);
    }
}

// ------------------------------------------------------------------------------------------------------- I: refusals

fn refused(text: &str) -> Vec<(String, String)> {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    let d = built.err().unwrap_or_default();
    d.into_iter().map(|d| (d.path, d.message)).collect()
}

#[test]
fn i_refusals_at_their_keys() {
    let good = two_blocks("factors = { pull = 1.5 }");
    assert_eq!(refused(&good), []);
    let hard = "damage.blocks.hard";
    let limit = format!("{NUMBERS}endurance = 6.0e7\n");
    let hot = good.replace("rest = [\"hold\"]", "rest = [\"hold\", \"temperature\"]")
        + "[temperature]\nreference = 300.0\nuniform = 300.0\n\n";
    assert_eq!(refused(&hot), []);
    let in_hard = |text: &str, more: &str| text.replace("cycles = 2000.0\n", &format!("cycles = 2000.0\n{more}\n"));
    let slope = |rows: &str| hot.clone() + &format!("[temperature.materials.metal]\n{rows}\n\n");
    let own = slope("temperatures = [300.0, 400.0]\nfatigue_exponent = [-0.09, -0.1]");
    let rough = gap().replace("gap = 0.0002", "gap = 0.0002\nfriction = 0.1").replace(
        "tolerance = 1.0e-12",
        "tolerance = 1.0e-12\nstate_path = \"cycle\"\ncycle = [\"light\", \"loaded\"]",
    );
    let cases: Vec<(&str, String, String, &str)> = vec![
        (
            "no states",
            format!("{hard}.states"),
            good.replacen("states = [\"loaded\", \"rest\"]", "states = [\"loaded\"]", 1),
            "two or more",
        ),
        (
            "unknown state",
            format!("{hard}.states"),
            good.replacen("[\"loaded\", \"rest\"]", "[\"loaded\", \"idle\"]", 1),
            "idle",
        ),
        (
            "twice",
            format!("{hard}.states"),
            good.replacen("[\"loaded\", \"rest\"]", "[\"loaded\", \"loaded\"]", 1),
            "twice",
        ),
        (
            "cycles",
            format!("{hard}.cycles"),
            good.replace("cycles = 2000.0", "cycles = 0.0"),
            "above 0",
        ),
        (
            "no cycles",
            hard.into(),
            good.replace("cycles = 2000.0\n", ""),
            "cycles",
        ),
        (
            "unknown load",
            format!("{hard}.factors.push"),
            good.replace("pull = 1.5", "push = 1.5"),
            "push",
        ),
        (
            "factor on heat",
            format!("{hard}.factors.temperature"),
            hot.replace("pull = 1.5", "temperature = 1.5"),
            "uniform_temperature",
        ),
        (
            "state in no block",
            "fatigue.states.idle".into(),
            good.replace("rest = [\"hold\"]", "rest = [\"hold\"]\nidle = []"),
            "in no block",
        ),
        (
            "a taken name",
            "damage.blocks.rate".into(),
            good.replace("blocks.hard", "blocks.rate"),
            "damage_rate",
        ),
        (
            "allowed sum",
            "damage.allowed_sum".into(),
            format!("{good}[damage]\nallowed_sum = 0.0\n"),
            "above 0",
        ),
        (
            "limit",
            "damage".into(),
            good.replace(NUMBERS, &limit),
            "below_endurance",
        ),
        (
            "no limit",
            "damage.below_endurance".into(),
            format!("{good}[damage]\nbelow_endurance = \"no_damage\"\n"),
            "has none",
        ),
        (
            "no field",
            format!("{hard}.uniform_temperature"),
            in_hard(&good, "uniform_temperature = 400.0"),
            "[temperature]",
        ),
        (
            "two fields",
            format!("{hard}.temperature_file"),
            in_hard(&hot, "uniform_temperature = 400.0\ntemperature_file = \"a.csv\""),
            "one field",
        ),
        (
            "no file",
            format!("{hard}.temperature_file"),
            in_hard(&hot, "temperature_file = \"none.csv\""),
            "none.csv",
        ),
        (
            "unused field",
            format!("{hard}.uniform_temperature"),
            in_hard(
                &(good.clone() + "[temperature]\nreference = 300.0\nuniform = 300.0\n\n"),
                "uniform_temperature = 400.0",
            ),
            "no state of this block",
        ),
        (
            "slope above 0",
            "temperature.materials.metal.fatigue_exponent".into(),
            slope("fatigue_exponent = [0.1]"),
            "below 0",
        ),
        (
            "slope and number",
            "fatigue.fatigue_exponent".into(),
            own.clone(),
            "no material uses it",
        ),
        (
            "slope and one limit",
            "fatigue.endurance".into(),
            own.replace("fatigue_exponent = -0.09\n", "endurance = 6.0e7\n"),
            "endurance",
        ),
        (
            "no slope",
            "fatigue.fatigue_exponent".into(),
            good.replace("fatigue_exponent = -0.09\n", ""),
            "required",
        ),
        (
            "without states",
            "damage".into(),
            pulled(&[("pull", PULL)]) + &block("hard", "\"a\", \"b\"", 1.0, ""),
            "[fatigue.states]",
        ),
        ("cycle", "damage".into(), rough, "cycle"),
    ];
    // an error of the whole table stands at its first block
    let whole = SolidCase::parse_toml_in(&good.replace(NUMBERS, &limit), Path::new("."));
    assert!(whole.err().unwrap().iter().all(|d| d.line.is_some()));
    for (name, path, text, part) in cases {
        let found = refused(&text);
        println!("I {name}: {found:?}");
        assert!(
            found.iter().any(|(p, m)| *p == path && m.contains(part)),
            "{name}: {found:?}\n{text}"
        );
    }
    assert_eq!(refused(&own.replace("fatigue_exponent = -0.09\n", "")), []);
}
