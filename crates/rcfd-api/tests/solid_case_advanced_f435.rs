//! F-435 part 1 (ADR 0869): orthotropic materials, the direct harmonic solve with a loss factor and the radiated sound in
//! the solid case file. Checks B1 to B3, O1, O2, H1, H2, E1, E2, R1 to R5 and the negative controls N1, N2 of the
//! registration (D1 is in `solid_case_advanced_default_bits_f435.rs`). The case files are in `tests/solid_cases_si/`; the
//! other angles and the refusal texts are made from their texts in memory and read by the same reader.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    run, run_advanced, run_solid_case_any, run_solid_case_file, AdvancedOutcome, AdvancedRun, CaseRun, DirectSweep,
    SolidCase, SolidOutcome,
};
use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicResponse};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor};
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use rcfd_linalg::complex::C64;
use rcfd_post::solid_acoustic::{equivalent_radiated_power, VibratingSurface};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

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
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f435_advanced").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text_of(name: &str) -> String {
    std::fs::read_to_string(cases().join(name)).unwrap()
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

fn replace_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    text.replace(old, new)
}

// ------------------------------------------------------------------------------------------------------ off-axis block

const E_O: [f64; 3] = [1.4e11, 1.0e10, 1.0e10];
const NU_O: [f64; 3] = [0.3, 0.3, 0.45];
const G_O: [f64; 3] = [5.0e9, 5.0e9, 3.5e9];
const SIGMA: f64 = 1e6;
const ORTHO: &str = "ortho_off_axis_30.toml";
const AXIS_1_30: &str = "axis_1 = [0.8660254037844387, 0.49999999999999994, 0.0]";
const AXIS_2_30: &str = "axis_2 = [-0.49999999999999994, 0.8660254037844387, 0.0]";

/// `(degrees, c, s)` as the registration writes them (arithmetic 1).
const ANGLES: [(f64, &str, &str); 4] = [
    (15.0, "0.9659258262890683", "0.25881904510252074"),
    (30.0, "0.8660254037844387", "0.49999999999999994"),
    (45.0, "0.7071067811865476", "0.7071067811865476"),
    (60.0, "0.5000000000000001", "0.8660254037844386"),
];

fn at_angle(c: &str, s: &str) -> String {
    let t = replace_once(&text_of(ORTHO), AXIS_1_30, &format!("axis_1 = [{c}, {s}, 0.0]"));
    replace_once(&t, AXIS_2_30, &format!("axis_2 = [-{s}, {c}, 0.0]"))
}

/// The worst axial-strain and shear-extension errors of a static run of the block against the closed form at `(c, s)`.
fn off_axis_errors(model: &SolidModel, u: &[f64], c: f64, s: f64) -> (f64, f64) {
    let field = IntegrationPointField::compute(model, u).unwrap();
    let inv_ex = c.powi(4) / E_O[0] + s.powi(4) / E_O[1] + (1.0 / G_O[0] - 2.0 * NU_O[0] / E_O[0]) * s * s * c * c;
    let (s11, s22, s12, s66) = (1.0 / E_O[0], 1.0 / E_O[1], -NU_O[0] / E_O[0], 1.0 / G_O[0]);
    let s16 = (2.0 * s11 - 2.0 * s12 - s66) * s * c.powi(3) - (2.0 * s22 - 2.0 * s12 - s66) * s.powi(3) * c;
    let eta = s16 / inv_ex;
    let (mut ea, mut ee) = (0.0f64, 0.0f64);
    for eps in field.strain() {
        ea = ea.max((eps[0] / (SIGMA * inv_ex) - 1.0).abs());
        ee = ee.max((eps[3] / eps[0] - eta).abs() / eta.abs());
    }
    (ea, ee)
}

