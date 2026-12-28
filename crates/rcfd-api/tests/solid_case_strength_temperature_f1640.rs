//! F-1640 (ADR 1721): fatigue and yield safety with strengths over temperature. A bar whose weakest place is not that of the
//! largest stress (A, A2), a restrained bar with heat stress as mean stress (B), a strength with a dip (C), the bits of the
//! number (D, E), the refusals (F, M), the names (G), strengths at a number of cycles (K, L). Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const B: f64 = -0.09;
const DESIGN: f64 = 1e6;
/// The largest body force stress of a bar of length 1: density times acceleration.
const WEIGHT: f64 = 20e6;

/// A bar of Tet10 along x, 1.0 by 0.2 by 0.2, on three symmetry planes, without a Poisson ratio; `material`: more keys.
fn bar(material: &str) -> String {
    let mut s = format!(
        "[mesh]\nelement = \"tet10\"\nlengths = [1.0, 0.2, 0.2]\ndivisions = [6, 1, 1]\n\n[materials.metal]\n\
         youngs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 1.0e4\n{material}\n"
    );
    for c in ["x", "y", "z"] {
        s += &format!("[constraints.{c}]\nset = \"{c}min\"\ncomponents = [\"{c}\"]\n\n");
    }
    s
}

const GRAVITY: &str = "[loads.weight]\nkind = \"gravity\"\nacceleration = [2.0e3, 0.0, 0.0]\n\n";
const PULL: &str = "[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e8, 0.0, 0.0]\n\n";
const FILES: &str = "\n[output]\nvtu = \"result.vtu\"\nreport = \"result.json\"\n";

/// `[fatigue]` with the numbers `keys`.
fn fatigue(keys: &str, states: &str) -> String {
    format!(
        "[fatigue]\nfrequency = 10.0\nfatigue_exponent = {B:?}\ndesign_life = {DESIGN:?}\nfields = true\n{keys}\n\
         [fatigue.states]\n{states}\n\n"
    )
}

type Arrays = Vec<(String, Vec<f64>)>;

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1640").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The report without the names of the files and the point arrays of the `.vtu`.
fn run_in(dir: &Path, text: &str) -> Result<(Value, Arrays), String> {
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, Some(&out)) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("not a run of [fatigue]"),
        Err(d) => return Err(format!("{d:?}")),
    };
    let mut report = r.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    let vtu = std::fs::read_to_string(out.join("result.vtu")).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let body = rest.split("</DataArray>").next().unwrap();
        let values = body.split_whitespace().map(|x| x.parse().unwrap()).collect();
        (name.to_string(), values)
    };
    Ok((report, block.split("<DataArray").skip(1).map(array).collect()))
}

fn ok(tag: &str, text: &str) -> (Value, Arrays) {
    run_in(&scratch(tag), text).unwrap_or_else(|d| panic!("{tag}: {d}\n{text}"))
}

fn array<'a>(arrays: &'a [(String, Vec<f64>)], name: &str) -> &'a [f64] {
    let found = arrays.iter().find(|a| a.0 == name);
    &found.unwrap_or_else(|| panic!("no array {name}")).1
}

