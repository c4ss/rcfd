//! F-973 (ADR 0867): the nonlinear static analysis of the solid case file, the table `[nonlinear]`. File runs against the
//! same library calls (FB1 to FB6, the heavy H1 and H2 on the 16^3 block of ADR 0694), the uniaxial closed form (C1, C2), the
//! refusals with key and line (RF, NC1), the report and the page (R1, DOC1), and the negative controls NC2, NC3. Every row is
//! printed with its number; a test fails at its end if a row missed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_nonlinear, run_solid_case_any, run_solid_case_file, CaseRun, NonlinearRun, SolidCase};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::nl_incompatible::IncompatibleStabilisation;
use rcfd_fem::nonlinear::{solve, NewtonOptions, NonlinearResult};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{BlockProperty, Constraint, Load, Material, SolidFormulation, SolidMesh, SolidModel};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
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

fn base_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f973").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

// ============================================================================ the case files (ADR 0867 D4, amendment 1)

const NH: &str = "kind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 3.0e6\ndensity = 1100.0\n";

fn point_set(name: &str, p: Vec3) -> String {
    let lo: Vec<String> = p.iter().map(|x| format!("{:?}", x - 1e-9)).collect();
    let hi: Vec<String> = p.iter().map(|x| format!("{:?}", x + 1e-9)).collect();
    format!(
        "[node_sets.{name}]\nbox_min = [{}]\nbox_max = [{}]\n\n",
        lo.join(", "),
        hi.join(", ")
    )
}

/// The beam support: `root_x` on `xmin`, the pins `root_n0` (y, z) and `root_n1` (z) at height `zp`.
fn cantilever_support(zp: f64) -> String {
    format!(
        "{}{}[constraints.root_n0]\nset = \"root_n0\"\ncomponents = [\"y\", \"z\"]\n\n[constraints.root_n1]\nset = \
         \"root_n1\"\ncomponents = [\"z\"]\n\n[constraints.root_x]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n",
        point_set("root_n0", [0.0, 0.0, zp]),
        point_set("root_n1", [0.0, 0.1, zp]),
    )
}

fn mesh_text(element: &str, lengths: Vec3, div: [usize; 3]) -> String {
    format!(
        "[mesh]\nelement = \"{element}\"\nlengths = [{:?}, {:?}, {:?}]\ndivisions = [{}, {}, {}]\n\n",
        lengths[0], lengths[1], lengths[2], div[0], div[1], div[2]
    )
}

fn fb1_text() -> String {
    format!(
        "title = \"FB1\"\n{}{}[materials.rubber]\n{NH}\n[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, \
         -100.0]\n\n[nonlinear]\nsteps = 4\nresidual_tolerance = 1e-9\nenergy_tolerance = 1e-12\nfactor = \"envelope\"\n",
        mesh_text("hex8", [2.0, 0.1, 0.1], [20, 2, 2]),
        cantilever_support(0.05)
    )
}

fn symmetry(prescribed: &str) -> String {
    format!(
        "[constraints.a_xmin]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n[constraints.b_ymin]\nset = \"ymin\"\ncomponents = \
         [\"y\"]\n\n[constraints.c_zmin]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n{prescribed}\n"
    )
}

fn fb2_text() -> String {
    format!(
        "title = \"FB2\"\n{}[materials.rubber]\nkind = \"hyperelastic\"\nenergy = \"mooney_rivlin\"\nc10 = 3.0e5\nc01 = \
         2.0e5\nkappa = 5.0e7\ndensity = 1100.0\nformulation = \"bbar\"\n\n{}[nonlinear]\nsteps = 5\nfactor = \
         \"supernodal\"\n",
        mesh_text("hex8", [1.0, 1.0, 1.0], [4, 4, 4]),
        symmetry("[constraints.d_zmax]\nset = \"zmax\"\ncomponents = [\"z\"]\nvalue = -0.2\n")
    )
}

