//! F-1628 (ADR 1709): `[fatigue.states]` of the solid case file, fatigue from named load states. Two states against the
//! file written by hand (A), three states of a uniform bar against the closed form (B), the refusals (F), the names of the
//! report and of the `.vtu` (G), the schema (I), the solver of the states (M, N, amendment 2).

use rcfd_api::solid_case::{intermediate_schema, run_solid_case_any, CaseRun, SolidCase};
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::Path;

const SF: f64 = 900e6;
const SU: f64 = 600e6;
const B: f64 = -0.09;
const DESIGN: f64 = 1e6;

/// A clamped steel bar, 1.0 by 0.1 by 0.08, with the loads as tractions on its end.
fn bar(poisson: f64, loads: &[(&str, [f64; 3])]) -> String {
    let mut s = format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.08]\ndivisions = [8, 2, 2]\n\n[materials.steel]\n\
         youngs_modulus = 2.0e11\npoisson_ratio = {poisson:?}\ndensity = 7850.0\n\n[constraints.root]\nset = \"xmin\"\n\
         components = [\"x\", \"y\", \"z\"]\n\n"
    );
    for (name, t) in loads {
        s += &format!("[loads.{name}]\nkind = \"traction\"\nset = \"xmax\"\ntraction = {t:?}\n\n");
    }
    s
}

/// The keys of `[fatigue]` that both ways share.
fn curve(frequency: f64, more: &str) -> String {
    format!(
        "frequency = {frequency:?}\nfatigue_strength = {SF:?}\nfatigue_exponent = {B:?}\nmean_stress = \"goodman\"\n\
         ultimate_strength = {SU:?}\n{more}"
    )
}

const ALL: &str = "design_life = 1.0e6\nfields = true\n";
const VTU: &str = "\n[output]\nvtu = \"result.vtu\"\n";

/// The point arrays of a `.vtu` with their names.
type Arrays = Vec<(String, Vec<f64>)>;

/// Runs the text; the report without its paths and the point arrays of the `.vtu`.
fn run(tag: &str, text: &str) -> Result<(Value, Arrays), String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1628").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, Some(&out)) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("{tag}: not a run of ADR 0872"),
        Err(d) => return Err(format!("{d:?}")),
    };
    let mut report = r.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    let vtu = std::fs::read_to_string(out.join("result.vtu")).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let arrays = block
        .split("<DataArray")
        .skip(1)
        .map(|e| {
            let (head, rest) = e.split_once('>').unwrap();
            let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
            let body = rest.split("</DataArray>").next().unwrap();
            (
                name.to_string(),
                body.split_whitespace().map(|x| x.parse().unwrap()).collect(),
            )
        })
        .collect();
    Ok((report, arrays))
}

fn ok(tag: &str, text: &str) -> (Value, Arrays) {
    run(tag, text).unwrap_or_else(|d| panic!("{tag}: {d}\n{text}"))
}

fn array<'a>(arrays: &'a [(String, Vec<f64>)], name: &str) -> &'a [f64] {
    &arrays
        .iter()
        .find(|a| a.0 == name)
        .unwrap_or_else(|| panic!("no array {name}"))
        .1
}

/// The largest relative difference is at most `limit`.
fn close(name: &str, got: &[f64], want: &[f64], limit: f64) {
    assert_eq!(got.len(), want.len(), "{name}");
    let worst = got
        .iter()
        .zip(want)
        .map(|(g, w)| if g == w { 0.0 } else { ((g - w) / w).abs() })
        .fold(0.0, |m: f64, d| if d.is_nan() { f64::NAN } else { m.max(d) });
    println!("{name}: {worst:e}, limit {limit:e}, {} values", got.len());
    assert!(worst <= limit, "{name}: {worst:e} above {limit:e}");
}

#[test]
fn a_two_states_are_the_file_written_by_hand() {
    let hold = [0.0, 2.0e4, 0.0];
    let (push, pull) = ([100e6, 0.0, 5.0e4], [60e6, 0.0, -3.0e4]);
    let half = |sign: f64| [0, 1, 2].map(|c| 0.5 * (push[c] + sign * pull[c]));
    for equivalent in ["von_mises", "max_principal"] {
        let keys = curve(1e-3, &format!("equivalent = \"{equivalent}\"\n{ALL}"));
        let states = bar(0.3, &[("hold", hold), ("push", push), ("pull", pull)])
            + &format!(
                "[fatigue]\n{keys}\n[fatigue.states]\nin = [\"push\", \"hold\"]\nout = [\"hold\", \"pull\"]\n{VTU}"
            );
        let by_hand = bar(0.3, &[("hold", hold), ("sum", half(1.0)), ("difference", half(-1.0))])
            + &format!(
                "[fatigue]\nmean_loads = [\"hold\", \"sum\"]\nalternating_loads = [\"difference\"]\n{keys}{VTU}"
            );
        let (report, arrays) = ok("a-states", &states);
        let (want, want_arrays) = ok("a-hand", &by_hand);
        let (got, want) = (&report["largest_damage"], &want["largest_damage"]);
        println!("A {equivalent}: {got}\n   {want}");
        assert_eq!(got["node"], want["node"], "{equivalent}");
        assert_eq!(got["states"], json!(["in", "out"]));
        for k in ["amplitude", "mean", "equivalent_amplitude"] {
            close(k, &[got[k].as_f64().unwrap()], &[want[k].as_f64().unwrap()], 1e-9);
        }
        for (name, limit) in [("safety_factor", 1e-8), ("life", 1e-7), ("damage_rate", 1e-7)] {
            close(name, array(&arrays, name), array(&want_arrays, name), limit);
        }
    }
}

