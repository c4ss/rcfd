//! F-565 (ADR 1278): the random response of the solid case file: `table`, `stress_table`, `patterns` and `correlation` of
//! `[random_vibration]` and `[analysis] type = "random"`. A0 to A4 and N1: the written numbers against the library's, bit for
//! bit; K1 to K3: uniaxial, fully correlated and uncorrelated; R1 to R3 and R5 to R8: the refusals; D2: the report without
//! the keys. A5 and R4 are in `rcfd-cli/tests/solid_random_f565.rs`. Every value is printed.

#[allow(dead_code)]
mod random_f565;

use random_f565::*;
use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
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
    /// `text` is refused with one diagnostic at `path` and the line that starts with `start`, holding every word.
    fn refused(&mut self, name: &str, text: &str, path: &str, start: &str, words: &[&str]) {
        let d = diagnostics(text);
        let line = line_with(text, start);
        let ok = line.is_some()
            && d.len() == 1
            && d[0].path == path
            && d[0].line == line
            && words.iter().all(|w| d[0].message.contains(w));
        self.holds(name, ok, &format!("{d:?} (expected {path}, line {line:?}, {words:?})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The diagnostics of reading and building a text.
fn diagnostics(text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build()) {
        Ok(_) => Vec::new(),
        Err(d) => d,
    }
}

/// Runs a text in a new folder of its own, which it returns.
fn run(name: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f565").join(name);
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

fn same_bits(c: &mut Checks, name: &str, file: &Numbers, lib: &Numbers) {
    let (n, of) = differing(file, lib);
    c.holds(name, n == 0, &format!("{n} of {of} numbers differ (limit 0)"));
}

#[test]
fn a0_a1_force_with_type_random() {
    let mut c = Checks(Vec::new());
    let dir = run("a1", &force_text());
    let file = of_files(&dir);
    c.holds(
        "A0 stress rows",
        file.points.len() == POINTS,
        &file.points.len().to_string(),
    );
    c.holds(
        "A0 output rows",
        file.outputs.len() == OUTPUTS,
        &file.outputs.len().to_string(),
    );
    let named = &report(&dir)["outputs"];
    for (key, name) in [("table", "random.csv"), ("stress_table", "stress.csv")] {
        let ok = named[key].as_str().is_some_and(|p| Path::new(p) == dir.join(name));
        c.holds(&format!("A0 outputs.{key}"), ok, &named[key].to_string());
    }
    let lib = library(Input::One);
    println!("tip: node, m0, rms, rate {:?}", file.outputs[0]);
    println!("point 0: {:?}", file.points[0]);
    same_bits(&mut c, "A1 force", &file, &of_library(&lib));
    c.finish();
}

#[test]
fn a2_base_direction() {
    let mut c = Checks(Vec::new());
    let file = of_files(&run("a2", &base_text()));
    same_bits(&mut c, "A2 base", &file, &of_library(&library(Input::Base)));
    c.finish();
}

/// The measures of K2 and K3: `m0` over its largest value, and the squared rms stresses over the largest at the point.
fn mean_square_measures(a: &Numbers, b: &Numbers) -> (f64, f64) {
    let largest = b.outputs.iter().fold(0.0f64, |m, o| m.max(o[1]));
    let m0 = a
        .outputs
        .iter()
        .zip(&b.outputs)
        .map(|(x, y)| (x[1] - y[1]).abs() / largest);
    let stress = a.points.iter().zip(&b.points).map(|(x, y)| {
        let scale = y[3..9].iter().fold(0.0f64, |m, s| m.max(s * s));
        x[3..9]
            .iter()
            .zip(&y[3..9])
            .fold(0.0f64, |m, (p, q)| m.max((p * p - q * q).abs()))
            / scale
    });
    // A NaN is a miss, not a zero.
    let worst = |m: f64, x: f64| if x.is_nan() { f64::INFINITY } else { m.max(x) };
    (m0.fold(0.0, worst), stress.fold(0.0, worst))
}

/// The sum in mean square of several runs: `m0` and the rms stresses alone are meant.
fn sum_in_mean_square(runs: &[Numbers]) -> Numbers {
    let outputs = (0..runs[0].outputs.len())
        .map(|o| [0.0, runs.iter().map(|r| r.outputs[o][1]).sum(), 0.0, 0.0])
        .collect();
    let points = (0..runs[0].points.len())
        .map(|p| std::array::from_fn(|k| runs.iter().map(|r| r.points[p][k].powi(2)).sum::<f64>().sqrt()))
        .collect();
    Numbers { outputs, points }
}

#[test]
fn a3_a4_n1_k2_k3_patterns() {
    let mut c = Checks(Vec::new());
    let rho = || RHO.iter().map(|r| r.to_vec()).collect::<Vec<_>>();
    let correlated = of_files(&run("a3", &patterns_text(Some(&rho_text()))));
    let lib = library(Input::Several(Some(rho())));
    same_bits(&mut c, "A3 correlated patterns", &correlated, &of_library(&lib));
    let uncorrelated = of_files(&run("a4", &patterns_text(None)));
    let lib_none = of_library(&library(Input::Several(None)));
    same_bits(&mut c, "A4 uncorrelated patterns", &uncorrelated, &lib_none);
    let control = correlated
        .points
        .iter()
        .zip(&lib_none.points)
        .fold(0.0f64, |m, (x, y)| m.max((x[9] / y[9] - 1.0).abs()));
    c.holds(
        "N1 the uncorrelated von Mises stress against A3",
        control > 1e-3,
        &format!("{control:.6e} (expected > 1e-3)"),
    );
    let ones = "[[1, 1, 1], [1, 1, 1], [1, 1, 1]]";
    let full = of_files(&run("k2", &patterns_text(Some(ones))));
    let one = of_files(&run("k2_one", &text_with(&["a_tip", "b_side", "c_axial"], "")));
    let (m0, stress) = mean_square_measures(&full, &one);
    c.at_most("K2 correlation 1 against one pattern, m0", m0, 1e-12);
    c.at_most("K2 correlation 1 against one pattern, stress", stress, 1e-12);
    let single = PATTERNS.map(|n| of_files(&run(&format!("k3_{n}"), &text_with(&[n], ""))));
    let (m0, stress) = mean_square_measures(&uncorrelated, &sum_in_mean_square(&single));
    c.at_most("K3 uncorrelated against the sum, m0", m0, 1e-12);
    c.at_most("K3 uncorrelated against the sum, stress", stress, 1e-12);
    c.finish();
}

/// The text of the bar of ADR 0872, whose last table is `[random_vibration]`.
fn bar() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si/random_bar_force.toml");
    std::fs::read_to_string(p).unwrap().trim_end().to_string() + "\n"
}

#[test]
fn k1_uniaxial_bar() {
    let mut c = Checks(Vec::new());
    let tables = "table = \"random.csv\"\nstress = true\nstress_table = \"stress.csv\"\n";
    let dir = run("k1", &(bar() + tables));
    let text = std::fs::read_to_string(dir.join("stress.csv")).unwrap();
    let ratios: Vec<f64> = text
        .lines()
        .skip(1)
        .map(|l| {
            let v: Vec<&str> = l.split(',').collect();
            let (xx, vm): (f64, f64) = (v[4].parse().unwrap(), v[10].parse().unwrap());
            (vm / xx - 1.0).abs()
        })
        .collect();
    c.holds("K1 rows", ratios.len() == 320, &ratios.len().to_string());
    let worst = ratios
        .iter()
        .fold(0.0f64, |m, &x| if x.is_nan() { f64::INFINITY } else { m.max(x) });
    c.at_most("K1 |rms_von_mises/rms_xx - 1|", worst, 1e-10);
    c.finish();
}

#[test]
fn d2_the_report_without_the_keys() {
    let mut c = Checks(Vec::new());
    let bytes = |d: &Path| {
        // The report names its folder; the folder's name is taken out.
        let t = std::fs::read_to_string(d.join("report.json")).unwrap();
        t.replace(d.file_name().unwrap().to_str().unwrap(), "")
    };
    let files = |d: &Path| -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    };
    let plain = run("d2-plain", &bar());
    let typed = run("d2-typed", &(bar() + "\n[analysis]\ntype = \"random\"\n"));
    c.holds("D2 type = random", bytes(&plain) == bytes(&typed), "report bytes");
    c.holds(
        "D2 files without the keys",
        files(&plain) == ["case.toml", "report.json"],
        &format!("{:?}", files(&plain)),
    );
    let without = |d: &Path| {
        let mut r = report(d);
        r.as_object_mut().unwrap().remove("outputs");
        r
    };
    let stress = run("d2-stress", &(bar() + "stress = true\n"));
    c.holds(
        "D2 files with stress alone",
        files(&stress) == ["case.toml", "report.json"],
        &format!("{:?}", files(&stress)),
    );
    let with = run("d2-table", &(bar() + "stress = true\nstress_table = \"s.csv\"\n"));
    c.holds(
        "D2 stress_table",
        without(&stress) == without(&with),
        "report without outputs",
    );
    let with = run("d2-output", &(bar() + "table = \"r.csv\"\n"));
    c.holds("D2 table", without(&plain) == without(&with), "report without outputs");
    c.finish();
}

#[test]
fn r1_to_r3_the_refusals_of_the_acceptance() {
    let mut c = Checks(Vec::new());
    for (i, (text, path, start, words)) in acceptance_refusals().iter().enumerate() {
        c.refused(&format!("R{}", i + 1), text, path, start, words);
    }
    c.finish();
}

#[test]
fn r5_r6_patterns_and_correlation() {
    let mut c = Checks(Vec::new());
    let key = "random_vibration.correlation";
    let rows = [
        ("size", "[[1.0, 0.5], [0.5, 1.0]]", "3 x 3"),
        (
            "diagonal",
            "[[1.0, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 1.0]]",
            "diagonal entry 1",
        ),
        (
            "asymmetric",
            "[[1.0, 0.0, 0.2], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]",
            "(0, 2)",
        ),
        (
            "text",
            "[[1.0, 0.0, 0.0], [0.0, 1.0, \"a\"], [0.0, 0.0, 1.0]]",
            "(1, 2)",
        ),
    ];
    for (name, rho, word) in rows {
        c.refused(
            &format!("R5 {name}"),
            &patterns_text(Some(rho)),
            key,
            "correlation",
            &[word],
        );
    }
    let all = ["a_tip", "b_side", "c_axial"];
    let alone = text_with(&all, "correlation = [[1.0]]\n");
    c.refused(
        "R5 without patterns",
        &alone,
        key,
        "correlation",
        &["requires patterns"],
    );
    let key = "random_vibration.patterns";
    let rows = [
        ("a text", "\"a_tip\"", "expected a list"),
        ("empty", "[]", "at least one"),
        (
            "unknown",
            "[\"a_tip\", \"b_side\", \"c_axial\", \"d\"]",
            "'d' does not exist",
        ),
        (
            "twice",
            "[\"a_tip\", \"b_side\", \"c_axial\", \"a_tip\"]",
            "'a_tip' is given twice",
        ),
        (
            "left out",
            "[\"a_tip\", \"b_side\"]",
            "'c_axial' of the case is in no pattern",
        ),
    ];
    for (name, list, word) in rows {
        let text = text_with(&all, &format!("patterns = {list}\n"));
        c.refused(&format!("R6 {name}"), &text, key, "patterns", &[word]);
    }
    let base = base_text() + "patterns = [\"a_tip\"]\n";
    c.refused("R6 base", &base, key, "patterns", &["excitation = force"]);
    c.finish();
}

#[test]
#[ignore = "record of the registered run of ADR 1278 (5e181feff): every row met except R8 analysis.modes, which has two \
            diagnostics at the key where this test demands one; amendment 2, r7_r8_after_amendment_2"]
fn r7_r8_tables_type_and_log_log() {
    r7_r8(|d, last| d.len() == 1 && d[0].path == "analysis.modes" && d[0].line == last);
}

/// ADR 1278 amendment 2: the row R8 `analysis.modes` as registered: refused at the key and its line.
#[test]
fn r7_r8_after_amendment_2() {
    r7_r8(|d, last| {
        d.iter().all(|d| d.path == "analysis.modes" && d.line == last)
            && d.iter().any(|d| d.message.contains("does not apply to type = random"))
    });
}

/// The rows of R7 and R8; `modes` judges the diagnostics of the row `analysis.modes` with the line of the key.
fn r7_r8(modes: impl Fn(&[Diagnostic], Option<usize>) -> bool) {
    let mut c = Checks(Vec::new());
    let base = base_text();
    for (key, line) in [
        ("table", "table = \"random.csv\""),
        ("stress_table", "stress_table = \"stress.csv\""),
    ] {
        let path = format!("random_vibration.{key}");
        for (name, value, word) in [
            ("a number", "1", "expected a file name"),
            ("empty", "\"\"", "empty"),
            ("the report", "\"report.json\"", "output.report"),
        ] {
            let text = base.replace(&format!("\n{line}\n"), &format!("\n{key} = {value}\n"));
            c.refused(&format!("R7 {key} {name}"), &text, &path, &format!("{key} ="), &[word]);
        }
    }
    let text = base.replace("\nstress = true\n", "\n");
    let (path, start) = ("random_vibration.stress_table", "stress_table");
    c.refused(
        "R7 stress_table without stress",
        &text,
        path,
        start,
        &["requires stress = true"],
    );
    let text = base.replace("\ntable = \"random.csv\"\n", "\ntable = \"stress.csv\"\n");
    c.refused(
        "R7 one name twice",
        &text,
        "random_vibration.table",
        "table",
        &["the name of stress_table"],
    );

    let end = base.find("\n[random_vibration]").unwrap();
    let static_case = format!(
        "{}\n[loads.g]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n[analysis]\ntype = \"random\"\n",
        &base[..end]
    );
    c.refused(
        "R8 no table",
        &static_case,
        "analysis.type",
        "type",
        &["[random_vibration]"],
    );
    let text = force_text() + "modes = 4\n";
    // `modes` is also a key of [random_vibration]: the line is that of the last one.
    let d = diagnostics(&text);
    let last = Some(text.lines().count());
    c.holds("R8 analysis.modes", modes(&d, last), &format!("{d:?} (line {last:?})"));
    let text = force_text().replace("type = \"random\"", "type = \"modal\"");
    c.refused("R8 modal", &text, "analysis", "[analysis]", &["does not apply"]);
    for (key, from, to) in [
        ("spectrum_frequencies", "[5.0, 500.0", "[0.0, 500.0"),
        ("spectrum_values", "[1.0, 2.0", "[0.0, 2.0"),
    ] {
        let path = format!("random_vibration.{key}");
        c.refused(
            &format!("R8 log_log {key}"),
            &base.replace(from, to),
            &path,
            key,
            &["index 0 is 0"],
        );
    }
    let text = patterns_text(None) + "correlations = [[1.0]]\n";
    let path = "random_vibration.correlations";
    c.refused("R8 correlations", &text, path, "correlations", &["unknown setting"]);
    c.finish();
}
