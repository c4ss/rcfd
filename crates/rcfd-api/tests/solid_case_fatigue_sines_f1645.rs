//! F-1645 (ADR 1726): `fatigue.equivalent = "sines"` in the solid case file, on a block with a uniform stress: states (F), mean
//! and alternating loads (G), the refusals (H, K), the default (I), strengths over temperature (J). Every value is printed.

#[allow(dead_code)]
mod random_f565;

use random_f565::force_text;
use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

const B: f64 = -0.09;
const DESIGN: f64 = 1e6;

/// The safety factor by hand for an amplitude and a mean, MPa, and the two strengths, MPa.
fn safety(a: f64, m: f64, strength: f64, ultimate: f64) -> f64 {
    let s = strength * (2.0 * DESIGN).powf(B);
    s / (a + s * m.max(0.0) / ultimate)
}

/// The von Mises stress of two normal stresses.
fn von_mises(x: f64, y: f64) -> f64 {
    (x * x - x * y + y * y).sqrt()
}

/// A block on three symmetry planes with the tractions `loads`: name, face and its normal component, stress in MPa.
fn block(loads: &[(&str, &str, usize, f64)]) -> String {
    let mut s = String::from(
        "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 1.0, 1.0]\ndivisions = [2, 2, 2]\n\n[materials.metal]\n\
         youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7.8e3\n\n",
    );
    for c in ["x", "y", "z"] {
        s += &format!("[constraints.{c}]\nset = \"{c}min\"\ncomponents = [\"{c}\"]\n\n");
    }
    for (name, face, k, stress) in loads {
        let mut t = [0.0; 3];
        t[*k] = stress * 1e6;
        s += &format!("[loads.{name}]\nkind = \"traction\"\nset = \"{face}\"\ntraction = {t:?}\n\n");
    }
    s + "[output]\nvtu = \"result.vtu\"\nreport = \"result.json\"\n\n"
}

const STRENGTHS: &str = "fatigue_strength = 9.0e8\nultimate_strength = 6.0e8\n";
const SINES: &str = "equivalent = \"sines\"\n";

fn fatigue(keys: &str) -> String {
    format!("[fatigue]\nfrequency = 10.0\nfatigue_exponent = {B:?}\ndesign_life = {DESIGN:?}\nfields = true\n{keys}\n")
}

const STATES: &str = "[fatigue.states]\nloaded = [\"along\", \"across\"]\nrest = []\n\n";

fn folder(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1645").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    dir
}

/// The report without the names of the files, its text and that of the `.vtu`.
fn run(tag: &str, text: &str) -> Result<(Value, String), Vec<Diagnostic>> {
    let dir = folder(tag);
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, Some(&out))? {
        CaseRun::Part2(r) => r,
        _ => panic!("not a run of [fatigue]"),
    };
    let mut report = r.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    println!("{tag} {report:#}");
    Ok((report, std::fs::read_to_string(out.join("result.vtu")).unwrap()))
}

fn ok(tag: &str, text: &str) -> (Value, String) {
    run(tag, text).unwrap_or_else(|d| panic!("{tag}: {d:?}\n{text}"))
}

fn close(name: &str, got: &Value, want: f64, limit: f64) {
    let got = got.as_f64().unwrap_or_else(|| panic!("{name}: not a number: {got}"));
    let d = ((got - want) / want).abs();
    println!("{name}: {got}, by hand {want}: {d:e} (limit {limit:e})");
    assert!(d <= limit, "{name}: {d:e}");
}

/// The entries of the report for a mean stress of `sum` and `signed` and an amplitude `a`, MPa.
fn entries(tag: &str, r: &Value, a: f64, [sum, signed]: [f64; 2], factor: f64, near: f64) {
    assert_eq!(r["mean_measure"], "sum of the normal stresses");
    let life = &r["largest_damage"];
    close(&format!("{tag} amplitude"), &life["amplitude"], a * 1e6, near);
    close(&format!("{tag} mean"), &life["mean"], sum * 1e6, 1e-8);
    close(&format!("{tag} safety"), &life["safety_factor"], factor, near);
    for name in ["largest_damage", "smallest_safety_factor"] {
        // the second stands in the report of the states only
        if !r[name].is_null() {
            close(
                &format!("{tag} {name} sum"),
                &r[name]["mean_sum_of_normal_stresses"],
                sum * 1e6,
                1e-8,
            );
            close(
                &format!("{tag} {name} signed"),
                &r[name]["mean_signed_von_mises"],
                signed * 1e6,
                1e-8,
            );
        }
    }
}

#[test]
fn f_states_of_two_axes() {
    for (tag, x, y, counted) in [
        ("f_mixed", 100.0, -60.0, true),
        ("f_both_pull", 100.0, 60.0, false),
        ("f_more_push", -100.0, 60.0, true),
    ] {
        let model = block(&[("along", "xmax", 0, x), ("across", "ymax", 1, y)]);
        let (r, _) = ok(
            tag,
            &(model.clone() + &fatigue(&(STRENGTHS.to_string() + SINES)) + STATES),
        );
        let a = von_mises(0.5 * x, 0.5 * y);
        let sum = 0.5 * (x + y);
        entries(tag, &r, a, [sum, a * sum.signum()], safety(a, sum, 900.0, 600.0), 1e-8);
        close(
            &format!("{tag} smallest"),
            &r["smallest_safety_factor"]["safety_factor"],
            safety(a, sum, 900.0, 600.0),
            1e-8,
        );
        let nodes = r["mesh"]["nodes"].as_u64().unwrap();
        assert_eq!(nodes, 27);
        let want = if counted { nodes } else { 0 };
        assert_eq!(r["nodes_with_larger_signed_mean"].as_u64(), Some(want), "{tag}");
        assert!(r["assumptions"]
            .as_str()
            .unwrap()
            .contains("the sum of the normal stresses"));
        let (old, _) = ok(&format!("{tag}_old"), &(model + &fatigue(STRENGTHS) + STATES));
        close(
            &format!("{tag} von Mises"),
            &old["largest_damage"]["safety_factor"],
            safety(a, a * sum.signum(), 900.0, 600.0),
            1e-8,
        );
    }
}

