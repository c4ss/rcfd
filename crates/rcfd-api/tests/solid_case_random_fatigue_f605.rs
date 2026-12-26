//! F-605 (ADR 1537): `[fatigue]` with `method` beside `[random_vibration]` of the solid case file. A1 to A4: the written rms,
//! zero-crossing rate, damage rate and life against the library's, bit for bit; H1 and H2: the narrow-band closed form;
//! N1: Dirlik against narrow-band; O1: the report; Z1: points without stress; R1 to R4: the refusals; S1: the schema
//! gains only the four keys; P1: the registry. Every value is printed.

#[allow(dead_code)]
mod random_f565;

use random_f565::{base_text, force_text, library, line_with, patterns_text, rho_text, Input, RHO};
use rcfd_api::case::Diagnostic;
use rcfd_api::features::FeatureRegistry;
use rcfd_api::solid_case::{intermediate_schema, run_solid_case_any, SolidCase};
use rcfd_fem::fatigue::SnCurve;
use rcfd_fem::random::{Moments, RandomStress};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The rows of the table: rms, zero-crossing rate (NaN: none), damage rate, life.
type Rows = Vec<[f64; 4]>;

const HEADER: &str = "point,x,y,z,rms,zero_crossing_rate,damage_rate,life";
/// The curve of the rows A.
const STRENGTH: f64 = 1.0e6;
const EXPONENT: f64 = -0.1;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.6e} (limit <= {limit:e})"));
    }
    /// `text` is refused with a diagnostic at `path` and `line` that holds `word`.
    fn refused(&mut self, name: &str, text: &str, path: &str, line: Option<usize>, word: &str) {
        let d = diagnostics(text);
        let ok = line.is_some()
            && d.iter()
                .any(|d| d.path == path && d.line == line && d.message.contains(word));
        self.holds(name, ok, &format!("{d:?} (expected {path}, line {line:?}, '{word}')"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn diagnostics(text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build()) {
        Ok(_) => Vec::new(),
        Err(d) => d,
    }
}

fn run(name: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f605").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    run_solid_case_any(&case, Some(&dir)).unwrap_or_else(|d| panic!("{name}: {d:?}"));
    dir
}

fn report(dir: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap()
}

fn rows(file: &Path) -> Rows {
    let text = std::fs::read_to_string(file).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(HEADER));
    lines
        .enumerate()
        .map(|(p, l)| {
            let cells: Vec<&str> = l.split(',').collect();
            assert_eq!(cells.len(), 8, "{l}");
            assert_eq!(cells[0], p.to_string());
            std::array::from_fn(|k| match cells[4 + k] {
                "" => f64::NAN,
                x => x.parse().unwrap(),
            })
        })
        .collect()
}

/// The table `[fatigue]` with the curve of the rows A.
fn fatigue(method: &str, stress: &str) -> String {
    format!(
        "\n[fatigue]\nmethod = \"{method}\"\nstress = \"{stress}\"\nfatigue_strength = \"1 MPa\"\n\
         fatigue_exponent = {EXPONENT:?}\n"
    )
}

/// The library's rows: `moments` of each point, then the rate of the method.
fn of_library(s: &RandomStress, dirlik: bool, moments: impl Fn(usize) -> Moments) -> Rows {
    let curve = SnCurve::basquin(STRENGTH, EXPONENT).unwrap();
    let (m, c) = curve.power_law().unwrap();
    (0..s.covariance.len())
        .map(|p| {
            let x = moments(p);
            let rate = if dirlik {
                x.broadband_damage_rate(m, c).unwrap()
            } else {
                x.narrow_band_damage_rate(m, c).unwrap()
            };
            [x.rms(), x.zero_crossing_rate().unwrap(), rate, 1.0 / rate]
        })
        .collect()
}

fn same_bits(c: &mut Checks, name: &str, a: &Rows, b: &Rows) {
    let n = a.iter().flatten().zip(b.iter().flatten());
    let n = n.filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    c.holds(
        name,
        n == 0 && a.len() == 512 && b.len() == 512,
        &format!("{n} of {} numbers differ, {} rows (limit 0, 512)", 4 * b.len(), a.len()),
    );
}

#[test]
fn a1_a4_n1_component_by_dirlik() {
    let mut c = Checks(Vec::new());
    let file = rows(&run("a1", &(force_text() + &fatigue("dirlik", "xx"))).join("fatigue.csv"));
    let (lib, _) = library(Input::One);
    let s = lib.stress.as_ref().unwrap();
    println!("point 0: rms, rate, damage rate, life {:?}", file[0]);
    let dirlik = of_library(s, true, |p| s.moments(p, 0).unwrap());
    same_bits(&mut c, "A1 dirlik xx", &file, &dirlik);
    let plane = fatigue("dirlik", "normal") + "plane_normal = [3.0, 0.0, 0.0]\n";
    let plane = rows(&run("a4", &(force_text() + &plane)).join("fatigue.csv"));
    same_bits(&mut c, "A4 plane x against xx", &plane, &file);
    let narrow = of_library(s, false, |p| s.moments(p, 0).unwrap());
    let largest = dirlik
        .iter()
        .zip(&narrow)
        .fold(0.0f64, |m, (d, n)| m.max((d[2] / n[2] - 1.0).abs()));
    let detail = format!("{largest:.6e} (expected > 5e-3)");
    c.holds("N1 dirlik over narrow-band", largest > 5e-3, &detail);
    c.finish();
}

#[test]
fn a2_component_by_narrow_band() {
    let mut c = Checks(Vec::new());
    let file = rows(&run("a2", &(base_text() + &fatigue("narrow-band", "zx"))).join("fatigue.csv"));
    let (lib, _) = library(Input::Base);
    let s = lib.stress.as_ref().unwrap();
    let want = of_library(s, false, |p| s.moments(p, 5).unwrap());
    same_bits(&mut c, "A2 narrow-band zx", &file, &want);
    c.finish();
}

#[test]
fn a3_o1_plane_normal_and_the_report() {
    let mut c = Checks(Vec::new());
    let tail = "plane_normal = [2.0, -1.0, 2.0]\ntable = \"life.csv\"\n";
    let text = patterns_text(Some(&rho_text())) + &fatigue("dirlik", "normal") + tail;
    let dir = run("a3", &text);
    let file = rows(&dir.join("life.csv"));
    let rho = RHO.iter().map(|r| r.to_vec()).collect();
    let (lib, _) = library(Input::Several(Some(rho)));
    let s = lib.stress.as_ref().unwrap();
    let n = [2.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0];
    let w = [
        n[0] * n[0],
        n[1] * n[1],
        n[2] * n[2],
        2.0 * n[0] * n[1],
        2.0 * n[1] * n[2],
        2.0 * n[2] * n[0],
    ];
    let want = of_library(s, true, |p| s.combination_moments(p, &w).unwrap());
    same_bits(&mut c, "A3 dirlik on a plane", &file, &want);

    let r = report(&dir);
    let f = &r["fatigue"];
    println!("O1 {f}");
    c.holds("O1 analysis", r["analysis"] == "random_vibration", "random_vibration");
    let named = r["outputs"]["fatigue_table"].as_str().map(Path::new);
    c.holds(
        "O1 outputs",
        named == Some(&dir.join("life.csv")),
        &r["outputs"].to_string(),
    );
    c.holds("O1 method", f["method"] == "dirlik", &f["method"].to_string());
    c.holds("O1 stress", f["stress"] == "normal", &f["stress"].to_string());
    c.holds(
        "O1 normal",
        f["plane_normal"] == json!(n),
        &f["plane_normal"].to_string(),
    );
    let (m, k) = SnCurve::basquin(STRENGTH, EXPONENT).unwrap().power_law().unwrap();
    let curve = json!({"fatigue_strength": STRENGTH, "fatigue_exponent": EXPONENT, "m": m, "c": k});
    c.holds("O1 curve", f["curve"] == curve && m == 10.0, &f["curve"].to_string());
    let words = f["assumptions"].as_str().is_some_and(|t| t.contains("zero mean"));
    c.holds("O1 assumptions", words, &f["assumptions"].to_string());
    let counts = f["points"] == 512 && f["points_without_stress"] == 0;
    c.holds("O1 points", counts, "512 points, none without stress");
    let largest = file.iter().fold(0.0f64, |m, x| m.max(x[2]));
    let l = &f["largest_damage"];
    let at = l["point"].as_u64().map_or(usize::MAX, |p| p as usize);
    let same = file.get(at).is_some_and(|x| {
        x[2] == largest
            && [&l["rms"], &l["zero_crossing_rate"], &l["damage_rate"], &l["life"]] == x.map(|v| json!(v)).each_ref()
    });
    c.holds("O1 largest damage", same, &l.to_string());
    c.finish();
}

/// The bar of ADR 0872 with the root-mean-square stress; its last table is `[random_vibration]`.
fn bar() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si/random_bar_force.toml");
    std::fs::read_to_string(p).unwrap().trim_end().to_string() + "\nstress = true\n"
}

