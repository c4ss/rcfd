//! F-533 (ADR 1271): `fatigue.fields` of the solid case file. The plate with a hole of ADR 0449, its mesh in a native mesh
//! file, run from a case text: the point arrays `life`, `damage_rate` and `safety_factor` of the `.vtu` against the library's
//! `FatigueField` (A0 to A3, E1, E2, N1) and the hand values (K1, K2); the refusals (R1 to R3); the bytes without the key
//! (D2). Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::fatigue::{Equivalent, FatigueField, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve};
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions};
use rcfd_fem::hex20::{faces, upgrade_to_hex20_mapped};
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.6e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------- the plate of ADR 0449

const HR: f64 = 0.005;
const HA: f64 = 0.1;
const HB: f64 = 0.05;
const HT: f64 = 0.001;
const S0: f64 = 50e6;
const SM: f64 = 100e6;
const SM_REFUSED: f64 = 250e6;
const SF: f64 = 900e6;
const BB: f64 = -0.09;
const SU: f64 = 600e6;
const W: f64 = 100.0;
const DESIGN: f64 = 1e6;
const ENDURANCE: f64 = 60e6;

fn plate_map(p: Vec3) -> Vec3 {
    let (s, q) = (p[0], p[1]);
    let (circle, outer) = if q == 1.0 {
        ([0.0, HR], [0.0, HB])
    } else {
        let th = 0.5 * PI * q;
        let ell = q * (HA + HB);
        let o = if ell <= HB { [HA, ell] } else { [HA - (ell - HB), HB] };
        ([HR * th.cos(), HR * th.sin()], o)
    };
    let g = ((4.0 * s).exp() - 1.0) / (4f64.exp() - 1.0);
    [
        circle[0] + g * (outer[0] - circle[0]),
        circle[1] + g * (outer[1] - circle[1]),
        p[2],
    ]
}

fn plate_mesh() -> SolidMesh {
    let (mut mesh, _) =
        upgrade_to_hex20_mapped(&hex_box([0.0; 3], [1.0, 1.0, HT], [24, 24, 1]).unwrap(), plate_map).unwrap();
    let right: Vec<_> = mesh
        .surface_set("xmax")
        .unwrap()
        .iter()
        .copied()
        .filter(|f| {
            let nodes = mesh.element_nodes(f.element);
            faces()[f.face]
                .iter()
                .all(|&a| (mesh.nodes()[nodes[a]][0] - HA).abs() <= 1e-12)
        })
        .collect();
    assert_eq!(right.len(), 8, "faces on x = A");
    mesh.add_surface_set("right", right).unwrap();
    mesh
}

