//! F-1010 (ADR 1066, after ADR 1010): the elastic material of the solid case file takes `formulation = "bbar"`, the
//! mean-dilatation Hex8 of ADR 0493. Checks FB1 to FB4, C1, C2, RF, G1, DOC1 and the controls NC1 to NC3 of the
//! registration. The case files are texts of this file, parsed in memory (`SolidCase::parse_toml_in`) and run by
//! `rcfd_api::solid_case::run`.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run, schema, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::hex_box;
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static_report, StaticOptions, StaticSolver};
use rcfd_fem::{BlockProperty, Constraint, Load, Material, SolidFormulation, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::path::Path;

// EB (ADR 1066, the models; ADR 1010 arithmetic 1).
const E_B: f64 = 3.0e6;
const NU_B: f64 = 0.4999;
const RHO_B: f64 = 1100.0;
// EBM, U1, U2.
const E_S: f64 = 2.0e11;
const RHO_S: f64 = 7850.0;
// The uniaxial box (ADR 1010 arithmetic 2).
const SIGMA: f64 = 1.0e4;
const L_U: f64 = 2.0;
/// The first S0 digest that `s0_schemas_unchanged` printed in R0 at the merge commit a270ea54.
const S0_SCHEMA: u64 = 0xbfcd_9be1_8dfa_0856; // with `surface_force` (ADR 1700)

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

const EB: &str = "youngs_modulus = 3.0e6\npoisson_ratio = 0.4999\ndensity = 1100.0\nformulation = \"bbar\"\n";
const EF0: &str = "youngs_modulus = 3.0e6\npoisson_ratio = 0.4999\ndensity = 1100.0\n";
const EF1: &str = "youngs_modulus = 3.0e6\npoisson_ratio = 0.4999\ndensity = 1100.0\nformulation = \"full\"\n";
const EBM: &str = "youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\nformulation = \"bbar\"\n";
const NH_B: &str = "kind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e9\ndensity = 1100.0\nformulation = \"bbar\"\n";

/// The support of `cantilever_hex8.toml` and the tip traction (the F-621 test's `SUPPORT`).
const SUPPORT: &str =
    "[node_sets.root_n0]\nbox_min = [-1e-9, -1e-9, 0.049999999]\nbox_max = [1e-9, 1e-9, 0.050000001]\n\n\
[node_sets.root_n1]\nbox_min = [-1e-9, 0.099999999, 0.049999999]\nbox_max = [1e-9, 0.100000001, 0.050000001]\n\n\
[constraints.root_n0]\nset = \"root_n0\"\ncomponents = [\"y\", \"z\"]\n\n\
[constraints.root_n1]\nset = \"root_n1\"\ncomponents = [\"z\"]\n\n\
[constraints.root_x]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e3]\n";

const CLAMP_MODAL: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
[analysis]\ntype = \"modal\"\nmodes = 4\nresidual_test = \"backward\"\n";

/// A cantilever `[2, 0.1, 0.1]` of `element` and `divisions` with the material lines `material`, then `tail`.
fn cantilever(element: &str, divisions: &str, material: &str, tail: &str) -> String {
    format!(
        "[mesh]\nelement = \"{element}\"\nlengths = [2.0, 0.1, 0.1]\ndivisions = {divisions}\n\n[materials.steel]\n{material}\n{tail}"
    )
}

fn hex(material: &str) -> String {
    cantilever("hex8", "[20, 2, 2]", material, SUPPORT)
}

/// The uniaxial box of ADR 1010 arithmetic 2, Hex8 B-bar, `E = 2e11`, with `nu`.
fn uniaxial(nu: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [2.0, 1.0, 1.0]\ndivisions = [4, 2, 2]\n\n\
         [node_sets.corner_a]\nbox_min = [-1e-9, -1e-9, -1e-9]\nbox_max = [1e-9, 1e-9, 1e-9]\n\n\
         [node_sets.corner_b]\nbox_min = [-1e-9, 0.999999999, -1e-9]\nbox_max = [1e-9, 1.000000001, 1e-9]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = {nu}\nformulation = \"bbar\"\n\n\
         [constraints.corner_a]\nset = \"corner_a\"\ncomponents = [\"y\", \"z\"]\n\n\
         [constraints.corner_b]\nset = \"corner_b\"\ncomponents = [\"z\"]\n\n\
         [constraints.inlet]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
         [loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e4, 0.0, 0.0]\n"
    )
}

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
        mesh.set_block_property(0, BlockProperty::solid(SolidFormulation::BBar))
            .unwrap();
    }
    mesh
}

