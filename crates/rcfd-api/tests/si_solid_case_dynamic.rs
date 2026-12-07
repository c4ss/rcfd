//! F-403 part 2 (ADR 0866): cyclic modes, harmonic response, linear transient, the mesh map, linear constraints, rigid
//! sets, supports and element properties in the solid case file. Checks B1 to B4, C1, H1 to H3, T1 to T4, S1, K1, R1 to
//! R5 and the negative controls N1 to N3 of the registration (D1 is in `si_solid_case_dynamic_default_bits.rs`). The case
//! files are in `tests/solid_cases_si/`; the refusal texts are in this file, parsed in memory.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    run_dynamic, run_solid_case_any, run_solid_case_file, CaseRun, DynamicOutcome, DynamicRun, HarmonicSweep,
    SolidAnalysis, SolidCase, SolidOutcome, SolidRun, TransientHistory,
};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cyclic::{modal_analysis_harmonic, HarmonicModes};
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicOptions, HarmonicSolver, ModalBasis, ModalDamping};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::mass::consistent;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static, solve_static_with, StaticOptions};
use rcfd_fem::transient::{Integrator, Method, TransientOptions};
use rcfd_fem::{
    BlockProperty, Constraint, ElasticSupport, LinearTerm, Load, Material, SolidFormulation, SolidMesh, SolidModel,
};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::CsrMatrix;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
/// `pi/6` as the ring file writes it.
const ALPHA: f64 = 0.5235987755982988;
const C30: f64 = 0.8660254037844387;
const S30: f64 = 0.49999999999999994;

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed.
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
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value >= limit;
        println!(
            "{name}: {value:.6} (limit >= {limit}) {}",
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
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f403_dynamic").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(cases().join(name)).unwrap()
}

fn run_file(name: &str) -> DynamicRun {
    let out = out_dir(name.trim_end_matches(".toml"));
    match run_solid_case_any(cases().join(name), Some(&out)) {
        Ok(CaseRun::Dynamic(r)) => *r,
        Ok(_) => panic!("{name}: not a dynamic run"),
        Err(d) => panic!("{name}: {d:?}"),
    }
}

fn run_text(text: &str) -> DynamicRun {
    let case = SolidCase::parse_toml_in(text, &cases()).unwrap_or_else(|d| panic!("{d:?}"));
    run_dynamic(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"))
}

fn run_static_file(name: &str) -> SolidRun {
    let out = out_dir(name.trim_end_matches(".toml"));
    match run_solid_case_any(cases().join(name), Some(&out)) {
        Ok(CaseRun::Solid(r)) => *r,
        Ok(_) => panic!("{name}: not a static run"),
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

fn bit_row(ck: &mut Checks, name: &str, a: &[f64], b: &[f64]) {
    let (rel, same) = compare(a, b);
    println!("  {name}: {} values, bit-identical {same}", b.len());
    ck.at_most(name, rel, 1e-12);
}

fn mv(m: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; m.n];
    m.matvec(x, &mut y);
    y
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn steel(nu: f64, rho: f64) -> Material {
    Material::isotropic_elastic(E, nu, rho, 0.0).unwrap()
}

fn model_on(mesh: SolidMesh, nu: f64, rho: f64) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel(nu, rho)).unwrap();
    m
}

/// The axial bar of ADR 0389 and ADR 0391: `all` held in y and z, `xmin` in x.
fn axial_bar(b: f64, cells: usize) -> SolidModel {
    let mut m = model_on(hex_box([0.0; 3], [1.0, b, b], [cells, 1, 1]).unwrap(), 0.0, RHO);
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m
}

fn tip_equation(model: &SolidModel) -> usize {
    let node = model.mesh().node_set("xmax").unwrap()[0];
    model.dof_map().equation(node, 0).unwrap()
}

/// The diagnostics of a text: of the reader, else of the build; empty when both pass.
fn problems(text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, &cases()) {
        Err(d) => d,
        Ok(case) => case.build().err().unwrap_or_default(),
    }
}

