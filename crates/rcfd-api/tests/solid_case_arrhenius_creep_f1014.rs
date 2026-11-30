//! F-1014 (ADR 0922): the case-file key of Arrhenius creep, `activation` on `[creep_materials.<name>]` with `temperature` on
//! `[time_stepping]`. Checks K0, K1, K1m (the file reproduces the library run of ADR 0558 A1e bit for bit), K2 and the
//! negative control N1, and the refusals R0 to R3 of the registration. Every value is printed. The library run is built by
//! the code of `rcfd-fem/tests/sa_creep_arrhenius.rs` (its constants, `hot`, `pulled`, `tight`, `times`).

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_part2, run_solid_case_any, CaseRun, Part2Outcome, Part2Run, SolidCase};
use rcfd_fem::builders::hex_box;
use rcfd_fem::nonlinear::{solve_in_time, NewtonOptions, TimeHistory, TimeSteppingOptions};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use std::path::{Path, PathBuf};

const E: f64 = 2.0e9;
const NU: f64 = 0.3;
const RHO: f64 = 1200.0;
/// The activation energy of A1e, J/mol.
const Q: f64 = 2.0e5;
const T1: f64 = 700.0;
const T2: f64 = 750.0;
/// The gas constant of `sa_creep_arrhenius.rs` (its own literal, J/(mol K)).
const R: f64 = 8.314_462_618;
const SIGMA_E: f64 = 0.2;
/// The coefficient written in `creep_arrhenius_cube.toml` (ADR 0922 arithmetic 1).
const A_FILE: f64 = 1049062.7738599875;

fn f(t: f64) -> f64 {
    (-(Q / (R * t))).exp()
}

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn base() -> Material {
    Material::isotropic_elastic(E, NU, RHO, 0.0).unwrap()
}

/// The factor material whose `A f(T1)` is `a_eff` (`sa_creep_arrhenius.rs`).
fn hot(a_eff: f64, n: f64, m: f64) -> Material {
    Material::creep_arrhenius(base(), a_eff / f(T1), n, m, Q).unwrap()
}

/// The unit cube of one Hex8 with three symmetry planes under the dead traction on `xmax`.
fn pulled(material: Material) -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    m.add_load(Load::traction("xmax", [SIGMA_E, 0.0, 0.0])).unwrap();
    m
}

fn tight() -> NewtonOptions {
    let mut newton = NewtonOptions::new(1);
    newton.residual_tolerance = 1e-12;
    newton
}

fn times(steps: usize, dt: f64) -> Vec<f64> {
    (1..=steps).map(|k| k as f64 * dt).collect()
}

/// A1e's library run of a material at a temperature (`None`: no temperature option).
fn library(material: Material, temperature: Option<f64>) -> TimeHistory {
    let mut o = TimeSteppingOptions::new(f64::INFINITY).newton(tight());
    if let Some(t) = temperature {
        o = o.temperature(t);
    }
    solve_in_time(&pulled(material), &[], &times(100, 0.1), &o).unwrap()
}

/// Every field of every step end of a time history, as bits (`flat_history` of `sa_creep_arrhenius.rs`).
fn flat_history(h: &TimeHistory) -> Vec<u64> {
    let mut v = Vec::new();
    for s in &h.steps {
        v.push(s.time);
        v.extend_from_slice(&s.u);
        v.extend_from_slice(&s.internal_force);
        for e in &s.states {
            v.push(e.values().len() as f64);
            v.extend_from_slice(e.values());
        }
        v.push(s.halvings as f64);
        v.push(s.substeps as f64);
        v.push(s.max_creep_increment);
        v.push(s.iterations as f64);
    }
    v.iter().map(|x| x.to_bits()).collect()
}

fn bits_row(c: &mut Checks, name: &str, file: &TimeHistory, lib: &TimeHistory) {
    let (a, b) = (flat_history(file), flat_history(lib));
    let differ = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    c.holds(
        name,
        a.len() == b.len() && differ == 0,
        &format!(
            "{} and {} values, {differ} differ (steps {} and {})",
            a.len(),
            b.len(),
            file.steps.len(),
            lib.steps.len()
        ),
    );
}

/// The worst relative error of `eps_c,xx` over the step ends `k >= 1` and points of a one-element history against `want(t)`.
fn element_error(h: &TimeHistory, want: impl Fn(f64) -> f64) -> f64 {
    let mut worst: f64 = 0.0;
    for s in h.steps.iter().skip(1) {
        let w = want(s.time);
        for q in s.states[0].values().chunks(7) {
            let e = (q[0] - w).abs() / w;
            if !e.is_finite() {
                return f64::NAN;
            }
            worst = worst.max(e);
        }
    }
    worst
}

fn last_creep(h: &TimeHistory) -> f64 {
    h.steps.last().unwrap().states[0].values()[0]
}

fn case_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
}

fn text() -> String {
    std::fs::read_to_string(case_dir().join("creep_arrhenius_cube.toml")).unwrap()
}

/// `text` with the first line that starts with `start` replaced by `new` (empty: removed).
fn replace_line(text: &str, start: &str, new: &str) -> String {
    let mut done = false;
    let mut out = String::new();
    for l in text.lines() {
        if !done && l.trim_start().starts_with(start) {
            done = true;
            if !new.is_empty() {
                out.push_str(new);
                out.push('\n');
            }
        } else {
            out.push_str(l);
            out.push('\n');
        }
    }
    assert!(done, "no line starts with {start}");
    out
}

/// Reads and builds a text; the diagnostics of either step.
fn diagnostics(text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, &case_dir()) {
        Err(d) => d,
        Ok(case) => case.build().err().unwrap_or_default(),
    }
}