fn fb3_text() -> String {
    format!(
        "title = \"FB3\"\n{}{}[materials.rubber]\n{NH}\n[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, \
         -100.0]\n\n[nonlinear]\nsteps = 3\nfactor = \"supernodal\"\nformulation = \"incompatible\"\nstabilisation = \
         \"linear_stress\"\n",
        mesh_text("hex8", [2.0, 0.1, 0.1], [10, 1, 1]),
        cantilever_support(0.0)
    )
}

fn fb4_text() -> String {
    format!(
        "title = \"FB4\"\n{}{}[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[loads.a_tip]\n\
         kind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -2.0e6]\n\n[loads.b_weight]\nkind = \"gravity\"\n\
         acceleration = [0.0, 0.0, -9.81]\n\n[nonlinear]\nsteps = 2\n",
        mesh_text("tet10", [2.0, 0.1, 0.1], [10, 2, 2]),
        cantilever_support(0.05)
    )
}

fn fb5_text(indefinite: bool) -> String {
    format!(
        "title = \"FB5\"\n{}{}{}[materials.rubber]\n{NH}\n[constraints.a_root]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
         [constraints.b_pin0]\nset = \"pin0\"\ncomponents = [\"y\", \"z\"]\n\n[constraints.c_pin1]\nset = \"pin1\"\ncomponents \
         = [\"z\"]\n\n[constraints.d_end]\nset = \"xmax\"\ncomponents = [\"x\"]\nvalue = -0.05\n\n[nonlinear]\nsteps = 10\n\
         formulation = \"incompatible\"\n{}",
        mesh_text("hex8", [1.0, 0.05, 0.05], [20, 1, 1]),
        point_set("pin0", [0.0, 0.0, 0.0]),
        point_set("pin1", [0.0, 0.05, 0.0]),
        if indefinite { "indefinite_tangent = true\n" } else { "" }
    )
}

fn c1_text() -> String {
    format!(
        "title = \"C1\"\n{}[materials.rubber]\n{NH}\n{}[nonlinear]\nsteps = 4\n",
        mesh_text("hex8", [1.0, 1.0, 1.0], [2, 2, 2]),
        symmetry("[constraints.d_xmax]\nset = \"xmax\"\ncomponents = [\"x\"]\nvalue = 0.2\n")
    )
}

fn block_text(n: usize) -> String {
    std::fs::read_to_string(base_dir().join(format!("nonlinear_block{n}.toml"))).unwrap()
}

// ============================================================================ the library side

fn select(mesh: &SolidMesh, lo: Vec3, hi: Vec3) -> Vec<usize> {
    mesh.nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| (0..3).all(|c| p[c] >= lo[c] && p[c] <= hi[c]))
        .map(|(i, _)| i)
        .collect()
}

fn add_point(mesh: &mut SolidMesh, name: &str, p: Vec3) {
    let lo = [p[0] - 1e-9, p[1] - 1e-9, p[2] - 1e-9];
    let hi = [p[0] + 1e-9, p[1] + 1e-9, p[2] + 1e-9];
    let nodes = select(mesh, lo, hi);
    mesh.add_node_set(name, nodes).unwrap();
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Full,
    BBar,
    Incompatible,
}