fn relative(a: f64, b: f64) -> f64 {
    let e = (a / b - 1.0).abs();
    if e.is_nan() {
        f64::INFINITY
    } else {
        e
    }
}

#[test]
fn h1_h2_the_narrow_band_closed_form() {
    let mut c = Checks(Vec::new());
    let table =
        "\n[fatigue]\nmethod = \"narrow-band\"\nstress = \"xx\"\nfatigue_strength = 1.0e6\nfatigue_exponent = -0.25\n";
    let file = rows(&run("h1", &(bar() + table)).join("fatigue.csv"));
    c.holds("H rows", file.len() == 320, &file.len().to_string());

    // ADR 1537, "Arithmetic made beforehand": no library call
    let (e, rho, h, a) = (2.0e11f64, 7850.0f64, 0.025f64, 0.01f64);
    let k = std::f64::consts::PI / 80.0;
    let omega2 = 6.0 * e / (rho * h * h) * (1.0 - k.cos()) / (2.0 + k.cos());
    let f1 = omega2.sqrt() / (2.0 * std::f64::consts::PI);
    let phi = |i: usize| (k * i as f64).sin();
    let mass: f64 = (0..40)
        .map(|i| (phi(i), phi(i + 1)))
        .map(|(p, q)| rho * a * h / 3.0 * (p * p + p * q + q * q))
        .sum();
    let (i0, i2) = (39.26957079652609f64, 39.16923599186199f64);
    let s = e * k.sin() / h;
    let m0 = s * s * f1 * i0 / (mass * omega2).powi(2);
    let nu0 = f1 * (i2 / i0).sqrt();
    let rate = 16.0 * nu0 * m0 * m0 / 1.0e24;
    println!(
        "H1 by hand: rms {}, nu0 {nu0}, rate {rate}, life {}",
        m0.sqrt(),
        1.0 / rate
    );
    println!("H1 file, point 0: {:?}", file[0]);
    c.at_most("H1 the hand value against the ADR's", relative(rate, 0.0130088), 1e-5);
    let worst = |f: &dyn Fn(&[f64; 4]) -> f64, x: &[[f64; 4]]| x.iter().fold(0.0f64, |m, r| m.max(f(r)));
    let first = &file[..8];
    c.at_most("H1 rate", worst(&|r| relative(r[2], rate), first), 1e-6);
    c.at_most("H1 life", worst(&|r| relative(r[3], 1.0 / rate), first), 1e-6);
    let own = |r: &[f64; 4]| relative(r[2], 16.0 * r[1] * r[0].powi(4) / 1.0e24);
    c.at_most("H2 rate", worst(&own, &file), 1e-12);
    c.at_most("H2 life", worst(&|r| relative(r[3], 1.0 / r[2]), &file), 1e-12);
    c.finish();
}