/// The largest relative difference is at most `limit`.
fn close(name: &str, got: &[f64], want: &[f64], limit: f64) {
    assert_eq!(got.len(), want.len(), "{name}");
    let far = |(g, w): (&f64, &f64)| if g == w { 0.0 } else { ((g - w) / w).abs() };
    let worst = got
        .iter()
        .zip(want)
        .map(far)
        .fold(0.0, |m: f64, d| if d.is_nan() { f64::NAN } else { m.max(d) });
    println!("{name}: {worst:e}, limit {limit:e}, {} values", got.len());
    assert!(worst <= limit, "{name}: {worst:e} above {limit:e}");
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

/// The x of the nodes of a case.
fn places(text: &str) -> Vec<f64> {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    let setup = built.unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    setup.model.mesh().nodes().iter().map(|p| p[0]).collect()
}

/// The amplitude that the curve allows at the design life.
fn allowed(strength: f64) -> f64 {
    strength * (2.0 * DESIGN).powf(B)
}

/// The factor on the whole stress between `s1` and `s2` with Goodman, by hand.
fn goodman(s1: f64, s2: f64, strength: f64, ultimate: f64) -> f64 {
    let (a, m, s) = (0.5 * (s1 - s2).abs(), 0.5 * (s1 + s2), allowed(strength));
    s / (a + s * m.max(0.0) / ultimate)
}

/// Linear from `a` to `b`.
fn line(a: f64, b: f64, x: f64) -> f64 {
    a + (b - a) * x
}

const TABLES: &str =
    "[temperature.materials.metal]\ntemperatures = [300.0, 500.0]\nfatigue_strength = [9.0e8, 5.0e8]\n\
                      ultimate_strength = [6.0e8, 4.0e8]\nyield_strength = [4.0e8, 2.5e8]\n";

/// The bar of A under its weight and a pull, with the field that `source` gives.
fn weight_on_a_bar(tag: &str, dir: &Path, source: &str, tables: &str) {
    let text = bar("")
        + GRAVITY
        + PULL
        + &fatigue(
            "",
            "loaded = [\"temperature\", \"pull\", \"weight\"]\nrest = [\"temperature\"]",
        )
        + &format!("[temperature]\nreference = 300.0\n{source}\n{tables}")
        + FILES;
    let x = places(&text.replace(source, "uniform = 300.0\n"));
    let (report, arrays) = run_in(dir, &text).unwrap_or_else(|d| panic!("{tag}: {d}\n{text}"));
    println!("{tag} {report:#}");
    let stress = |x: f64| 1e8 + WEIGHT * (1.0 - x);
    let of = |f: &dyn Fn(f64) -> f64| x.iter().map(|&x| f(x)).collect::<Vec<_>>();
    let safety = of(&|x| goodman(stress(x), 0.0, line(9e8, 5e8, x), line(6e8, 4e8, x)));
    let yielding = of(&|x| line(4e8, 2.5e8, x) / stress(x));
    let field = of(&|x| line(300.0, 500.0, x));
    close("temperature", array(&arrays, "temperature"), &field, 1e-9);
    close("safety", array(&arrays, "safety_factor"), &safety, 1e-8);
    close("yield", array(&arrays, "yield_safety_factor"), &yielding, 1e-8);
    // the largest stress is at the root, the weakest place at the end
    assert!(stress(0.0) > stress(1.0));
    let (least, first) = (
        &report["smallest_safety_factor"],
        &report["smallest_yield_safety_factor"],
    );
    for (entry, want) in [(least, goodman(1e8, 0.0, 5e8, 4e8)), (first, 2.5)] {
        assert_eq!(number(&entry["position"][0]), 1.0, "{entry}");
        close("smallest", &[number(&entry["safety_factor"])], &[want], 1e-8);
        close("its temperature", &[number(&entry["temperature"])], &[500.0], 1e-9);
    }
    for (entry, key, want) in [
        (least, "sigma_f", 5e8),
        (least, "ultimate_strength", 4e8),
        (least, "strength_at_design_life", allowed(5e8)),
        (first, "yield_strength", 2.5e8),
        (first, "von_mises", 1e8),
    ] {
        close(key, &[number(&entry[key])], &[want], 1e-8);
    }
    assert_eq!(least["states"], json!(["loaded", "rest"]));
    assert_eq!(first["state"], "loaded");
}

#[test]
fn a_the_weakest_place_is_not_that_of_the_largest_stress() {
    let dir = scratch("a");
    let nodes = places(&(bar("") + GRAVITY));
    let mut csv = String::from("node,temperature\n");
    for (n, x) in nodes.iter().enumerate() {
        csv += &format!("{n},{:?}\n", line(300.0, 500.0, *x));
    }
    std::fs::write(dir.join("field.csv"), csv).unwrap();
    weight_on_a_bar("A", &dir, "file = \"field.csv\"\n", TABLES);
}

#[test]
fn a2_with_the_heat_solution_of_the_case() {
    let ends = "\n[temperature.boundaries.cold]\nsurface = \"xmin\"\ntemperature = 300.0\n\n\
                [temperature.boundaries.hot]\nsurface = \"xmax\"\ntemperature = 500.0\n";
    // the table reaches a little beyond the ends, for the rounding of the heat solution
    let wide = "[temperature.materials.metal]\ntemperatures = [200.0, 600.0]\nfatigue_strength = [1.1e9, 3.0e8]\n\
                ultimate_strength = [7.0e8, 3.0e8]\nyield_strength = [4.75e8, 1.75e8]\nconductivity = [40.0, 40.0]\n";
    weight_on_a_bar("A2", &scratch("a2"), ends, wide);
}

/// The restrained bar of B, 50 K below its reference.
fn restrained(states: &str) -> String {
    bar("expansion = 1.0e-5\n")
        + "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n"
        + GRAVITY
        + &fatigue("", states)
        + "[temperature]\nreference = 300.0\nuniform = 250.0\n\n[temperature.materials.metal]\n\
           temperatures = [200.0, 400.0]\nyoungs_modulus = [2.0e11, 1.8e11]\nfatigue_strength = [9.0e8, 5.0e8]\n\
           ultimate_strength = [6.0e8, 4.0e8]\nyield_strength = [4.0e8, 2.0e8]\n"
        + FILES
}

#[test]
fn b_heat_stress_is_the_mean_stress_of_a_restrained_bar() {
    let at = |a: f64, b: f64, t: f64| line(a, b, (t - 200.0) / 200.0);
    let (sf, su, sy) = (|t| at(9e8, 5e8, t), |t| at(6e8, 4e8, t), |t| at(4e8, 2e8, t));
    let heat = 1.95e11 * 1e-5 * 50.0;
    let weight = |x: f64| WEIGHT * (0.5 - x);
    // the field in both states: the heat stress is mean stress alone
    let text = restrained("shaken = [\"temperature\", \"weight\"]\nstill = [\"temperature\"]");
    let x = places(&text);
    let (report, arrays) = ok("b-both", &text);
    println!("B both {report:#}");
    let of = |f: &dyn Fn(f64) -> f64| x.iter().map(|&x| f(x)).collect::<Vec<_>>();
    let safety = of(&|x| goodman(heat + weight(x), heat, sf(250.0), su(250.0)));
    close("safety, both", array(&arrays, "safety_factor"), &safety, 1e-8);
    let yielding = of(&|x| sy(250.0) / heat.max(heat + weight(x)));
    close("yield, both", array(&arrays, "yield_safety_factor"), &yielding, 1e-8);
    // the field in one state: its half is amplitude, and the strength is that of the hotter state, at 300 K
    let text = restrained("cold = [\"temperature\", \"weight\"]\nwarm = [\"weight\"]");
    let (report, arrays) = ok("b-one", &text);
    println!("B one {report:#}");
    let safety = of(&|x| goodman(heat + weight(x), weight(x), sf(300.0), su(300.0)));
    close("safety, one", array(&arrays, "safety_factor"), &safety, 1e-8);
    let yielding = of(&|x| (sy(250.0) / (heat + weight(x))).min(sy(300.0) / weight(x).abs()));
    close("yield, one", array(&arrays, "yield_safety_factor"), &yielding, 1e-8);
    assert_eq!(report["smallest_safety_factor"]["temperature"], 300.0);
    assert_eq!(report["smallest_yield_safety_factor"]["temperature"], 250.0);
    assert_eq!(report["smallest_yield_safety_factor"]["state"], "cold");
}

#[test]
fn c_the_smallest_strength_on_the_way_between_two_temperatures() {
    let text = bar("")
        + PULL
        + &fatigue(
            "ultimate_strength = 6.0e8\n",
            "off = []\non = [\"pull\", \"temperature\"]",
        )
        + "[temperature]\nreference = 300.0\nuniform = 500.0\n\n[temperature.materials.metal]\n\
           temperatures = [300.0, 400.0, 500.0]\nfatigue_strength = [9.0e8, 6.0e8, 8.0e8]\n"
        + FILES;
    let (report, arrays) = ok("c", &text);
    println!("C {report:#}");
    let want = goodman(1e8, 0.0, 6e8, 6e8);
    let safety = array(&arrays, "safety_factor");
    close("safety", safety, &vec![want; safety.len()], 1e-9);
    for entry in ["smallest_safety_factor", "largest_damage"] {
        assert_eq!(report[entry]["temperature"], 400.0, "{entry}");
        assert_eq!(report[entry]["sigma_f"], 6e8, "{entry}");
        assert_eq!(report[entry]["ultimate_strength"], 6e8, "{entry}");
    }
    // no yield strength, so nothing about yield
    assert!(report.get("smallest_yield_safety_factor").is_none());
    assert!(arrays.iter().all(|a| a.0 != "yield_safety_factor"));
}

/// The same bits in every array and the same report.
fn same(name: &str, a: &(Value, Arrays), b: &(Value, Arrays)) {
    assert_eq!(a.0, b.0, "{name}");
    assert_eq!(a.1.len(), b.1.len(), "{name}");
    for ((n, x), (m, y)) in a.1.iter().zip(&b.1) {
        assert_eq!(n, m, "{name}");
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(x), bits(y), "{name}: {n}");
    }
}