/// The 1-based line of the first line of `text` that starts with `start`.
fn line(text: &str, start: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(start))
        .map(|i| i + 1)
}

/// Whether `problems(text)` holds a diagnostic at `path` on the line starting with `at`, with `words` in its message.
fn refused(ck: &mut Checks, name: &str, text: &str, path: &str, at: &str, words: &[&str]) {
    let d = problems(text);
    let want = line(text, at);
    let hit = d
        .iter()
        .any(|x| x.path == path && x.line == want && words.iter().all(|w| x.message.contains(w)));
    ck.holds(name, hit, &format!("{path} at line {want:?}, {words:?}: {d:?}"));
}

// ------------------------------------------------------------------------------------------------------------- ring

fn ring_library(hex20: bool) -> SolidModel {
    let b = hex_box([0.975, 0.0, -0.05], [0.05, ALPHA, 0.1], [1, 6, 1]).unwrap();
    let polar = |p: Vec3| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]];
    let mesh = if hex20 {
        upgrade_to_hex20_mapped(&b, polar).unwrap().0
    } else {
        unreachable!()
    };
    let mut m = model_on(mesh, 0.0, RHO);
    m.add_constraint(Constraint::cyclic("ymin", "ymax", [0.0, 0.0, 1.0], [0.0; 3], 12))
        .unwrap();
    m
}

/// `omega_n^2` of the thin ring in in-plane bending (ADR 0386 C1), `R = 1`, `T = 0.05`.
fn ring_closed(n: f64) -> f64 {
    let (r, t) = (1.0f64, 0.05f64);
    E * t * t * n * n * (n * n - 1.0).powi(2) / (12.0 * RHO * r.powi(4) * (n * n + 1.0))
}

fn harmonics_of(run: &DynamicRun) -> &[HarmonicModes] {
    match &run.outcome {
        DynamicOutcome::CyclicModal(h) => h,
        _ => panic!("not a cyclic run"),
    }
}

#[test]
fn b1_c1_n3_ring_by_harmonic_index() {
    let mut ck = Checks::new();
    let run = run_file("cyclic_ring.toml");
    let lib = ring_library(true);
    let opts = ModalOptions::new(2)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward);
    for (h, k) in harmonics_of(&run).iter().zip([0usize, 2, 3]) {
        let l = modal_analysis_harmonic(&lib, &[], k, &opts).unwrap();
        println!("B1 k = {k}: values {:?}", h.values);
        bit_row(
            &mut ck,
            &format!("B1 k = {k} eigenvalues"),
            &h.eigenvalues,
            &l.eigenvalues,
        );
        bit_row(&mut ck, &format!("B1 k = {k} values"), &h.values, &l.values);
        ck.holds(
            &format!("B1 k = {k} mode count"),
            h.modes.len() == l.modes.len(),
            &format!("{} {}", h.modes.len(), l.modes.len()),
        );
        for (j, (a, b)) in h.modes.iter().zip(&l.modes).enumerate() {
            bit_row(&mut ck, &format!("B1 k = {k} mode {j} cos"), &a.cos, &b.cos);
            bit_row(&mut ck, &format!("B1 k = {k} mode {j} sin"), &a.sin, &b.sin);
        }
    }
    let k2 = &harmonics_of(&run)[1];
    ck.holds("C1 harmonic", k2.harmonic == 2, &format!("{}", k2.harmonic));
    let c1 = (k2.values[0] / ring_closed(2.0) - 1.0).abs();
    println!("C1 signed {:+.4e}", k2.values[0] / ring_closed(2.0) - 1.0);
    ck.at_most("C1 |lambda/omega_2^2 - 1|", c1, 0.02);
    // N3: the same sector of Hex8 (no hex20), k = 2 only.
    let text = text_of("cyclic_ring.toml")
        .replace("hex20 = true", "hex20 = false")
        .replace("harmonics = [0, 2, 3]", "harmonics = [2]");
    let hex8 = run_text(&text);
    let n3 = (harmonics_of(&hex8)[0].values[0] / ring_closed(2.0) - 1.0).abs();
    ck.above("N3 Hex8 ring |lambda/omega_2^2 - 1|", n3, 0.02);
    ck.finish();
}

