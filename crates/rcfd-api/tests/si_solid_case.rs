//! F-403 (ADR 0863): buckling, pre-stressed modes and rotating modes with a Campbell table in the solid case file. Checks
//! B1 to B3, A1 to A5, K1, R1, R2, R4, R6 and the negative controls N1 to N3 of the registration (S1 is in
//! `si_solid_case_default_bits.rs`). The case files of the closed forms are in `tests/solid_cases_si/` (amendment 1); the
//! refusal texts are in this file, parsed in memory.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    run_intermediate, run_solid_case_any, run_solid_case_file, CaseRun, IntermediateOutcome, IntermediateRun, SolidCase,
};
use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::{factors, BucklingOptions, BucklingResult};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::modal::{ModalOptions, ModalResult};
use rcfd_fem::rotating::{CampbellTable, RotatingOptions, RotatingPart};
use rcfd_fem::solve::{solve_static, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const L: f64 = 2.0;
const H: f64 = 0.1;
const AREA: f64 = 0.01;
/// The clamped-free column, ADR 0390 arithmetic 6.
const PC: f64 = 1.028084e6;
const S_COLUMN: f64 = 1.0e6;
const S_BEAM: f64 = 1.0e8;
const SPEEDS: [f64; 16] = [
    0.0, 50.0, 500.0, 1000.0, 1500.0, 2000.0, 2500.0, 3000.0, 3500.0, 4000.0, 4500.0, 5000.0, 5500.0, 6000.0, 6500.0,
    7000.0,
];

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed. A non-finite
/// value is a miss.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.3e} (limit <= {limit:.1e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.3e} (expected > {limit:.1e}) {}",
            if ok { "as expected" } else { "NOT" }
        );
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f403").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run_file(name: &str) -> IntermediateRun {
    let out = out_dir(name.trim_end_matches(".toml"));
    match run_solid_case_any(cases().join(name), Some(&out)) {
        Ok(CaseRun::Intermediate(r)) => *r,
        Ok(_) => panic!("{name}: not an intermediate run"),
        Err(d) => panic!("{name}: {d:?}"),
    }
}

/// ADR 0438's measure: the largest `|a - b| / max |b|`, and whether every value has the same bits.
fn compare(a: &[f64], b: &[f64]) -> (f64, bool) {
    if a.len() != b.len() {
        return (f64::INFINITY, false);
    }
    let scale = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let diff = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    let same = a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
    (if scale > 0.0 { diff / scale } else { diff }, same)
}

fn bit_row(ck: &mut Checks, name: &str, a: &[f64], b: &[f64]) -> f64 {
    let (rel, same) = compare(a, b);
    println!("  {name}: {} values, bit-identical {same}", b.len());
    ck.at_most(name, rel, 1e-12);
    rel
}

fn material(e: f64) -> Material {
    Material::isotropic_elastic(e, 0.0, RHO, 0.0).unwrap()
}

fn tet10_box(lengths: Vec3, divisions: [usize; 3]) -> SolidMesh {
    upgrade_to_tet10(&tet_box([0.0; 3], lengths, divisions).unwrap())
        .unwrap()
        .0
}

fn static_options() -> StaticOptions {
    StaticOptions::with_solver(StaticSolver::Direct)
}

fn static_prestress(model: &SolidModel) -> Prestress {
    let r = solve_static(model, &static_options()).expect("static solve");
    Prestress::from_static(model, &r).expect("pre-stress")
}

// ------------------------------------------------------------------------------------------------- the same by library calls

/// Column C as `buckling_column.toml` builds it.
fn lib_column(e: f64) -> SolidModel {
    let mut m = SolidModel::new(tet10_box([L, H, H], [40, 2, 2]));
    m.add_material("all", material(e)).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_load(Load::traction("xmax", [-S_COLUMN, 0.0, 0.0])).unwrap();
    m
}

fn nodes_in(mesh: &SolidMesh, lo: Vec3, hi: Vec3) -> Vec<usize> {
    (0..mesh.nodes().len())
        .filter(|&i| (0..3).all(|c| mesh.nodes()[i][c] >= lo[c] && mesh.nodes()[i][c] <= hi[c]))
        .collect()
}