/// The amplitude after the correction, the life and the safety factor of a pull that goes from `a` to `b`.
fn by_formula(a: f64, b: f64) -> (f64, f64, f64) {
    let (amplitude, mean) = (0.5 * (a - b).abs(), 0.5 * (a + b));
    let strength = SF * (2.0 * DESIGN).powf(B);
    // a compressive mean gets no credit
    let corrected = mean.max(0.0) / SU;
    let equivalent = amplitude / (1.0 - corrected);
    let life = 0.5 * (equivalent / SF).powf(1.0 / B);
    (equivalent, life, strength / (amplitude + strength * corrected))
}

#[test]
fn b_three_states_of_a_uniform_bar() {
    let text = bar(0.0, &[("out", [100e6, 0.0, 0.0]), ("in", [-60e6, 0.0, 0.0])])
        + &format!(
            "[fatigue]\n{}\n[fatigue.states]\nrest = []\nhigh = [\"out\"]\nlow = [\"in\"]\n{VTU}",
            curve(4.0 * PI, ALL)
        );
    let (report, arrays) = ok("b", &text);
    println!("B {report:#}");
    let worst = &report["largest_damage"];
    assert_eq!(worst["states"], json!(["high", "low"]));
    let (equivalent, life, _) = by_formula(100e6, -60e6);
    let number = |v: &Value| [v.as_f64().unwrap()];
    close("amplitude", &number(&worst["amplitude"]), &[80e6], 1e-9);
    close("mean", &number(&worst["mean"]), &[20e6], 1e-9);
    close(
        "equivalent",
        &number(&worst["equivalent_amplitude"]),
        &[equivalent],
        1e-9,
    );
    let least = [(100e6, -60e6), (100e6, 0.0), (-60e6, 0.0)]
        .map(|(a, b)| by_formula(a, b).2)
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    let smallest = &report["smallest_safety_factor"];
    close("smallest", &number(&smallest["safety_factor"]), &[least], 1e-9);
    assert_eq!(smallest["states"], json!(["high", "low"]));
    let nodes = array(&arrays, "life").len();
    assert_eq!(nodes, 9 * 3 * 3);
    // twice a second through the states
    close("life", array(&arrays, "life"), &vec![life; nodes], 1e-8);
    close("rate", array(&arrays, "damage_rate"), &vec![2.0 / life; nodes], 1e-8);
    close("safety", array(&arrays, "safety_factor"), &vec![least; nodes], 1e-9);
    // high is the first state and low the second in the order of the names
    assert!(array(&arrays, "state_1").iter().all(|&s| s == 1.0));
    assert!(array(&arrays, "state_2").iter().all(|&s| s == 2.0));
    let names: Vec<&Value> = report["states"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| &s["name"])
        .collect();
    assert_eq!(names, ["high", "low", "rest"]);
    // F L / (E A)
    let end = &report["states"][0]["displacement"]["magnitude"];
    close("displacement", &number(end), &[100e6 / 2.0e11], 1e-9);
    assert_eq!(report["states"][2]["displacement"]["magnitude"], 0.0);
}

fn good(states: &str) -> String {
    bar(0.3, &[("a", [1e6, 0.0, 0.0]), ("b", [0.0, 0.0, 1e4])])
        + &format!("[fatigue]\n{}\n[fatigue.states]\n{states}\n", curve(1.0, ""))
}