// --------------------------------------------------------------------------------------------------------- harmonic

fn sweep_of(run: &DynamicRun) -> &HarmonicSweep {
    match &run.outcome {
        DynamicOutcome::Harmonic(s) => s,
        _ => panic!("not a harmonic run"),
    }
}

fn b40_modal() -> ModalOptions {
    ModalOptions::new(10)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
}

fn forces_of(model: &SolidModel, f: &[f64]) -> Vec<NodalForceAt> {
    let dofs = model.dof_map();
    (0..model.mesh().nodes().len())
        .map(|a| {
            let c = |k: usize| dofs.equation(a, k).map(|e| f[e]).unwrap_or(0.0);
            NodalForceAt::new(a, [c(0), c(1), c(2)])
        })
        .collect()
}

/// `F tan(k L)/(E A k)`, `F = 1 N`, `L = 1`, `A = 0.04^2` (ADR 0391 A4).
fn closed_tip(omega: f64) -> f64 {
    let k = omega / (E / RHO).sqrt();
    k.tan() / (E * 0.04 * 0.04 * k)
}

#[test]
fn b2_h1_h2_h3_n2_harmonic_response() {
    let mut ck = Checks::new();
    // The load M phi_1 at omega_1.
    let run = run_file("harmonic_bar_mode.toml");
    let s = sweep_of(&run);
    let lib = axial_bar(0.04, 40);
    let basis = ModalBasis::from_result(&modal_analysis(&lib, &b40_modal()).unwrap()).unwrap();
    let omega1 = basis.eigenvalues()[0].sqrt();
    let f = mv(&consistent(&lib, None).unwrap(), &basis.modes()[0]);
    let solver = HarmonicSolver::new(
        &lib,
        basis.clone(),
        &HarmonicOptions::new(ModalDamping::Ratio(0.01)).static_correction(true),
    )
    .unwrap();
    let load = HarmonicLoad::real(f.clone()).unwrap();
    let want = solver.sweep(&load, &[omega1]).unwrap();
    bit_row(&mut ck, "B2 mode load", &s.load, &f);
    bit_row(&mut ck, "B2 mode omegas", &s.omegas, &[omega1]);
    bit_row(&mut ck, "B2 mode re", &s.responses[0].re, &want[0].re);
    bit_row(&mut ck, "B2 mode im", &s.responses[0].im, &want[0].im);
    let xs = solve_static_with(&lib, &[], &forces_of(&lib, &f), &StaticOptions::default())
        .unwrap()
        .displacement_values()
        .to_vec();
    let t = tip_equation(&lib);
    let x = &s.responses[0];
    let zeta = 0.01;
    ck.at_most(
        "H1 |abs(X_tip)/(abs(x_s)/(2 zeta)) - 1|",
        (x.amplitude(t) / (xs[t].abs() / (2.0 * zeta)) - 1.0).abs(),
        1e-8,
    );
    let lag = wrap_phase(0.0f64.atan2(xs[t]) - x.phase(t));
    ck.at_most("H2 |phase lag - pi/2|, rad", (lag - PI / 2.0).abs(), 1e-6);
    // The tip force at 0.5 and 1.5 omega_1.
    let run = run_file("harmonic_bar_tip.toml");
    let s = sweep_of(&run);
    let mut lib = axial_bar(0.04, 40);
    lib.add_load(Load::nodal_force("xmax", [0.25, 0.0, 0.0])).unwrap();
    let basis = ModalBasis::from_result(&modal_analysis(&lib, &b40_modal()).unwrap()).unwrap();
    let omega1 = basis.eigenvalues()[0].sqrt();
    let omegas = [0.5 * omega1, 1.5 * omega1];
    let solver = HarmonicSolver::new(
        &lib,
        basis,
        &HarmonicOptions::new(ModalDamping::Ratio(0.0)).static_correction(true),
    )
    .unwrap();
    let want = solver.sweep(&HarmonicLoad::from_model(&lib).unwrap(), &omegas).unwrap();
    bit_row(&mut ck, "B2 tip omegas", &s.omegas, &omegas);
    for j in 0..2 {
        bit_row(&mut ck, &format!("B2 tip {j} re"), &s.responses[j].re, &want[j].re);
        bit_row(&mut ck, &format!("B2 tip {j} im"), &s.responses[j].im, &want[j].im);
        let w = s.omegas[j];
        let h3 = (s.responses[j].re[t] / closed_tip(w) - 1.0).abs();
        ck.at_most(&format!("H3 s = {} tip / closed form - 1", [0.5, 1.5][j]), h3, 0.005);
    }
    // N2: without the static correction at 0.5 omega_1.
    let text = text_of("harmonic_bar_tip.toml").replace(
        "frequencies = [0.5, 1.5]",
        "frequencies = [0.5]\nstatic_correction = false",
    );
    let n2run = run_text(&text);
    let n2s = sweep_of(&n2run);
    let n2 = (n2s.responses[0].re[t] / closed_tip(n2s.omegas[0]) - 1.0).abs();
    ck.above("N2 no static correction, s = 0.5", n2, 0.01);
    ck.finish();
}