fn static_of(text: &str) -> (SolidModel, Vec<f64>) {
    let case = SolidCase::parse_toml_in(text, &cases()).unwrap_or_else(|d| panic!("{d:?}"));
    let r = run(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"));
    match r.outcome {
        SolidOutcome::Static { result, .. } => (r.setup.model, result.displacement_values().to_vec()),
        SolidOutcome::Modal(_) => panic!("not static"),
    }
}

/// The block of the file built by library calls (ADR 0452 `off_axis_block` with the rows of the file).
fn library_block() -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap();
    let at = |mesh: &rcfd_fem::SolidMesh, x: [f64; 3]| {
        mesh.nodes()
            .iter()
            .position(|p| (0..3).all(|i| (p[i] - x[i]).abs() <= 1e-9))
            .unwrap()
    };
    let (p0, p1, p2) = (
        at(&mesh, [0.0, 0.0, 0.0]),
        at(&mesh, [1.0, 0.0, 0.0]),
        at(&mesh, [0.0, 1.0, 0.0]),
    );
    mesh.add_node_set("p0", vec![p0]).unwrap();
    mesh.add_node_set("p1", vec![p1]).unwrap();
    mesh.add_node_set("p2", vec![p2]).unwrap();
    let mut m = SolidModel::new(mesh);
    let rows = [
        [0.8660254037844387, 0.49999999999999994, 0.0],
        [-0.49999999999999994, 0.8660254037844387, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let mat = Material::orthotropic(
        E_O,
        NU_O,
        G_O,
        1600.0,
        [-1e-6, 3e-5, 2e-5],
        MaterialAxes::fixed(rows).unwrap(),
    )
    .unwrap();
    m.add_material("all", mat).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("p0", c, 0.0)).unwrap();
    }
    for c in 1..3 {
        m.add_constraint(Constraint::displacement("p1", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("p2", 2, 0.0)).unwrap();
    m.add_load(Load::traction("xmax", [SIGMA, 0.0, 0.0])).unwrap();
    m.add_load(Load::traction("xmin", [-SIGMA, 0.0, 0.0])).unwrap();
    m
}

#[test]
fn b1_o1_o2_n1_off_axis_block() {
    let mut ck = Checks::new();
    // B1: the committed file through run_solid_case_any against the library.
    let out = out_dir("ortho_off_axis_30");
    let file = match run_solid_case_any(cases().join(ORTHO), Some(&out)) {
        Ok(CaseRun::Solid(r)) => *r,
        Ok(_) => panic!("not a static run"),
        Err(d) => panic!("{d:?}"),
    };
    let SolidOutcome::Static { result, .. } = &file.outcome else {
        panic!("not static")
    };
    let lib = solve_static(&library_block(), &StaticOptions::default()).unwrap();
    bit_row(
        &mut ck,
        "B1 off-axis block 30 deg: displacement",
        result.displacement_values(),
        lib.displacement_values(),
    );
    // O1, O2 at the four angles, from the file text.
    for (deg, c, s) in ANGLES {
        let (model, u) = static_of(&at_angle(c, s));
        let (ea, ee) = off_axis_errors(&model, &u, c.parse().unwrap(), s.parse().unwrap());
        ck.at_most(&format!("O1 {deg} deg axial strain sigma/E_x"), ea, 1e-10);
        ck.at_most(&format!("O2 {deg} deg shear-extension ratio"), ee, 1e-10);
    }
    // N1: the 30-degree run against the closed form at 31 degrees.
    let (model, u) = static_of(&text_of(ORTHO));
    let (c31, s31) = (31.0f64 * PI / 180.0).cos_sin();
    let (ea, ee) = off_axis_errors(&model, &u, c31, s31);
    ck.above("N1 30 deg run against 31 deg closed form", ea.max(ee), 1e-6);
    ck.finish();
}

trait CosSin {
    fn cos_sin(self) -> (f64, f64);
}

impl CosSin for f64 {
    fn cos_sin(self) -> (f64, f64) {
        (self.cos(), self.sin())
    }
}

// -------------------------------------------------------------------------------------------------- loss-factor bar

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const B: f64 = 0.04;
const BAR: &str = "direct_harmonic_bar.toml";
const AIR_RHO: f64 = 1.2;
const AIR_C: f64 = 340.0;

fn library_bar() -> SolidModel {
    let mut m = SolidModel::new(hex_box([0.0; 3], [1.0, B, B], [80, 1, 1]).unwrap());
    m.add_material("all", Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_load(Load::nodal_force("xmax", [0.25, 0.0, 0.0])).unwrap();
    m
}

fn csin(z: C64) -> C64 {
    C64::new(z.re.sin() * z.im.cosh(), z.re.cos() * z.im.sinh())
}

fn ccos(z: C64) -> C64 {
    C64::new(z.re.cos() * z.im.cosh(), -z.re.sin() * z.im.sinh())
}

fn csqrt(z: C64) -> C64 {
    let r = z.abs();
    C64::new(((r + z.re) / 2.0).sqrt(), ((r - z.re) / 2.0).sqrt().copysign(z.im))
}

fn wrap(x: f64) -> f64 {
    let mut y = x % (2.0 * PI);
    if y > PI {
        y -= 2.0 * PI;
    }
    if y <= -PI {
        y += 2.0 * PI;
    }
    y
}

/// `F tan(k L)/(E* A k)` with `F = 1`, `L = 1`, `E* = E (1 + i eta)`.
fn closed_tip(eta: f64, w: f64) -> C64 {
    let es = C64::new(E, E * eta);
    let k = csqrt(C64::from_real(RHO) / es).scale(w);
    csin(k) / (ccos(k) * es.scale(B * B) * k)
}

fn tip(model: &SolidModel, r: &HarmonicResponse) -> C64 {
    let node = model.mesh().node_set("xmax").unwrap()[0];
    let j = model.dof_map().equation(node, 0).unwrap();
    C64::new(r.re[j], r.im[j])
}

fn advanced_of(text: &str) -> AdvancedRun {
    let case = SolidCase::parse_toml_in(text, &cases()).unwrap_or_else(|d| panic!("{d:?}"));
    run_advanced(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"))
}

fn sweep_of(r: &AdvancedRun) -> &DirectSweep {
    let AdvancedOutcome::DirectHarmonic(s) = &r.outcome else {
        panic!("not a direct harmonic run")
    };
    s
}

#[test]
fn b2_b3_h1_h2_e1_e2_n2_loss_factor_bar() {
    let mut ck = Checks::new();
    let out = out_dir("direct_harmonic_bar");
    let file = match run_solid_case_any(cases().join(BAR), Some(&out)) {
        Ok(CaseRun::Advanced(r)) => *r,
        Ok(_) => panic!("not an advanced run"),
        Err(d) => panic!("{d:?}"),
    };
    let s = sweep_of(&file);
    let model = &file.setup.model;
    // B2, B3: the library run of the same model.
    let lib = library_bar();
    let options = DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(0.02));
    let solver = DirectHarmonic::new(&lib, &options).unwrap();
    let lib_resp = solver
        .sweep(&HarmonicLoad::from_model(&lib).unwrap(), &s.omegas)
        .unwrap();
    ck.holds(
        "B2 three frequencies",
        lib_resp.len() == 3 && s.responses.len() == 3,
        "",
    );
    for (j, (a, b)) in s.responses.iter().zip(&lib_resp).enumerate() {
        bit_row(&mut ck, &format!("B2 re of frequency {}", j + 1), &a.re, &b.re);
        bit_row(&mut ck, &format!("B2 im of frequency {}", j + 1), &a.im, &b.im);
        let surface = VibratingSurface::from_response(&lib, "xmax", b).unwrap();
        let p = equivalent_radiated_power(&surface, AIR_RHO, AIR_C).unwrap().power;
        bit_row(
            &mut ck,
            &format!("B3 power of frequency {}", j + 1),
            &[s.sound[j].power],
            &[p],
        );
    }
    // H1, H2, E1 against the closed forms at the run's own omegas.
    for (r, x) in s.responses.iter().enumerate() {
        let w = x.omega;
        let xh = tip(model, x);
        let exact = closed_tip(0.02, w);
        let tag = ["0.5", "1.0", "1.5"][r];
        ck.at_most(
            &format!("H1 amplitude error at {tag} omega_1"),
            (xh.abs() / exact.abs() - 1.0).abs(),
            5e-3,
        );
        ck.at_most(
            &format!("H2 phase error / |arg X| at {tag} omega_1"),
            wrap(xh.arg() - exact.arg()).abs() / exact.arg().abs(),
            5e-3,
        );
        ck.at_most(
            &format!("H2 complex error at {tag} omega_1"),
            (xh - exact).abs() / exact.abs(),
            5e-3,
        );
        let v = w * xh.abs();
        let reference = AIR_RHO * AIR_C * B * B * v * v / 2.0;
        ck.at_most(
            &format!("E1 ERP against rho c S v^2/2 at {tag} omega_1"),
            (s.sound[r].power / reference - 1.0).abs(),
            1e-12,
        );
    }
    // E2: the report.
    let rs = &file.report["radiated_sound"];
    let note = rs["note"].as_str().unwrap_or("");
    ck.holds(
        "E2 note names a radiation efficiency of one",
        note.contains("radiation efficiency of one"),
        note,
    );
    let area = rs["area"].as_f64().unwrap_or(f64::NAN);
    ck.at_most("E2 area against 0.0016", (area / (B * B) - 1.0).abs(), 1e-12);
    // N2: no loss factor, at 0.5 omega_1, against the lossy closed form.
    let lossless = advanced_of(&replace_once(&text_of(BAR), "loss_factor = 0.02", "loss_factor = 0.0"));
    let x0 = &sweep_of(&lossless).responses[0];
    let exact = closed_tip(0.02, x0.omega);
    ck.above(
        "N2 lossless bar at 0.5 omega_1 against the lossy closed form",
        (tip(&lossless.setup.model, x0) - exact).abs() / exact.abs(),
        5e-3,
    );
    ck.finish();
}

// ---------------------------------------------------------------------------------------------------------- refusals

const SOUND: &str = "[radiated_sound]\nset = \"xmax\"\ndensity = 1.2\nsound_speed = 340.0\n";

#[test]
fn r3_frequencies_not_increasing() {
    let mut ck = Checks::new();
    let t = replace_once(
        &text_of(BAR),
        "frequencies = [3964.332298758904, 7928.664597517808, 11892.996896276713]",
        "frequencies = [7928.0, 3964.0]",
    );
    refused(
        &mut ck,
        "R3 frequencies not increasing",
        &t,
        "direct_harmonic.frequencies",
        "frequencies",
        &["not increasing", "index 1"],
    );
    ck.finish();
}

#[test]
#[ignore = "record of ADR 0869 (registered run, 09863887): every row met except R5 not positive definite, whose set-up was defective (nu12 = 3 is positive definite for these moduli, amendment 2); continued in r5_not_positive_definite_after_amendment_2"]
fn r1_r2_r4_r5_refusals_known_miss() {
    let mut ck = Checks::new();
    let bar = text_of(BAR);
    let ortho = text_of(ORTHO);
    // R1: unknown keys.
    let t = replace_once(&bar, "loss_factor = 0.02", "loss_factor = 0.02\nfrequency = [1.0]");
    refused(
        &mut ck,
        "R1 direct_harmonic.frequency",
        &t,
        "direct_harmonic.frequency",
        "frequency =",
        &["unknown setting"],
    );
    let t = replace_once(&ortho, "density = 1600.0", "density = 1600.0\nyoungs_modulus = 1.0");
    refused(
        &mut ck,
        "R1 orthotropic_materials.fibre.youngs_modulus",
        &t,
        "orthotropic_materials.fibre.youngs_modulus",
        "youngs_modulus =",
        &["unknown setting"],
    );
    let t = replace_once(&bar, "density = 1.2", "densty = 1.2");
    refused(
        &mut ck,
        "R1 radiated_sound.densty",
        &t,
        "radiated_sound.densty",
        "densty",
        &["unknown setting"],
    );
    // R2: a material lacking a required constant.
    let t = replace_once(&ortho, "shear_moduli = [5.0e9, 5.0e9, 3.5e9]\n", "");
    refused(
        &mut ck,
        "R2 shear_moduli missing",
        &t,
        "orthotropic_materials.fibre.shear_moduli",
        "[orthotropic_materials.fibre]",
        &["required"],
    );
    let t = replace_once(&ortho, "axis_3 = [0.0, 0.0, 1.0]\n", "");
    refused(
        &mut ck,
        "R2 axis_3 missing",
        &t,
        "orthotropic_materials.fibre.axis_3",
        "[orthotropic_materials.fibre]",
        &["required"],
    );
    // R4: a missing set.
    let t = replace_once(&bar, "set = \"xmax\"\ndensity", "set = \"nowhere\"\ndensity");
    refused(
        &mut ck,
        "R4 radiated_sound.set",
        &t,
        "radiated_sound.set",
        "set = \"nowhere\"",
        &["nowhere"],
    );
    let t = replace_once(
        &ortho,
        "[orthotropic_materials.fibre]\n",
        "[orthotropic_materials.fibre]\nelement_set = \"blade\"\n",
    );
    refused(
        &mut ck,
        "R4 orthotropic element_set",
        &t,
        "orthotropic_materials.fibre.element_set",
        "element_set",
        &["blade"],
    );
    // R5.
    let t = format!("{bar}\n[harmonic]\nfrequencies = [1.0]\n");
    refused(
        &mut ck,
        "R5 with [harmonic]",
        &t,
        "direct_harmonic",
        "[direct_harmonic]",
        &["one analysis per case", "[harmonic]"],
    );
    let t = format!("{bar}\n[buckling]\n");
    refused(
        &mut ck,
        "R5 with [buckling]",
        &t,
        "direct_harmonic",
        "[direct_harmonic]",
        &["one analysis per case", "[buckling]"],
    );
    let t = format!("{bar}\n[nonlinear]\nsteps = 1\n");
    refused(
        &mut ck,
        "R5 with [nonlinear]",
        &t,
        "direct_harmonic",
        "[direct_harmonic]",
        &["one analysis per case", "[nonlinear]"],
    );
    let t = format!("{bar}\n[analysis]\ntype = \"static\"\n");
    refused(
        &mut ck,
        "R5 [analysis] with it",
        &t,
        "analysis",
        "[analysis]",
        &["does not apply"],
    );
    let t = format!("{ortho}\n{SOUND}");
    refused(
        &mut ck,
        "R5 [radiated_sound] alone",
        &t,
        "radiated_sound",
        "[radiated_sound]",
        &["requires [direct_harmonic]"],
    );
    let t = replace_once(&bar, "loss_factor = 0.02", "loss_factor = -0.1");
    refused(
        &mut ck,
        "R5 negative loss factor",
        &t,
        "direct_harmonic.loss_factor",
        "loss_factor",
        &["at least 0"],
    );
    let t = replace_once(
        &ortho,
        "poisson_ratios = [0.3, 0.3, 0.45]",
        "poisson_ratios = [3.0, 0.3, 0.45]",
    );
    refused(
        &mut ck,
        "R5 not positive definite",
        &t,
        "orthotropic_materials.fibre.poisson_ratios",
        "poisson_ratios",
        &["nu_12"],
    );
    let t = replace_once(
        &ortho,
        AXIS_2_30,
        "axis_2 = [-0.5150380749100542, 0.8571673007021123, 0.0]",
    );
    refused(
        &mut ck,
        "R5 axes not orthonormal",
        &t,
        "orthotropic_materials.fibre.axes",
        "axes",
        &["orthonormal"],
    );
    let t = replace_once(&ortho, "axes = \"fixed\"", "axes = \"global\"");
    refused(
        &mut ck,
        "R5 axis_1 with global axes",
        &t,
        "orthotropic_materials.fibre.axis_1",
        "axis_1",
        &["applies to axes"],
    );
    let t = replace_once(
        &bar,
        "[loads.tip]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [0.25, 0.0, 0.0]\n",
        "",
    );
    refused(
        &mut ck,
        "R5 no load",
        &t,
        "loads",
        "[direct_harmonic]",
        &["requires at least one"],
    );
    let e = run_solid_case_file(cases().join(BAR), Some(&out_dir("r5_file")))
        .err()
        .unwrap_or_default();
    let want = line(&bar, "[direct_harmonic]");
    ck.holds(
        "R5 run_solid_case_file names run_solid_case_any",
        e.iter()
            .any(|d| d.path == "direct_harmonic" && d.line == want && d.message.contains("run_solid_case_any")),
        &format!("{e:?}"),
    );
    ck.finish();
}

/// ADR 0869 amendment 2: the corrected set-up of the refusal of constants that are not positive definite.
#[test]
fn r5_not_positive_definite_after_amendment_2() {
    let mut ck = Checks::new();
    let t = replace_once(
        &text_of(ORTHO),
        "poisson_ratios = [0.3, 0.3, 0.45]",
        "poisson_ratios = [4.0, 0.3, 0.45]",
    );
    refused(
        &mut ck,
        "R5 not positive definite (amendment 2)",
        &t,
        "orthotropic_materials.fibre.poisson_ratios",
        "poisson_ratios",
        &["nu_12"],
    );
    ck.finish();
}

/// ADR 0869 amendment 3: the rows of the record above that its run met, as an active test (the defective row is in
/// `r5_not_positive_definite_after_amendment_2`).
#[test]
fn r1_r2_r4_r5_refusals_after_amendment_3() {
    let mut ck = Checks::new();
    let bar = text_of(BAR);
    let ortho = text_of(ORTHO);
    // R1: unknown keys.
    let t = replace_once(&bar, "loss_factor = 0.02", "loss_factor = 0.02\nfrequency = [1.0]");
    refused(
        &mut ck,
        "R1 direct_harmonic.frequency",
        &t,
        "direct_harmonic.frequency",
        "frequency =",
        &["unknown setting"],
    );
    let t = replace_once(&ortho, "density = 1600.0", "density = 1600.0\nyoungs_modulus = 1.0");
    refused(
        &mut ck,
        "R1 orthotropic_materials.fibre.youngs_modulus",
        &t,
        "orthotropic_materials.fibre.youngs_modulus",
        "youngs_modulus =",
        &["unknown setting"],
    );
    let t = replace_once(&bar, "density = 1.2", "densty = 1.2");
    refused(
        &mut ck,
        "R1 radiated_sound.densty",
        &t,
        "radiated_sound.densty",
        "densty",
        &["unknown setting"],
    );
    // R2: a material lacking a required constant.
    let t = replace_once(&ortho, "shear_moduli = [5.0e9, 5.0e9, 3.5e9]\n", "");
    refused(
        &mut ck,
        "R2 shear_moduli missing",
        &t,
        "orthotropic_materials.fibre.shear_moduli",
        "[orthotropic_materials.fibre]",
        &["required"],
    );
    let t = replace_once(&ortho, "axis_3 = [0.0, 0.0, 1.0]\n", "");
    refused(
        &mut ck,
        "R2 axis_3 missing",
        &t,
        "orthotropic_materials.fibre.axis_3",
        "[orthotropic_materials.fibre]",
        &["required"],
    );
    // R4: a missing set.
    let t = replace_once(&bar, "set = \"xmax\"\ndensity", "set = \"nowhere\"\ndensity");
    refused(
        &mut ck,
        "R4 radiated_sound.set",
        &t,
        "radiated_sound.set",
        "set = \"nowhere\"",
        &["nowhere"],
    );
    let t = replace_once(
        &ortho,
        "[orthotropic_materials.fibre]\n",
        "[orthotropic_materials.fibre]\nelement_set = \"blade\"\n",
    );
    refused(
        &mut ck,
        "R4 orthotropic element_set",
        &t,
        "orthotropic_materials.fibre.element_set",
        "element_set",
        &["blade"],
    );
    // R5.
    let t = format!("{bar}\n[harmonic]\nfrequencies = [1.0]\n");
    refused(
        &mut ck,
        "R5 with [harmonic]",
        &t,
        "direct_harmonic",
        "[direct_harmonic]",
        &["one analysis per case", "[harmonic]"],
    );
    let t = format!("{bar}\n[buckling]\n");
    refused(
        &mut ck,
        "R5 with [buckling]",
        &t,
        "direct_harmonic",
        "[direct_harmonic]",
        &["one analysis per case", "[buckling]"],
    );
    let t = format!("{bar}\n[nonlinear]\nsteps = 1\n");
    refused(
        &mut ck,
        "R5 with [nonlinear]",
        &t,
        "direct_harmonic",
        "[direct_harmonic]",
        &["one analysis per case", "[nonlinear]"],
    );
    let t = format!("{bar}\n[analysis]\ntype = \"static\"\n");
    refused(
        &mut ck,
        "R5 [analysis] with it",
        &t,
        "analysis",
        "[analysis]",
        &["does not apply"],
    );
    let t = format!("{ortho}\n{SOUND}");
    refused(
        &mut ck,
        "R5 [radiated_sound] alone",
        &t,
        "radiated_sound",
        "[radiated_sound]",
        &["requires [direct_harmonic]"],
    );
    let t = replace_once(&bar, "loss_factor = 0.02", "loss_factor = -0.1");
    refused(
        &mut ck,
        "R5 negative loss factor",
        &t,
        "direct_harmonic.loss_factor",
        "loss_factor",
        &["at least 0"],
    );
    let t = replace_once(
        &ortho,
        AXIS_2_30,
        "axis_2 = [-0.5150380749100542, 0.8571673007021123, 0.0]",
    );
    refused(
        &mut ck,
        "R5 axes not orthonormal",
        &t,
        "orthotropic_materials.fibre.axes",
        "axes",
        &["orthonormal"],
    );
    let t = replace_once(&ortho, "axes = \"fixed\"", "axes = \"global\"");
    refused(
        &mut ck,
        "R5 axis_1 with global axes",
        &t,
        "orthotropic_materials.fibre.axis_1",
        "axis_1",
        &["applies to axes"],
    );
    let t = replace_once(
        &bar,
        "[loads.tip]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [0.25, 0.0, 0.0]\n",
        "",
    );
    refused(
        &mut ck,
        "R5 no load",
        &t,
        "loads",
        "[direct_harmonic]",
        &["requires at least one"],
    );
    let e = run_solid_case_file(cases().join(BAR), Some(&out_dir("r5_file")))
        .err()
        .unwrap_or_default();
    let want = line(&bar, "[direct_harmonic]");
    ck.holds(
        "R5 run_solid_case_file names run_solid_case_any",
        e.iter()
            .any(|d| d.path == "direct_harmonic" && d.line == want && d.message.contains("run_solid_case_any")),
        &format!("{e:?}"),
    );
    ck.finish();
}
