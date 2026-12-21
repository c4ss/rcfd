//! F-842 (ADR 1270, design of ADR 0780): `[nonlinear] indefinite_retry` of the solid case file, the inertia and the retry
//! flag of every accepted increment in the report and the warnings for `nu > 0`. K1, K2: the key and its refusals; R1: the
//! report against the library's records; E1: a column past its Euler load; E2, W1: the warnings and their absence; R2: a case
//! without the opt-in; D1: the page; H16, H17: the 16^3 block of ADR 0694 (heavy, ignored). Every row is printed with what
//! it found; a test fails at its end if a row missed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    increment_warnings, run_nonlinear, run_solid_case_any, CaseRun, NonlinearRun, SolidCase, SolidSetup,
};
use rcfd_fem::nonlinear::{solve, LoadStep, NewtonOptions};
use rcfd_fem::solve::DirectFactor;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Default)]
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si")
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f842").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// COL: the column of ADR 0867 arithmetic 3 compressed by 0.006 in four steps; `keys` ends the table `[nonlinear]`.
fn column(keys: &str) -> String {
    format!(
        "title = \"COL\"\n[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.05, 0.05]\ndivisions = [20, 1, 1]\n\n\
         [node_sets.pin0]\nbox_min = [-1e-9, -1e-9, -1e-9]\nbox_max = [1e-9, 1e-9, 1e-9]\n\n\
         [node_sets.pin1]\nbox_min = [-1e-9, 0.049999999, -1e-9]\nbox_max = [1e-9, 0.050000001, 1e-9]\n\n\
         [materials.rubber]\nkind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 3.0e6\ndensity = 1100.0\n\n\
         [constraints.a_root]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
         [constraints.b_pin0]\nset = \"pin0\"\ncomponents = [\"y\", \"z\"]\n\n\
         [constraints.c_pin1]\nset = \"pin1\"\ncomponents = [\"z\"]\n\n\
         [constraints.d_end]\nset = \"xmax\"\ncomponents = [\"x\"]\nvalue = -0.006\n\n\
         [nonlinear]\nsteps = 4\nformulation = \"incompatible\"\n{keys}"
    )
}

/// The punch block on `n^3` with `line` in the place of `indefinite_tangent = true`.
fn block(n: usize, line: &str) -> String {
    let text = std::fs::read_to_string(cases_dir().join(format!("nonlinear_block{n}.toml"))).unwrap();
    let old = "indefinite_tangent = true";
    assert_eq!(text.matches(old).count(), 1);
    text.replace(old, line)
}

fn setup(text: &str) -> Result<SolidSetup, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, &cases_dir())?.build()
}

fn run(text: &str) -> NonlinearRun {
    run_nonlinear(setup(text).unwrap()).unwrap()
}

/// `key` of every increment of a report.
fn column_of(report: &Value, key: &str) -> Vec<Value> {
    let incs = report["increments"].as_array().unwrap();
    incs.iter()
        .map(|i| i.get(key).cloned().unwrap_or(json!("absent")))
        .collect()
}

/// The first text of ADR 1270 D3.
fn unstable(k: usize, lambda: &str, nu: usize) -> String {
    format!(
        "increment {k} (load factor {lambda}): the accepted state has inertia nu = {nu} > 0, the equilibrium is not shown to \
         be stable (ADR 0719 D2)"
    )
}