#[test]
fn z1_a_plane_without_stress() {
    let mut c = Checks(Vec::new());
    let table = fatigue("dirlik", "normal") + "plane_normal = [0.0, 1.0, 0.0]\n";
    let dir = run("z1", &(bar() + &table));
    let file = rows(&dir.join("fatigue.csv"));
    println!("Z1 point 0 {:?}; {}", file[0], report(&dir)["fatigue"]);
    let ok = file.iter().filter(|r| r[2].is_finite() && r[3] > 0.0).count();
    c.holds("Z1", ok == 320 && file.len() == 320, &format!("{ok} of 320 rows"));
    c.finish();
}

/// The line of `key` in the table `[fatigue]`, or that of the table without the key.
fn line_in_fatigue(text: &str, key: &str) -> Option<usize> {
    let table = line_with(text, "[fatigue]")?;
    let own = text
        .lines()
        .skip(table)
        .position(|l| l.starts_with(&format!("{key} =")));
    Some(own.map_or(table, |i| table + i + 1))
}

/// A refusal at `fatigue.<key>` and its line.
fn refused_at(c: &mut Checks, name: &str, text: &str, key: &str, word: &str) {
    let line = line_in_fatigue(text, key);
    c.refused(name, text, &format!("fatigue.{key}"), line, word);
}

