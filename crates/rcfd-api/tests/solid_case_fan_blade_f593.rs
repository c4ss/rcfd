//! F-593 (ADR 0852): the mesh source `fan_blade` and the load `centrifugal` of the solid case file. Checks FB0 to FB4,
//! C1 to C5, RF, G1, DOC1 and the negative controls NC1 to NC3 of the registration, RF as corrected by its amendment 1.
//! The case files are texts of this file, parsed in memory (`SolidCase::parse_toml_in`) and run by
//! `rcfd_api::solid_case::run`.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run, schema, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::{computer_fan_blade_tet10, hex_box};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static_report, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_mesh::fan_design::{BladeDeviation, ComputerFan, Deviation};
use serde_json::Value;
use std::f64::consts::PI;
use std::path::Path;

// The blade of ADR 0500 as ADR 0505 ran it.
const B_E: f64 = 2.5e9;
const B_NU: f64 = 0.38;
const B_RHO: f64 = 1300.0;
const RPM: f64 = 2000.0;
const PRESSURE: f64 = 50.0;
const M1: [usize; 3] = [12, 2, 8];
// The rotating bar of ADR 0276 arithmetic 6.
const E_MOD: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const OMEGA: f64 = 300.0;
const BAR_L: f64 = 1.0;
const BAR_B: f64 = 0.1;
// The schema digests of main held by F-616 and F-889 (finding 1 of ADR 0852).
const S1_F616: u64 = 0x58644d2a87375794; // with `surface_force` (ADR 1700)
const S1_F889: u64 = 0x6f934f8dbfaeec70; // with `surface_force` (ADR 1700)

fn omega_blade() -> f64 {
    RPM * 2.0 * PI / 60.0
}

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

fn blade_spin() -> String {
    format!(
        "[loads.spin]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = {:?}\n",
        omega_blade()
    )
}

/// The blade case: `[mesh] generator = "fan_blade"` with `mesh_keys`, the material and the clamp of ADR 0500, then `tail`.
fn blade_text(mesh_keys: &str, tail: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"fan_blade\"\n{mesh_keys}\n[materials.pa]\nyoungs_modulus = {B_E:?}\npoisson_ratio = {B_NU:?}\n\
         density = {B_RHO:?}\n\n[constraints.hub]\nset = \"hub\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{tail}"
    )
}

/// The table `[mesh.fan]` of `cf` as the fan design's serde form writes it (to be put at the end of a text).
fn fan_table(cf: &ComputerFan) -> String {
    let mut mesh = toml::Table::new();
    mesh.insert("fan".into(), toml::Value::try_from(cf).unwrap());
    let mut root = toml::Table::new();
    root.insert("mesh".into(), toml::Value::Table(mesh));
    let text = toml::to_string(&root).unwrap();
    let kept: Vec<&str> = text.lines().filter(|l| l.trim() != "[mesh]").collect();
    format!("\n{}\n", kept.join("\n"))
}

/// The rotating bar: Hex8 `[16, 2, 2]` from `x0`, clamped on `xmin`, with the load lines `load`.
fn bar_text(x0: f64, mesh_extra: &str, load: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [{x0:?}, -0.05, -0.05]\nlengths = [1.0, 0.1, 0.1]\ndivisions = [16, 2, 2]\n\
         {mesh_extra}\n[materials.steel]\nyoungs_modulus = {E_MOD:?}\npoisson_ratio = 0.0\ndensity = {RHO:?}\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{load}"
    )
}