fn plate(traction: f64) -> SolidModel {
    let mut m = SolidModel::new(plate_mesh());
    m.add_material("all", Material::isotropic_elastic(2e11, 0.0, 7850.0, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("ymax", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    m.add_load(Load::traction("right", [traction, 0.0, 0.0])).unwrap();
    m
}

type Nodal = Vec<[f64; 6]>;

fn nodal(model: &SolidModel, field: &IntegrationPointField, v: &[[f64; 6]]) -> Nodal {
    nodal_average(model, field, v, None)
        .unwrap()
        .into_iter()
        .map(|s| s.unwrap())
        .collect()
}

fn mean_stress(traction: f64) -> Nodal {
    let m = plate(traction);
    let r = solve_static(&m, &StaticOptions::default()).unwrap();
    let f = IntegrationPointField::from_result(&m, &r).unwrap();
    nodal(&m, &f, f.stress())
}

/// The library's nodal stresses of the plate: the mean at 100 MPa, the real and the imaginary part at 50 MPa.
fn library() -> &'static (Nodal, Nodal, Nodal) {
    static S: OnceLock<(Nodal, Nodal, Nodal)> = OnceLock::new();
    S.get_or_init(|| {
        let m = plate(S0);
        let dh = DirectHarmonic::new(&m, &DirectHarmonicOptions::new()).unwrap();
        let resp = dh.response(&HarmonicLoad::from_model(&m).unwrap(), W).unwrap();
        let st = dh.stress(&m, &resp).unwrap();
        let f = IntegrationPointField::compute(&m, &resp.re).unwrap();
        (mean_stress(SM), nodal(&m, &f, &st.re), nodal(&m, &f, &st.im))
    })
}

fn spec(kind: MeanStress, endurance: Option<f64>) -> FatigueSpec {
    let mut c = SnCurve::basquin(SF, BB).unwrap();
    if let Some(e) = endurance {
        c = c.with_endurance(e).unwrap();
    }
    FatigueSpec::new(c, MeanStressCorrection::new(kind), Equivalent::VonMises).with_design_life(DESIGN)
}

const GOODMAN: MeanStress = MeanStress::Goodman { ultimate: SU };

fn library_field(kind: MeanStress, endurance: Option<f64>) -> FatigueField {
    let (m, re, im) = library();
    FatigueField::harmonic(&spec(kind, endurance), Some(m), re, im, W / (2.0 * PI)).unwrap()
}

fn lives(f: &FatigueField) -> Vec<f64> {
    f.points.iter().map(|p| p.life).collect()
}

fn rates(f: &FatigueField) -> Vec<f64> {
    (0..f.points.len()).map(|p| f.damage_rate(p)).collect()
}

fn factors(f: &FatigueField) -> Vec<f64> {
    f.points.iter().map(|p| p.safety_factor.unwrap()).collect()
}

// ------------------------------------------------------------------------------------------------- the case file

const MEAN_KEYS: &str = "mean_stress = \"goodman\"\nultimate_strength = \"600 MPa\"";

/// The case of ADR 1271: the mean traction, the lines of the correction, further lines of `[fatigue]`, `output.vtu`.
fn case_text(mean: f64, correction: &str, extra: &str, vtu: &str) -> String {
    format!(
        "title = \"plate with a hole\"\n\n[mesh]\nsource = \"file\"\nfile = \"plate.rcfdmesh\"\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
         [constraints.a]\nset = \"ymin\"\ncomponents = [\"y\"]\n\n[constraints.b]\nset = \"ymax\"\ncomponents = [\"x\"]\n\n\
         [constraints.c]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n\
         [loads.alternating]\nkind = \"traction\"\nset = \"right\"\ntraction = [{S0:?}, 0.0, 0.0]\n\n\
         [loads.mean]\nkind = \"traction\"\nset = \"right\"\ntraction = [{mean:?}, 0.0, 0.0]\n\n\
         [fatigue]\nmean_loads = [\"mean\"]\nalternating_loads = [\"alternating\"]\nfrequency = {W:?}\n\
         fatigue_strength = \"900 MPa\"\nfatigue_exponent = {BB:?}\n{correction}\n{extra}\n\n[output]\nvtu = \"{vtu}\"\n"
    )
}

/// Writes the mesh and the text into a folder of its own and runs it; the output folder is empty before the run.
fn run(tag: &str, text: &str) -> (PathBuf, Result<(String, Value), Vec<Diagnostic>>) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f533").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let mesh = NativeMesh {
        solid: Some(plate_mesh()),
        ..Default::default()
    };
    write_file(dir.join("plate.rcfdmesh"), &mesh).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    let r = run_solid_case_any(&case, Some(&out)).map(|r| {
        let CaseRun::Part2(r) = r else {
            panic!("{tag}: not a run of ADR 0872")
        };
        let mut report = r.report.clone();
        report.as_object_mut().unwrap().remove("outputs");
        (std::fs::read_to_string(out.join("result.vtu")).unwrap(), report)
    });
    (out, r)
}

fn run_ok(tag: &str, extra: &str) -> (String, Value) {
    let text = case_text(SM, MEAN_KEYS, extra, "result.vtu");
    run(tag, &text).1.unwrap_or_else(|d| panic!("{tag}: {d:?}"))
}

const ALL: &str = "design_life = 1.0e6\nfields = true";

/// The run of the plate with the three fields.
fn full() -> &'static (String, Value) {
    static S: OnceLock<(String, Value)> = OnceLock::new();
    S.get_or_init(|| run_ok("full", ALL))
}

// ------------------------------------------------------------------------------------------------- reading the .vtu

/// The `<DataArray>` elements of the point data: name, components, the whole element text, the numbers.
fn point_arrays(vtu: &str) -> Vec<(String, usize, String, Vec<f64>)> {
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let attr = |head: &str, key: &str| -> String {
        let s = head.find(&format!("{key}=\"")).unwrap() + key.len() + 2;
        head[s..].split('"').next().unwrap().to_string()
    };
    block
        .split("<DataArray")
        .skip(1)
        .map(|e| {
            let (head, rest) = e.split_once('>').unwrap();
            let body = rest.split("</DataArray>").next().unwrap();
            (
                attr(head, "Name"),
                attr(head, "NumberOfComponents").parse().unwrap(),
                format!("<DataArray{e}"),
                body.split_whitespace().map(|x| x.parse().unwrap()).collect(),
            )
        })
        .collect()
}