struct Lib {
    mesh: SolidMesh,
    form: Form,
    rule: IncompatibleStabilisation,
    material: Material,
    constraints: Vec<(&'static str, Vec<usize>, f64)>,
    loads: Vec<Load>,
}

impl Lib {
    fn model(&self) -> SolidModel {
        let mut mesh = self.mesh.clone();
        match self.form {
            Form::Full => {}
            Form::BBar => mesh
                .set_block_property(0, rcfd_fem::nonlinear_md::block_property())
                .unwrap(),
            Form::Incompatible => mesh
                .set_block_property(0, BlockProperty::solid(SolidFormulation::Incompatible))
                .unwrap(),
        }
        let mut m = SolidModel::new(mesh);
        m.set_incompatible_stabilisation(self.rule);
        m.add_material("all", self.material.clone()).unwrap();
        for (set, comps, value) in &self.constraints {
            for &c in comps {
                m.add_constraint(Constraint::displacement(set, c, *value)).unwrap();
            }
        }
        for l in &self.loads {
            m.add_load(l.clone()).unwrap();
        }
        m
    }
}

fn nh() -> Material {
    Material::hyperelastic(HyperelasticEnergy::neo_hookean(1.0e6, 3.0e6).unwrap(), 1100.0).unwrap()
}

fn cantilever_lib(mesh: SolidMesh, zp: f64, form: Form, rule: IncompatibleStabilisation, material: Material) -> Lib {
    let mut mesh = mesh;
    add_point(&mut mesh, "root_n0", [0.0, 0.0, zp]);
    add_point(&mut mesh, "root_n1", [0.0, 0.1, zp]);
    Lib {
        mesh,
        form,
        rule,
        material,
        constraints: vec![
            ("root_n0", vec![1, 2], 0.0),
            ("root_n1", vec![2], 0.0),
            ("xmin", vec![0], 0.0),
        ],
        loads: vec![Load::traction("xmax", [0.0, 0.0, -100.0])],
    }
}

fn fb1_lib() -> (Lib, NewtonOptions) {
    let lib = cantilever_lib(
        hex_box([0.0; 3], [2.0, 0.1, 0.1], [20, 2, 2]).unwrap(),
        0.05,
        Form::Full,
        IncompatibleStabilisation::Off,
        nh(),
    );
    let mut o = NewtonOptions::new(4).factor(DirectFactor::Envelope);
    o.residual_tolerance = 1e-9;
    o.energy_tolerance = 1e-12;
    (lib, o)
}

fn symmetry_lib(mesh: SolidMesh, material: Material, form: Form, last: (&'static str, usize, f64)) -> Lib {
    Lib {
        mesh,
        form,
        rule: IncompatibleStabilisation::Off,
        material,
        constraints: vec![
            ("xmin", vec![0], 0.0),
            ("ymin", vec![1], 0.0),
            ("zmin", vec![2], 0.0),
            (last.0, vec![last.1], last.2),
        ],
        loads: vec![],
    }
}

fn fb2_lib() -> (Lib, NewtonOptions) {
    let mr = Material::hyperelastic(HyperelasticEnergy::mooney_rivlin(3.0e5, 2.0e5, 5.0e7).unwrap(), 1100.0).unwrap();
    let lib = symmetry_lib(
        hex_box([0.0; 3], [1.0; 3], [4, 4, 4]).unwrap(),
        mr,
        Form::BBar,
        ("zmax", 2, -0.2),
    );
    (
        lib,
        NewtonOptions::new(5).factor(DirectFactor::SupernodalNestedDissection),
    )
}

fn fb3_lib() -> (Lib, NewtonOptions) {
    let lib = cantilever_lib(
        hex_box([0.0; 3], [2.0, 0.1, 0.1], [10, 1, 1]).unwrap(),
        0.0,
        Form::Incompatible,
        IncompatibleStabilisation::LinearStress,
        nh(),
    );
    (
        lib,
        NewtonOptions::new(3).factor(DirectFactor::SupernodalNestedDissection),
    )
}

fn fb4_lib() -> (Lib, NewtonOptions) {
    let mesh = upgrade_to_tet10(&tet_box([0.0; 3], [2.0, 0.1, 0.1], [10, 2, 2]).unwrap())
        .unwrap()
        .0;
    let steel = Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap();
    let mut lib = cantilever_lib(mesh, 0.05, Form::Full, IncompatibleStabilisation::Off, steel);
    lib.loads = vec![
        Load::traction("xmax", [0.0, 0.0, -2.0e6]),
        Load::gravity([0.0, 0.0, -9.81]),
    ];
    (lib, NewtonOptions::new(2))
}

fn fb5_lib(indefinite: bool) -> (Lib, NewtonOptions) {
    let mut mesh = hex_box([0.0; 3], [1.0, 0.05, 0.05], [20, 1, 1]).unwrap();
    add_point(&mut mesh, "pin0", [0.0, 0.0, 0.0]);
    add_point(&mut mesh, "pin1", [0.0, 0.05, 0.0]);
    let lib = Lib {
        mesh,
        form: Form::Incompatible,
        rule: IncompatibleStabilisation::Off,
        material: nh(),
        constraints: vec![
            ("xmin", vec![0], 0.0),
            ("pin0", vec![1, 2], 0.0),
            ("pin1", vec![2], 0.0),
            ("xmax", vec![0], -0.05),
        ],
        loads: vec![],
    };
    (lib, NewtonOptions::new(10).indefinite_tangent(indefinite))
}

const KAPPA_BLOCK: f64 = 49666666.66666662;

fn block_lib(n: usize) -> (Lib, NewtonOptions) {
    let mut mesh = hex_box([0.0; 3], [1.0; 3], [n, n, n]).unwrap();
    let punch = select(
        &mesh,
        [-1e-9, -1e-9, 0.999999999],
        [0.500000001, 0.500000001, 1.000000001],
    );
    let corner = select(&mesh, [0.999999999; 3], [1.000000001; 3]);
    mesh.add_node_set("punch", punch).unwrap();
    mesh.add_node_set("corner", corner).unwrap();
    let material =
        Material::hyperelastic(HyperelasticEnergy::neo_hookean(1.0e6, KAPPA_BLOCK).unwrap(), 1000.0).unwrap();
    let lib = Lib {
        mesh,
        form: Form::Incompatible,
        rule: IncompatibleStabilisation::LinearStress,
        material,
        constraints: vec![
            ("xmin", vec![0], 0.0),
            ("xmax", vec![0], 0.0),
            ("ymin", vec![1], 0.0),
            ("ymax", vec![1], 0.0),
            ("zmin", vec![2], 0.0),
            ("punch", vec![2], -0.1),
        ],
        loads: vec![],
    };
    let o = NewtonOptions::new(10)
        .factor(DirectFactor::SupernodalNestedDissection)
        .indefinite_tangent(true);
    (lib, o)
}

// ============================================================================ runs and the comparison

fn parse(text: &str) -> Result<SolidCase, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, &base_dir())
}