#[test]
fn d_e_one_number_keeps_every_bit() {
    let states = "high = [\"temperature\", \"weight\", \"pull\"]\nlow = [\"weight\"]\nnone = []";
    let start = bar("expansion = 1.0e-5\n") + GRAVITY + PULL;
    let heat = "[temperature]\nreference = 300.0\nuniform = 350.0\n\n";
    for (kind, strength) in [
        ("goodman", "ultimate_strength"),
        ("gerber", "ultimate_strength"),
        ("soderberg", "yield_strength"),
    ] {
        let mean = format!("mean_stress = \"{kind}\"\n");
        let values = [
            ("fatigue_strength", "9.1e8"),
            ("endurance", "1.3e7"),
            (strength, "5.3e8"),
        ];
        let write = |f: &dyn Fn(&str) -> String| -> String {
            values.iter().map(|(k, v)| format!("{k} = {}\n", f(v))).collect()
        };
        let numbers = start.clone() + &fatigue(&(mean.clone() + &write(&|v| v.to_string())), states);
        let by_number = ok(&format!("d-{kind}-number"), &(numbers.clone() + heat + FILES));
        let table = start.clone() + &fatigue(&mean, states) + heat + "[temperature.materials.metal]\n";
        let two = table.clone() + "temperatures = [300.0, 400.0]\n" + &write(&|v| format!("[{v}, {v}]")) + FILES;
        same("two equal values", &by_number, &ok(&format!("d-{kind}-two"), &two));
        let one = table + &write(&|v| format!("[{v}]")) + FILES;
        same("one value", &by_number, &ok(&format!("d-{kind}-one"), &one));
        // E: the field at the reference against the case without the table
        let level = numbers.clone() + "[temperature]\nreference = 300.0\nuniform = 300.0\n" + FILES;
        let (_, level) = ok(&format!("e-{kind}-level"), &level);
        let without = numbers.replace("\"temperature\", ", "") + FILES;
        let (_, without) = ok(&format!("e-{kind}-without"), &without);
        for name in ["life", "damage_rate", "safety_factor"] {
            let bits = |v: &[(String, Vec<f64>)]| array(v, name).iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&level), bits(&without), "{kind}: {name}");
        }
    }
}