/// Runs a text by `run_part2`.
fn run_text(text: &str) -> Part2Run {
    let case = SolidCase::parse_toml_in(text, &case_dir()).unwrap_or_else(|d| panic!("{d:?}"));
    run_part2(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"))
}

fn history(run: &Part2Run) -> &TimeHistory {
    match &run.outcome {
        Part2Outcome::TimeStepping(h) => h,
        _ => panic!("not a time history"),
    }
}

/// `(a, n, m, activation)` of the one material of a run's model.
fn creep_of(run: &Part2Run) -> (f64, f64, f64, Option<f64>) {
    let mats = run.setup.model.materials();
    assert_eq!(mats.len(), 1, "one material");
    match &mats[0].1 {
        Material::Creep {
            a, n, m, activation, ..
        } => (*a, *n, *m, *activation),
        other => panic!("not a creep material: {}", other.name()),
    }
}

// ------------------------------------------------------------------------------------------------- K0, K1, K1m

#[test]
fn k0_k1_the_file_reproduces_the_library_run_of_a1e() {
    let mut c = Checks::new();
    let a = 1.25e-9 / f(T1);
    c.holds(
        "K0 the file's coefficient has the bits of 1.25e-9 / f(T1)",
        A_FILE.to_bits() == a.to_bits(),
        &format!("{A_FILE:?} and {a:?}"),
    );
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1014_arrhenius_creep");
    std::fs::create_dir_all(&out).unwrap();
    let run = match run_solid_case_any(case_dir().join("creep_arrhenius_cube.toml"), Some(&out)) {
        Ok(CaseRun::Part2(r)) => *r,
        Ok(_) => panic!("not a run of ADR 0872"),
        Err(d) => panic!("{d:?}"),
    };
    let (fa, fn_, fm, fq) = creep_of(&run);
    c.holds(
        "K0 the built material is creep_arrhenius(base, A, 3, 0, 2e5)",
        fa.to_bits() == a.to_bits() && fn_ == 3.0 && fm == 0.0 && fq == Some(Q),
        &format!("a {fa:?}, n {fn_}, m {fm}, activation {fq:?}"),
    );
    let lib = library(hot(1.25e-9, 3.0, 0.0), Some(T1));
    let file = history(&run);
    bits_row(
        &mut c,
        "K1 the file against A1e's library run, every field of every step end",
        file,
        &lib,
    );
    let s3 = SIGMA_E.powf(3.0);
    c.at_most(
        "K1m A1e's measure on the file's run",
        element_error(file, |t| a * f(T1) * s3 * t),
        1e-8,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- K2, N1

#[test]
fn k2_n1_without_the_activation_and_at_t2() {
    let mut c = Checks::new();
    // K2: without `activation`, with the effective coefficient: Material::creep.
    let t = replace_line(&text(), "activation", "");
    let t = replace_line(&t, "coefficient", "coefficient = 1.25e-9");
    let run = run_text(&t);
    let (a, n, m, q) = creep_of(&run);
    c.holds(
        "K2 the built material is creep(base, 1.25e-9, 3, 0) without activation",
        a.to_bits() == 1.25e-9f64.to_bits() && n == 3.0 && m == 0.0 && q.is_none(),
        &format!("a {a:?}, n {n}, m {m}, activation {q:?}"),
    );
    let lib = library(Material::creep(base(), 1.25e-9, 3.0, 0.0).unwrap(), Some(T1));
    bits_row(
        &mut c,
        "K2 the file without activation against the library's Material::creep run",
        history(&run),
        &lib,
    );

    // N1: the file at T2 against the file at T1: the ratio of the final creep strains against f(T2)/f(T1).
    let h1 = run_text(&text());
    let h2 = run_text(&replace_line(&text(), "temperature", "temperature = 750.0"));
    let ratio = last_creep(history(&h2)) / last_creep(history(&h1));
    let want = f(T2) / f(T1);
    println!("N1 ratio {ratio:.10} against f(T2)/f(T1) = {want:.10}");
    let e = (ratio / want - 1.0).abs();
    c.at_most(
        "N1 the ratio of the creep strains of the file at T2 and T1 against f(T2)/f(T1)",
        if e.is_finite() { e } else { f64::NAN },
        1e-8,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- R0 to R3

fn refused_at(c: &mut Checks, name: &str, text: &str, path: &str) {
    let d = diagnostics(text);
    let hit = d.iter().any(|x| x.path == path);
    let all: Vec<String> = d.iter().map(|x| format!("{}: {}", x.path, x.message)).collect();
    c.holds(name, hit, &format!("at {path}: {all:?}"));
}

#[test]
fn r0_to_r3_refusals() {
    let mut c = Checks::new();
    let d = diagnostics(&text());
    c.holds("R0 the file builds", d.is_empty(), &format!("{d:?}"));
    for v in ["0.0", "-2.0e5", "inf", "nan"] {
        refused_at(
            &mut c,
            &format!("R1 activation = {v}"),
            &replace_line(&text(), "activation", &format!("activation = {v}")),
            "creep_materials.alloy.activation",
        );
    }
    refused_at(
        &mut c,
        "R2 activation without time_stepping.temperature",
        &replace_line(&text(), "temperature", ""),
        "time_stepping.temperature",
    );
    for v in ["0.0", "-1.0", "inf", "nan"] {
        refused_at(
            &mut c,
            &format!("R3 temperature = {v}"),
            &replace_line(&text(), "temperature", &format!("temperature = {v}")),
            "time_stepping.temperature",
        );
    }
    c.finish();
}