fn file_run(text: &str) -> Result<NonlinearRun, Vec<Diagnostic>> {
    let case = parse(text)?;
    run_nonlinear(case.build()?)
}

fn rel_diff(a: &[f64], b: &[f64]) -> (f64, usize) {
    let scale = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut worst = 0.0f64;
    let mut bits = 0;
    for (x, y) in a.iter().zip(b) {
        worst = worst.max((x - y).abs());
        if x.to_bits() != y.to_bits() {
            bits += 1;
        }
    }
    bits += a.len().abs_diff(b.len());
    (if scale > 0.0 { worst / scale } else { worst }, bits)
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect())
        .unwrap_or_default()
}

/// FB: the file run against the library result, displacements, reactions, increments and the report's increments.
fn compare(c: &mut Checks, id: &str, file: &NonlinearRun, lib: &NonlinearResult) {
    let (du, bu) = rel_diff(
        file.result.result.displacement_values(),
        lib.result.displacement_values(),
    );
    c.at_most(&format!("{id} displacement"), du, 1e-12);
    println!(
        "{id} displacement components whose bits differ: {bu} of {}",
        lib.result.displacement_values().len()
    );
    let empty: &[f64] = &[];
    let (dr, br) = rel_diff(
        file.result.result.reactions().unwrap_or(empty),
        lib.result.reactions().unwrap_or(empty),
    );
    c.at_most(&format!("{id} reactions"), dr, 1e-12);
    println!("{id} reaction components whose bits differ: {br}");
    let fs = &file.result.steps;
    let same_steps = fs.len() == lib.steps.len()
        && fs.iter().zip(&lib.steps).all(|(a, b)| {
            a.step == b.step
                && a.halvings == b.halvings
                && a.load_factor.to_bits() == b.load_factor.to_bits()
                && rel_diff(&a.residuals, &b.residuals).1 == 0
                && rel_diff(&a.energies, &b.energies).1 == 0
        });
    c.holds(
        &format!("{id} increments"),
        same_steps,
        &format!(
            "{} increments from the file, {} from the library",
            fs.len(),
            lib.steps.len()
        ),
    );
    let rep = file.report["increments"].as_array().cloned().unwrap_or_default();
    let same_report = rep.len() == lib.steps.len()
        && rep.iter().zip(&lib.steps).all(|(r, s)| {
            r["step"].as_u64() == Some(s.step as u64)
                && r["halvings"].as_u64() == Some(s.halvings as u64)
                && r["iterations"].as_u64() == Some(s.energies.len() as u64)
                && r["load_factor"].as_f64().map(f64::to_bits) == Some(s.load_factor.to_bits())
                && rel_diff(&f64s(&r["residuals"]), &s.residuals).1 == 0
                && rel_diff(&f64s(&r["energies"]), &s.energies).1 == 0
        });
    c.holds(
        &format!("{id} report increments"),
        same_report,
        "equal to the LoadStep records",
    );
    let full = lib.steps.last().is_some_and(|s| s.load_factor == 1.0);
    c.holds(&format!("{id} full load"), full, "the last increment at load factor 1");
}