#[test]
fn r1_the_von_mises_stress() {
    let mut c = Checks(Vec::new());
    let reason = "is not Gaussian (a non-negative square root of a quadratic form of the Gaussian stress)";
    let (lib, _) = library(Input::One);
    let own = lib.stress.unwrap().von_mises_broadband_damage_rate(0, 10.0, 1.0);
    let own = own.unwrap_err().to_string();
    c.holds("R1 the library's reason", own.contains(reason), &own);
    for s in ["von-mises", "von_mises"] {
        let text = force_text() + &fatigue("dirlik", s);
        refused_at(&mut c, &format!("R1 {s}"), &text, "stress", reason);
    }
    c.finish();
}

#[test]
fn r2_r3_the_curve_and_the_keys_that_are_not_read() {
    let mut c = Checks(Vec::new());
    let good = force_text() + &fatigue("dirlik", "xx");
    c.holds("R0 the case without a fault", diagnostics(&good).is_empty(), "accepted");
    let (s, b) = ("fatigue_strength = \"1 MPa\"\n", "fatigue_exponent = -0.1\n");
    for (name, key, from, to, word) in [
        ("no strength", "fatigue_strength", s, "", "required"),
        ("no exponent", "fatigue_exponent", b, "", "required"),
        (
            "strength 0",
            "fatigue_strength",
            s,
            "fatigue_strength = 0.0\n",
            "positive",
        ),
        (
            "exponent 0.1",
            "fatigue_exponent",
            b,
            "fatigue_exponent = 0.1\n",
            "negative",
        ),
    ] {
        let text = good.replace(from, to);
        assert_ne!(text, good);
        refused_at(&mut c, &format!("R2 {name}"), &text, key, word);
    }
    for line in [
        "mean_loads = [\"a_tip\"]",
        "alternating_loads = [\"b_side\"]",
        "frequency = 1.0",
        "endurance = 1.0",
        "mean_stress = \"none\"",
        "ultimate_strength = 1.0",
        "yield_strength = 1.0",
        "equivalent = \"von_mises\"",
        "design_life = 1.0",
        "fields = true",
    ] {
        let key = line.split(' ').next().unwrap();
        let text = format!("{good}{line}\n");
        refused_at(
            &mut c,
            &format!("R3 {key}"),
            &text,
            key,
            "is not read with fatigue.method",
        );
    }
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si/fatigue_cantilever.toml");
    let harmonic = std::fs::read_to_string(p).unwrap();
    for line in ["stress = \"xx\"", "plane_normal = [1.0, 0.0, 0.0]", "table = \"a.csv\""] {
        let key = line.split(' ').next().unwrap();
        let text = harmonic.replacen("[fatigue]\n", &format!("[fatigue]\n{line}\n"), 1);
        assert_ne!(text, harmonic);
        refused_at(
            &mut c,
            &format!("R3 {key} without method"),
            &text,
            key,
            "only with fatigue.method",
        );
    }
    let text = format!("{good}plane_normal = [1.0, 0.0, 0.0]\n");
    refused_at(
        &mut c,
        "R3 plane_normal beside xx",
        &text,
        "plane_normal",
        "stress = normal",
    );
    let text = format!("{good}methods = \"dirlik\"\n");
    refused_at(&mut c, "R3 unknown key", &text, "methods", "unknown setting");
    c.finish();
}