// -------------------------------------------------------------------------------------------------------- transient

fn history_of(run: &DynamicRun) -> &TransientHistory {
    match &run.outcome {
        DynamicOutcome::Transient(h) => h,
        _ => panic!("not a transient run"),
    }
}

/// The relative period error of `q_n` from its zero crossings (ADR 0389 A3).
fn period_error(q: &[f64], dt: f64, period: f64) -> f64 {
    let mut times = Vec::new();
    for n in 0..q.len() - 1 {
        let (a, c) = (q[n], q[n + 1]);
        if a != 0.0 && (a > 0.0) != (c > 0.0) {
            times.push(n as f64 * dt + dt * a / (a - c));
        }
    }
    let tm = 2.0 * (times[times.len() - 1] - times[0]) / (times.len() - 1) as f64;
    tm / period - 1.0
}

#[test]
fn b3_t1_to_t4_free_vibration_of_the_bar() {
    let mut ck = Checks::new();
    let mut errs = Vec::new();
    for (name, omega_dt, steps) in [
        ("transient_bar.toml", 0.2, 3142u64),
        ("transient_bar_fine.toml", 0.1, 6284),
    ] {
        let run = run_file(name);
        let h = history_of(&run);
        let omega = h.omega.unwrap();
        ck.holds(
            &format!("{name} steps"),
            h.time.len() as u64 == steps + 1,
            &format!("{}", h.time.len()),
        );
        if omega_dt == 0.2 {
            // B3: the same run by library calls.
            let lib = axial_bar(0.1, 20);
            let modal = modal_analysis(
                &lib,
                &ModalOptions::new(2)
                    .tolerance(1e-10)
                    .residual_test(ResidualTest::Relative),
            )
            .unwrap();
            let phi = modal.modes[0].clone();
            let w = modal.eigenvalues[0].sqrt();
            let dt = 0.2 / w;
            let o = TransientOptions::new(dt).method(Method::Newmark { beta: 0.25, gamma: 0.5 });
            let mut it = Integrator::new(&lib, &[], &o).unwrap();
            let u0: Vec<f64> = phi.iter().map(|x| 1.0 * x).collect();
            it.start(0.0, &u0, &vec![0.0; phi.len()]).unwrap();
            let mp = mv(&consistent(&lib, None).unwrap(), &phi);
            let (mut ke, mut se, mut q, mut p) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for s in 0..=steps {
                if s > 0 {
                    it.step().unwrap();
                }
                ke.push(it.kinetic_energy().unwrap());
                se.push(it.strain_energy().unwrap());
                q.push(dot(&mp, &it.displacement().unwrap()));
                p.push(dot(&mp, &it.velocity().unwrap()));
            }
            bit_row(&mut ck, "B3 time step", &[h.time_step], &[dt]);
            bit_row(&mut ck, "B3 kinetic", &h.kinetic, &ke);
            bit_row(&mut ck, "B3 strain", &h.strain, &se);
            bit_row(&mut ck, "B3 q", &h.q, &q);
            bit_row(&mut ck, "B3 p", &h.p, &p);
            bit_row(&mut ck, "B3 last u", &h.displacement, &it.displacement().unwrap());
            bit_row(&mut ck, "B3 last v", &h.velocity, &it.velocity().unwrap());
        }
        let n = h.q.len() - 1;
        let amp = |j: usize| (h.q[j] * h.q[j] + (h.p[j] / omega) * (h.p[j] / omega)).sqrt();
        ck.at_most(
            &format!("T1 Omega {omega_dt}: |A_N/A_0 - 1| ({n} steps)"),
            (amp(n) / amp(0) - 1.0).abs(),
            1e-9,
        );
        let e: Vec<f64> = h.kinetic.iter().zip(&h.strain).map(|(a, b)| a + b).collect();
        let de = e.iter().fold(0.0f64, |m, x| m.max((x / e[0] - 1.0).abs()));
        ck.at_most(&format!("T2 Omega {omega_dt}: max |E_n/E_0 - 1|"), de, 1e-10);
        let err = period_error(&h.q, h.time_step, 2.0 * PI / omega);
        let amount = omega_dt * omega_dt / 12.0;
        println!("T3 Omega {omega_dt}: period error {err:.9e}, ratio {:.6}", err / amount);
        ck.at_most(
            &format!("T3 Omega {omega_dt}: |e/(Omega^2/12) - 1|"),
            (err / amount - 1.0).abs(),
            0.05,
        );
        errs.push(err);
    }
    ck.at_least("T4 observed order", (errs[0] / errs[1]).log2(), 1.9);
    ck.finish();
}