fn bit_row(c: &mut Checks, id: &str, text: &str, lib: (Lib, NewtonOptions)) -> Option<NonlinearRun> {
    let t0 = Instant::now();
    let file = file_run(text);
    let t1 = t0.elapsed().as_secs_f64();
    let model = lib.0.model();
    let lib_run = solve(&model, &[], &[], &lib.1);
    println!(
        "{id}: file run {t1:.1} s, library run {:.1} s",
        t0.elapsed().as_secs_f64() - t1
    );
    match (file, lib_run) {
        (Ok(f), Ok(l)) => {
            compare(c, id, &f, &l);
            Some(f)
        }
        (f, l) => {
            c.holds(
                id,
                false,
                &format!(
                    "file {:?}, library {:?}",
                    f.as_ref().err(),
                    l.as_ref().err().map(|e| e.to_string())
                ),
            );
            None
        }
    }
}

#[test]
fn fb_file_against_library() {
    let mut c = Checks::new();
    let fb1 = bit_row(&mut c, "FB1", &fb1_text(), fb1_lib());
    bit_row(&mut c, "FB2", &fb2_text(), fb2_lib());
    bit_row(&mut c, "FB3", &fb3_text(), fb3_lib());
    bit_row(&mut c, "FB4", &fb4_text(), fb4_lib());
    // FB5-D: both fail, the file at `nonlinear` with the library's text, which names a singular tangent.
    let file = file_run(&fb5_text(false));
    let (lib, o) = fb5_lib(false);
    let lib_run = solve(&lib.model(), &[], &[], &o);
    match (&file, &lib_run) {
        (Err(d), Err(e)) => {
            let text = e.to_string();
            let ok =
                d.len() == 1 && d[0].path == "nonlinear" && d[0].message == text && text.contains("singular tangent");
            c.holds("FB5-D", ok, &format!("file {:?}; library {text}", d));
        }
        _ => c.holds(
            "FB5-D",
            false,
            &format!("file ok {}, library ok {}", file.is_ok(), lib_run.is_ok()),
        ),
    }
    bit_row(&mut c, "FB5-I", &fb5_text(true), fb5_lib(true));
    bit_row(&mut c, "FB6", &block_text(8), block_lib(8));
    // NC2: the comparison sees a change of the step count.
    if let Some(f) = fb1 {
        let (lib, mut o) = fb1_lib();
        o.steps = 2;
        match solve(&lib.model(), &[], &[], &o) {
            Ok(l) => {
                let (_, bits) = rel_diff(f.result.result.displacement_values(), l.result.displacement_values());
                c.above("NC2 displacement components whose bits differ", bits as f64, 0.0);
            }
            Err(e) => c.holds("NC2", false, &e.to_string()),
        }
    } else {
        c.holds("NC2", false, "FB1 did not run");
    }
    c.finish();
}