#[test]
fn r4_method_stress_and_file() {
    let mut c = Checks(Vec::new());
    let good = force_text() + &fatigue("dirlik", "xx");
    let text = force_text() + &fatigue("rainflow", "xx");
    refused_at(&mut c, "R4 method", &text, "method", "unknown method 'rainflow'");
    let text = force_text() + &fatigue("dirlik", "x");
    refused_at(&mut c, "R4 stress", &text, "stress", "unknown stress 'x'");
    let text = good.replace("stress = \"xx\"\n", "");
    refused_at(&mut c, "R4 no stress", &text, "stress", "required");
    let normal = force_text() + &fatigue("dirlik", "normal");
    refused_at(&mut c, "R4 no normal", &normal, "plane_normal", "required");
    for n in ["[1.0, 0.0]", "[0.0, 0.0, 0.0]"] {
        let text = format!("{normal}plane_normal = {n}\n");
        refused_at(
            &mut c,
            &format!("R4 normal {n}"),
            &text,
            "plane_normal",
            "3 finite numbers",
        );
    }
    let start = good.find("\n[random_vibration]").unwrap();
    let model = &good[..start];
    let text = format!("{model}{}", fatigue("dirlik", "xx"));
    refused_at(&mut c, "R4 no response", &text, "method", "requires [random_vibration]");
    let text = format!("{model}\n[harmonic]\nfrequencies = [1.0]\n{}", fatigue("dirlik", "xx"));
    refused_at(&mut c, "R4 harmonic", &text, "method", "requires [random_vibration]");
    let text = good.replace("\nstress = true\nstress_table = \"stress.csv\"\n", "\n");
    assert_ne!(text, good);
    refused_at(
        &mut c,
        "R4 stress not asked",
        &text,
        "method",
        "random_vibration.stress = true",
    );
    for (name, file, word) in [
        ("empty", "", "empty"),
        ("the report", "report.json", "output.report"),
        ("the stress table", "stress.csv", "random_vibration.stress_table"),
    ] {
        let text = format!("{good}table = \"{file}\"\n");
        refused_at(&mut c, &format!("R4 table: {name}"), &text, "table", word);
    }
    c.finish();
}

#[test]
fn s1_the_schema_gains_only_the_four_keys() {
    let mut c = Checks(Vec::new());
    let fnv = |v: &Value| {
        v.to_string().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let mut v = intermediate_schema().to_json_schema();
    let whole = fnv(&v);
    let keys = v["properties"]["fatigue"]["properties"].as_object_mut().unwrap();
    let mut n = 0;
    for (k, kind) in [
        ("method", "string"),
        ("stress", "string"),
        ("plane_normal", "array"),
        ("table", "string"),
    ] {
        let gone = keys.remove(k).unwrap_or_default();
        println!("S1 {k}: {gone}");
        n += usize::from(gone["type"] == kind && gone["description"].as_str().is_some_and(|d| !d.is_empty()));
    }
    c.holds("S1 keys", n == 4, &format!("{n} of 4"));
    let rest = fnv(&v);
    let detail = format!("{rest:#018x} (limit 0x0bb60c9a093c4d8c); whole schema {whole:#018x}");
    c.holds("S1 the rest", rest == 0x0bb6_0c9a_093c_4d8c, &detail);
    c.finish();
}

#[test]
fn p1_the_registry_accepts_the_pair() {
    let settings: Value = toml::from_str(&(force_text() + &fatigue("dirlik", "xx"))).unwrap();
    let mut reg = FeatureRegistry::builtin();
    reg.features
        .retain(|f| f.name == "fatigue" || f.name == "random_vibration");
    for f in &mut reg.features {
        f.conflicts
            .retain(|c| c.id.as_deref().is_some_and(|i| i.ends_with("_one_part2")));
    }
    let n: usize = reg.features.iter().map(|f| f.conflicts.len()).sum();
    let found = reg.violations(&settings, None).len();
    let mut old = settings;
    old["fatigue"].as_object_mut().unwrap().remove("method");
    let control = reg.violations(&old, None).len();
    println!("P1: {n} conditions, {found} violations (limit 0), without method {control} (limit 2)");
    assert_eq!((n, found, control), (2, 0, 2));
}