/// Beam B as the `prestressed_beam_*.toml` files build it, the axial stress `s` (tension for `s > 0`).
fn lib_beam(s: f64) -> SolidModel {
    let mut mesh = tet10_box([L, H, H], [40, 2, 1]);
    let ke0 = nodes_in(&mesh, [-1e-9, 0.049999999, -1e-9], [1e-9, 0.050000001, 0.100000001]);
    let ke1 = nodes_in(
        &mesh,
        [1.999999999, 0.049999999, -1e-9],
        [2.000000001, 0.050000001, 0.100000001],
    );
    mesh.add_node_set("ke0", ke0).unwrap();
    mesh.add_node_set("ke1", ke1).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material(E)).unwrap();
    m.add_constraint(Constraint::displacement("ke0", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("ke0", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("ke1", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_load(Load::traction("xmax", [s, 0.0, 0.0])).unwrap();
    m.add_load(Load::traction("xmin", [-s, 0.0, 0.0])).unwrap();
    m
}

/// Bar B as the `rotating_bar*.toml` files build it.
fn lib_bar() -> SolidModel {
    let mesh = hex_box([0.0, -0.025, -0.025], [1.0, 0.05, 0.05], [40, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material(E)).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m
}

fn lib_campbell(stiffening: bool) -> CampbellTable {
    let model = lib_bar();
    let options = RotatingOptions::new(2)
        .modal(
            ModalOptions::new(2)
                .tolerance(1e-10)
                .residual_test(ResidualTest::Relative),
        )
        .stress_stiffening(stiffening)
        .spin_softening(true);
    let mut options = options;
    options.static_options = static_options();
    let part = RotatingPart::new(&model, [0.0, 0.0, 1.0], [0.0; 3], &options).unwrap();
    part.campbell(&SPEEDS).unwrap()
}

fn buckling_of(r: &IntermediateRun) -> &BucklingResult {
    match &r.outcome {
        IntermediateOutcome::Buckling(b) => b,
        _ => panic!("buckling expected"),
    }
}

fn modal_of(r: &IntermediateRun) -> &ModalResult {
    match &r.outcome {
        IntermediateOutcome::PrestressedModal(m) => m,
        _ => panic!("pre-stressed modes expected"),
    }
}

fn table_of(r: &IntermediateRun) -> &CampbellTable {
    match &r.outcome {
        IntermediateOutcome::Rotating(t) => t,
        _ => panic!("rotating modes expected"),
    }
}

fn floats(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

fn bits_equal(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

// ------------------------------------------------------------------------------------------------------------ buckling

#[test]
fn b1_a1_k1_n1_buckling_column() {
    let mut ck = Checks::new();
    let run = run_file("buckling_column.toml");
    let b = buckling_of(&run);
    let lib_model = lib_column(E);
    let lib = factors(&lib_model, &static_prestress(&lib_model), &BucklingOptions::new(2)).unwrap();
    println!("factors: file {:?}, library {:?}", b.factors, lib.factors);
    bit_row(&mut ck, "B1 factors", &b.factors, &lib.factors);
    let flat = |r: &BucklingResult| r.modes.iter().flatten().copied().collect::<Vec<f64>>();
    bit_row(&mut ck, "B1 modes", &flat(b), &flat(&lib));
    ck.at_most(
        "A1 |lambda_1 s A / P_c - 1|",
        (b.factors[0] * S_COLUMN * AREA / PC - 1.0).abs(),
        0.01,
    );
    ck.holds(
        "K1 report factors",
        bits_equal(&floats(&run.report["factors"]), &b.factors) && run.report["analysis"] == "buckling",
        "the report's factors have the result's bits",
    );
    let vtu = run.written.iter().find(|p| p.extension().is_some_and(|e| e == "vtu"));
    let text = vtu.map(|p| std::fs::read_to_string(p).unwrap()).unwrap_or_default();
    ck.holds(
        "K1 buckling .vtu",
        text.contains("Name=\"mode_1\"") && text.contains("Name=\"mode_2\"") && !text.contains("Name=\"mode_3\""),
        &format!("{:?}", vtu),
    );
    // N1: a library model with E 1e-9 off.
    let other = lib_column(2.0000000002e11);
    let n1 = factors(&other, &static_prestress(&other), &BucklingOptions::new(2)).unwrap();
    let (rel, _) = compare(&b.factors, &n1.factors);
    ck.above("N1 B1's measure against E (1 + 1e-9)", rel, 0.0);
    ck.at_most("N1 (below)", rel, 1e-6);
    ck.finish();
}

#[test]
fn n2_buckling_in_tension_has_no_factor() {
    let mut ck = Checks::new();
    let text = std::fs::read_to_string(cases().join("buckling_column.toml"))
        .unwrap()
        .replace("traction = [-1.0e6, 0.0, 0.0]", "traction = [1.0e6, 0.0, 0.0]");
    let case = SolidCase::parse_toml_in(&text, &cases()).unwrap();
    let run = run_intermediate(case.build().unwrap()).unwrap();
    let b = buckling_of(&run);
    println!("N2: factors {:?}, exhausted {:?}", b.factors, b.exhausted);
    ck.holds(
        "N2 tension: no factor, the bound given",
        b.factors.is_empty() && b.exhausted.is_some() && run.report["exhausted"].is_number(),
        &format!("{:?} {}", b.factors, run.report["exhausted"]),
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------- pre-stressed modes

#[test]
fn b2_a5_k1_prestressed_beam() {
    let mut ck = Checks::new();
    let opts = ModalOptions::new(2)
        .tolerance(1e-10)
        .residual_test(ResidualTest::Backward);
    let rest = match run_solid_case_any(cases().join("prestressed_beam_rest.toml"), Some(&out_dir("rest"))) {
        Ok(CaseRun::Solid(r)) => match &r.outcome {
            rcfd_api::solid_case::SolidOutcome::Modal(m) => m.clone(),
            _ => panic!("modal expected"),
        },
        Ok(_) => panic!("a solid run expected"),
        Err(d) => panic!("{d:?}"),
    };
    let mut shifts = Vec::new();
    for (name, s) in [
        ("prestressed_beam_tension.toml", S_BEAM),
        ("prestressed_beam_compression.toml", -S_BEAM),
    ] {
        let run = run_file(name);
        let m = modal_of(&run);
        let model = lib_beam(s);
        let lib = prestressed_modes(&model, &static_prestress(&model), &opts).unwrap();
        bit_row(
            &mut ck,
            &format!("B2 {name} eigenvalues"),
            &m.eigenvalues,
            &lib.eigenvalues,
        );
        bit_row(
            &mut ck,
            &format!("B2 {name} frequencies"),
            &m.frequencies,
            &lib.frequencies,
        );
        let flat = |r: &ModalResult| r.modes.iter().flatten().copied().collect::<Vec<f64>>();
        bit_row(&mut ck, &format!("B2 {name} modes"), &flat(m), &flat(&lib));
        ck.holds(
            &format!("K1 {name} report"),
            bits_equal(&floats(&run.report["eigenvalues"]), &m.eigenvalues)
                && run.report["analysis"] == "prestressed_modal",
            "the report's eigenvalues have the result's bits",
        );
        shifts.push((name, s, m.eigenvalues.clone()));
    }
    println!("omega^2 at rest {:?}", rest.eigenvalues);
    for (name, s, w2) in &shifts {
        for n in 1..=2 {
            let k = n as f64 * PI / L;
            let reference = k * k * s.abs() / RHO;
            let delta = (w2[n - 1] - rest.eigenvalues[n - 1]) * s.signum();
            println!("  {name} n = {n}: Delta {delta:.6e}, Delta_ref {reference:.6e}");
            ck.at_most(
                &format!("A5 {name} n = {n} |Delta/Delta_ref - 1|"),
                (delta / reference - 1.0).abs(),
                0.01,
            );
        }
    }
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------- rotating modes

fn table_rows(ck: &mut Checks, tag: &str, a: &CampbellTable, b: &CampbellTable) {
    ck.holds(
        &format!("B3 {tag} shape"),
        a.speeds == b.speeds && a.tracks.len() == b.tracks.len() && a.losses == b.losses,
        &format!("{} tracks, {} losses", a.tracks.len(), a.losses.len()),
    );
    for (t, (x, y)) in a.tracks.iter().zip(&b.tracks).enumerate() {
        let some = |v: &[Option<f64>]| v.iter().map(|x| x.unwrap_or(f64::NAN)).collect::<Vec<f64>>();
        bit_row(
            ck,
            &format!("B3 {tag} track {t} eigenvalues"),
            &some(&x.eigenvalues),
            &some(&y.eigenvalues),
        );
        bit_row(
            ck,
            &format!("B3 {tag} track {t} frequencies"),
            &some(&x.frequencies),
            &some(&y.frequencies),
        );
        let modes = |v: &[Option<Vec<f64>>]| v.iter().flatten().flatten().copied().collect::<Vec<f64>>();
        bit_row(
            ck,
            &format!("B3 {tag} track {t} modes"),
            &modes(&x.modes),
            &modes(&y.modes),
        );
    }
    ck.holds(&format!("B3 {tag} CSV"), a.to_csv() == b.to_csv(), "the same text");
}

#[test]
fn b3_a2_a3_a4_k1_n3_rotating_bar() {
    let mut ck = Checks::new();
    let run = run_file("rotating_bar.toml");
    let t = table_of(&run);
    table_rows(&mut ck, "softening only", t, &lib_campbell(false));
    let full = run_file("rotating_bar_full.toml");
    let tf = table_of(&full);
    table_rows(&mut ck, "both effects", tf, &lib_campbell(true));

    // A2: the spin softening of the axial modes at every speed above 0.
    for n in 0..2 {
        let l0 = t.tracks[n].eigenvalues[0].unwrap();
        let worst = SPEEDS
            .iter()
            .enumerate()
            .skip(1)
            .map(|(j, w)| ((l0 - t.tracks[n].eigenvalues[j].unwrap()) / (w * w) - 1.0).abs())
            .fold(0.0f64, f64::max);
        ck.at_most(&format!("A2 n = {} largest |(w0^2 - w^2)/W^2 - 1|", n + 1), worst, 1e-3);
    }
    // A3, A4: the crossings.
    for k in 1..=4u32 {
        for track in 0..2 {
            let cr: Vec<f64> = t
                .crossings(k)
                .iter()
                .filter(|c| c.track == track)
                .map(|c| c.speed)
                .collect();
            let expected = usize::from(track == 0 || k == 4);
            ck.holds(
                &format!("A3 track {track} k = {k} count"),
                cr.len() == expected,
                &format!("{} crossing(s), {expected} expected", cr.len()),
            );
            if let Some(&x) = cr.first() {
                let reference = (t.tracks[track].eigenvalues[0].unwrap() / f64::from(k * k + 1)).sqrt();
                println!("  track {track} k = {k}: {x:.10} rad/s, closed form {reference:.10}");
                ck.at_most(
                    &format!("A4 track {track} k = {k} relative"),
                    (x / reference - 1.0).abs(),
                    1e-8,
                );
            }
        }
    }
    // K1: the report and the CSV file.
    let campbell: Value = serde_json::from_str(&t.to_json(&[1, 2, 3, 4])).unwrap();
    ck.holds(
        "K1 report campbell",
        run.report["campbell"] == campbell && run.report["analysis"] == "rotating_modal",
        "equals to_json(orders) parsed",
    );
    let csv = run.written.iter().find(|p| p.extension().is_some_and(|e| e == "csv"));
    ck.holds(
        "K1 CSV file",
        csv.is_some_and(|p| std::fs::read_to_string(p).unwrap() == t.to_csv()),
        &format!("{csv:?}"),
    );
    ck.holds(
        "K1 no .vtu",
        !run.written.iter().any(|p| p.extension().is_some_and(|e| e == "vtu")),
        "the rotating run writes the table and the report",
    );
    // N3: the full operator's crossing against the softening-only form.
    let x = tf
        .crossings(4)
        .iter()
        .find(|c| c.track == 0)
        .map_or(f64::NAN, |c| c.speed);
    let soft = (tf.tracks[0].eigenvalues[0].unwrap() / 17.0).sqrt();
    ck.above(
        "N3 full operator k = 4 against the softening-only form",
        (x / soft - 1.0).abs(),
        1e-3,
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------------ refusals

const BASE: &str = "[mesh]
element = \"hex8\"
lengths = [1.0, 0.1, 0.1]
divisions = [4, 1, 1]

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[constraints.clamp]
set = \"xmin\"
components = [\"x\", \"y\", \"z\"]
";

const LOAD: &str = "
[loads.end]
kind = \"traction\"
set = \"xmax\"
traction = [-1.0e6, 0.0, 0.0]
";

fn errors_of(text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, Path::new(".")) {
        Ok(case) => match case.build() {
            Ok(setup) => match run_intermediate(setup) {
                Ok(_) => Vec::new(),
                Err(d) => d,
            },
            Err(d) => d,
        },
        Err(d) => d,
    }
}

/// The line (1-based) of the first line of `text` that starts with `start`.
fn line_starting(text: &str, start: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(start))
        .map(|i| i + 1)
}

/// One refusal: a diagnostic with `path`, on the line that starts with `at`, whose message contains `contains`.
fn refusal(ck: &mut Checks, id: &str, text: &str, path: &str, at: &str, contains: &str) {
    let errs = errors_of(text);
    let line = line_starting(text, at);
    let hit = errs
        .iter()
        .any(|d| d.path == path && d.line == line && line.is_some() && d.message.contains(contains));
    ck.holds(
        id,
        hit,
        &format!("expected {path} at line {line:?} with '{contains}'; got {errs:?}"),
    );
}

#[test]
fn r1_r2_r4_r6_refusals() {
    let mut ck = Checks::new();
    let rot = |extra: &str| format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\n{extra}");
    // R1: unknown keys of the new tables.
    let t = format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeed = [0.0, 100.0]\n");
    refusal(
        &mut ck,
        "R1 rotating.speed",
        &t,
        "rotating.speed",
        "speed =",
        "unknown setting",
    );
    let t = format!("{BASE}{LOAD}\n[buckling]\nfactor = 2\n");
    refusal(
        &mut ck,
        "R1 buckling.factor",
        &t,
        "buckling.factor",
        "factor =",
        "unknown setting",
    );
    // R2: an analysis that lacks a required table or key.
    let t = format!("{BASE}\n[buckling]\nfactors = 2\n");
    refusal(
        &mut ck,
        "R2 buckling without loads",
        &t,
        "loads",
        "[buckling]",
        "[loads.<name>]",
    );
    let t = format!("{BASE}\n[prestressed_modal]\nmodes = 2\n");
    refusal(
        &mut ck,
        "R2 prestressed_modal without loads",
        &t,
        "loads",
        "[prestressed_modal]",
        "[loads.<name>]",
    );
    let t = format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 1.0]\n");
    refusal(
        &mut ck,
        "R2 rotating without speeds",
        &t,
        "rotating.speeds",
        "[rotating]",
        "required",
    );
    // R4: a speed list that is not increasing.
    let t = format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0, 100.0]\n");
    refusal(&mut ck, "R4 equal speeds", &t, "rotating.speeds", "speeds =", "index 2");
    let t = format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 200.0, 100.0]\n");
    refusal(
        &mut ck,
        "R4 decreasing speeds",
        &t,
        "rotating.speeds",
        "speeds =",
        "index 2",
    );
    // R6: the other refusals of D2.
    let t = format!("{BASE}{LOAD}\n[buckling]\nfactors = 2\n\n[prestressed_modal]\nmodes = 2\n");
    refusal(
        &mut ck,
        "R6 two tables",
        &t,
        "prestressed_modal",
        "[prestressed_modal]",
        "one analysis",
    );
    let t = format!("{BASE}{LOAD}\n[analysis]\ntype = \"modal\"\n\n[buckling]\nfactors = 2\n");
    refusal(
        &mut ck,
        "R6 [analysis] with [buckling]",
        &t,
        "analysis",
        "[analysis]",
        "does not apply",
    );
    let t = format!("{BASE}{LOAD}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\n");
    refusal(
        &mut ck,
        "R6 rotating with a load",
        &t,
        "loads.end",
        "[loads.end]",
        "does not apply",
    );
    let t = rot("\n[output]\nvtu = \"r.vtu\"\n");
    refusal(
        &mut ck,
        "R6 rotating with output.vtu",
        &t,
        "output.vtu",
        "vtu =",
        "does not apply",
    );
    let t = format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 0.0]\nspeeds = [0.0, 100.0]\n");
    refusal(&mut ck, "R6 zero axis", &t, "rotating.axis", "axis =", "zero");
    let t = format!("{BASE}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [-1.0, 100.0]\n");
    refusal(
        &mut ck,
        "R6 negative speed",
        &t,
        "rotating.speeds",
        "speeds =",
        "index 0",
    );
    let t = format!("{BASE}{LOAD}\n[buckling]\nfactors = 2\n\n[reduction]\ninterface = \"xmax\"\n");
    refusal(
        &mut ck,
        "R6 buckling with reduction",
        &t,
        "buckling",
        "[buckling]",
        "does not apply",
    );
    let errs = match run_solid_case_file(cases().join("buckling_column.toml"), Some(&out_dir("refused"))) {
        Ok(_) => Vec::new(),
        Err(d) => d,
    };
    let text = std::fs::read_to_string(cases().join("buckling_column.toml")).unwrap();
    ck.holds(
        "R6 run_solid_case_file names run_solid_case_any",
        errs.iter().any(|d| {
            d.path == "buckling"
                && d.line == line_starting(&text, "[buckling]")
                && d.message.contains("run_solid_case_any")
        }),
        &format!("{errs:?}"),
    );
    ck.finish();
}