/// `P_11` of uniaxial stress at the stretch `l1` (ADR 0867 arithmetic 2).
fn p11(mu: f64, kappa: f64, l1: f64) -> f64 {
    let g = |l2: f64| {
        let j = l1 * l2 * l2;
        kappa * j * (j - 1.0) - mu / 3.0 * j.powf(-2.0 / 3.0) * (l1 * l1 - l2 * l2)
    };
    let (mut a, mut b) = (0.5, l1);
    assert!(g(a) < 0.0 && g(b) > 0.0);
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if g(m) < 0.0 {
            a = m;
        } else {
            b = m;
        }
        if (b - a) <= 1e-15 * b {
            break;
        }
    }
    let l2 = 0.5 * (a + b);
    let j = l1 * l2 * l2;
    mu * j.powf(-2.0 / 3.0) * (l1 * l1 - l2 * l2) / l1
}

#[test]
fn c_closed_form() {
    let mut c = Checks::new();
    match file_run(&c1_text()) {
        Ok(run) => {
            let r = run.report["reactions"]["d_xmax"][0].as_f64().unwrap_or(f64::NAN);
            let p = p11(1.0e6, 3.0e6, 1.2);
            println!("C1: reaction {r:e}, P_11 A {p:e}");
            c.at_most("C1 relative error", (r / p - 1.0).abs(), 1e-8);
            let q = p11(3.0e6, 1.0e6, 1.2);
            c.above(
                "NC3 relative error with mu and kappa swapped",
                (r / q - 1.0).abs(),
                1e-2,
            );
            let inc = run.report["increments"].as_array().cloned().unwrap_or_default();
            let want = [0.25, 0.5, 0.75, 1.0];
            let ok = inc.len() == 4
                && inc.iter().zip(want).all(|(i, w)| {
                    i["load_factor"].as_f64() == Some(w)
                        && i["halvings"].as_u64() == Some(0)
                        && i["iterations"].as_u64() == Some(f64s(&i["energies"]).len() as u64)
                        && f64s(&i["residuals"]).len() == f64s(&i["energies"]).len() + 1
                });
            c.holds(
                "C2",
                ok,
                &format!(
                    "{} increments: {:?}",
                    inc.len(),
                    inc.iter().map(|i| &i["load_factor"]).collect::<Vec<_>>()
                ),
            );
        }
        Err(d) => c.holds("C1", false, &format!("{d:?}")),
    }
    c.finish();
}

/// The diagnostics of a text: from the reader, else from the build; empty when both accept it.
fn refusal(text: &str) -> Vec<Diagnostic> {
    match parse(text) {
        Err(d) => d,
        Ok(case) => case.build().err().unwrap_or_default(),
    }
}

fn line_of_marker(text: &str, marker: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(marker))
        .map(|i| i + 1)
}