#[test]
fn g_mean_and_alternating_loads() {
    let model = block(&[
        ("along", "xmax", 0, 100.0),
        ("across", "ymax", 1, -60.0),
        ("shake", "xmax", 0, 50.0),
    ]);
    let cases = "mean_loads = [\"along\", \"across\"]\nalternating_loads = [\"shake\"]\n";
    let (r, _) = ok("g", &(model + &fatigue(&format!("{STRENGTHS}{SINES}{cases}"))));
    let signed = von_mises(100.0, -60.0);
    entries("G", &r, 50.0, [40.0, signed], safety(50.0, 40.0, 900.0, 600.0), 1e-3);
    assert_eq!(r["nodes_with_larger_signed_mean"], r["mesh"]["nodes"]);
}

/// The diagnostics of the build at `fatigue.equivalent`, with their line.
fn refused(text: &str) -> Vec<(Option<usize>, String)> {
    let d = SolidCase::parse_toml_in(text, Path::new("."))
        .and_then(|c| c.build())
        .err()
        .unwrap_or_default();
    println!("H {d:?}");
    let own = d.into_iter().filter(|d| d.path == "fatigue.equivalent");
    own.map(|d| (d.line, d.message)).collect()
}

#[test]
fn h_where_the_value_does_not_apply() {
    let line = |text: &str| text.lines().position(|l| l.starts_with("equivalent")).map(|n| n + 1);
    let random = force_text()
        + "\n[fatigue]\nmethod = \"dirlik\"\nstress = \"xx\"\nfatigue_strength = \"1 MPa\"\nfatigue_exponent = -0.1\n"
        + SINES;
    let d = refused(&random);
    assert!(!d.is_empty() && d[0].0 == line(&random), "{d:?}");
    let model = block(&[("along", "xmax", 0, 100.0), ("across", "ymax", 1, -60.0)]);
    let unknown = model + &fatigue(&format!("{STRENGTHS}equivalent = \"sinus\"\n")) + STATES;
    let d = refused(&unknown);
    assert!(
        !d.is_empty() && d[0].0 == line(&unknown) && d[0].1.contains("sines"),
        "{d:?}"
    );
}

#[test]
fn i_the_default_stays() {
    let model = block(&[("along", "xmax", 0, 100.0), ("across", "ymax", 1, -60.0)]);
    let pair = "mean_loads = [\"along\"]\nalternating_loads = [\"across\"]\n";
    for (tag, keys, tail) in [
        ("states", STRENGTHS.to_string(), STATES),
        ("pair", format!("{STRENGTHS}{pair}"), ""),
    ] {
        let said = format!("{keys}equivalent = \"von_mises\"\n");
        let a = ok(&format!("i_{tag}"), &(model.clone() + &fatigue(&keys) + tail));
        let b = ok(&format!("i_{tag}_said"), &(model.clone() + &fatigue(&said) + tail));
        assert_eq!(a.0.to_string(), b.0.to_string());
        assert_eq!(a.1, b.1);
        let text = a.0.to_string();
        for new in ["mean_measure", "mean_sum", "mean_signed", "larger_signed"] {
            assert!(!text.contains(new), "{new}");
        }
    }
}

#[test]
fn j_with_strengths_over_temperature() {
    let model = block(&[("along", "xmax", 0, 100.0), ("across", "ymax", 1, -60.0)]);
    let text = model
        + &fatigue(SINES)
        + "[fatigue.states]\nloaded = [\"along\", \"across\", \"temperature\"]\nrest = [\"temperature\"]\n\n\
           [temperature]\nreference = 300.0\nuniform = 400.0\n\n[temperature.materials.metal]\n\
           temperatures = [300.0, 500.0]\nfatigue_strength = [9.0e8, 5.0e8]\nultimate_strength = [6.0e8, 4.0e8]\n";
    let (r, _) = ok("j", &text);
    entries("J", &r, 70.0, [20.0, 70.0], safety(70.0, 20.0, 700.0, 500.0), 1e-8);
    assert_eq!(r["smallest_safety_factor"]["temperature"], 400.0);
}

#[test]
fn k_a_sum_at_the_ultimate_strength() {
    let model = block(&[
        ("along", "xmax", 0, 401.0),
        ("across", "ymax", 1, 401.0),
        ("up", "zmax", 2, 401.0),
    ]);
    let states = "[fatigue.states]\nloaded = [\"along\", \"across\", \"up\"]\nrest = []\n\n";
    let d = run(
        "k",
        &(model.clone() + &fatigue(&format!("{STRENGTHS}{SINES}")) + states),
    )
    .unwrap_err();
    println!("K {d:?}");
    assert!(d[0].path == "fatigue" && d[0].message.contains("point 0") && d[0].message.contains("strength"));
    ok("k_old", &(model + &fatigue(STRENGTHS) + states));
}