#[test]
fn k_key_and_refusals() {
    let mut c = Checks::default();
    let options = |keys: &str| setup(&column(keys)).unwrap().nonlinear.unwrap().options;
    let (absent, off, on) = (
        options(""),
        options("indefinite_retry = false\n"),
        options("indefinite_retry = true\n"),
    );
    let flags = [absent.indefinite_retry, off.indefinite_retry, on.indefinite_retry];
    let rest = off == absent && on.clone().indefinite_retry(false) == absent;
    c.holds(
        "K1",
        flags == [false, false, true] && rest,
        &format!("absent, false, true: {flags:?}; the other options equal: {rest}"),
    );

    let key = "nonlinear.indefinite_retry";
    let on = "indefinite_retry = true\n";
    let rows = [
        (column("indefinite_retry = 1\n"), key, "indefinite_retry"),
        (
            column(&format!("study = \"transient\"\ntime_step = 0.1\n{on}")),
            key,
            "indefinite_retry",
        ),
        (
            column(&format!("indefinite_tangent = true\n{on}")),
            key,
            "indefinite_retry",
        ),
        (
            column(&format!("{on}\n[analysis]\ntype = \"static\"\n")),
            "analysis",
            "[analysis]",
        ),
        (
            column(&format!("{on}\n[buckling]\nfactors = 2\n")),
            "buckling",
            "[buckling]",
        ),
    ];
    for (i, (text, path, marker)) in rows.iter().enumerate() {
        let line = text.lines().position(|l| l.starts_with(marker)).map(|l| l + 1);
        let diags = setup(text).err().unwrap_or_default();
        let ok = line.is_some() && diags.iter().any(|d| d.path == *path && d.line == line);
        let got: Vec<String> = diags.iter().map(|d| d.to_string()).collect();
        c.holds(
            &format!("K2.{}", i + 1),
            ok,
            &format!("{path} at line {line:?}: {got:?}"),
        );
    }
    c.finish();
}

#[test]
fn r_report_against_the_library_and_the_column() {
    let mut c = Checks::default();
    let col = run(&column("indefinite_retry = true\n"));
    let b8 = run(&block(8, "indefinite_retry = true"));
    let col_options = NewtonOptions::new(4).indefinite_retry(true);
    let b8_options = NewtonOptions::new(10)
        .factor(DirectFactor::SupernodalNestedDissection)
        .indefinite_retry(true);
    for (id, r, options) in [("COL", &col, col_options), ("B8R", &b8, b8_options)] {
        let lib = solve(&r.setup.model, &[], &[], &options).unwrap();
        let inertia: Vec<Value> = lib.steps.iter().map(|s| json!(s.inertia)).collect();
        let retried: Vec<Value> = lib.steps.iter().map(|s| json!(s.retried)).collect();
        let (gi, gr) = (column_of(&r.report, "inertia"), column_of(&r.report, "retried"));
        let flag = &r.report["solver"]["indefinite_retry"];
        c.holds(
            &format!("R1 {id}"),
            gi == inertia && gr == retried && *flag == json!(true),
            &format!("inertia {gi:?} (library {inertia:?}), retried {gr:?} (library {retried:?}), solver flag {flag}"),
        );
    }

    let (gi, gr) = (column_of(&col.report, "inertia"), column_of(&col.report, "retried"));
    let want = json!([unstable(2, "0.5", 2), unstable(3, "0.75", 2), unstable(4, "1.0", 2)]);
    let got = col.report.get("warnings").cloned().unwrap_or_default();
    c.holds(
        "E1",
        gi == [0, 2, 2, 2] && gr == [false, true, true, true] && got == want,
        &format!("inertia {gi:?}, retried {gr:?}, warnings {got}"),
    );

    let (gi, gr) = (column_of(&b8.report, "inertia"), column_of(&b8.report, "retried"));
    let warnings = b8.report.get("warnings");
    c.holds(
        "E2",
        gi == vec![json!(0); 10] && gr == vec![json!(false); 10] && warnings.is_none(),
        &format!("inertia {gi:?}, retried {gr:?}, warnings {warnings:?}"),
    );
    c.finish();
}

#[test]
fn w_warnings_of_records() {
    let mut c = Checks::default();
    let rec = |load_factor: f64, inertia: Option<usize>| LoadStep {
        step: 1,
        load_factor,
        residuals: vec![],
        energies: vec![],
        halvings: 0,
        yielded: vec![],
        set_changed: vec![],
        step_lengths: vec![],
        inertia,
        retried: false,
        factored: vec![],
    };
    let got = increment_warnings(&[
        rec(0.25, Some(0)),
        rec(0.5, Some(1)),
        rec(0.75, Some(21)),
        rec(1.0, None),
    ]);
    let want = [
        unstable(2, "0.5", 1),
        unstable(3, "0.75", 21),
        "increment 4 (load factor 1.0): the inertia of the accepted state could not be determined (ADR 0719 D2)"
            .to_string(),
    ];
    c.holds("W1", got == want, &format!("{got:#?}"));
    c.finish();
}