#[test]
fn rf_refusals() {
    let mut c = Checks::new();
    let base = fb1_text();
    let nl = "[nonlinear]\nsteps = 4\n";
    assert!(base.contains(nl));
    let add = |extra: &str| base.replace(nl, &format!("{nl}{extra}\n"));
    let set = |from: &str, to: &str| {
        assert!(base.contains(from), "{from}");
        base.replace(from, to)
    };
    let rows: Vec<(String, &str, &str)> = vec![
        (set("steps = 4\n", ""), "nonlinear.steps", "[nonlinear]"),
        (set("steps = 4", "steps = 0"), "nonlinear.steps", "steps"),
        (set("steps = 4", "steps = 2.5"), "nonlinear.steps", "steps"),
        (add("line_search = true"), "nonlinear.line_search", "line_search"),
        (
            set("factor = \"envelope\"", "factor = \"lu\""),
            "nonlinear.factor",
            "factor",
        ),
        (add("formulation = \"bbar\""), "nonlinear.formulation", "formulation"),
        (
            add("formulation = \"incompatible\"\nstabilisation = \"rule_l\""),
            "nonlinear.stabilisation",
            "stabilisation",
        ),
        (
            add("stabilisation = \"linear_stress\""),
            "nonlinear.stabilisation",
            "stabilisation",
        ),
        (
            add("formulation = \"full\"\nstabilisation = \"off\""),
            "nonlinear.stabilisation",
            "stabilisation",
        ),
        (
            set("residual_tolerance = 1e-9", "residual_tolerance = 0.0"),
            "nonlinear.residual_tolerance",
            "residual_tolerance",
        ),
        (
            set("energy_tolerance = 1e-12", "energy_tolerance = -1e-10"),
            "nonlinear.energy_tolerance",
            "energy_tolerance",
        ),
        (
            set("residual_tolerance = 1e-9", "residual_tolerance = inf"),
            "nonlinear.residual_tolerance",
            "residual_tolerance",
        ),
        (add("max_iterations = 0"), "nonlinear.max_iterations", "max_iterations"),
        (add("max_halvings = -1"), "nonlinear.max_halvings", "max_halvings"),
        (
            add("indefinite_tangent = 1"),
            "nonlinear.indefinite_tangent",
            "indefinite_tangent",
        ),
        (
            format!("{base}\n[analysis]\ntype = \"static\"\n"),
            "analysis",
            "[analysis]",
        ),
        (format!("{base}\n[solver]\nmethod = \"direct\"\n"), "solver", "[solver]"),
        (format!("{base}\n[buckling]\nfactors = 1\n"), "buckling", "[buckling]"),
        (
            format!("{base}\n[reduction]\ninterface = \"xmax\"\n"),
            "reduction",
            "[reduction]",
        ),
        (
            format!("{base}\n[superelements.p]\nfile = \"p.cms\"\nset = \"xmax\"\n"),
            "superelements",
            "[superelements.p]",
        ),
        (
            add("formulation = \"incompatible\"")
                .replace("density = 1100.0\n", "density = 1100.0\nformulation = \"bbar\"\n"),
            "nonlinear.formulation",
            "formulation = \"incompatible\"",
        ),
        (
            add("formulation = \"incompatible\"").replace("element = \"hex8\"", "element = \"tet10\""),
            "nonlinear.formulation",
            "formulation = \"incompatible\"",
        ),
    ];
    let mut met = 0;
    for (k, (text, path, marker)) in rows.iter().enumerate() {
        let line = line_of_marker(text, marker);
        let d = refusal(text);
        let hit = d.iter().find(|x| x.path == *path && x.line == line);
        let ok = hit.is_some();
        met += usize::from(ok);
        println!(
            "RF {}: {path} at line {line:?}: {} ({:?})",
            k + 1,
            if ok { "met" } else { "MISSED" },
            d.iter()
                .map(|x| format!("{} | {:?} | {}", x.path, x.line, x.message))
                .collect::<Vec<_>>()
        );
    }
    c.holds("RF", met == rows.len(), &format!("{met} of {}", rows.len()));
    // NC1: the files of the checks are accepted.
    let files = [
        ("FB1", fb1_text()),
        ("FB2", fb2_text()),
        ("FB3", fb3_text()),
        ("FB4", fb4_text()),
        ("FB5-D", fb5_text(false)),
        ("FB5-I", fb5_text(true)),
        ("FB6", block_text(8)),
        ("H1", block_text(16)),
        ("C1", c1_text()),
    ];
    let mut ok = 0;
    for (id, text) in &files {
        let d = refusal(text);
        println!("NC1 {id}: {} diagnostics {d:?}", d.len());
        ok += usize::from(d.is_empty());
    }
    c.holds("NC1", ok == files.len(), &format!("{ok} of {}", files.len()));
    c.finish();
}