// ----------------------------------------------------------------------------------------------- static model data

fn displacement_of(run: &SolidRun) -> Vec<f64> {
    match &run.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values().to_vec(),
        _ => panic!("not a static run"),
    }
}

fn static_options(run: &SolidRun) -> StaticOptions {
    match &run.setup.analysis {
        SolidAnalysis::Static(o) => o.clone(),
        _ => panic!("not static"),
    }
}

fn turned(mesh: &SolidMesh, deg: f64) -> SolidMesh {
    let a = deg.to_radians();
    let (c, s) = (a.cos(), a.sin());
    let mut out = SolidMesh::new(
        mesh.nodes()
            .iter()
            .map(|p| [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]])
            .collect(),
    )
    .unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for n in mesh.node_set_names() {
        out.add_node_set(n, mesh.node_set(n).unwrap().to_vec()).unwrap();
    }
    for n in mesh.element_set_names() {
        out.add_element_set(n, mesh.element_set(n).unwrap().to_vec()).unwrap();
    }
    for n in mesh.surface_set_names() {
        out.add_surface_set(n, mesh.surface_set(n).unwrap().to_vec()).unwrap();
    }
    out
}

/// The skew roller of ADR 0296 S1 with the normals at `deg` (the file: 30, as its literals).
fn skew_library(deg: f64) -> SolidModel {
    let mut m = model_on(
        turned(&hex_box([0.0; 3], [1.0, 0.5, 0.4], [4, 2, 2]).unwrap(), 30.0),
        0.3,
        0.0,
    );
    let (c, s) = if deg == 30.0 {
        (C30, S30)
    } else {
        (deg.to_radians().cos(), deg.to_radians().sin())
    };
    m.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    for a in m.mesh().node_set("xmin").unwrap().to_vec() {
        m.add_constraint(Constraint::linear(
            vec![LinearTerm::new(a, 0, c), LinearTerm::new(a, 1, s)],
            0.0,
        ))
        .unwrap();
    }
    for a in m.mesh().node_set("ymin").unwrap().to_vec() {
        m.add_constraint(Constraint::linear(
            vec![LinearTerm::new(a, 0, -s), LinearTerm::new(a, 1, c)],
            0.0,
        ))
        .unwrap();
    }
    m.add_load(Load::traction("xmax", [866025.4037844387, 499999.99999999994, 0.0]))
        .unwrap();
    m
}

