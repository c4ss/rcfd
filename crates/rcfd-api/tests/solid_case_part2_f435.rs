//! F-435 part 2 (ADR 0872): the viscoelastic and creep materials on `[time_stepping]`, `[fatigue]`, the Coriolis option of
//! `[rotating]` and `[random_vibration]` read and run from solid case files. Checks BV, BC, BF, BG, BR (bits against the
//! library), V1 (relaxation curve), C1 (rotating creeping bar), F1 to F3 (cantilever life), P3 (plane oscillator's split),
//! M1, S1, M2 (single-mode mean square), R1 to R6 (refusals) and the negative controls N1 to N4 of the registration; D1 is
//! `solid_case_part2_default_bits_f435.rs`. Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    run_part2, run_solid_case_any, run_solid_case_file, CaseRun, IntermediateOutcome, Part2Outcome, Part2Run, SolidCase,
};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::element::{element_for, ElementState};
use rcfd_fem::fatigue::{Equivalent, FatigueField, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve};
use rcfd_fem::gyro::SplitModes;
use rcfd_fem::harmonic::{participation, HarmonicLoad, HarmonicOptions, ModalBasis, ModalDamping};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::material::PronyTerm;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::nonlinear::{
    element_second_piola_kirchhoff, solve_in_time, NewtonOptions, TimeHistory, TimeSteppingOptions,
};
use rcfd_fem::random::{Excitation, Quantity, RandomRequest, RandomResponse, RandomSolver, Spectrum};
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, ElasticSupport, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::CsrMatrix;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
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
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.6e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "NOT AS EXPECTED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not above {limit:e}"));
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

/// ADR 0438's measure: `(max |a - b| / max |b|, bits equal)`.
fn bit_measure(a: &[f64], b: &[f64]) -> (f64, bool) {
    if a.len() != b.len() {
        return (f64::INFINITY, false);
    }
    let scale = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let diff = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    let same = a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
    (if scale > 0.0 { diff / scale } else { diff }, same)
}

fn bits_row(c: &mut Checks, name: &str, a: &[f64], b: &[f64]) {
    let (m, same) = bit_measure(a, b);
    c.at_most(&format!("{name} (bit-identical: {same}, {} values)", a.len()), m, 1e-12);
    c.holds(&format!("{name} identical"), same, "bits");
}

fn rel(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

fn case_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(case_dir().join(name)).unwrap()
}

/// Runs a case file by `run_solid_case_any` into a temporary folder.
fn run_file(name: &str) -> Part2Run {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f435_part2")
        .join(name.trim_end_matches(".toml"));
    std::fs::create_dir_all(&out).unwrap();
    match run_solid_case_any(case_dir().join(name), Some(&out)) {
        Ok(CaseRun::Part2(r)) => *r,
        Ok(_) => panic!("{name}: not a run of ADR 0872"),
        Err(d) => panic!("{name}: {d:?}"),
    }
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

/// The 1-based line of the first line of `text` that starts (after spaces) with `start`.
fn line_with(text: &str, start: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(start))
        .map(|i| i + 1)
}

/// `text` with the first line that starts with `start` replaced by `new` (several lines allowed).
fn replace_line(text: &str, start: &str, new: &str) -> String {
    let mut done = false;
    let mut out = Vec::new();
    for l in text.lines() {
        if !done && l.trim_start().starts_with(start) {
            done = true;
            if !new.is_empty() {
                out.push(new.to_string());
            }
        } else {
            out.push(l.to_string());
        }
    }
    assert!(done, "no line starts with {start}");
    out.join("\n") + "\n"
}

/// `text` without the table that starts at the header `header`.
fn remove_table(text: &str, header: &str) -> String {
    let mut skip = false;
    let mut found = false;
    let mut out = Vec::new();
    for l in text.lines() {
        if l.trim() == header {
            skip = true;
            found = true;
            continue;
        }
        if skip && l.trim_start().starts_with('[') {
            skip = false;
        }
        if !skip {
            out.push(l);
        }
    }
    assert!(found, "no table {header}");
    out.join("\n") + "\n"
}

/// Whether `d` has a diagnostic at `path`, on `line` (when given), whose message holds every word of `words`.
fn refused(c: &mut Checks, name: &str, d: &[Diagnostic], path: &str, line: Option<usize>, words: &[&str]) {
    let ok = d
        .iter()
        .any(|x| x.path == path && (line.is_none() || x.line == line) && words.iter().all(|w| x.message.contains(w)));
    c.holds(
        name,
        ok,
        &format!("expected {path} at line {line:?} with {words:?}; got {d:?}"),
    );
}

fn hex20_identity(mesh: &SolidMesh) -> SolidMesh {
    let a = 0.0f64.to_radians();
    let (cs, sn) = (a.cos(), a.sin());
    upgrade_to_hex20_mapped(mesh, move |p: Vec3| {
        [cs * p[0] - sn * p[1], sn * p[0] + cs * p[1], p[2]]
    })
    .unwrap()
    .0
}

fn state_values(states: &[ElementState]) -> Vec<f64> {
    states.iter().flat_map(|s| s.values().to_vec()).collect()
}

fn history_bits(c: &mut Checks, name: &str, file: &TimeHistory, lib: &TimeHistory) {
    c.holds(
        &format!("{name} step count"),
        file.steps.len() == lib.steps.len(),
        &format!("{} and {}", file.steps.len(), lib.steps.len()),
    );
    let fu: Vec<f64> = file.steps.iter().flat_map(|s| s.u.clone()).collect();
    let lu: Vec<f64> = lib.steps.iter().flat_map(|s| s.u.clone()).collect();
    bits_row(c, &format!("{name} displacements of every step end"), &fu, &lu);
    let fs: Vec<f64> = file.steps.iter().flat_map(|s| state_values(&s.states)).collect();
    let ls: Vec<f64> = lib.steps.iter().flat_map(|s| state_values(&s.states)).collect();
    bits_row(c, &format!("{name} state values of every step end"), &fs, &ls);
}