fn array(vtu: &str, name: &str) -> Vec<f64> {
    let a = point_arrays(vtu).into_iter().find(|a| a.0 == name);
    a.unwrap_or_else(|| panic!("no array {name}")).3
}

/// The largest relative difference; two equal infinities are equal, an infinity against a number is infinite.
fn largest(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).fold(0.0, |m, (x, y)| {
        let d = if x == y {
            0.0
        } else if x.is_finite() && y.is_finite() {
            (x - y).abs() / x.abs().max(y.abs())
        } else {
            f64::INFINITY
        };
        m.max(d)
    })
}

fn against(c: &mut Checks, name: &str, a: &[f64], b: &[f64]) {
    let same = a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
    c.at_most(
        &format!("{name} ({} nodes, bits equal: {same})", a.len()),
        largest(a, b),
        1e-12,
    );
}

const NAMES: [&str; 6] = [
    "mean_displacement",
    "re_1",
    "im_1",
    "life",
    "damage_rate",
    "safety_factor",
];

#[test]
fn a0_to_a3_k_n1_the_fields_of_the_plate() {
    let mut c = Checks(Vec::new());
    let (vtu, _) = full();
    let lib = library_field(GOODMAN, None);
    let n = lib.points.len();
    let a = point_arrays(vtu);
    let names: Vec<&str> = a.iter().map(|x| x.0.as_str()).collect();
    let shape = a.iter().skip(3).all(|x| x.1 == 1 && x.3.len() == n);
    c.holds(
        "A0",
        names == NAMES && shape,
        &format!("{names:?}, {n} nodes, scalar: {shape}"),
    );
    let (life, rate, safety) = (
        array(vtu, "life"),
        array(vtu, "damage_rate"),
        array(vtu, "safety_factor"),
    );
    against(&mut c, "A1 life", &life, &lives(&lib));
    against(&mut c, "A2 damage_rate", &rate, &rates(&lib));
    against(&mut c, "A3 safety_factor", &safety, &factors(&lib));
    let mesh = plate_mesh();
    let p = lib.largest_damage().unwrap();
    let x = mesh.nodes()[p];
    c.holds(
        "K node of largest damage at (0, r)",
        x[0].abs() <= 1e-9 && (x[1] - HR).abs() <= 1e-9,
        &format!("node {p} at {x:?}"),
    );
    let (sa, sm) = (3.0 * S0, 3.0 * SM);
    let hand = (sa / (1.0 - sm / SU) / SF).powf(1.0 / BB) / 2.0;
    let r = life[p] / hand;
    c.holds(
        "K1 life over the hand life in [0.513314, 1.948124]",
        (0.513314..=1.948124).contains(&r),
        &format!("{r:.6} (life {:.6e}, hand {hand:.6e})", life[p]),
    );
    let s = SF * (2.0 * DESIGN).powf(BB);
    let hand = s / (sa + s * sm / SU);
    let r = safety[p] / hand;
    c.holds(
        "K2 safety factor over the hand value in [0.970874, 1.030928]",
        (0.970874..=1.030928).contains(&r),
        &format!("{r:.6} (factor {:.6}, hand {hand:.6})", safety[p]),
    );
    let d = largest(&life, &lives(&library_field(MeanStress::None, None)));
    c.holds(
        "N1 life without the correction differs by > 1e-3",
        d > 1e-3,
        &format!("{d:.6e}"),
    );
    c.finish();
}

#[test]
fn e1_e2_infinite_lives_and_no_design_life() {
    let mut c = Checks(Vec::new());
    let (vtu, _) = run_ok("endurance", &format!("{ALL}\nendurance = \"60 MPa\""));
    let lib = library_field(GOODMAN, Some(ENDURANCE));
    let life = array(&vtu, "life");
    against(&mut c, "E1 life", &life, &lives(&lib));
    against(&mut c, "E1 damage_rate", &array(&vtu, "damage_rate"), &rates(&lib));
    against(
        &mut c,
        "E1 safety_factor",
        &array(&vtu, "safety_factor"),
        &factors(&lib),
    );
    let inf = life.iter().filter(|x| x.is_infinite()).count();
    c.holds(
        "E1 infinite and finite lives",
        inf > 0 && inf < life.len(),
        &format!("{inf} of {} infinite", life.len()),
    );
    let (short, _) = run_ok("no_design_life", "fields = true");
    let names: Vec<String> = point_arrays(&short).into_iter().map(|a| a.0).collect();
    let same = ["life", "damage_rate"]
        .iter()
        .all(|k| array(&short, k) == array(&full().0, k));
    c.holds(
        "E2",
        names == NAMES[..5] && same,
        &format!("{names:?}, numbers equal: {same}"),
    );
    c.finish();
}

