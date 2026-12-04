//! F-621 (ADR 0864): the material `kind = "hyperelastic"` (`energy`, `mu`, `kappa`, `c10`, `c01`) and its block formulation
//! `formulation = "bbar"` in the solid case file. Checks FB1 to FB3, C1 to C3, RF, G1, DOC1 and the negative controls NC1 to
//! NC3 of the registration. The case files are texts of this file, parsed in memory (`SolidCase::parse_toml_in`) and run by
//! `rcfd_api::solid_case::run`.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run, schema, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static_report, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use serde_json::Value;
use std::path::Path;

// The bit models of ADR 0864 D4.
const MU: f64 = 1.0e6;
const KAPPA_B: f64 = 1.0e9;
const RHO: f64 = 1100.0;
const C10: f64 = 3.0e5;
const C01: f64 = 2.0e5;
const KAPPA_MR: f64 = 3.0e6;
// The uniaxial box (arithmetic 2): G = 1e6, K = 3e6, sigma = 1e4 Pa, L = 2 m.
const G_U: f64 = 1.0e6;
const K_U: f64 = 3.0e6;
const SIGMA: f64 = 1.0e4;
const L_U: f64 = 2.0;
// The schema digests held by the existing tests (finding 1 of ADR 0864).
const S1_F616: u64 = 0x72d0_c562_b8a4_84fd;
const S1_F889: u64 = 0x9dc4_10d8_122f_6237;
const S1_F616_OLD: u64 = 0xc01a_fe05_8f94_d1ca;
const S1_F889_OLD: u64 = 0x12e2_175f_7491_b4aa;

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed. A non-finite
/// value is a miss.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, id: &str, ok: bool, detail: &str) {
        println!("{id}: {} ({detail})", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{id}: {detail}"));
        }
    }
    fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        self.holds(id, ok, &format!("{value:.3e}, limit {limit:e}"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------------- the texts

const NH_B: &str = "kind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e9\ndensity = 1100.0\nformulation = \"bbar\"\n";
const MR_F: &str =
    "kind = \"hyperelastic\"\nenergy = \"mooney_rivlin\"\nc10 = 3.0e5\nc01 = 2.0e5\nkappa = 3.0e6\ndensity = 1100.0\n";

/// The support of `cantilever_hex8.toml` and the tip traction.
const SUPPORT: &str =
    "[node_sets.root_n0]\nbox_min = [-1e-9, -1e-9, 0.049999999]\nbox_max = [1e-9, 1e-9, 0.050000001]\n\n\
[node_sets.root_n1]\nbox_min = [-1e-9, 0.099999999, 0.049999999]\nbox_max = [1e-9, 0.100000001, 0.050000001]\n\n\
[constraints.root_n0]\nset = \"root_n0\"\ncomponents = [\"y\", \"z\"]\n\n\
[constraints.root_n1]\nset = \"root_n1\"\ncomponents = [\"z\"]\n\n\
[constraints.root_x]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e3]\n";

const CLAMP_MODAL: &str =
    "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[analysis]\ntype = \"modal\"\nmodes = 4\n";

/// A cantilever `[2, 0.1, 0.1]` of `element` and `divisions` with the material lines `material`, then `tail`.
fn cantilever(element: &str, divisions: &str, material: &str, tail: &str) -> String {
    format!(
        "[mesh]\nelement = \"{element}\"\nlengths = [2.0, 0.1, 0.1]\ndivisions = {divisions}\n\n[materials.rubber]\n{material}\n{tail}"
    )
}

fn nh_b() -> String {
    cantilever("hex8", "[20, 2, 2]", NH_B, SUPPORT)
}

fn mr_f() -> String {
    cantilever("tet10", "[10, 2, 2]", MR_F, SUPPORT)
}

fn nh_b_modal() -> String {
    cantilever("hex8", "[20, 2, 2]", NH_B, CLAMP_MODAL)
}

/// The uniaxial box of arithmetic 2 of `element` with the material lines `material`.
fn uniaxial(element: &str, material: &str) -> String {
    format!(
        "[mesh]\nelement = \"{element}\"\nlengths = [2.0, 1.0, 1.0]\ndivisions = [4, 2, 2]\n\n\
         [node_sets.corner_a]\nbox_min = [-1e-9, -1e-9, -1e-9]\nbox_max = [1e-9, 1e-9, 1e-9]\n\n\
         [node_sets.corner_b]\nbox_min = [-1e-9, 0.999999999, -1e-9]\nbox_max = [1e-9, 1.000000001, 1e-9]\n\n\
         [materials.rubber]\n{material}\n\
         [constraints.corner_a]\nset = \"corner_a\"\ncomponents = [\"y\", \"z\"]\n\n\
         [constraints.corner_b]\nset = \"corner_b\"\ncomponents = [\"z\"]\n\n\
         [constraints.inlet]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
         [loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e4, 0.0, 0.0]\n"
    )
}

const U_NH: &str = "kind = \"hyperelastic\"\nmu = \"1 MPa\"\nkappa = \"3 MPa\"\n";
const U_NHB: &str = "kind = \"hyperelastic\"\nmu = \"1 MPa\"\nkappa = \"3 MPa\"\nformulation = \"bbar\"\n";
const U_MR: &str = "kind = \"hyperelastic\"\nenergy = \"mooney_rivlin\"\nc10 = 3.0e5\nc01 = 2.0e5\nkappa = 3.0e6\n";

fn parse(text: &str) -> Result<SolidCase, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, Path::new("."))
}