const STATES: &str = "one = [\"temperature\", \"pull\"]\ntwo = [\"temperature\"]";
const NUMBERS: &str = "fatigue_strength = 9.0e8\nultimate_strength = 6.0e8\n";

fn hot(keys: &str, states: &str, table: &str) -> String {
    bar("")
        + PULL
        + &fatigue(keys, states)
        + "[temperature]\nreference = 300.0\nuniform = 350.0\n\n[temperature.materials.metal]\n\
           temperatures = [300.0, 400.0]\n"
        + table
        + FILES
}

/// The text is refused before the run with a problem at `path` that says `word`.
fn refused(text: &str, path: &str, word: &str) {
    let d = SolidCase::parse_toml_in(text, Path::new("."))
        .and_then(|c| c.build())
        .err()
        .unwrap_or_else(|| panic!("not refused, expected {path}:\n{text}"));
    let named = d
        .iter()
        .any(|d| d.path == path && d.message.contains(word) && d.line.is_some());
    assert!(named, "expected {path} with '{word}': {d:#?}\n{text}");
}

#[test]
fn f_the_refusals() {
    let strength = "fatigue_strength = [9.0e8, 5.0e8]\n";
    let ultimate = "ultimate_strength = 6.0e8\n";
    let good = hot(ultimate, STATES, strength);
    places(&good);
    let table = |k: &str| format!("temperature.materials.metal.{k}");
    // D2: a number is needed, or is not used
    refused(&hot("", STATES, strength), "fatigue.ultimate_strength", "required");
    refused(
        &hot(ultimate, STATES, "conductivity = [1.0, 1.0]\n"),
        "fatigue.fatigue_strength",
        "required",
    );
    refused(
        &hot(NUMBERS, STATES, strength),
        "fatigue.fatigue_strength",
        "no material uses it",
    );
    let none = format!("mean_stress = \"none\"\n{NUMBERS}").replace("ultimate_strength = 6.0e8\n", "");
    refused(
        &hot(&none, STATES, "ultimate_strength = [6.0e8, 4.0e8]\n"),
        &table("ultimate_strength"),
        "does not apply to mean_stress = none",
    );
    let limit = format!("{ultimate}endurance = 1.0e8\n");
    refused(&hot(&limit, STATES, strength), "fatigue.endurance", "hide its fall");
    places(&hot(
        ultimate,
        STATES,
        &format!("{strength}endurance = [1.0e8, 0.5e8]\n"),
    ));
    for (values, word) in [
        ("[9.0e8]", "1 values for 2 temperatures"),
        ("[9.0e8, -1.0]", "above 0"),
        ("[]", "0 values"),
    ] {
        let wrong = format!("fatigue_strength = {values}\n");
        refused(&hot(NUMBERS, STATES, &wrong), &table("fatigue_strength"), word);
    }
    // M: the cycles of the column
    for (n, word) in [("0.0", "above 0"), ("-1.0e7", "above 0"), ("inf", "expected number")] {
        let text = hot(ultimate, STATES, &format!("{strength}fatigue_strength_cycles = {n}\n"));
        refused(&text, &table("fatigue_strength_cycles"), word);
    }
    refused(
        &hot(
            NUMBERS,
            STATES,
            "conductivity = [1.0, 1.0]\nfatigue_strength_cycles = 1.0e7\n",
        ),
        &table("fatigue_strength_cycles"),
        "applies to the column",
    );
    // D3: the name of the field
    refused(
        &hot(ultimate, "one = [\"pull\"]\ntwo = []", strength),
        "temperature",
        "in no state",
    );
    let taken = good
        .replace("[loads.pull]", "[loads.temperature]")
        .replace("\"pull\"", "\"temperature\"");
    refused(&taken, "loads.temperature", "take another name");
    let no_table = good[..good.find("[temperature]").unwrap()].replace(ultimate, NUMBERS);
    refused(&no_table, "fatigue.states.one", "load 'temperature' does not exist");
    let by_hand = good.replace(&format!("[fatigue.states]\n{STATES}\n"), "").replace(
        "[fatigue]\n",
        "[fatigue]\nmean_loads = [\"pull\"]\nalternating_loads = [\"pull\"]\n",
    );
    refused(&by_hand, "temperature", "does not apply with [fatigue]");
    // a strength without fatigue
    let start = good.find("[fatigue]").unwrap();
    let end = good.find("[temperature]").unwrap();
    let no_fatigue = format!("{}{}", &good[..start], &good[end..]);
    refused(&no_fatigue, &table("fatigue_strength"), "applies to [fatigue.states]");
    // D8: a yield strength in one of two materials
    let two = "[materials.other]\nelement_set = \"other\"\nyoungs_modulus = 1.0e11\npoisson_ratio = 0.0\n\n";
    let yields = format!("{strength}yield_strength = [4.0e8, 3.0e8]\n");
    let half = hot(NUMBERS, STATES, &yields).replace("[constraints.x]", &format!("{two}[constraints.x]"));
    let half = half + "\n[temperature.materials.other]\nconductivity = [1.0]\n";
    refused(&half, "temperature.materials.other.yield_strength", "has none");
    // D5: outside the table, with node, temperature and state
    for (from, to, state, kelvin) in [
        ("uniform = 350.0", "uniform = 401.0", "one", "401.000000 K"),
        (
            "temperatures = [300.0, 400.0]",
            "temperatures = [310.0, 400.0]",
            "two",
            "300.000000 K",
        ),
    ] {
        let states = "one = [\"temperature\"]\ntwo = [\"pull\"]";
        let text = hot(ultimate, states, strength).replace(from, to);
        let e = run_in(&scratch("f-range"), &text).unwrap_err();
        println!("F {e}");
        for word in [
            &table("temperatures"),
            "node 0 at [",
            kelvin,
            &format!("in the state '{state}'"),
            "nothing is extrapolated",
            "line: Some(",
        ] {
            assert!(e.contains(word), "no '{word}' in {e}");
        }
    }
}