#[test]
fn g_schema_and_report() {
    let mut c = Checks::new();
    // R1: the report, the .vtu and the refusal by run_solid_case_file.
    let dir = out_dir("r1");
    let path = dir.join("fb1.toml");
    std::fs::write(
        &path,
        format!("{}\n[output]\nvtu = \"fb1.vtu\"\nreport = \"fb1.json\"\n", fb1_text()),
    )
    .unwrap();
    match run_solid_case_any(&path, Some(&dir)) {
        Ok(CaseRun::Nonlinear(run)) => {
            let r = &run.report;
            let keys = [
                "format",
                "title",
                "mesh",
                "analysis",
                "unknowns",
                "displacement",
                "reactions",
                "solver",
                "increments",
                "outputs",
            ];
            let has = keys.iter().all(|k| r.get(*k).is_some());
            let ok = has
                && r["analysis"] == "nonlinear_static"
                && r.get("stress").is_none()
                && r["solver"]["name"] == "newton"
                && r["solver"]["factor"] == "envelope";
            c.holds(
                "R1 report",
                ok,
                &format!(
                    "keys {:?}",
                    r.as_object().map(|m| m.keys().cloned().collect::<Vec<_>>())
                ),
            );
            let vtu = std::fs::read_to_string(dir.join("fb1.vtu")).unwrap_or_default();
            c.holds(
                "R1 vtu",
                vtu.contains("Name=\"displacement\""),
                "the point array displacement",
            );
        }
        Ok(_) => c.holds("R1", false, "not a nonlinear run"),
        Err(d) => c.holds("R1", false, &format!("{d:?}")),
    }
    match run_solid_case_file(&path, Some(&dir)) {
        Err(d) => {
            let ok = d
                .iter()
                .any(|x| x.path == "nonlinear" && x.message.contains("run_solid_case_any"));
            c.holds("R1 run_solid_case_file", ok, &format!("{d:?}"));
        }
        Ok(_) => c.holds("R1 run_solid_case_file", false, "accepted"),
    }
    // DOC1: the page names the table and its keys.
    let page =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/solid-case-file.md")).unwrap();
    let names = [
        "`[nonlinear]`",
        "`steps`",
        "`max_iterations`",
        "`residual_tolerance`",
        "`energy_tolerance`",
        "`max_halvings`",
        "`factor`",
        "`indefinite_tangent`",
        "`formulation`",
        "`stabilisation`",
        "`increments`",
        "`incompatible`",
        "`linear_stress`",
        "`supernodal`",
    ];
    let missing: Vec<&str> = names.iter().copied().filter(|n| !page.contains(n)).collect();
    c.holds("DOC1", missing.is_empty(), &format!("missing {missing:?}"));
    c.finish();
}

/// H1 and H2: the 16^3 block of ADR 0694 from the file (heavy, run once).
#[test]
#[ignore = "heavy record (ADR 0867 H1, H2): the 16^3 block, file and library, minutes"]
fn h_block16_heavy() {
    let mut c = Checks::new();
    let t0 = Instant::now();
    let run = bit_row(&mut c, "H1", &block_text(16), block_lib(16));
    println!("H1: total {:.1} s", t0.elapsed().as_secs_f64());
    if let Some(run) = run {
        let r = run.report["reactions"]["f_punch"][2].as_f64().unwrap_or(f64::NAN) / 1.0e6;
        let m = &run.setup.model;
        let corner = m.mesh().node_set("corner").unwrap()[0];
        let w = run.result.result.displacement(corner)[2];
        println!("H2: R/mu = {:.10}, w_c = {:.10}", -r, w);
        c.at_most("H2 R/mu relative to 0.33937627", (-r / 0.33937627 - 1.0).abs(), 3e-8);
        c.at_most("H2 w_c relative to 0.06245308", (w / 0.06245308 - 1.0).abs(), 1.6e-7);
    }
    c.finish();
}