/// The text is refused with a problem at `path` that says `word`.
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
    let two = "one = [\"a\"]\ntwo = [\"b\"]";
    let text = good(two);
    let case = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build());
    case.unwrap_or_else(|d| panic!("{d:#?}"));
    for (states, path, word) in [
        ("one = [\"a\", \"b\"]", "fatigue.states", "at least two states"),
        (
            "one = [\"a\"]\ntwo = [\"b\", \"c\"]",
            "fatigue.states.two",
            "load 'c' does not exist",
        ),
        ("one = [\"a\", \"a\"]\ntwo = [\"b\"]", "fatigue.states.one", "twice"),
        (
            "one = [\"a\", \"b\"]\ntwo = [\"b\", \"a\"]",
            "fatigue.states.two",
            "the same loads as the state 'one'",
        ),
        ("one = [\"a\"]\ntwo = []", "loads.b", "in no state"),
        ("one = [\"a\"]\n\"two <\" = [\"b\"]", "fatigue.states.two <", "letters"),
    ] {
        refused(&good(states), path, word);
    }
    for key in ["mean_loads", "alternating_loads"] {
        let more = text.replace("[fatigue]\n", &format!("[fatigue]\n{key} = [\"a\"]\n"));
        refused(&more, &format!("fatigue.{key}"), "use one or the other");
    }
    refused(&text.replace("frequency = 1.0\n", ""), "fatigue.frequency", "required");
    refused(
        &text.replace("frequency = 1.0\n", "frequency = -1.0\n"),
        "fatigue.frequency",
        "positive",
    );
    refused(
        &format!("{text}\n[nonlinear]\nsteps = 2\n"),
        "fatigue",
        "one analysis per case",
    );
    let method = text.replace("[fatigue]\n", "[fatigue]\nmethod = \"dirlik\"\n");
    refused(&method, "fatigue.states", "is not read with fatigue.method");
    // the schema: a state is a list of names
    for states in ["one = \"a\"\ntwo = [\"b\"]", "one = [1]\ntwo = [\"b\"]"] {
        let d = SolidCase::parse_toml_in(&good(states), Path::new(".")).err().unwrap();
        assert!(d.iter().any(|d| d.path.starts_with("fatigue.states.one")), "{d:#?}");
    }
    // a load of any kind in no state is named once
    let force = "[loads.b]\nkind = \"surface_force\"\nset = \"xmax\"\nforce = [1.0, 0.0, 0.0]\n";
    let start = text.find("[loads.b]").unwrap();
    let end = text.find("[fatigue]").unwrap();
    let with = format!("{}{force}\n{}", &text[..start], &text[end..]);
    let case = SolidCase::parse_toml_in(&with, Path::new(".")).and_then(|c| c.build());
    case.unwrap_or_else(|d| panic!("{d:#?}"));
    let without = with.replace("two = [\"b\"]", "two = []");
    let d = SolidCase::parse_toml_in(&without, Path::new(".")).err().unwrap();
    assert_eq!(d.iter().filter(|d| d.path == "loads.b").count(), 1, "{d:#?}");
    // a mean above the strength is found in the run and names the states
    let high = bar(0.0, &[("a", [700e6, 0.0, 0.0]), ("b", [650e6, 0.0, 0.0])])
        + &format!("[fatigue]\n{}\n[fatigue.states]\n{two}\n{VTU}", curve(1.0, ""));
    let e = run("f-high", &high).unwrap_err();
    assert!(
        e.contains("states 'one' and 'two', point ") && e.contains("(Goodman)"),
        "{e}"
    );
}

#[test]
fn g_the_names_of_the_report_and_of_the_vtu() {
    let two = good("one = [\"a\"]\ntwo = [\"b\"]") + VTU;
    let names = |arrays: &[(String, Vec<f64>)]| arrays.iter().map(|a| a.0.clone()).collect::<Vec<_>>();
    let (report, arrays) = ok("g-plain", &two);
    assert_eq!(names(&arrays), ["displacement_one", "displacement_two"]);
    assert_eq!(report["analysis"], "fatigue");
    assert_eq!(report["states"][1]["loads"], json!(["b"]));
    assert!(report["frequency_hz"].is_f64() && report["assumptions"].is_string());
    assert!(report.get("smallest_safety_factor").is_none());
    let (report, arrays) = ok("g-all", &two.replace("[fatigue]\n", &format!("[fatigue]\n{ALL}")));
    let fields = ["life", "damage_rate", "safety_factor", "state_1", "state_2"];
    assert_eq!(names(&arrays)[2..], fields);
    let smallest = &report["smallest_safety_factor"];
    let all = array(&arrays, "safety_factor");
    let node = smallest["node"].as_u64().unwrap() as usize;
    assert_eq!(all[node], all.iter().copied().fold(f64::INFINITY, f64::min));
    assert_eq!(smallest["states"], json!(["one", "two"]));
}

const CG: &str = "\n[solver]\nmethod = \"cg\"\ntolerance = 1.0e-12\n";