/// A bar with a linear field from 300 to 500 K, pulled, and pushed when `push` is.
fn at_cycles(tag: &str, push: bool, table: &str) -> (Vec<f64>, (Value, Arrays)) {
    let start = bar("") + PULL;
    let x = places(&start);
    let dir = scratch(tag);
    let rows = x
        .iter()
        .enumerate()
        .map(|(n, x)| format!("{n},{:?}\n", line(300.0, 500.0, *x)));
    let csv = String::from("node,temperature\n") + &rows.collect::<String>();
    std::fs::write(dir.join("field.csv"), csv).unwrap();
    let (load, other) = if push {
        let load = "[loads.push]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [-1.0e8, 0.0, 0.0]\n\n";
        (load, "\"temperature\", \"push\"")
    } else {
        ("", "\"temperature\"")
    };
    let states = format!("one = [\"temperature\", \"pull\"]\ntwo = [{other}]");
    let text = start
        + load
        + &fatigue("ultimate_strength = 6.0e8\n", &states)
        + "[temperature]\nreference = 300.0\nfile = \"field.csv\"\n\n[temperature.materials.metal]\n\
           temperatures = [300.0, 500.0]\n"
        + table
        + FILES;
    let run = run_in(&dir, &text).unwrap_or_else(|d| panic!("{tag}: {d}\n{text}"));
    (x, run)
}