fn bar_spin(axis: &str, origin: &str) -> String {
    format!("[loads.spin]\nkind = \"centrifugal\"\naxis = {axis}\n{origin}speed = {OMEGA:?}\n")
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

fn lib_blade(cf: &ComputerFan, blade: usize, load: Option<Load>) -> SolidModel {
    let mut m = SolidModel::new(computer_fan_blade_tet10(cf, blade, M1).unwrap());
    m.add_material("all", Material::isotropic_elastic(B_E, B_NU, B_RHO, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("hub", c, 0.0)).unwrap();
    }
    if let Some(l) = load {
        m.add_load(l).unwrap();
    }
    m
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

/// Differences of two meshes: coordinates and connectivity by bits, counts, and the registered sets.
fn mesh_differences(a: &SolidMesh, b: &SolidMesh) -> usize {
    let mut d = 0;
    if a.nodes().len() != b.nodes().len() || a.n_elements() != b.n_elements() {
        return usize::MAX;
    }
    for (p, q) in a.nodes().iter().zip(b.nodes()) {
        d += (0..3).filter(|&c| p[c].to_bits() != q[c].to_bits()).count();
    }
    for e in 0..a.n_elements() {
        d += usize::from(a.element_nodes(e) != b.element_nodes(e));
    }
    for s in ["all", "hub", "tip"] {
        d += usize::from(a.node_set(s).is_none() || a.node_set(s) != b.node_set(s));
    }
    d += usize::from(a.element_set("all").is_none() || a.element_set("all") != b.element_set("all"));
    for s in ["hub", "tip", "pressure", "suction"] {
        d += usize::from(a.surface_set(s).is_none() || a.surface_set(s) != b.surface_set(s));
    }
    d
}

fn deviated_fan() -> ComputerFan {
    let mut cf = ComputerFan::default();
    let mut blades = vec![BladeDeviation::default(); cf.n_blades];
    blades[1].chord_rel = 0.05;
    cf.deviation = Some(Deviation {
        blades,
        ..Deviation::default()
    });
    cf
}

// ------------------------------------------------------------------------------------------------------ FB rows

#[test]
fn fb_blade_file_against_library() {
    let mut ck = Checks::new();
    let cf = ComputerFan::default();
    let spin = Load::centrifugal([0.0, 0.0, 1.0], [0.0; 3], omega_blade());

    // FB0 and FB1: the default blade, load (a).
    let file = run_text(&blade_text("", &blade_spin()));
    let lib = lib_blade(&cf, 0, Some(spin.clone()));
    let d0 = mesh_differences(file.setup.model.mesh(), lib.mesh());
    let ne = file.setup.model.mesh().n_elements();
    ck.holds(
        "FB0 mesh and sets against the library",
        d0 == 0 && ne == 1056,
        &format!("{d0} differences, {ne} elements"),
    );
    let (rel, bits) = compare(&file_static(&file), &lib_static(&lib));
    ck.at_most("FB1 centrifugal displacement, file against library", rel, 1e-12);
    println!("FB1 record: {bits} components differ in bits");

    // FB2: load (b).
    let file = run_text(&blade_text(
        "",
        &format!("[loads.p]\nkind = \"pressure\"\nset = \"pressure\"\npressure = {PRESSURE:?}\n"),
    ));
    let lib = lib_blade(&cf, 0, Some(Load::pressure("pressure", PRESSURE)));
    let (rel, bits) = compare(&file_static(&file), &lib_static(&lib));
    ck.at_most("FB2 pressure displacement, file against library", rel, 1e-12);
    println!("FB2 record: {bits} components differ in bits");

    // FB3: the modal analysis (c).
    let file = run_text(&blade_text(
        "",
        "[analysis]\ntype = \"modal\"\nmodes = 4\ntolerance = 1e-12\nresidual_test = \"backward\"\n",
    ));
    let lib = lib_blade(&cf, 0, None);
    let opts = ModalOptions::new(4)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward);
    let lm = modal_analysis(&lib, &opts).unwrap();
    let ff = match &file.outcome {
        SolidOutcome::Modal(m) => m.frequencies.clone(),
        _ => panic!("not modal"),
    };
    let rel = if ff.len() == lm.frequencies.len() {
        ff.iter()
            .zip(&lm.frequencies)
            .fold(0.0f64, |s, (a, b)| s.max((a - b).abs() / b.abs()))
    } else {
        f64::INFINITY
    };
    let bits = ff
        .iter()
        .zip(&lm.frequencies)
        .filter(|(a, b)| a.to_bits() != b.to_bits())
        .count();
    ck.at_most("FB3 frequencies, file against library", rel, 1e-12);
    println!("FB3 record: frequencies {ff:?} Hz, {bits} differ in bits");

    // FB4: blade 1 of a fan with a deviation, given as the table `fan`.
    let dev = deviated_fan();
    let text = blade_text("blade = 1\ndivisions = [12, 2, 8]\n", &blade_spin()) + &fan_table(&dev);
    let file = run_text(&text);
    let lib = lib_blade(&dev, 1, Some(spin.clone()));
    let lib0 = lib_blade(&cf, 0, None);
    let d4 = mesh_differences(file.setup.model.mesh(), lib.mesh());
    let d40 = mesh_differences(file.setup.model.mesh(), lib0.mesh());
    let (rel, bits) = compare(&file_static(&file), &lib_static(&lib));
    ck.holds(
        "FB4 mesh of blade 1 against the library; differs from blade 0",
        d4 == 0 && d40 >= 1,
        &format!("{d4} differences; {d40} against the default blade 0"),
    );
    ck.at_most("FB4 centrifugal displacement, file against library", rel, 1e-12);
    println!("FB4 record: {bits} components differ in bits");

    // NC2: the file's default blade 0 against the library's blade 1 of the deviated fan.
    let file0 = parse(&blade_text("", &blade_spin())).unwrap().build().unwrap();
    let nc2 = mesh_differences(file0.model.mesh(), lib.mesh());
    ck.holds(
        "NC2 the comparison sees another blade",
        nc2 >= 1,
        &format!("{nc2} differences"),
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------- C rows

fn tip(r: &SolidRun) -> f64 {
    let m = r.setup.model.mesh();
    let set = m.node_set("xmax").unwrap();
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    set.iter().map(|&a| result.displacement(a)[0]).sum::<f64>() / set.len() as f64
}

#[test]
fn c_rotating_bar() {
    let mut ck = Checks::new();
    let exact = RHO * OMEGA * OMEGA * BAR_L.powi(3) / (3.0 * E_MOD);
    println!("exact tip rho w^2 L^3/(3E) = {exact:.6e} m");

    let r1 = run_text(&bar_text(0.0, "", &bar_spin("[0.0, 0.0, 1.0]", "")));
    let t1 = tip(&r1);
    ck.at_most("C1 rotating bar tip from the file", (t1 - exact).abs() / exact, 1e-2);

    let r2 = run_text(&bar_text(
        0.5,
        "",
        &bar_spin("[0.0, 0.0, 1.0]", "origin = [0.5, 0.0, 0.0]\n"),
    ));
    let t2 = tip(&r2);
    ck.at_most(
        "C2 shifted bar tip with the load's origin",
        (t2 - exact).abs() / exact,
        1e-2,
    );

    let total: Vec<f64> = r1.report["reactions"]["total"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    let mag = total.iter().map(|x| x * x).sum::<f64>().sqrt();
    let want = RHO * OMEGA * OMEGA * BAR_B * BAR_B * BAR_L * BAR_L / 2.0;
    println!("C3 record: reactions.total {total:?}, closed form {want} N");
    ck.at_most(
        "C3 total reaction against rho w^2 b^2 L^2/2",
        (mag - want).abs() / want,
        1e-8,
    );

    let r4 = run_text(&bar_text(0.0, "", &bar_spin("[0.0, 0.0, 2.0]", "")));
    let (rel, bits) = compare(&file_static(&r4), &file_static(&r1));
    ck.at_most("C4 axis [0, 0, 2] against [0, 0, 1]", rel, 1e-12);
    println!("C4 record: {bits} components differ in bits");

    let mesh = hex_box([0.0, -BAR_B / 2.0, -BAR_B / 2.0], [BAR_L, BAR_B, BAR_B], [16, 2, 2]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E_MOD, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_load(Load::centrifugal([0.0, 0.0, 1.0], [0.0; 3], OMEGA)).unwrap();
    let (rel, bits) = compare(&file_static(&r1), &lib_static(&m));
    ck.at_most("C5 rotating bar, file against library", rel, 1e-12);
    println!("C5 record: {bits} components differ in bits");

    let rpm_exact = RHO * (OMEGA * 2.0 * PI / 60.0).powi(2) * BAR_L.powi(3) / (3.0 * E_MOD);
    let nc3 = (t1 - rpm_exact).abs() / rpm_exact;
    ck.holds(
        "NC3 the tip against a reader in rpm misses",
        nc3 > 1e-2,
        &format!("{nc3:.3e}"),
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------ RF rows

/// The 1-based line of the first line of `text` that contains `marker`.
fn line_with(text: &str, marker: &str) -> usize {
    text.lines()
        .position(|l| l.contains(marker))
        .unwrap_or_else(|| panic!("no line with {marker:?} in\n{text}"))
        + 1
}

/// The 1-based line of the first line of `text` that starts with `marker` after leading spaces (ADR 0852 amendment 1).
fn line_starting(text: &str, marker: &str) -> usize {
    text.lines()
        .position(|l| l.trim_start().starts_with(marker))
        .unwrap_or_else(|| {
            panic!(
                "no line starts with {marker:?} in
{text}"
            )
        })
        + 1
}

fn fan_without(key: &str) -> String {
    fan_table(&ComputerFan::default())
        .lines()
        .filter(|l| !l.starts_with(&format!("{key} =")))
        .collect::<Vec<_>>()
        .join("\n")
}

fn fan_replaced(key: &str, value: &str) -> String {
    fan_table(&ComputerFan::default())
        .lines()
        .map(|l| {
            if l.starts_with(&format!("{key} =")) {
                format!("{key} = {value}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The record of the registered run of RF (ADR 0852): RF 8 and RF 12 missed by two defects of this set-up (amendment 1).
#[test]
#[ignore = "ADR 0852 amendment 1: the registered set-up of RF 8 and RF 12 was defective; kept as the record of that run"]
fn rf_refusals() {
    rf_check(false);
}

/// RF and NC1 with the set-up of ADR 0852 amendment 1: the path of RF 8 is the schema's indexed `mesh.divisions.1`, and a
/// marker's line is the first line that starts with it.
#[test]
fn rf_refusals_corrected() {
    rf_check(true);
}

fn rf_check(corrected: bool) {
    let mut ck = Checks::new();
    let spin = blade_spin();
    let w = format!("{:?}", omega_blade());
    let full_fan = fan_table(&ComputerFan::default());
    let r_hub = format!("{:?}", ComputerFan::default().r_hub);
    let spin_with = |lines: &str| format!("[loads.spin]\nkind = \"centrifugal\"\n{lines}");
    // (number, text, path, marker of the line)
    let cases: Vec<(usize, String, &str, String)> = vec![
        (
            1,
            blade_text("lengths = [1.0, 0.1, 0.1]\n", &spin),
            "mesh.lengths",
            "lengths =".into(),
        ),
        (
            2,
            blade_text("element = \"tet10\"\n", &spin),
            "mesh.element",
            "element =".into(),
        ),
        (
            3,
            blade_text("origin = [0.0, 0.0, 0.0]\n", &spin),
            "mesh.origin",
            "origin =".into(),
        ),
        (
            4,
            bar_text(0.0, "blade = 0\n", &bar_spin("[0.0, 0.0, 1.0]", "")),
            "mesh.blade",
            "blade =".into(),
        ),
        (
            5,
            bar_text(0.0, "", &bar_spin("[0.0, 0.0, 1.0]", "")) + &full_fan,
            "mesh.fan",
            "[mesh.fan]".into(),
        ),
        (
            6,
            "[mesh]\nsource = \"file\"\nfile = \"x.msh\"\nblade = 1\n\n[materials.pa]\nyoungs_modulus = 2.5e9\n\
             poisson_ratio = 0.38\n"
                .to_string(),
            "mesh.blade",
            "blade =".into(),
        ),
        (
            7,
            blade_text("divisions = [1, 2, 8]\n", &spin),
            "mesh.divisions",
            "divisions =".into(),
        ),
        (
            8,
            blade_text("divisions = [12, 0, 8]\n", &spin),
            "mesh.divisions",
            "divisions =".into(),
        ),
        (
            9,
            blade_text("divisions = [12, 2]\n", &spin),
            "mesh.divisions",
            "divisions =".into(),
        ),
        (10, blade_text("blade = 7\n", &spin), "mesh.blade", "blade =".into()),
        (11, blade_text("blade = -1\n", &spin), "mesh.blade", "blade =".into()),
        (
            12,
            blade_text("", &spin) + &fan_replaced("n_blades", "7\nblades = 7"),
            "mesh.fan.blades",
            "blades = 7".into(),
        ),
        (
            13,
            blade_text("", &spin) + &fan_without("r_tip"),
            "mesh.fan",
            "[mesh.fan]".into(),
        ),
        (
            14,
            blade_text("", &spin) + &fan_replaced("r_tip", &r_hub),
            "mesh.fan",
            "[mesh.fan]".into(),
        ),
        (
            15,
            blade_text("", &spin) + &fan_replaced("n_blades", "\"seven\""),
            "mesh.fan.n_blades",
            "n_blades =".into(),
        ),
        (
            16,
            blade_text("", &spin_with(&format!("speed = {w}\n"))),
            "loads.spin.axis",
            "[loads.spin]".into(),
        ),
        (
            17,
            blade_text("", &spin_with("axis = [0.0, 0.0, 1.0]\n")),
            "loads.spin.speed",
            "[loads.spin]".into(),
        ),
        (
            18,
            blade_text("", &spin_with(&format!("axis = [0.0, 0.0, 0.0]\nspeed = {w}\n"))),
            "loads.spin.axis",
            "axis =".into(),
        ),
        (
            19,
            blade_text("", &spin_with(&format!("axis = [0.0, 1.0]\nspeed = {w}\n"))),
            "loads.spin.axis",
            "axis =".into(),
        ),
        (
            20,
            blade_text(
                "",
                &spin_with(&format!("axis = [0.0, 0.0, 1.0]\norigin = [0.0, 0.0]\nspeed = {w}\n")),
            ),
            "loads.spin.origin",
            "origin =".into(),
        ),
        (
            21,
            blade_text("", &spin_with("axis = [0.0, 0.0, 1.0]\nspeed = \"2000 rpm\"\n")),
            "loads.spin.speed",
            "speed =".into(),
        ),
        (
            22,
            blade_text("", &spin_with("axis = [0.0, 0.0, 1.0]\nspeed = inf\n")),
            "loads.spin.speed",
            "speed =".into(),
        ),
        (
            23,
            blade_text("", &format!("{spin}set = \"all\"\n")),
            "loads.spin.set",
            "set = \"all\"".into(),
        ),
        (
            24,
            blade_text("", &format!("{spin}traction = [1.0, 0.0, 0.0]\n")),
            "loads.spin.traction",
            "traction =".into(),
        ),
        (
            25,
            blade_text(
                "",
                "[loads.g]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\naxis = [0.0, 0.0, 1.0]\n",
            ),
            "loads.g.axis",
            "axis =".into(),
        ),
        (
            26,
            blade_text(
                "",
                "[loads.t]\nkind = \"traction\"\nset = \"tip\"\ntraction = [1.0, 0.0, 0.0]\nspeed = 1.0\n",
            ),
            "loads.t.speed",
            "speed =".into(),
        ),
        (
            27,
            blade_text("", &format!("{spin}rpm = 2000.0\n")),
            "loads.spin.rpm",
            "rpm =".into(),
        ),
    ];
    let mut met = 0;
    for (n, text, path, marker) in &cases {
        let (path, line) = if corrected {
            let path = if *n == 8 { "mesh.divisions.1" } else { *path };
            (path, line_starting(text, marker))
        } else {
            (*path, line_with(text, marker))
        };
        let found = problems(text);
        let ok = found.iter().any(|d| d.path == path && d.line == Some(line));
        let shown: Vec<String> = found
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
        blade_text("", &spin),
        bar_text(0.0, "", &bar_spin("[0.0, 0.0, 1.0]", "")),
        bar_text(0.5, "", &bar_spin("[0.0, 0.0, 1.0]", "origin = [0.5, 0.0, 0.0]\n")),
    ];
    let clean = valid.iter().filter(|t| problems(t).is_empty()).count();
    ck.holds("NC1 valid cases build", clean == 3, &format!("{clean} of 3"));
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

/// The schema with the additions of ADR 0852 D1 removed.
fn schema_without_the_additions() -> Value {
    let mut v = schema().to_json_schema();
    let mesh = &mut v["properties"]["mesh"];
    remove_enum_value(&mut mesh["properties"]["generator"], "fan_blade");
    remove_keys(mesh, &["fan", "blade"]);
    let load = &mut v["properties"]["loads"]["additionalProperties"];
    remove_enum_value(&mut load["properties"]["kind"], "centrifugal");
    remove_keys(load, &["axis", "origin", "speed"]);
    v
}

#[test]
fn g_schema_and_page() {
    let mut ck = Checks::new();
    if let Ok(p) = std::env::var("F593_SCHEMA_OUT") {
        std::fs::write(p, serde_json::to_string_pretty(&schema().to_json_schema()).unwrap()).unwrap();
    }
    let base = schema_without_the_additions();
    let mut a = base.clone();
    remove_keys(&mut a, &["superelements", "reduction"]);
    let d616 = fnv(serde_json::to_string(&a).unwrap().bytes());
    let mut b = base;
    remove_keys(
        &mut b["properties"]["reduction"],
        &["cutoff", "residual_vectors", "load_patterns"],
    );
    let d889 = fnv(serde_json::to_string(&b).unwrap().bytes());
    ck.holds(
        "G1 the schema less the additions is main's",
        d616 == S1_F616 && d889 == S1_F889,
        &format!("F-616 procedure {d616:#018x}, F-889 procedure {d889:#018x}"),
    );

    let page = include_str!("../../../docs/solid-case-file.md");
    let other = include_str!("../../../docs/structural-solver.md");
    let missing: Vec<&str> = [
        "fan_blade",
        "`fan`",
        "`blade`",
        "centrifugal",
        "`axis`",
        "`origin`",
        "`speed`",
    ]
    .into_iter()
    .filter(|k| !page.contains(k))
    .chain(["fan_blade", "centrifugal"].into_iter().filter(|k| !other.contains(k)))
    .collect();
    ck.holds(
        "DOC1 the pages name the keys",
        missing.is_empty(),
        &format!("missing {missing:?}"),
    );
    ck.finish();
}