#[test]
fn m_n_the_states_take_the_solver_of_the_file() {
    let text = bar(0.3, &[("push", [100e6, 0.0, 5.0e4]), ("pull", [-40e6, 0.0, -3.0e4])])
        + &format!(
            "[fatigue]\n{}\n[fatigue.states]\npush = [\"push\"]\npull = [\"pull\"]\nrest = []\n{VTU}",
            curve(1.0, ALL)
        );
    let (direct, direct_arrays) = ok("m-direct", &text);
    let (cg, cg_arrays) = ok("m-cg", &format!("{text}{CG}"));
    let number = |v: &Value| v.as_f64().unwrap();
    for k in ["amplitude", "mean", "equivalent_amplitude"] {
        let of = |r: &Value| [number(&r["largest_damage"][k])];
        close(k, &of(&cg), &of(&direct), 1e-8);
    }
    for (name, limit) in [("safety_factor", 1e-8), ("life", 1e-7), ("damage_rate", 1e-7)] {
        close(name, array(&cg_arrays, name), array(&direct_arrays, name), limit);
    }
    // N: what solved each state, in the order of the names; the state without loads takes no iteration
    let states = |r: &Value| r["states"].as_array().unwrap().clone();
    for s in states(&direct) {
        assert_eq!(
            (&s["solver"], &s["iterations"]),
            (&json!("skyline-ldlt"), &json!(0)),
            "{s}"
        );
    }
    let by_cg = states(&cg);
    println!("N {by_cg:#?}");
    assert_eq!(by_cg.len(), 3);
    // the static solve adds the shift of its preconditioner to the name, where it needs one
    let cg_ic1 = |s: &Value| {
        let name = s["solver"].as_str().unwrap();
        name == "cg-ic1" || name.starts_with("cg-ic1, shift ")
    };
    assert!(by_cg.iter().all(cg_ic1));
    assert!(by_cg[..2].iter().all(|s| s["iterations"].as_u64().unwrap() > 1));
    assert!(by_cg.iter().all(|s| number(&s["relative_residual"]) <= 1e-12));
    assert_eq!(
        (&by_cg[2]["name"], &by_cg[2]["iterations"]),
        (&json!("rest"), &json!(0))
    );
    let short = run("n-short", &format!("{text}{CG}max_iterations = 1\n")).unwrap_err();
    assert!(
        short.contains("state 'pull'") && short.contains("not converged"),
        "{short}"
    );
    refused(
        &format!("{text}\n[solver]\ntolerance = 1.0e-9\n"),
        "solver.tolerance",
        "applies to method = cg",
    );
}

#[test]
fn i_the_schema_gains_the_states_and_four_texts() {
    let mut v = intermediate_schema().to_json_schema();
    let f = &mut v["properties"]["fatigue"];
    f["description"] = json!("High-cycle fatigue of a mean and an alternating load case (ADR 0449, ADR 0872 D3)");
    let p = f["properties"].as_object_mut().unwrap();
    let states = p.remove("states").unwrap();
    assert_eq!(states["type"], "object", "{states}");
    p["mean_loads"]["description"] = json!("The loads of the mean (static) case (required)");
    p["alternating_loads"]["description"] = json!("The loads of the alternating (harmonic) case (required)");
    p["frequency"]["description"] = json!("The angular frequency of the alternating case, rad/s (required)");
    // F-1645 (ADR 1726, amendment 1): the value `sines`, the last of `equivalent`, and what the text says of it
    let measures = p["equivalent"]["enum"].as_array_mut().unwrap();
    assert_eq!(measures.pop(), Some(json!("sines")));
    p["equivalent"]["description"] = json!("The equivalent stress");
    let digest = |v: &Value| {
        v.to_string().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    // the digest that F-973, F-1142, F-1028 and F-1080 had before this item
    assert_eq!(digest(&v), 0xaeaf_4948_b34f_74fa, "{:#018x}", digest(&v));
    let mut less = |keys: &[(&str, &str)]| {
        for (table, key) in keys {
            let p = v.pointer_mut(&format!("/properties/{table}/properties")).unwrap();
            assert!(p.as_object_mut().unwrap().remove(*key).is_some(), "{table}.{key}");
        }
        digest(&v)
    };
    // the digest that F-605 had, which leaves out its four keys
    let rest = less(&["method", "stress", "plane_normal", "table"].map(|k| ("fatigue", k)));
    assert_eq!(rest, 0x0bb6_0c9a_093c_4d8c, "{rest:#018x}");
    // the digest that F-1074 had, which leaves out these too
    let rest = less(&[
        ("fatigue", "fields"),
        ("rotating", "campbell"),
        ("transient", "speed_history"),
        ("random_vibration", "table"),
        ("random_vibration", "stress_table"),
        ("random_vibration", "patterns"),
        ("random_vibration", "correlation"),
        ("rigid_sets/additionalProperties", "element_set"),
    ]);
    assert_eq!(rest, 0xa252_2fa6_b9ef_e42a, "{rest:#018x}");
}