#[test]
fn k_strengths_at_a_number_of_cycles_are_sigma_f_converted_by_hand() {
    let (s, n) = ([1.3e8, 8.0e7], 5e8_f64);
    let given = format!("fatigue_strength = {s:?}\nfatigue_strength_cycles = {n:?}\n");
    let by_hand = format!("fatigue_strength = {:?}\n", s.map(|s| s / (2.0 * n).powf(B)));
    let (_, (report, arrays)) = at_cycles("k-given", false, &given);
    let (_, (want, want_arrays)) = at_cycles("k-hand", false, &by_hand);
    println!("K {report:#}\n{by_hand}");
    assert_eq!(arrays.len(), want_arrays.len());
    for ((name, got), (other, want)) in arrays.iter().zip(&want_arrays) {
        assert_eq!(name, other);
        close(name, got, want, 1e-12);
    }
    for (entry, factor) in [("largest_damage", "life"), ("smallest_safety_factor", "safety_factor")] {
        for key in [factor, "sigma_f", "strength_at_design_life", "temperature"] {
            close(key, &[number(&report[entry][key])], &[number(&want[entry][key])], 1e-12);
        }
        assert_eq!(report[entry]["node"], want[entry]["node"]);
    }
    // the example of the docs: 100 MPa at 1e7 cycles
    close("sigma_f of the docs", &[1e8 / 2e7_f64.powf(B)], &[454.04e6], 1e-5);
}