fn run_text(text: &str) -> SolidRun {
    let case = parse(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    run(case.build().unwrap_or_else(|e| panic!("{e:?}"))).unwrap()
}

/// All diagnostics of a text: of the reading, else of the build; empty if it builds.
fn problems(text: &str) -> Vec<Diagnostic> {
    match parse(text) {
        Err(e) => e,
        Ok(c) => c.build().err().unwrap_or_default(),
    }
}

// ------------------------------------------------------------------------------------------- the library side

/// The nodes of `mesh` inside the inclusive box.
fn in_box(mesh: &SolidMesh, lo: [f64; 3], hi: [f64; 3]) -> Vec<usize> {
    mesh.nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| (0..3).all(|c| p[c] >= lo[c] && p[c] <= hi[c]))
        .map(|(i, _)| i)
        .collect()
}

fn hex_cantilever(bbar: bool) -> SolidMesh {
    let mut mesh = hex_box([0.0; 3], [2.0, 0.1, 0.1], [20, 2, 2]).unwrap();
    if bbar {
        mesh.set_block_property(0, rcfd_fem::nonlinear_md::block_property())
            .unwrap();
    }
    mesh
}

fn tet10_cantilever() -> SolidMesh {
    let b = tet_box([0.0; 3], [2.0, 0.1, 0.1], [10, 2, 2]).unwrap();
    upgrade_to_tet10(&b).unwrap().0
}