/// The cantilever by library calls: the support and the tip traction of `SUPPORT`, in the file's order of names.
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

fn eb_material() -> Material {
    Material::isotropic_elastic(E_B, NU_B, RHO_B, 0.0).unwrap()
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

// ------------------------------------------------------------------------------------------------- FB1 to FB4

#[test]
fn fb_file_against_library() {
    let mut ck = Checks::new();

    // FB1: EB static.
    let file = file_static(&run_text(&hex(EB)));
    let lib = lib_static(&lib_cantilever(hex_cantilever(true), eb_material()));
    let (d, bits) = compare(&file, &lib);
    ck.at_most("FB1 EB static, file against library", d, 1e-12);
    println!("FB1 components whose bits differ: {bits} of {}", file.len());

    // NC2: the same file against the library model without the block property (full integration).
    let full = lib_static(&lib_cantilever(hex_cantilever(false), eb_material()));
    let (d_nc, bits_nc) = compare(&file, &full);
    ck.holds(
        "NC2 B-bar file against the full library model differs",
        d_nc.is_finite() && d_nc > 1e-6,
        &format!("{d_nc:.3e} ({bits_nc} components differ), limit > 1e-6"),
    );

    // FB2: EBM modal.
    let r = run_text(&cantilever("hex8", "[20, 2, 2]", EBM, CLAMP_MODAL));
    let SolidOutcome::Modal(fm) = &r.outcome else {
        panic!("not modal")
    };
    let mut model = SolidModel::new(hex_cantilever(true));
    model
        .add_material("all", Material::isotropic_elastic(E_S, 0.3, RHO_S, 0.0).unwrap())
        .unwrap();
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
    ck.at_most("FB2 EBM modal eigenvalues, file against library", de, 1e-12);
    ck.at_most("FB2 EBM modal modes, file against library", dm, 1e-12);
    println!(
        "FB2 bits differ: {be} of {} eigenvalues, {bm} of {} mode values; frequencies {:?} Hz",
        fm.eigenvalues.len(),
        fmodes.len(),
        fm.frequencies
    );

    // FB3: EF0 (no key) and EF1 (full) against the library model without a block property, bit for bit.
    for (id, text) in [("FB3 EF0", hex(EF0)), ("FB3 EF1", hex(EF1))] {
        let f = file_static(&run_text(&text));
        let (d, bits) = compare(&f, &full);
        ck.holds(
            &format!("{id} file against the full library model, bits"),
            bits == 0 && d == 0.0,
            &format!("{bits} of {} components differ (relative {d:.3e}), limit 0", f.len()),
        );
    }

    // FB4: NH-B (F-621's hyperelastic dispatch kept).
    let file = file_static(&run_text(&hex(NH_B)));
    let nh = Material::hyperelastic(HyperelasticEnergy::neo_hookean(1.0e6, 1.0e9).unwrap(), 1100.0).unwrap();
    let lib = lib_static(&lib_cantilever(hex_cantilever(true), nh));
    let (d, bits) = compare(&file, &lib);
    ck.at_most("FB4 NH-B static, file against library", d, 1e-12);
    println!("FB4 components whose bits differ: {bits} of {}", file.len());
    ck.finish();
}

// -------------------------------------------------------------------------------------------------- C1 and C2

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
    let u1 = run_text(&uniaxial("0.3"));
    ck.at_most(
        "C1 U1 (nu = 0.3) against the closed form",
        uniaxial_error(&u1, E_S, 0.3),
        1e-10,
    );
    let u2 = run_text(&uniaxial("0.49"));
    ck.at_most(
        "C2 U2 (nu = 0.49) against the closed form",
        uniaxial_error(&u2, E_S, 0.49),
        1e-10,
    );
    // NC3: the closed form with nu = 0 misses.
    let nc3 = uniaxial_error(&u1, E_S, 0.0);
    ck.holds(
        "NC3 the closed form with nu = 0 misses",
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

#[test]
fn rf_refusals() {
    let mut ck = Checks::new();
    let eb_with = |line: &str| EB.replace("formulation = \"bbar\"", line);
    let key = "materials.steel.formulation";
    // (row, text, path, marker of the line, message fragment)
    let cases: Vec<(usize, String, &str, &str, Option<&str>)> = vec![
        (
            1,
            cantilever("tet10", "[10, 2, 2]", EB, SUPPORT),
            key,
            "formulation =",
            Some("bbar is a Hex8 formulation"),
        ),
        (
            2,
            cantilever("tet4", "[10, 2, 2]", EB, SUPPORT),
            key,
            "formulation =",
            Some("bbar is a Hex8 formulation"),
        ),
        (3, hex(&eb_with("formulation = \"fbar\"")), key, "formulation =", None),
        (
            4,
            format!(
                "{}\n[properties.all]\nelement_set = \"all\"\nformulation = \"incompatible\"\n",
                hex(EB)
            ),
            "properties.all",
            "[properties.all]",
            Some("already has a property"),
        ),
        (
            5,
            format!("{}\n[nonlinear]\nsteps = 1\nformulation = \"incompatible\"\n", hex(EB)),
            "nonlinear.formulation",
            "formulation = \"incompatible\"",
            Some("sets formulation = bbar"),
        ),
        (6, hex(&eb_with("formulation = 1")), key, "formulation =", None),
    ];
    let mut met = 0;
    for (n, text, path, marker, fragment) in &cases {
        let line = line_starting(text, marker);
        let got = problems(text);
        let ok = got
            .iter()
            .any(|d| d.path == *path && d.line == Some(line) && fragment.is_none_or(|f| d.message.contains(f)));
        let shown: Vec<String> = got
            .iter()
            .map(|d| format!("{} (line {:?}): {}", d.path, d.line, d.message))
            .collect();
        println!("RF {n}: want {path} at line {line} with {fragment:?}; got {shown:?}");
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
        hex(EB),
        hex(EF0),
        hex(EF1),
        cantilever("hex8", "[20, 2, 2]", EBM, CLAMP_MODAL),
        uniaxial("0.3"),
        uniaxial("0.49"),
    ];
    let mut clean = 0;
    for (i, t) in valid.iter().enumerate() {
        let p = problems(t);
        if p.is_empty() {
            clean += 1;
        } else {
            println!("NC1 case {}: {p:?}", i + 1);
        }
    }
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

#[test]
fn g_schema_and_page() {
    let mut ck = Checks::new();
    let got = fnv(serde_json::to_string(&schema().to_json_schema()).unwrap().into_bytes());
    ck.holds(
        "G1 the schema is the merge commit's",
        got == S0_SCHEMA,
        &format!("{got:#018x}, R0 {S0_SCHEMA:#018x}"),
    );
    let page = include_str!("../../../docs/solid-case-file.md");
    let row = page
        .lines()
        .find(|l| l.starts_with("| `[materials.<name>]`"))
        .unwrap_or("");
    let elastic_part = row.split("`kind`").next().unwrap_or("");
    ck.holds(
        "DOC1 the page names ADR 1066 and the materials row the key for the elastic kind",
        page.contains("ADR 1066") && elastic_part.contains("`formulation`"),
        &format!("ADR 1066 named: {}; row: {row}", page.contains("ADR 1066")),
    );
    ck.finish();
}