fn time_options(residual: f64, energy: f64) -> TimeSteppingOptions {
    let mut newton = NewtonOptions::new(1).max_iterations(20);
    newton.residual_tolerance = residual;
    newton.energy_tolerance = energy;
    TimeSteppingOptions::new(f64::INFINITY).newton(newton).max_halvings(5)
}

fn times(steps: usize, dt: f64) -> Vec<f64> {
    (1..=steps).map(|k| k as f64 * dt).collect()
}

// ------------------------------------------------------------------------------------------------- BV, V1, N1

const E0: f64 = 2.0e9;
const W3: [f64; 3] = [0.3, 0.2, 0.1];
const TAU3: [f64; 3] = [0.01, 0.1, 1.0];

fn relaxation(t: f64) -> f64 {
    let einf = E0 * (1.0 - W3.iter().sum::<f64>());
    einf + W3
        .iter()
        .zip(&TAU3)
        .map(|(wi, ti)| E0 * wi * (-t / ti).exp())
        .sum::<f64>()
}

#[test]
fn bv_v1_n1_relaxation() {
    let mut c = Checks::new();
    let run = run_file("visco_relaxation_cube.toml");
    let Part2Outcome::TimeStepping(file) = &run.outcome else {
        panic!("not a time history")
    };
    // The library model with the numbers of the file.
    let mesh = hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap();
    let mut model = SolidModel::new(mesh);
    let terms = W3
        .iter()
        .zip(&TAU3)
        .map(|(&w, &t)| PronyTerm::new(w, w, t).unwrap())
        .collect();
    let base = Material::isotropic_elastic(2.0e9, 0.35, 1200.0, 0.0).unwrap();
    model
        .add_material("all", Material::viscoelastic(base, terms, None).unwrap())
        .unwrap();
    model.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    model.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    model.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    model
        .add_constraint(Constraint::displacement("xmax", 0, 1.0e-3))
        .unwrap();
    let lib = solve_in_time(&model, &[], &times(100, 0.02), &time_options(1e-13, 1.0)).unwrap();
    history_bits(&mut c, "BV", file, &lib);
    // V1, N1: the driver's own measures at every step end and point of the file's run.
    let m = &run.setup.model;
    let mesh = m.mesh();
    let dofs = m.dof_map();
    let nodes = mesh.element_nodes(0);
    let coords: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
    let q = dofs.equation(mesh.node_set("xmax").unwrap()[0], 0).unwrap();
    let material = &m.materials()[0].1;
    let (mut worst, mut count, mut n1) = (0.0f64, 0usize, 0.0f64);
    for s in &file.steps {
        let ue: Vec<f64> = nodes
            .iter()
            .flat_map(|&n| (0..3).map(move |k| (n, k)))
            .map(|(n, k)| s.u[dofs.equation(n, k).unwrap()])
            .collect();
        let a = s.u[q];
        let e = a + 0.5 * a * a;
        let want = e * relaxation(s.time);
        for st in
            element_second_piola_kirchhoff(element_for(mesh.element_kind(0)), &coords, material, &ue, &s.states[0])
                .unwrap()
        {
            worst = worst.max((st[0] - want).abs() / (E0 * e));
            count += 1;
            if (s.time - 2.0).abs() < 1e-9 {
                n1 = n1.max((st[0] - e * E0).abs() / (E0 * e));
            }
        }
    }
    c.holds("V1 set-up", count == 101 * 8, &format!("{count} point values"));
    c.at_most("V1 relaxation of one element, three branches", worst, 1e-10);
    c.above("N1 the same at t = 2 s against the elastic stress E_xx E_0", n1, 0.1);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- BC, C1

#[test]
fn bc_c1_rotating_creeping_bar() {
    let mut c = Checks::new();
    let run = run_file("creep_rotating_bar.toml");
    let Part2Outcome::TimeStepping(file) = &run.outcome else {
        panic!("not a time history")
    };
    let (l, w, omega, n, rho, e) = (0.05, 5e-4, 250.0, 3.0, 1200.0, 2.0e9);
    let a = 5.688888888888889e-20;
    let mesh = hex20_identity(&hex_box([0.0; 3], [l, w, w], [10, 1, 1]).unwrap());
    let mut model = SolidModel::new(mesh);
    let base = Material::isotropic_elastic(e, 0.3, rho, 0.0).unwrap();
    model
        .add_material("all", Material::creep(base, a, n, 0.0).unwrap())
        .unwrap();
    model.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    model.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    model.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    model
        .add_load(Load::centrifugal([0.0, 0.0, 1.0], [0.0, 0.0, 0.0], omega))
        .unwrap();
    let lib = solve_in_time(&model, &[], &times(50, 0.1), &time_options(1e-10, 1e-10)).unwrap();
    history_bits(&mut c, "BC", file, &lib);
    let m = &run.setup.model;
    let tip = (0..m.mesh().nodes().len())
        .find(|&v| {
            let p = m.mesh().nodes()[v];
            (p[0] - l).abs() < 1e-12 && p[1] == 0.0 && p[2] == 0.0
        })
        .unwrap();
    let q = m.dof_map().equation(tip, 0).unwrap();
    let rate = (file.steps[50].u[q] - file.steps[40].u[q]) / (file.steps[50].time - file.steps[40].time);
    let exact = a * (rho * omega * omega / 2.0).powf(n) * 16.0 / 35.0 * l.powi(7);
    println!("C1: tip rate {rate:e} against {exact:e}");
    c.at_most(
        "C1 |rate / (A (rho Omega^2/2)^3 (16/35) L^7) - 1|",
        rel(rate, exact),
        5e-3,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- BF, F1 to F3, N3

const SF: f64 = 900e6;
const BB: f64 = -0.09;
const SU: f64 = 600e6;
const CL: f64 = 0.5;
const CB: f64 = 0.05;
const CH: f64 = 0.05;

fn cantilever(traction: f64) -> SolidModel {
    let mut mesh = hex20_identity(&hex_box([0.0; 3], [CL, CB, CH], [20, 2, 4]).unwrap());
    let neutral: Vec<usize> = mesh
        .node_set("xmin")
        .unwrap()
        .iter()
        .copied()
        .filter(|&n| (mesh.nodes()[n][2] - 0.5 * CH).abs() <= 1e-9)
        .collect();
    let y0: Vec<usize> = neutral
        .iter()
        .copied()
        .filter(|&n| mesh.nodes()[n][1].abs() <= 1e-9)
        .collect();
    mesh.add_node_set("root_neutral", neutral).unwrap();
    mesh.add_node_set("root_neutral_y", y0).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.0, 7850.0, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("root_neutral", 2, 0.0))
        .unwrap();
    m.add_constraint(Constraint::displacement("root_neutral_y", 1, 0.0))
        .unwrap();
    m.add_load(Load::traction("xmax", [0.0, 0.0, traction])).unwrap();
    m
}

#[test]
fn bf_f1_f2_f3_n3_cantilever_life() {
    let mut c = Checks::new();
    let run = run_file("fatigue_cantilever.toml");
    let Part2Outcome::Fatigue { field: file, .. } = &run.outcome else {
        panic!("not a fatigue run")
    };
    let ms = cantilever(-1666666.6666666665);
    let mh = cantilever(-2499999.9999999995);
    let w = 10.24637538576113;
    let res = solve_static(&ms, &StaticOptions::default()).unwrap();
    let field = IntegrationPointField::from_result(&ms, &res).unwrap();
    let dh = DirectHarmonic::new(&mh, &DirectHarmonicOptions::new()).unwrap();
    let resp = dh.response(&HarmonicLoad::from_model(&mh).unwrap(), w).unwrap();
    let st = dh.stress(&mh, &resp).unwrap();
    let nodal = |v: &[[f64; 6]]| -> Vec<[f64; 6]> {
        nodal_average(&ms, &field, v, None)
            .unwrap()
            .into_iter()
            .map(|x| x.unwrap())
            .collect()
    };
    let spec = FatigueSpec::new(
        SnCurve::basquin(SF, BB).unwrap(),
        MeanStressCorrection::new(MeanStress::Goodman { ultimate: SU }),
        Equivalent::VonMises,
    );
    let lib = FatigueField::harmonic(
        &spec,
        Some(&nodal(field.stress())),
        &nodal(&st.re),
        &nodal(&st.im),
        w / (2.0 * PI),
    )
    .unwrap();
    let pick = |f: &FatigueField| -> Vec<f64> {
        f.points
            .iter()
            .flat_map(|p| [p.amplitude, p.mean, p.equivalent_amplitude, p.life])
            .chain([f.frequency_hz])
            .collect()
    };
    bits_row(
        &mut c,
        "BF amplitude, mean, equivalent amplitude and life of every node",
        &pick(file),
        &pick(&lib),
    );
    let mesh = run.setup.model.mesh();
    let p = file.largest_damage().unwrap();
    let x = mesh.nodes()[p];
    c.holds(
        "F1 largest damage on the root surface (x = 0, z = h)",
        x[0].abs() <= 1e-12 && (x[2] - CH).abs() <= 1e-12,
        &format!("node {p} at {x:?}"),
    );
    let p_a = 150e6 * CB * CH * CH / (6.0 * CL);
    let p_s = 100e6 * CB * CH * CH / (6.0 * CL);
    let sa = 6.0 * p_a * CL / (CB * CH * CH);
    let sm = 6.0 * p_s * CL / (CB * CH * CH);
    let n_hand = (sa / (1.0 - sm / SU) / SF).powf(1.0 / BB) / 2.0;
    let r = file.points[p].life / n_hand;
    c.holds(
        "F2 life over the hand life in [0.767541, 1.308433]",
        (0.767541..=1.308433).contains(&r),
        &format!("{r:.6} (life {:.6e}, hand {n_hand:.6e})", file.points[p].life),
    );
    c.at_most(
        "F3 amplitude against 6 P_a L/(b h^2)",
        rel(file.points[p].amplitude, sa),
        0.02,
    );
    c.at_most("F3 mean against 6 P_s L/(b h^2)", rel(file.points[p].mean, sm), 0.02);
    let n_plain = (sa / SF).powf(1.0 / BB) / 2.0;
    let r3 = file.points[p].life / n_plain;
    c.holds(
        "N3 life over the hand life without the mean correction outside [0.767541, 1.308433]",
        !(0.767541..=1.308433).contains(&r3),
        &format!("{r3:.6}"),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- BG, P3, N2

const W0: f64 = 1000.0;
const SPEEDS: [f64; 7] = [100.0, 300.0, 500.0, 700.0, 900.0, 1200.0, 1500.0];

fn block() -> SolidModel {
    let mesh = hex_box([-0.05; 3], [0.1; 3], [1, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    let kn = 981250.0000000001;
    m.add_support(ElasticSupport::nodal_spring("all", 0, kn)).unwrap();
    m.add_support(ElasticSupport::nodal_spring("all", 1, kn)).unwrap();
    m
}

fn matvec(a: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; a.n];
    a.matvec(x, &mut y);
    y
}

fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

/// The share of `span{1_x, 1_y}` in a complex shape, `M` norm (ADR 0472 P3).
fn translation_share(model: &SolidModel, m: &CsrMatrix, re: &[f64], im: &[f64]) -> f64 {
    let dofs = model.dof_map();
    let mut s = 0.0;
    for comp in 0..2 {
        let mut u = vec![0.0; dofs.n_equations()];
        for node in 0..model.mesh().nodes().len() {
            u[dofs.equation(node, comp).unwrap()] = 1.0;
        }
        let mu = matvec(m, &u);
        let (a, b) = (dot(&mu, re), dot(&mu, im));
        s += (a * a + b * b) / dot(&u, &mu);
    }
    s / (dot(re, &matvec(m, re)) + dot(im, &matvec(m, im)))
}

/// The two `(share, omega)` of largest translation share, and the error of their sorted omegas against `w_0 -+ Omega`.
fn pair_error(shares: &mut [(f64, f64)], om: f64) -> (f64, f64) {
    shares.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut got = [shares[0].1, shares[1].1];
    got.sort_by(f64::total_cmp);
    let mut want = [(W0 - om).abs(), W0 + om];
    want.sort_by(f64::total_cmp);
    let e = got.iter().zip(&want).map(|(g, w)| rel(*g, *w)).fold(0.0, f64::max);
    (shares[1].0, e)
}

#[test]
fn bg_p3_n2_plane_oscillator_split() {
    let mut c = Checks::new();
    let run = run_file("coriolis_block.toml");
    let Part2Outcome::Coriolis { speeds: file, campbell } = &run.outcome else {
        panic!("not a Coriolis run")
    };
    let model = block();
    let options = RotatingOptions::new(3)
        .modal(
            ModalOptions::new(3)
                .tolerance(1e-10)
                .residual_test(ResidualTest::Relative),
        )
        .stress_stiffening(true)
        .spin_softening(true)
        .coriolis(true);
    let part = RotatingPart::new(&model, [0.0, 0.0, 1.0], [0.0; 3], &options).unwrap();
    let lib: Vec<SplitModes> = SPEEDS.iter().map(|&w| part.split_modes(w).unwrap()).collect();
    let flat = |v: &[SplitModes]| -> Vec<f64> {
        v.iter()
            .flat_map(|s| {
                s.modes
                    .iter()
                    .flat_map(|m| [m.omega].into_iter().chain(m.re.clone()).chain(m.im.clone()))
                    .collect::<Vec<f64>>()
            })
            .collect()
    };
    bits_row(
        &mut c,
        "BG omega and shapes of every split mode",
        &flat(file),
        &flat(&lib),
    );
    let csv = part.split_campbell(&SPEEDS).unwrap().to_csv();
    c.holds(
        "BG the split Campbell table",
        campbell.as_ref().is_some_and(|t| t.to_csv() == csv),
        "CSV text equal",
    );
    let m = part.mass();
    let mut p3 = 0.0f64;
    let mut share_ok = true;
    for s in file {
        let mut shares: Vec<(f64, f64)> = s
            .modes
            .iter()
            .map(|x| (translation_share(&model, m, &x.re, &x.im), x.omega))
            .collect();
        let (second, e) = pair_error(&mut shares, s.speed);
        share_ok &= second >= 1.0 - 1e-8;
        println!("  P3 speed {}: error {e:.3e}, second share {second:.12}", s.speed);
        p3 = p3.max(e);
    }
    c.holds(
        "P3 set-up: translation shares >= 1 - 1e-8",
        share_ok,
        "two modes per speed",
    );
    c.at_most("P3 max |omega/omega_PM - 1| over the seven speeds", p3, 1e-3);
    // N2: the same file without the option, the Campbell table of ADR 0863.
    let text = replace_line(&text_of("coriolis_block.toml"), "coriolis", "coriolis = false");
    let case = SolidCase::parse_toml_in(&text, &case_dir()).unwrap();
    let setup = case.build().unwrap();
    let run = rcfd_api::solid_case::run_intermediate(setup).unwrap();
    let IntermediateOutcome::Rotating(table) = &run.outcome else {
        panic!("not a Campbell table")
    };
    let mut n2 = 0.0f64;
    for (j, &om) in table.speeds.iter().enumerate() {
        let mut shares: Vec<(f64, f64)> = table
            .tracks
            .iter()
            .filter_map(|t| match (&t.modes[j], t.eigenvalues[j]) {
                (Some(v), Some(l)) => Some((translation_share(&model, m, v, &vec![0.0; v.len()]), l.max(0.0).sqrt())),
                _ => None,
            })
            .collect();
        if shares.len() >= 2 {
            n2 = n2.max(pair_error(&mut shares, om).1);
        }
    }
    c.above(
        "N2 without the option: the translation pair against w_0 -+ Omega",
        n2,
        1e-2,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- BR, M1, S1, M2, N4

const ZETA: f64 = 0.02;
const I0_10: f64 = 39.26957079652609;
const I2_10: f64 = 39.16923599186199;
const F_HI: f64 = 12619.67;

/// `I_0(r) = int_0^r dx/((1 - x^2)^2 + (2 zeta x)^2)` by the composite Simpson rule of 2,000,000 intervals.
fn i0(r: f64, zeta: f64) -> f64 {
    let n = 2_000_000usize;
    let h = r / n as f64;
    let f = |x: f64| 1.0 / ((1.0 - x * x).powi(2) + (2.0 * zeta * x).powi(2));
    let mut s = f(0.0) + f(r);
    for k in 1..n {
        s += f(k as f64 * h) * if k % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}

fn bar(loaded: bool) -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, 0.1, 0.1], [40, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.0, 7850.0, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    if loaded {
        m.add_load(Load::nodal_force("xmax", [0.25, 0.0, 0.0])).unwrap();
    }
    m
}

fn moments(r: &RandomResponse) -> Vec<f64> {
    r.moments.iter().flat_map(|m| [m.m0, m.m1, m.m2, m.m4]).collect()
}

fn base_text() -> String {
    let t = remove_table(&text_of("random_bar_force.toml"), "[loads.tip]");
    replace_line(
        &t,
        "excitation",
        "excitation = \"base\"\ndirection = [1.0, 0.0, 0.0]\nquantity = \"acceleration\"",
    )
}

#[test]
fn br_m1_s1_m2_n4_single_mode_mean_square() {
    let mut c = Checks::new();
    let run = run_file("random_bar_force.toml");
    let Part2Outcome::Random {
        response: file,
        frequencies,
    } = &run.outcome
    else {
        panic!("not a random run")
    };
    let modal = ModalOptions::new(1)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
        .threads(1);
    let harmonic = HarmonicOptions::new(ModalDamping::Ratio(ZETA))
        .static_correction(false)
        .threads(1);
    let spec = Spectrum::new(vec![0.0, F_HI], vec![1.0, 1.0]).unwrap();
    let m = bar(true);
    let res = modal_analysis(&m, &modal).unwrap();
    let basis = ModalBasis::from_result(&res).unwrap();
    let solver = RandomSolver::new(&m, basis.clone(), &harmonic).unwrap();
    let dofs = m.dof_map();
    let eqs: Vec<usize> = m
        .mesh()
        .node_set("xmax")
        .unwrap()
        .iter()
        .map(|&p| dofs.equation(p, 0).unwrap())
        .collect();
    let f = nodal_load_vector(&m, &[]).unwrap();
    let lib = solver
        .response(
            &m,
            &Excitation::force(f.clone(), spec.clone()),
            &RandomRequest::new(eqs.clone())
                .quantity(Quantity::Displacement)
                .refinement(1)
                .stress(false),
        )
        .unwrap();
    bits_row(
        &mut c,
        "BR force: m0, m1, m2, m4 of every output",
        &moments(file),
        &moments(&lib),
    );
    bits_row(&mut c, "BR force: basis frequencies", frequencies, &res.frequencies);
    // M1, S1, N4.
    let l1 = basis.eigenvalues()[0];
    let f1 = l1.sqrt() / (2.0 * PI);
    let phi = &basis.modes()[0];
    let p: f64 = phi.iter().zip(&f).map(|(a, b)| a * b).sum();
    let i10 = i0(10.0, ZETA);
    c.at_most("M1 set-up |I_0(10)/39.26957079652609 - 1|", rel(i10, I0_10), 1e-10);
    let r_max = F_HI / f1;
    let m0 = file.moments[0].m0;
    let want = f1 * (phi[eqs[0]] * p).powi(2) * i0(r_max, ZETA) / (l1 * l1);
    println!("M1: f_1 {f1:.6} Hz, r_max {r_max:.9}, m0 {m0:.15e}, closed form {want:.15e}");
    c.at_most(
        "M1 tip m0 against G f_1 (phi_L p)^2 I_0(r_max)/lambda_1^2",
        rel(m0, want),
        1e-5,
    );
    let q = 1.0 / (2.0 * ZETA);
    c.at_most(
        "S1 tip m0 against (pi/2) f_1 Q G (phi_L p)^2/lambda_1^2",
        rel(m0, PI / 2.0 * f1 * q * (phi[eqs[0]] * p).powi(2) / (l1 * l1)),
        5e-3,
    );
    let wrong = f1 * (phi[eqs[0]] * p).powi(2) * i0(r_max, 2.0 * ZETA) / (l1 * l1);
    c.above("N4 tip m0 against the closed form with 2 zeta", rel(m0, wrong), 0.1);
    // The base text: BR, M2.
    let run = run_text(&base_text());
    let Part2Outcome::Random { response: file, .. } = &run.outcome else {
        panic!("not a random run")
    };
    let mb = bar(false);
    let res = modal_analysis(&mb, &modal).unwrap();
    let basis = ModalBasis::from_result(&res).unwrap();
    let solver = RandomSolver::new(&mb, basis.clone(), &harmonic).unwrap();
    let lib = solver
        .response(
            &mb,
            &Excitation::base([1.0, 0.0, 0.0], spec).unwrap(),
            &RandomRequest::new(eqs.clone())
                .quantity(Quantity::Acceleration)
                .refinement(1)
                .stress(false),
        )
        .unwrap();
    bits_row(
        &mut c,
        "BR base: m0, m1, m2, m4 of every output",
        &moments(file),
        &moments(&lib),
    );
    let phi = &basis.modes()[0];
    let l1 = basis.eigenvalues()[0];
    let f1 = l1.sqrt() / (2.0 * PI);
    let gamma = participation(&mb, &basis, [1.0, 0.0, 0.0], Some(1)).unwrap().factors[0];
    let a = phi[eqs[0]] * gamma;
    let z2 = 4.0 * ZETA * ZETA;
    let form = 10.0 * (1.0 - a).powi(2) + a * (2.0 - a) * I0_10 + (z2 * a * (2.0 - a) - 2.0 * a * (1.0 - a)) * I2_10;
    let got = file.moments[0].m0 / f1;
    println!("M2: a {a:.12}, m0/(G f_1) {got:.15e}, formula {form:.15e}");
    c.at_most("M2 tip absolute acceleration against the formula", rel(got, form), 1e-5);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- R1 to R6

fn visco_m() -> String {
    text_of("visco_relaxation_cube.toml").replace("[viscoelastic_materials.polymer]", "[viscoelastic_materials.m]")
}

fn creep_m() -> String {
    text_of("creep_rotating_bar.toml").replace("[creep_materials.alloy]", "[creep_materials.m]")
}

const TIME_TABLE: &str = "\n[time_stepping]\ntime_step = 0.1\nsteps = 1\n";

#[test]
#[ignore = "record of the registered run of ADR 0872 (fc71f9c6): every row met except R1 random_vibration.spectrum, a defective set-up (the key was written into [constraints.a_lateral_y], the first components line); corrected by amendment 2 as r1_to_r6_refusals_after_amendment_2"]
fn r1_to_r6_refusals_known_miss() {
    let mut c = Checks::new();
    let unknown = "unknown setting";
    // R1: unknown keys.
    for (name, text, start, path) in [
        (
            "R1 time_stepping.time_stp",
            replace_line(&visco_m(), "steps", "time_stp = 3"),
            "time_stp",
            "time_stepping.time_stp",
        ),
        (
            "R1 viscoelastic_materials.m.relaxation_time",
            replace_line(&visco_m(), "density", "relaxation_time = 1.0"),
            "relaxation_time =",
            "viscoelastic_materials.m.relaxation_time",
        ),
        (
            "R1 creep_materials.m.exponent",
            replace_line(&creep_m(), "density", "exponent = 3.0"),
            "exponent =",
            "creep_materials.m.exponent",
        ),
        (
            "R1 fatigue.mean_load",
            replace_line(&text_of("fatigue_cantilever.toml"), "equivalent", "mean_load = 1.0"),
            "mean_load =",
            "fatigue.mean_load",
        ),
        (
            "R1 random_vibration.spectrum",
            replace_line(&text_of("random_bar_force.toml"), "components", "spectrum = 1.0"),
            "spectrum =",
            "random_vibration.spectrum",
        ),
        (
            "R1 rotating.corriolis",
            replace_line(&text_of("coriolis_block.toml"), "modes", "corriolis = true"),
            "corriolis",
            "rotating.corriolis",
        ),
    ] {
        let d = diagnostics(&text);
        refused(&mut c, name, &d, path, line_with(&text, start), &[unknown]);
    }
    // R2: a material that lacks a required constant.
    let t = replace_line(&visco_m(), "relaxation_times", "");
    refused(
        &mut c,
        "R2 viscoelastic without relaxation_times",
        &diagnostics(&t),
        "viscoelastic_materials.m.relaxation_times",
        line_with(&t, "[viscoelastic_materials.m]"),
        &["required"],
    );
    for key in ["coefficient", "youngs_modulus"] {
        let t = replace_line(&creep_m(), key, "");
        refused(
            &mut c,
            &format!("R2 creep without {key}"),
            &diagnostics(&t),
            &format!("creep_materials.m.{key}"),
            line_with(&t, "[creep_materials.m]"),
            &["required"],
        );
    }
    // R3: a fatigue request without a mean or an alternating case.
    let fat = text_of("fatigue_cantilever.toml");
    for key in ["mean_loads", "alternating_loads"] {
        let t = replace_line(&fat, key, "");
        refused(
            &mut c,
            &format!("R3 fatigue without {key}"),
            &diagnostics(&t),
            &format!("fatigue.{key}"),
            line_with(&t, "[fatigue]"),
            &["required"],
        );
    }
    let t = replace_line(&fat, "mean_loads", "mean_loads = []");
    refused(
        &mut c,
        "R3 fatigue with mean_loads = []",
        &diagnostics(&t),
        "fatigue.mean_loads",
        line_with(&t, "mean_loads"),
        &["at least one load"],
    );
    // R4: a table that is not increasing.
    let rnd = text_of("random_bar_force.toml");
    let t = replace_line(
        &replace_line(
            &rnd,
            "spectrum_frequencies",
            "spectrum_frequencies = [0.0, 100.0, 50.0]",
        ),
        "spectrum_values",
        "spectrum_values = [1.0, 1.0, 1.0]",
    );
    refused(
        &mut c,
        "R4 spectrum_frequencies not increasing",
        &diagnostics(&t),
        "random_vibration.spectrum_frequencies",
        line_with(&t, "spectrum_frequencies"),
        &["not increasing", "index 2"],
    );
    // R5: an analysis that names a missing set.
    let at = rnd.find("[random_vibration]").unwrap();
    let (head, tail) = rnd.split_at(at);
    let tail = tail.replace("set = \"xmax\"", "set = \"nowhere\"");
    let t = format!("{head}{tail}");
    refused(
        &mut c,
        "R5 random_vibration.set nowhere",
        &diagnostics(&t),
        "random_vibration.set",
        line_with(&tail, "set =").map(|l| l + head.lines().count()),
        &["nowhere"],
    );
    let t = replace_line(&visco_m(), "density", "density = 1200.0\nelement_set = \"blade\"");
    refused(
        &mut c,
        "R5 viscoelastic_materials.m.element_set blade",
        &diagnostics(&t),
        "viscoelastic_materials.m.element_set",
        line_with(&t, "element_set"),
        &["blade"],
    );
    let t = replace_line(&fat, "mean_loads", "mean_loads = [\"nothing\"]");
    refused(
        &mut c,
        "R5 fatigue.mean_loads nothing",
        &diagnostics(&t),
        "fatigue.mean_loads",
        line_with(&t, "mean_loads"),
        &["nothing"],
    );
    // R6: the other refusals of D1 to D6.
    let one = "one analysis per case";
    let any = |c: &mut Checks, name: &str, text: &str, words: &[&str]| {
        let d = diagnostics(text);
        let ok = d.iter().any(|x| words.iter().all(|w| x.message.contains(w)));
        c.holds(name, ok, &format!("expected {words:?}; got {d:?}"));
    };
    any(
        &mut c,
        "R6 [time_stepping] with [fatigue]",
        &format!("{fat}{TIME_TABLE}"),
        &[one],
    );
    any(
        &mut c,
        "R6 [random_vibration] with [direct_harmonic]",
        &format!("{rnd}\n[direct_harmonic]\nfrequencies = [100.0]\n"),
        &[one],
    );
    any(
        &mut c,
        "R6 [fatigue] with [harmonic]",
        &format!("{fat}\n[harmonic]\nfrequencies = [10.0]\n"),
        &[one],
    );
    any(
        &mut c,
        "R6 [rotating] coriolis with [time_stepping]",
        &format!("{}{TIME_TABLE}", text_of("coriolis_block.toml")),
        &[one],
    );
    let t = format!(
        "{}\n[analysis]\ntype = \"static\"\n",
        text_of("visco_relaxation_cube.toml")
    );
    refused(
        &mut c,
        "R6 [analysis] with [time_stepping]",
        &diagnostics(&t),
        "analysis",
        None,
        &["does not apply"],
    );
    let t = remove_table(&text_of("visco_relaxation_cube.toml"), "[time_stepping]");
    refused(
        &mut c,
        "R6 viscoelastic material without [time_stepping]",
        &diagnostics(&t),
        "viscoelastic_materials.polymer",
        None,
        &["runs only on [time_stepping]"],
    );
    let t = replace_line(&rnd, "spectrum_values", "spectrum_values = [1.0]");
    refused(
        &mut c,
        "R6 spectrum_values of another length",
        &diagnostics(&t),
        "random_vibration.spectrum_values",
        line_with(&t, "spectrum_values"),
        &["one per frequency"],
    );
    let t = replace_line(&rnd, "spectrum_values", "spectrum_values = [1.0, -1.0]");
    refused(
        &mut c,
        "R6 a negative spectrum value",
        &diagnostics(&t),
        "random_vibration.spectrum_values",
        line_with(&t, "spectrum_values"),
        &["index 1"],
    );
    let t = replace_line(&base_text(), "direction", "");
    refused(
        &mut c,
        "R6 excitation = base without direction",
        &diagnostics(&t),
        "random_vibration.direction",
        None,
        &["required"],
    );
    let t = remove_table(&rnd, "[loads.tip]");
    refused(
        &mut c,
        "R6 [random_vibration] force without a load",
        &diagnostics(&t),
        "loads",
        line_with(&t, "[random_vibration]"),
        &["at least one [loads.<name>]"],
    );
    let t = replace_line(&fat, "alternating_loads", "alternating_loads = [\"mean\"]");
    refused(
        &mut c,
        "R6 a load in both fatigue cases",
        &diagnostics(&t),
        "fatigue.alternating_loads",
        None,
        &["in both cases"],
    );
    for name in [
        "visco_relaxation_cube.toml",
        "creep_rotating_bar.toml",
        "fatigue_cantilever.toml",
        "coriolis_block.toml",
        "random_bar_force.toml",
    ] {
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f435_part2_refusal");
        std::fs::create_dir_all(&out).unwrap();
        let d = run_solid_case_file(case_dir().join(name), Some(&out))
            .err()
            .unwrap_or_default();
        c.holds(
            &format!("R6 run_solid_case_file of {name} names run_solid_case_any"),
            d.iter().any(|x| x.message.contains("run_solid_case_any")),
            &format!("{d:?}"),
        );
    }
    c.finish();
}

/// ADR 0872 amendment 2: every row of the registered refusal test, with the row R1 `random_vibration.spectrum` written into
/// `[random_vibration]` (after its `excitation` line).
#[test]
fn r1_to_r6_refusals_after_amendment_2() {
    let mut c = Checks::new();
    let unknown = "unknown setting";
    // R1: unknown keys.
    for (name, text, start, path) in [
        (
            "R1 time_stepping.time_stp",
            replace_line(&visco_m(), "steps", "time_stp = 3"),
            "time_stp",
            "time_stepping.time_stp",
        ),
        (
            "R1 viscoelastic_materials.m.relaxation_time",
            replace_line(&visco_m(), "density", "relaxation_time = 1.0"),
            "relaxation_time =",
            "viscoelastic_materials.m.relaxation_time",
        ),
        (
            "R1 creep_materials.m.exponent",
            replace_line(&creep_m(), "density", "exponent = 3.0"),
            "exponent =",
            "creep_materials.m.exponent",
        ),
        (
            "R1 fatigue.mean_load",
            replace_line(&text_of("fatigue_cantilever.toml"), "equivalent", "mean_load = 1.0"),
            "mean_load =",
            "fatigue.mean_load",
        ),
        (
            "R1 random_vibration.spectrum",
            replace_line(
                &text_of("random_bar_force.toml"),
                "excitation",
                "excitation = \"force\"
spectrum = 1.0",
            ),
            "spectrum =",
            "random_vibration.spectrum",
        ),
        (
            "R1 rotating.corriolis",
            replace_line(&text_of("coriolis_block.toml"), "modes", "corriolis = true"),
            "corriolis",
            "rotating.corriolis",
        ),
    ] {
        let d = diagnostics(&text);
        refused(&mut c, name, &d, path, line_with(&text, start), &[unknown]);
    }
    // R2: a material that lacks a required constant.
    let t = replace_line(&visco_m(), "relaxation_times", "");
    refused(
        &mut c,
        "R2 viscoelastic without relaxation_times",
        &diagnostics(&t),
        "viscoelastic_materials.m.relaxation_times",
        line_with(&t, "[viscoelastic_materials.m]"),
        &["required"],
    );
    for key in ["coefficient", "youngs_modulus"] {
        let t = replace_line(&creep_m(), key, "");
        refused(
            &mut c,
            &format!("R2 creep without {key}"),
            &diagnostics(&t),
            &format!("creep_materials.m.{key}"),
            line_with(&t, "[creep_materials.m]"),
            &["required"],
        );
    }
    // R3: a fatigue request without a mean or an alternating case.
    let fat = text_of("fatigue_cantilever.toml");
    for key in ["mean_loads", "alternating_loads"] {
        let t = replace_line(&fat, key, "");
        refused(
            &mut c,
            &format!("R3 fatigue without {key}"),
            &diagnostics(&t),
            &format!("fatigue.{key}"),
            line_with(&t, "[fatigue]"),
            &["required"],
        );
    }
    let t = replace_line(&fat, "mean_loads", "mean_loads = []");
    refused(
        &mut c,
        "R3 fatigue with mean_loads = []",
        &diagnostics(&t),
        "fatigue.mean_loads",
        line_with(&t, "mean_loads"),
        &["at least one load"],
    );
    // R4: a table that is not increasing.
    let rnd = text_of("random_bar_force.toml");
    let t = replace_line(
        &replace_line(
            &rnd,
            "spectrum_frequencies",
            "spectrum_frequencies = [0.0, 100.0, 50.0]",
        ),
        "spectrum_values",
        "spectrum_values = [1.0, 1.0, 1.0]",
    );
    refused(
        &mut c,
        "R4 spectrum_frequencies not increasing",
        &diagnostics(&t),
        "random_vibration.spectrum_frequencies",
        line_with(&t, "spectrum_frequencies"),
        &["not increasing", "index 2"],
    );
    // R5: an analysis that names a missing set.
    let at = rnd.find("[random_vibration]").unwrap();
    let (head, tail) = rnd.split_at(at);
    let tail = tail.replace("set = \"xmax\"", "set = \"nowhere\"");
    let t = format!("{head}{tail}");
    refused(
        &mut c,
        "R5 random_vibration.set nowhere",
        &diagnostics(&t),
        "random_vibration.set",
        line_with(&tail, "set =").map(|l| l + head.lines().count()),
        &["nowhere"],
    );
    let t = replace_line(&visco_m(), "density", "density = 1200.0\nelement_set = \"blade\"");
    refused(
        &mut c,
        "R5 viscoelastic_materials.m.element_set blade",
        &diagnostics(&t),
        "viscoelastic_materials.m.element_set",
        line_with(&t, "element_set"),
        &["blade"],
    );
    let t = replace_line(&fat, "mean_loads", "mean_loads = [\"nothing\"]");
    refused(
        &mut c,
        "R5 fatigue.mean_loads nothing",
        &diagnostics(&t),
        "fatigue.mean_loads",
        line_with(&t, "mean_loads"),
        &["nothing"],
    );
    // R6: the other refusals of D1 to D6.
    let one = "one analysis per case";
    let any = |c: &mut Checks, name: &str, text: &str, words: &[&str]| {
        let d = diagnostics(text);
        let ok = d.iter().any(|x| words.iter().all(|w| x.message.contains(w)));
        c.holds(name, ok, &format!("expected {words:?}; got {d:?}"));
    };
    any(
        &mut c,
        "R6 [time_stepping] with [fatigue]",
        &format!("{fat}{TIME_TABLE}"),
        &[one],
    );
    any(
        &mut c,
        "R6 [random_vibration] with [direct_harmonic]",
        &format!("{rnd}\n[direct_harmonic]\nfrequencies = [100.0]\n"),
        &[one],
    );
    any(
        &mut c,
        "R6 [fatigue] with [harmonic]",
        &format!("{fat}\n[harmonic]\nfrequencies = [10.0]\n"),
        &[one],
    );
    any(
        &mut c,
        "R6 [rotating] coriolis with [time_stepping]",
        &format!("{}{TIME_TABLE}", text_of("coriolis_block.toml")),
        &[one],
    );
    let t = format!(
        "{}\n[analysis]\ntype = \"static\"\n",
        text_of("visco_relaxation_cube.toml")
    );
    refused(
        &mut c,
        "R6 [analysis] with [time_stepping]",
        &diagnostics(&t),
        "analysis",
        None,
        &["does not apply"],
    );
    let t = remove_table(&text_of("visco_relaxation_cube.toml"), "[time_stepping]");
    refused(
        &mut c,
        "R6 viscoelastic material without [time_stepping]",
        &diagnostics(&t),
        "viscoelastic_materials.polymer",
        None,
        &["runs only on [time_stepping]"],
    );
    let t = replace_line(&rnd, "spectrum_values", "spectrum_values = [1.0]");
    refused(
        &mut c,
        "R6 spectrum_values of another length",
        &diagnostics(&t),
        "random_vibration.spectrum_values",
        line_with(&t, "spectrum_values"),
        &["one per frequency"],
    );
    let t = replace_line(&rnd, "spectrum_values", "spectrum_values = [1.0, -1.0]");
    refused(
        &mut c,
        "R6 a negative spectrum value",
        &diagnostics(&t),
        "random_vibration.spectrum_values",
        line_with(&t, "spectrum_values"),
        &["index 1"],
    );
    let t = replace_line(&base_text(), "direction", "");
    refused(
        &mut c,
        "R6 excitation = base without direction",
        &diagnostics(&t),
        "random_vibration.direction",
        None,
        &["required"],
    );
    let t = remove_table(&rnd, "[loads.tip]");
    refused(
        &mut c,
        "R6 [random_vibration] force without a load",
        &diagnostics(&t),
        "loads",
        line_with(&t, "[random_vibration]"),
        &["at least one [loads.<name>]"],
    );
    let t = replace_line(&fat, "alternating_loads", "alternating_loads = [\"mean\"]");
    refused(
        &mut c,
        "R6 a load in both fatigue cases",
        &diagnostics(&t),
        "fatigue.alternating_loads",
        None,
        &["in both cases"],
    );
    for name in [
        "visco_relaxation_cube.toml",
        "creep_rotating_bar.toml",
        "fatigue_cantilever.toml",
        "coriolis_block.toml",
        "random_bar_force.toml",
    ] {
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f435_part2_refusal");
        std::fs::create_dir_all(&out).unwrap();
        let d = run_solid_case_file(case_dir().join(name), Some(&out))
            .err()
            .unwrap_or_default();
        c.holds(
            &format!("R6 run_solid_case_file of {name} names run_solid_case_any"),
            d.iter().any(|x| x.message.contains("run_solid_case_any")),
            &format!("{d:?}"),
        );
    }
    c.finish();
}