/// The cantilever of D4 by library calls: the support and the tip traction of `SUPPORT`, in the file's order of names.
fn lib_cantilever(mut mesh: SolidMesh, material: Material) -> SolidModel {
    let n0 = in_box(&mesh, [-1e-9, -1e-9, 0.049999999], [1e-9, 1e-9, 0.050000001]);
    let n1 = in_box(
        &mesh,
        [-1e-9, 0.099999999, 0.049999999],
        [1e-9, 0.100000001, 0.050000001],
    );
    mesh.add_node_set("root_n0", n0).unwrap();
    mesh.add_node_set("root_n1", n1).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material).unwrap();
    for c in [1, 2] {
        m.add_constraint(Constraint::displacement("root_n0", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("root_n1", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_load(Load::traction("xmax", [0.0, 0.0, -1.0e3])).unwrap();
    m
}

fn nh_material() -> Material {
    Material::hyperelastic(HyperelasticEnergy::neo_hookean(MU, KAPPA_B).unwrap(), RHO).unwrap()
}

fn mr_material() -> Material {
    Material::hyperelastic(HyperelasticEnergy::mooney_rivlin(C10, C01, KAPPA_MR).unwrap(), RHO).unwrap()
}

fn lib_static(m: &SolidModel) -> Vec<f64> {
    let o = StaticOptions::with_solver(StaticSolver::Direct);
    solve_static_report(m, &[], &[], &o)
        .unwrap()
        .0
        .displacement_values()
        .to_vec()
}

fn file_static(r: &SolidRun) -> Vec<f64> {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values().to_vec(),
        _ => panic!("not static"),
    }
}

/// (largest difference over the largest magnitude, count of components whose bits differ); a length mismatch is a miss.
fn compare(a: &[f64], b: &[f64]) -> (f64, usize) {
    if a.len() != b.len() {
        return (f64::INFINITY, a.len().max(b.len()));
    }
    let scale = b.iter().fold(0.0f64, |s, x| s.max(x.abs()));
    let diff = a.iter().zip(b).fold(0.0f64, |s, (x, y)| s.max((x - y).abs()));
    let bits = a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    (if scale > 0.0 { diff / scale } else { diff }, bits)
}

// ------------------------------------------------------------------------------------------------- FB1 to FB3

/// The record of the registered run (ADR 0864): FB1, FB2 and NC2 met; FB3 not measured, its modal model's relative residual
/// floor above the tolerance (amendment 1).
#[test]
#[ignore = "ADR 0864 amendment 1: the registered set-up of FB3 was defective; kept as the record of that run"]
fn fb_file_against_library() {
    let mut ck = Checks::new();

    // FB1: NH-B static.
    let file = file_static(&run_text(&nh_b()));
    let lib = lib_static(&lib_cantilever(hex_cantilever(true), nh_material()));
    let (d, bits) = compare(&file, &lib);
    ck.at_most("FB1 NH-B static, file against library", d, 1e-12);
    println!("FB1 components whose bits differ: {bits} of {}", file.len());

    // NC2: the same file against the library model without the block property (full integration).
    let full = lib_static(&lib_cantilever(hex_cantilever(false), nh_material()));
    let (d_nc, bits_nc) = compare(&file, &full);
    ck.holds(
        "NC2 B-bar file against the full library model differs",
        d_nc.is_finite() && d_nc > 1e-6,
        &format!("{d_nc:.3e} ({bits_nc} components differ), limit > 1e-6"),
    );

    // FB2: MR-F static.
    let file = file_static(&run_text(&mr_f()));
    let lib = lib_static(&lib_cantilever(tet10_cantilever(), mr_material()));
    let (d, bits) = compare(&file, &lib);
    ck.at_most("FB2 MR-F static, file against library", d, 1e-12);
    println!("FB2 components whose bits differ: {bits} of {}", file.len());

    // FB3: NH-B modal.
    let r = run_text(&nh_b_modal());
    let SolidOutcome::Modal(fm) = &r.outcome else {
        panic!("not modal")
    };
    let mut model = SolidModel::new(hex_cantilever(true));
    model.add_material("all", nh_material()).unwrap();
    for c in 0..3 {
        model.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    let o = ModalOptions::new(4)
        .tolerance(1e-10)
        .residual_test(ResidualTest::Relative);
    let lm = modal_analysis(&model, &o).unwrap();
    let (de, be) = compare(&fm.eigenvalues, &lm.eigenvalues);
    let fmodes: Vec<f64> = fm.modes.iter().flatten().copied().collect();
    let lmodes: Vec<f64> = lm.modes.iter().flatten().copied().collect();
    let (dm, bm) = compare(&fmodes, &lmodes);
    ck.at_most("FB3 NH-B modal eigenvalues, file against library", de, 1e-12);
    ck.at_most("FB3 NH-B modal modes, file against library", dm, 1e-12);
    println!(
        "FB3 bits differ: {be} of {} eigenvalues, {bm} of {} mode values; frequencies {:?} Hz",
        fm.eigenvalues.len(),
        fmodes.len(),
        fm.frequencies
    );
    ck.finish();
}

/// FB3 with the set-up of ADR 0864 amendment 1: the NH-B modal model with kappa = 3e6 and the backward residual test.
#[test]
fn fb3_modal_corrected() {
    let mut ck = Checks::new();
    let material = "kind = \"hyperelastic\"
mu = 1.0e6
kappa = 3.0e6
density = 1100.0
formulation = \"bbar\"
";
    let text = cantilever(
        "hex8",
        "[20, 2, 2]",
        material,
        &format!(
            "{CLAMP_MODAL}residual_test = \"backward\"
"
        ),
    );
    let r = run_text(&text);
    let SolidOutcome::Modal(fm) = &r.outcome else {
        panic!("not modal")
    };
    let mut model = SolidModel::new(hex_cantilever(true));
    let m = Material::hyperelastic(HyperelasticEnergy::neo_hookean(MU, KAPPA_MR).unwrap(), RHO).unwrap();
    model.add_material("all", m).unwrap();
    for c in 0..3 {
        model.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    let o = ModalOptions::new(4)
        .tolerance(1e-10)
        .residual_test(ResidualTest::Backward);
    let lm = modal_analysis(&model, &o).unwrap();
    let (de, be) = compare(&fm.eigenvalues, &lm.eigenvalues);
    let fmodes: Vec<f64> = fm.modes.iter().flatten().copied().collect();
    let lmodes: Vec<f64> = lm.modes.iter().flatten().copied().collect();
    let (dm, bm) = compare(&fmodes, &lmodes);
    ck.at_most("FB3 NH-B modal eigenvalues, file against library", de, 1e-12);
    ck.at_most("FB3 NH-B modal modes, file against library", dm, 1e-12);
    println!(
        "FB3 bits differ: {be} of {} eigenvalues, {bm} of {} mode values; frequencies {:?} Hz",
        fm.eigenvalues.len(),
        fmodes.len(),
        fm.frequencies
    );
    ck.finish();
}

// -------------------------------------------------------------------------------------------------- C1 to C3

/// The largest error of the field over all nodes against `u = eps (x, -nu y, -nu z)`, over `eps L`.
fn uniaxial_error(r: &SolidRun, e: f64, nu: f64) -> f64 {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let eps = SIGMA / e;
    let nodes = r.setup.model.mesh().nodes();
    let mut worst = 0.0f64;
    for (i, p) in nodes.iter().enumerate() {
        let u = result.displacement(i);
        let exact = [eps * p[0], -nu * eps * p[1], -nu * eps * p[2]];
        for (x, y) in u.iter().zip(exact) {
            let d = (x - y).abs();
            worst = if d.is_nan() || worst.is_nan() {
                f64::NAN
            } else {
                worst.max(d)
            };
        }
    }
    worst / (eps * L_U)
}

#[test]
fn c_uniaxial() {
    let mut ck = Checks::new();
    let s = 3.0 * K_U + G_U;
    let e = 9.0 * K_U * G_U / s;
    let nu = (3.0 * K_U - 2.0 * G_U) / (2.0 * s);
    println!("E = {e:e} Pa, nu = {nu}");
    let u_nh = run_text(&uniaxial("hex8", U_NH));
    ck.at_most("C1 U-NH against the closed form", uniaxial_error(&u_nh, e, nu), 1e-10);
    let u_nhb = run_text(&uniaxial("hex8", U_NHB));
    ck.at_most(
        "C2 U-NHB (B-bar) against the closed form",
        uniaxial_error(&u_nhb, e, nu),
        1e-10,
    );
    let u_mr = run_text(&uniaxial("tet10", U_MR));
    ck.at_most(
        "C3 U-MR (Tet10) against the closed form",
        uniaxial_error(&u_mr, e, nu),
        1e-10,
    );
    // NC3: the incompressible reading E = 3 mu misses.
    let nc3 = uniaxial_error(&u_nh, 3.0 * G_U, 0.5);
    ck.holds(
        "NC3 the closed form with E = 3 mu misses",
        nc3.is_finite() && nc3 > 1e-2,
        &format!("{nc3:.3e}, limit > 1e-2"),
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------ RF rows

/// The 1-based line of the first line of `text` that starts with `marker` after leading spaces.
fn line_starting(text: &str, marker: &str) -> usize {
    text.lines()
        .position(|l| l.trim_start().starts_with(marker))
        .unwrap_or_else(|| panic!("no line starts with {marker:?} in\n{text}"))
        + 1
}

/// NH-B's material with the line of `key` replaced by `line` (or removed if `line` is empty), or `line` added.
fn nh_with(key: &str, line: &str) -> String {
    with(NH_B, key, line)
}

fn with(material: &str, key: &str, line: &str) -> String {
    let prefix = format!("{key} =");
    let mut found = false;
    let mut out: Vec<String> = Vec::new();
    for l in material.lines() {
        if l.starts_with(&prefix) {
            found = true;
            if !line.is_empty() {
                out.push(line.to_string());
            }
        } else {
            out.push(l.to_string());
        }
    }
    if !found && !line.is_empty() {
        out.push(line.to_string());
    }
    format!("{}\n", out.join("\n"))
}

const MR_B: &str = "kind = \"hyperelastic\"\nenergy = \"mooney_rivlin\"\nc10 = 3.0e5\nc01 = 2.0e5\nkappa = 1.0e9\n\
density = 1100.0\nformulation = \"bbar\"\n";
const ELASTIC: &str = "youngs_modulus = 2.0e11\npoisson_ratio = 0.3\n";

#[test]
fn rf_refusals() {
    let mut ck = Checks::new();
    let hex = |m: String| cantilever("hex8", "[20, 2, 2]", &m, SUPPORT);
    let header = "[materials.rubber]";
    // (row, text, path, marker of the line: the key's line, else the table header)
    let cases: Vec<(usize, String, &str, &str)> = vec![
        (1, hex(nh_with("kind", "kind = \"plastic\"")), "kind", "kind ="),
        (2, hex(nh_with("energy", "energy = \"ogden\"")), "energy", "energy ="),
        (
            3,
            hex(nh_with("formulation", "formulation = \"fbar\"")),
            "formulation",
            "formulation =",
        ),
        (4, hex(nh_with("lambda", "lambda = 1.0")), "lambda", "lambda ="),
        (5, hex(nh_with("mu", "")), "mu", header),
        (6, hex(nh_with("kappa", "")), "kappa", header),
        (7, hex(nh_with("c10", "c10 = 1.0e5")), "c10", "c10 ="),
        (8, hex(nh_with("c01", "c01 = 1.0e5")), "c01", "c01 ="),
        (9, hex(with(MR_B, "mu", "mu = 1.0e6")), "mu", "mu ="),
        (10, hex(with(MR_B, "c10", "")), "c10", header),
        (11, hex(with(MR_B, "c01", "")), "c01", header),
        (
            12,
            hex(nh_with("youngs_modulus", "youngs_modulus = 2.0e11")),
            "youngs_modulus",
            "youngs_modulus =",
        ),
        (
            13,
            hex(nh_with("poisson_ratio", "poisson_ratio = 0.3")),
            "poisson_ratio",
            "poisson_ratio =",
        ),
        (
            14,
            hex(nh_with("expansion", "expansion = 1.0e-5")),
            "expansion",
            "expansion =",
        ),
        (
            15,
            hex(with(ELASTIC, "energy", "energy = \"neo_hookean\"")),
            "energy",
            "energy =",
        ),
        (16, hex(with(ELASTIC, "mu", "mu = 1.0e6")), "mu", "mu ="),
        (
            17,
            hex(with(ELASTIC, "formulation", "formulation = \"bbar\"")),
            "formulation",
            "formulation =",
        ),
        (18, hex(nh_with("mu", "mu = 0.0")), "mu", "mu ="),
        (19, hex(nh_with("mu", "mu = -1.0e6")), "mu", "mu ="),
        (20, hex(nh_with("kappa", "kappa = 0.0")), "kappa", "kappa ="),
        (21, hex(with(MR_B, "c01", "c01 = -3.0e5")), "c10", "c10 ="),
        (22, hex(nh_with("mu", "mu = \"1 m\"")), "mu", "mu ="),
        (23, hex(nh_with("mu", "mu = true")), "mu", "mu ="),
        (24, hex(nh_with("mu", "mu = inf")), "mu", "mu ="),
        (
            25,
            cantilever("tet10", "[10, 2, 2]", NH_B, SUPPORT),
            "formulation",
            "formulation =",
        ),
        (
            26,
            cantilever("tet4", "[10, 2, 2]", NH_B, SUPPORT),
            "formulation",
            "formulation =",
        ),
    ];
    let mut met = 0;
    for (n, text, key, marker) in &cases {
        let path = format!("materials.rubber.{key}");
        let line = line_starting(text, marker);
        let got = problems(text);
        let ok = got.iter().any(|d| d.path == path && d.line == Some(line));
        let shown: Vec<String> = got
            .iter()
            .map(|d| format!("{} (line {:?}): {}", d.path, d.line, d.message))
            .collect();
        println!("RF {n}: want {path} at line {line}; got {shown:?}");
        if ok {
            met += 1;
        } else {
            ck.holds(&format!("RF {n}"), false, &format!("want {path} at line {line}"));
        }
    }
    ck.holds(
        "RF refusals with key and line",
        met == cases.len(),
        &format!("{met} of {}", cases.len()),
    );

    // NC1: the valid cases build with no diagnostic.
    let valid = [
        nh_b(),
        mr_f(),
        nh_b_modal(),
        uniaxial("hex8", U_NH),
        uniaxial("hex8", U_NHB),
        uniaxial("tet10", U_MR),
    ];
    let clean = valid.iter().filter(|t| problems(t).is_empty()).count();
    ck.holds("NC1 valid cases build", clean == 6, &format!("{clean} of 6"));
    ck.finish();
}

// ------------------------------------------------------------------------------------------------- G1 and DOC1

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn remove_keys(table: &mut Value, keys: &[&str]) {
    for k in keys {
        if let Some(p) = table["properties"].as_object_mut() {
            p.remove(*k);
        }
        if let Some(r) = table.get_mut("required").and_then(Value::as_array_mut) {
            r.retain(|x| x != k);
        }
    }
}

fn remove_enum_value(node: &mut Value, value: &str) {
    if let Some(a) = node.get_mut("enum").and_then(Value::as_array_mut) {
        a.retain(|x| x != value);
    }
}

/// The schema with the seven keys of ADR 0864 D1 removed from the material table.
fn schema_without_the_key() -> Value {
    let mut v = schema().to_json_schema();
    remove_keys(
        &mut v["properties"]["materials"]["additionalProperties"],
        &["kind", "energy", "mu", "kappa", "c10", "c01", "formulation"],
    );
    v
}

/// The F-616 and F-889 procedures (their tests `s1_schema_without_the_keys` and `s1_schema_without_the_new_keys`).
fn digests(base: &Value) -> (u64, u64) {
    let mut a = base.clone();
    remove_keys(&mut a, &["superelements", "reduction"]);
    let mut b = base.clone();
    remove_keys(
        &mut b["properties"]["reduction"],
        &["cutoff", "residual_vectors", "load_patterns"],
    );
    (
        fnv(serde_json::to_string(&a).unwrap().bytes()),
        fnv(serde_json::to_string(&b).unwrap().bytes()),
    )
}

#[test]
fn g_schema_and_page() {
    let mut ck = Checks::new();
    if let Ok(p) = std::env::var("F621_SCHEMA_OUT") {
        std::fs::write(p, serde_json::to_string_pretty(&schema().to_json_schema()).unwrap()).unwrap();
    }
    let base = schema_without_the_key();
    let (d616, d889) = digests(&base);
    // F-593's additions removed as its own test does (ADR 0852 G1).
    let mut old = base;
    let mesh = &mut old["properties"]["mesh"];
    remove_enum_value(&mut mesh["properties"]["generator"], "fan_blade");
    remove_keys(mesh, &["fan", "blade"]);
    let load = &mut old["properties"]["loads"]["additionalProperties"];
    remove_enum_value(&mut load["properties"]["kind"], "centrifugal");
    remove_keys(load, &["axis", "origin", "speed"]);
    let (o616, o889) = digests(&old);
    ck.holds(
        "G1 the schema less the key is main's",
        d616 == S1_F616 && d889 == S1_F889 && o616 == S1_F616_OLD && o889 == S1_F889_OLD,
        &format!(
            "F-616 procedure {d616:#018x}, F-889 procedure {d889:#018x}; less F-593's additions {o616:#018x}, {o889:#018x}"
        ),
    );

    let page = include_str!("../../../docs/solid-case-file.md");
    let missing: Vec<&str> = [
        "hyperelastic",
        "neo_hookean",
        "mooney_rivlin",
        "`mu`",
        "`kappa`",
        "`c10`",
        "`c01`",
        "`formulation`",
        "bbar",
    ]
    .into_iter()
    .filter(|k| !page.contains(k))
    .collect();
    ck.holds(
        "DOC1 the page names the keys",
        missing.is_empty(),
        &format!("missing {missing:?}"),
    );
    ck.finish();
}