#[test]
fn l_at_the_cycles_of_the_table_the_safety_is_a_simple_ratio() {
    // the design life of `fatigue`
    let table = format!("fatigue_strength = [1.3e8, 8.0e7]\nfatigue_strength_cycles = {DESIGN:?}\n");
    let (x, (report, arrays)) = at_cycles("l", true, &table);
    println!("L {report:#}");
    // pulled and pushed by 100 MPa: that is the amplitude, without a mean
    let want: Vec<f64> = x.iter().map(|x| line(1.3e8, 8.0e7, *x) / 1e8).collect();
    close("safety", array(&arrays, "safety_factor"), &want, 1e-9);
    let least = &report["smallest_safety_factor"];
    close("smallest", &[number(&least["safety_factor"])], &[0.8], 1e-9);
    close("strength", &[number(&least["strength_at_design_life"])], &[8.0e7], 1e-9);
}

#[test]
fn g_the_names_of_the_report_and_of_the_vtu() {
    let table =
        "fatigue_strength = [9.0e8, 5.0e8]\nultimate_strength = [6.0e8, 4.0e8]\nyield_strength = [4.0e8, 3.0e8]\n";
    let text = hot("", STATES, table);
    let names = |arrays: &Arrays| arrays.iter().map(|a| a.0.clone()).collect::<Vec<_>>();
    let keys = |v: &Value| {
        v.as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    };
    let (report, arrays) = ok("g-all", &text);
    let all = [
        "displacement_one",
        "displacement_two",
        "life",
        "damage_rate",
        "safety_factor",
        "state_1",
        "state_2",
        "yield_safety_factor",
        "temperature",
    ];
    assert_eq!(names(&arrays), all);
    let set = |k: &[&str]| {
        k.iter()
            .map(|k| k.to_string())
            .collect::<std::collections::BTreeSet<_>>()
    };
    let least = [
        "node",
        "position",
        "safety_factor",
        "states",
        "temperature",
        "sigma_f",
        "ultimate_strength",
        "strength_at_design_life",
    ];
    assert_eq!(keys(&report["smallest_safety_factor"]), set(&least));
    let first = [
        "node",
        "position",
        "safety_factor",
        "state",
        "temperature",
        "yield_strength",
        "von_mises",
    ];
    assert_eq!(keys(&report["smallest_yield_safety_factor"]), set(&first));
    assert_eq!(report["largest_damage"]["sigma_f"], 7e8);
    assert!(report["largest_damage"]["strength_at_design_life"].is_f64());
    assert_eq!(report["temperature"]["max"], 350.0);
    assert_eq!(report["states"][0]["loads"], json!(["pull", "temperature"]));
    let (report, arrays) = ok("g-plain", &text.replace("fields = true\n", ""));
    assert_eq!(names(&arrays), ["displacement_one", "displacement_two", "temperature"]);
    assert!(report["smallest_yield_safety_factor"].is_object());
}