fn skew_exact(m: &SolidModel) -> Vec<f64> {
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let (nu, k) = (0.3, 1e6 / E);
    let mut out = Vec::new();
    for x in m.mesh().nodes() {
        let x1 = c * x[0] + s * x[1];
        let x2 = -s * x[0] + c * x[1];
        out.extend_from_slice(&[k * (x1 * c + nu * x2 * s), k * (x1 * s - nu * x2 * c), -k * nu * x[2]]);
    }
    out
}

fn inf_rel(a: &[f64], b: &[f64]) -> f64 {
    let d = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    d / b.iter().fold(0.0f64, |m, x| m.max(x.abs()))
}

fn cantilever(divisions: [usize; 3]) -> SolidModel {
    let mut m = model_on(hex_box([0.0; 3], [2.0, 0.1, 0.1], divisions).unwrap(), 0.3, 0.0);
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m
}

#[test]
fn b4_s1_k1_n1_static_model_data() {
    let mut ck = Checks::new();
    // The skew roller.
    let run = run_static_file("skew_roller.toml");
    let o = static_options(&run);
    let u = displacement_of(&run);
    let lib = skew_library(30.0);
    let want = solve_static(&lib, &o).unwrap();
    bit_row(&mut ck, "B4 skew roller", &u, want.displacement_values());
    ck.at_most(
        "S1 skew roller |u - u_exact|/|u_exact|",
        inf_rel(&u, &skew_exact(&lib)),
        1e-10,
    );
    let n31 = solve_static(&skew_library(31.0), &o).unwrap();
    ck.above(
        "N1 file against the normals at 31 degrees",
        compare(&u, n31.displacement_values()).0,
        1e-6,
    );
    // The bar on an end spring.
    let run = run_static_file("spring_bar.toml");
    let u = displacement_of(&run);
    let mut lib = model_on(hex_box([0.0; 3], [1.0, 0.1, 0.1], [10, 1, 1]).unwrap(), 0.0, 0.0);
    lib.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    lib.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    lib.add_support(ElasticSupport::nodal_spring("xmin", 0, 1.25e8))
        .unwrap();
    lib.add_load(Load::nodal_force("xmax", [2500.0, 0.0, 0.0])).unwrap();
    let want = solve_static(&lib, &static_options(&run)).unwrap();
    bit_row(&mut ck, "B4 spring bar", &u, want.displacement_values());
    let tip = 1e4 * (1.0 / 5e8 + 1.0 / (E * 0.01));
    let dofs = lib.dof_map();
    let k1 = lib
        .mesh()
        .node_set("xmax")
        .unwrap()
        .iter()
        .map(|&a| (u[dofs.equation(a, 0).unwrap()] - tip).abs() / tip)
        .fold(0.0f64, f64::max);
    ck.at_most("K1 tip of the spring bar", k1, 1e-10);
    // The rigid end.
    let run = run_static_file("rigid_end.toml");
    let mut lib = cantilever([20, 2, 2]);
    lib.add_constraint(Constraint::rigid_set("xmax", [2.0, 0.05, 0.05]))
        .unwrap();
    lib.add_load(Load::traction("xmax", [0.0, 0.0, -1e5])).unwrap();
    let want = solve_static(&lib, &static_options(&run)).unwrap();
    bit_row(
        &mut ck,
        "B4 rigid end",
        &displacement_of(&run),
        want.displacement_values(),
    );
    // The incompatible modes.
    let run = run_static_file("incompatible_cantilever.toml");
    let mut mesh = hex_box([0.0; 3], [2.0, 0.1, 0.1], [10, 2, 2]).unwrap();
    mesh.set_block_property(0, BlockProperty::solid(SolidFormulation::Incompatible))
        .unwrap();
    let mut lib = model_on(mesh, 0.3, 0.0);
    for c in 0..3 {
        lib.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    lib.add_load(Load::traction("xmax", [0.0, 0.0, -1e5])).unwrap();
    let want = solve_static(&lib, &static_options(&run)).unwrap();
    let u = displacement_of(&run);
    bit_row(&mut ck, "B4 incompatible cantilever", &u, want.displacement_values());
    let full = solve_static(&cantilever_loaded(), &static_options(&run)).unwrap();
    println!(
        "  incompatible against full Hex8: {:.3e}",
        compare(&u, full.displacement_values()).0
    );
    ck.finish();
}

fn cantilever_loaded() -> SolidModel {
    let mut m = cantilever([10, 2, 2]);
    m.add_load(Load::traction("xmax", [0.0, 0.0, -1e5])).unwrap();
    m
}

// --------------------------------------------------------------------------------------------------------- refusals

#[test]
fn r1_unknown_keys() {
    let mut ck = Checks::new();
    let tip = text_of("harmonic_bar_tip.toml");
    let t = tip.replace("frequencies = [0.5, 1.5]", "frequency = [0.5, 1.5]");
    refused(
        &mut ck,
        "R1 harmonic.frequency",
        &t,
        "harmonic.frequency",
        "frequency",
        &["unknown"],
    );
    let t = text_of("skew_roller.toml").replace("angle = 30.0", "angel = 30.0");
    refused(
        &mut ck,
        "R1 mesh_map.angel",
        &t,
        "mesh_map.angel",
        "angel",
        &["unknown"],
    );
    let t = text_of("spring_bar.toml").replace("stiffness = 1.25e8", "stifness = 1.25e8");
    refused(
        &mut ck,
        "R1 supports.end.stifness",
        &t,
        "supports.end.stifness",
        "stifness",
        &["unknown"],
    );
    ck.finish();
}

#[test]
fn r2_analysis_lacking_a_required_table() {
    let mut ck = Checks::new();
    let ring = text_of("cyclic_ring.toml");
    let cut = ring.find("[cyclic]").unwrap();
    let end = ring.find("[cyclic_modal]").unwrap();
    let no_cyclic = format!("{}{}", &ring[..cut], &ring[end..]);
    refused(
        &mut ck,
        "R2 [cyclic_modal] without [cyclic]",
        &no_cyclic,
        "cyclic",
        "[cyclic_modal]",
        &["[cyclic]"],
    );
    let tip = text_of("harmonic_bar_tip.toml");
    let cut = tip.find("[loads.tip]").unwrap();
    let end = tip.find("[harmonic]").unwrap();
    let no_load = format!("{}{}", &tip[..cut], &tip[end..]);
    refused(
        &mut ck,
        "R2 [harmonic] without a load",
        &no_load,
        "loads",
        "[harmonic]",
        &["[loads.<name>]"],
    );
    let no_modal = ring[..end_of(&ring, "[cyclic_modal]")].to_string();
    refused(
        &mut ck,
        "R2 [cyclic] without [cyclic_modal]",
        &no_modal,
        "cyclic",
        "[cyclic]",
        &["[cyclic_modal]"],
    );
    ck.finish();
}

fn end_of(text: &str, header: &str) -> usize {
    text.find(header).unwrap()
}

#[test]
fn r3_harmonic_index_above_half() {
    let mut ck = Checks::new();
    let ring = text_of("cyclic_ring.toml");
    let t = ring.replace("harmonics = [0, 2, 3]", "harmonics = [0, 7]");
    refused(
        &mut ck,
        "R3 k = 7 of N = 12",
        &t,
        "cyclic_modal.harmonics",
        "harmonics",
        &["7", "12"],
    );
    let t = ring.replace("harmonics = [0, 2, 3]", "harmonics = [6]");
    let ok = SolidCase::parse_toml_in(&t, &cases()).is_ok();
    ck.holds("R3 k = 6 of N = 12 accepted by the reader", ok, "");
    ck.finish();
}

#[test]
fn r4_property_naming_a_missing_set() {
    let mut ck = Checks::new();
    let t = text_of("incompatible_cantilever.toml").replace("element_set = \"all\"", "element_set = \"blade\"");
    refused(
        &mut ck,
        "R4 properties.all.element_set",
        &t,
        "properties.all.element_set",
        "element_set",
        &["blade"],
    );
    let t = text_of("skew_roller.toml").replace("set = \"xmin\"", "set = \"nowhere\"");
    refused(
        &mut ck,
        "R4 linear_constraints.a_xmin.set",
        &t,
        "linear_constraints.a_xmin.set",
        "set = \"nowhere\"",
        &["nowhere"],
    );
    ck.finish();
}

#[test]
fn r5_other_refusals() {
    let mut ck = Checks::new();
    let bar = text_of("transient_bar.toml");
    let tip = text_of("harmonic_bar_tip.toml");
    let ring = text_of("cyclic_ring.toml");
    let skew = text_of("skew_roller.toml");
    let t = format!("{tip}\n[transient]\ntime_step = 0.1\nsteps = 10\n");
    refused(
        &mut ck,
        "R5 two analyses",
        &t,
        "transient",
        "[transient]",
        &["one analysis per case"],
    );
    let t = format!("{bar}\n[analysis]\ntype = \"modal\"\n");
    refused(
        &mut ck,
        "R5 [analysis] with [transient]",
        &t,
        "analysis",
        "[analysis]",
        &["does not apply"],
    );
    let t = format!("{tip}\n[buckling]\nfactors = 1\n");
    refused(
        &mut ck,
        "R5 [buckling] with [harmonic]",
        &t,
        "harmonic",
        "[harmonic]",
        &["one analysis per case"],
    );
    let t = skew.replace("element = \"hex8\"", "source = \"file\"\nfile = \"none.msh\"");
    refused(
        &mut ck,
        "R5 mesh_map with a file",
        &t,
        "mesh_map",
        "[mesh_map]",
        &["box generator"],
    );
    let t = ring.replace("element = \"hex8\"", "element = \"tet10\"");
    refused(&mut ck, "R5 hex20 with tet10", &t, "mesh_map.hex20", "hex20", &["hex8"]);
    let t = tip.replace("frequencies = [0.5, 1.5]", "frequencies = [1.5, 0.5]");
    refused(
        &mut ck,
        "R5 frequencies not increasing",
        &t,
        "harmonic.frequencies",
        "frequencies",
        &["not increasing", "index 1"],
    );
    let t = bar.replace("time_step = 0.2", "time_step = 0.0");
    refused(
        &mut ck,
        "R5 time_step = 0",
        &t,
        "transient.time_step",
        "time_step",
        &["positive"],
    );
    let t = skew.replace(
        "direction = [0.8660254037844387, 0.49999999999999994, 0.0]",
        "direction = [0.0, 0.0, 0.0]",
    );
    refused(
        &mut ck,
        "R5 zero direction",
        &t,
        "linear_constraints.a_xmin.direction",
        "direction = [0.0",
        &["not zero"],
    );
    let t = text_of("spring_bar.toml").replace("component = \"x\"\n", "");
    refused(
        &mut ck,
        "R5 spring without component",
        &t,
        "supports.end.component",
        "[supports.end]",
        &["required"],
    );
    let t = format!("{ring}\n[output]\nvtu = \"ring.vtu\"\n");
    refused(
        &mut ck,
        "R5 output.vtu with [cyclic_modal]",
        &t,
        "output.vtu",
        "vtu",
        &["does not apply"],
    );
    let out = out_dir("r5_file");
    match run_solid_case_file(cases().join("transient_bar.toml"), Some(&out)) {
        Err(d) => {
            let hit = d.iter().any(|x| {
                x.path == "transient" && x.line == line(&bar, "[transient]") && x.message.contains("run_solid_case_any")
            });
            ck.holds("R5 run_solid_case_file of a transient", hit, &format!("{d:?}"));
        }
        Ok(_) => ck.holds("R5 run_solid_case_file of a transient", false, "accepted"),
    }
    ck.finish();
}

/// The phase `x` wrapped to `(-pi, pi]`.
fn wrap_phase(x: f64) -> f64 {
    let w = x.rem_euclid(2.0 * PI);
    if w > PI {
        w - 2.0 * PI
    } else {
        w
    }
}