#[test]
fn r_without_the_opt_in() {
    let mut c = Checks::default();
    let dir = out_dir("r2");
    let files = |text: &str| -> Vec<(PathBuf, Vec<u8>)> {
        let case = dir.join("case.txt");
        std::fs::write(&case, text).unwrap();
        let CaseRun::Nonlinear(r) = run_solid_case_any(&case, Some(&dir)).unwrap() else {
            panic!("a nonlinear run")
        };
        r.written
            .iter()
            .map(|p| (p.clone(), std::fs::read(p).unwrap()))
            .collect()
    };
    let absent = files(&block(8, "indefinite_tangent = true"));
    let off = files(&block(8, "indefinite_tangent = true\nindefinite_retry = false"));
    let texts: Vec<String> = absent
        .iter()
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect();
    let named: Vec<&str> = ["\"inertia\"", "\"retried\"", "\"warnings\"", "\"indefinite_retry\""]
        .into_iter()
        .filter(|k| texts.iter().any(|t| t.contains(k)))
        .collect();
    c.holds(
        "R2",
        absent == off && absent.len() == 2 && named.is_empty(),
        &format!(
            "{} files, bytes equal: {}; new keys found {named:?}",
            absent.len(),
            absent == off
        ),
    );
    c.finish();
}

#[test]
fn d_page() {
    let mut c = Checks::default();
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/solid-case-file.md");
    let page = std::fs::read_to_string(page).unwrap();
    let missing: Vec<&str> = ["`indefinite_retry`", "`inertia`", "`retried`", "`warnings`"]
        .into_iter()
        .filter(|n| !page.contains(n))
        .collect();
    c.holds("D1", missing.is_empty(), &format!("missing {missing:?}"));
    c.finish();
}

#[test]
#[ignore = "heavy record (ADR 1270 H16, H17): the 16^3 block of ADR 0694 through the case file, minutes"]
fn h_block16_heavy() {
    let mut c = Checks::default();
    let dir = out_dir("h16");
    let case = dir.join("nonlinear_block16_retry.txt");
    std::fs::write(&case, block(16, "indefinite_retry = true")).unwrap();
    let t0 = Instant::now();
    let CaseRun::Nonlinear(run) = run_solid_case_any(&case, Some(&dir)).unwrap() else {
        panic!("a nonlinear run")
    };
    println!("H16: {:.1} s", t0.elapsed().as_secs_f64());
    // The report as it stands on the disk.
    let path = run
        .written
        .iter()
        .find(|p| p.extension().is_some_and(|e| e == "json"))
        .unwrap();
    let report: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let lambda: Vec<f64> = column_of(&report, "load_factor")
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let (inertia, retried) = (column_of(&report, "inertia"), column_of(&report, "retried"));
    let tenths = lambda.len() == 10
        && lambda
            .iter()
            .enumerate()
            .all(|(i, l)| (l - (i + 1) as f64 / 10.0).abs() < 1e-12);
    let want_nu: Vec<Value> = (1..=10).map(|k| json!(usize::from(k == 10))).collect();
    let want_retried: Vec<Value> = (1..=10).map(|k| json!(k == 8 || k == 10)).collect();
    let warnings = &report["warnings"];
    c.holds(
        "H16",
        tenths && inertia == want_nu && retried == want_retried && *warnings == json!([unstable(10, "1.0", 1)]),
        &format!("load factors {lambda:?}, inertia {inertia:?}, retried {retried:?}, warnings {warnings}"),
    );
    let r = -report["reactions"]["f_punch"][2].as_f64().unwrap() / 1.0e6;
    let corner = run.setup.model.mesh().node_set("corner").unwrap()[0];
    let w = run.result.result.displacement(corner)[2];
    let (er, ew) = ((r / 0.33937627 - 1.0).abs(), (w / 0.06245308 - 1.0).abs());
    c.holds(
        "H17",
        er <= 3e-8 && ew <= 1.6e-7,
        &format!("R/mu {r:.10} ({er:.1e}, limit 3e-8), w_c {w:.10} ({ew:.1e}, limit 1.6e-7)"),
    );
    c.finish();
}