/// The one diagnostic of a refused mean: at `fatigue`, the table's line, the point `p`; nothing written.
fn refused(c: &mut Checks, name: &str, text: &str, mean: &[[f64; 6]], strength: f64) {
    let (out, r) = run(name, text);
    let d = r.err().unwrap_or_default();
    let p = mean
        .iter()
        .position(|s| rcfd_fem::fatigue::signed_von_mises(s) >= strength);
    let line = text.lines().position(|l| l == "[fatigue]").map(|i| i + 1);
    let written = std::fs::read_dir(out).unwrap().count();
    let ok = d.len() == 1
        && d[0].path == "fatigue"
        && d[0].line == line
        && p.is_some_and(|p| d[0].message.contains(&format!("point {p}: ")))
        && d[0].message.contains("at or above the strength")
        && written == 0;
    c.holds(
        name,
        ok,
        &format!("{d:?}; first point {p:?}, line {line:?}, {written} files"),
    );
}

#[test]
fn r1_r2_a_mean_at_or_above_the_strength() {
    let mut c = Checks(Vec::new());
    refused(
        &mut c,
        "R1",
        &case_text(SM_REFUSED, MEAN_KEYS, ALL, "result.vtu"),
        &mean_stress(SM_REFUSED),
        SU,
    );
    let soderberg = "mean_stress = \"soderberg\"\nyield_strength = \"250 MPa\"";
    refused(
        &mut c,
        "R2",
        &case_text(SM, soderberg, "", "result.vtu"),
        &library().0,
        250e6,
    );
    c.finish();
}

#[test]
fn r3_refusals_of_the_key() {
    let mut c = Checks(Vec::new());
    for (name, extra, vtu, path, says) in [
        (
            "R3 number",
            "fields = 1",
            "result.vtu",
            "fatigue.fields",
            "expected boolean",
        ),
        (
            "R3 text",
            "fields = \"yes\"",
            "result.vtu",
            "fatigue.fields",
            "expected boolean",
        ),
        (
            "R3 no vtu",
            "fields = true",
            "",
            "fatigue.fields",
            "requires output.vtu",
        ),
        (
            "R3 unknown",
            "field = true",
            "result.vtu",
            "fatigue.field",
            "unknown setting",
        ),
    ] {
        let text = case_text(SM, MEAN_KEYS, extra, vtu);
        let d = match rcfd_api::solid_case::SolidCase::parse_toml_in(&text, Path::new(".")) {
            Err(d) => d,
            Ok(_) => Vec::new(),
        };
        let line = text.lines().position(|l| l == extra).map(|i| i + 1);
        let ok = d.len() == 1 && d[0].path == path && d[0].line == line && d[0].message.contains(says);
        c.holds(name, ok, &format!("{d:?}, line {line:?}"));
    }
    c.finish();
}

#[test]
fn d2_the_bytes_without_the_key() {
    let mut c = Checks(Vec::new());
    let (absent, report) = run_ok("absent", "design_life = 1.0e6");
    let (off, report_off) = run_ok("off", "design_life = 1.0e6\nfields = false");
    c.holds("D2 fields = false", off == absent, "bytes of the .vtu against no key");
    let (on, report_on) = full();
    let mut cut = on.clone();
    for (name, _, text, _) in point_arrays(on) {
        if NAMES[3..].contains(&name.as_str()) {
            assert!(cut.contains(&text), "{name}");
            cut = cut.replacen(&text, "", 1);
        }
    }
    c.holds(
        "D2 fields = true",
        cut == absent && *on != absent,
        "bytes of the .vtu without the three arrays against no key",
    );
    c.holds(
        "D2 reports",
        report == report_off && report == *report_on,
        "the three reports without `outputs`",
    );
    c.finish();
}
