//! F-1122 (ADR 1287): `[load_only.<name>]` together with `rigid_sets.<name>.element_set` (F-1121). A rigid region beside a
//! load-only block against the case with the rigid set by hand (B), its reference (R) and the closed form of the bar behind
//! it (C1, C2); the regions that share elements with the block are refused (Y, N) and shown by `validate_case` (V). Every
//! value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome};
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::mass::set_mass_properties;
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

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

const E: f64 = 2e11;
const RHO: f64 = 7850.0;
const A: f64 = 0.01;
/// The mass of the block and of the rigid stub.
const M: f64 = 78.5 + 7.85;

fn bar() -> SolidMesh {
    let mut mesh = hex_box([0.0; 3], [1.2, 0.1, 0.1], [48, 3, 2]).unwrap();
    let x = |mesh: &SolidMesh, e: usize| {
        let ids = mesh.element_nodes(e);
        ids.iter().map(|&n| mesh.nodes()[n][0]).sum::<f64>() / ids.len() as f64
    };
    for (name, lo, hi) in [
        ("bar", 0.0, 1.0),
        ("block", 1.0, 1.2),
        ("stub", 0.9, 1.0),
        ("link", 0.95, 1.1),
        ("far", 1.1, 1.2),
        ("most", 0.5, 1.2),
    ] {
        let set = (0..mesh.n_elements())
            .filter(|&e| x(&mesh, e) > lo && x(&mesh, e) < hi)
            .collect();
        mesh.add_element_set(name, set).unwrap();
    }
    let faces = mesh.surface_set("ymax").unwrap().iter().copied();
    let side = faces.filter(|f| x(&mesh, f.element) > 1.0).collect();
    mesh.add_surface_set("side", side).unwrap();
    mesh
}

const LOAD_ONLY: &str = "[load_only.tip]\nelement_set = \"block\" # tip\n";
const SIDE: &str = "[loads.side]\nkind = \"traction\"\nset = \"side\"\ntraction = [1.0e6, 2.0e6, -3.0e6]\n";
const WEIGHT: &str = "[loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n";
const MODAL: &str = "[analysis]\ntype = \"modal\"\nmodes = 4\n";

/// The rigid set of the element set `region`, with the line of its reference.
fn rigid(region: &str, reference: &str) -> String {
    format!("[rigid_sets.r]\nelement_set = \"{region}\" # r\n{reference}")
}

fn text(parts: &[&str]) -> String {
    let mut out = String::from("[mesh]\nsource = \"file\"\nfile = \"bar.rcfdmesh\"\n");
    for (name, density) in [("bar", RHO), ("block", 39250.0)] {
        out += &format!(
            "\n[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {E:?}\npoisson_ratio = 0.0\n\
             density = {density:?}\n"
        );
    }
    out += "\n[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
    for p in parts {
        out += &format!("\n{p}");
    }
    out + "\n[output]\nvtu = \"result.vtu\"\n"
}

/// A folder of its own with the mesh and the case; its output folder is empty.
fn folder(tag: &str, text: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1122r").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let native = NativeMesh {
        solid: Some(bar()),
        ..Default::default()
    };
    write_file(dir.join("bar.rcfdmesh"), &native).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    (dir.join("case.toml"), out)
}

fn run(tag: &str, text: &str) -> (PathBuf, Result<CaseRun, Vec<Diagnostic>>) {
    let (case, out) = folder(tag, text);
    let r = run_solid_case_any(&case, Some(&out));
    (out, r)
}

/// The `.vtu` bytes and the report without `outputs`.
fn results(tag: &str, text: &str) -> (Vec<u8>, Value) {
    let (out, r) = run(tag, text);
    let Ok(CaseRun::Solid(r)) = r else {
        panic!("{tag}: {:?}", r.err())
    };
    let mut report = r.report;
    report.as_object_mut().unwrap().remove("outputs").unwrap();
    (std::fs::read(out.join("result.vtu")).unwrap(), report)
}

/// The centre of mass of the stub, from the mesh with materials on the element sets `with` by a library call.
fn centre(with: &[&str]) -> Vec3 {
    let mut m = SolidModel::new(bar());
    for name in with {
        m.add_material(name, Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap())
            .unwrap();
    }
    set_mass_properties(&m, "stub").unwrap().centre
}

#[test]
#[ignore = "ADR 1287 addendum 1: record of a faulty helper, the library asks for a material on every element"]
fn b_r_a_rigid_region_beside_the_block() {
    beside(centre(&["bar"]));
}

#[test]
fn b_r_a_rigid_region_beside_the_block_corrected() {
    beside(centre(&["bar", "block"]));
}

/// B and R; `centre`: the reference written by hand.
fn beside(centre: Vec3) {
    let mut c = Checks(Vec::new());
    let left_out = format!("reference = {centre:?}\n");
    let given = "reference = [0.9, 0.0, 0.0]\n";
    for (point, by_key, by_hand) in [("left out", "", left_out.as_str()), ("given", given, given)] {
        let hand = format!(
            "[node_sets.region]\nbox_min = [0.8999, -1.0, -1.0]\nbox_max = [1.0001, 1.0, 1.0]\n\n\
             [rigid_sets.r]\nset = \"region\"\n{by_hand}"
        );
        for (name, study) in [("static", [SIDE, WEIGHT]), ("modal", [MODAL, ""])] {
            let tag = format!("B_{}_{name}", point.replace(' ', "_"));
            let key = text(&[LOAD_ONLY, &rigid("stub", by_key), study[0], study[1]]);
            let hand = text(&[LOAD_ONLY, &hand, study[0], study[1]]);
            let (a, b) = (
                results(&format!("{tag}_key"), &key),
                results(&format!("{tag}_hand"), &hand),
            );
            let detail = format!(
                "{} and {} bytes, equal: {}; reports equal: {}",
                a.0.len(),
                b.0.len(),
                a.0 == b.0,
                a.1 == b.1
            );
            c.holds(&format!("B {name}, reference {point}"), a == b, &detail);
        }
    }
    let case = folder("R", &text(&[LOAD_ONLY, &rigid("stub", ""), SIDE])).0;
    let model = SolidCase::load(case).unwrap().build().unwrap().model;
    let points: Vec<Vec3> = model
        .constraints()
        .iter()
        .filter_map(|k| match k {
            Constraint::RigidSet { reference, .. } => Some(*reference),
            _ => None,
        })
        .collect();
    println!("R: {points:?}");
    assert_eq!(points.len(), 1);
    let off = points[0].iter().zip([0.95, 0.05, 0.05]);
    c.at_most("R", off.fold(0.0, |m, (a, b)| m.max((a - b).abs())), 1e-12);
    c.finish();
}

#[test]
fn c1_c2_the_bar_behind_a_rigid_stub() {
    let mut c = Checks(Vec::new());
    let l = 0.9;
    let pull = "[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
    let gravity = WEIGHT.replace("[0.0, 0.0, -9.81]", "[9.81, 0.0, 0.0]");
    let stub = rigid("stub", "");
    let Ok(CaseRun::Solid(r)) = run("C1", &text(&[LOAD_ONLY, &stub, pull, &gravity])).1 else {
        panic!("not a static run")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not a static run")
    };
    let exact = RHO * 9.81 * l * l / (2.0 * E) + (M * 9.81 + 1e4) * l / (E * A);
    let nodes = r.setup.model.mesh().nodes().iter().enumerate();
    let ends = nodes.filter(|(_, p)| (p[0] - 0.9).abs() < 1e-9 || (p[0] - 1.0).abs() < 1e-9);
    let errors: Vec<f64> = ends
        .map(|(n, _)| (result.displacement(n)[0] / exact - 1.0).abs())
        .collect();
    assert_eq!(errors.len(), 24);
    println!("C1: exact {exact:e} m");
    c.at_most("C1", errors.into_iter().fold(0.0, f64::max), 1e-9);

    // kL tan(kL) = rho A L / M, by bisection on (0, pi/2).
    let ratio = RHO * A * l / M;
    let (mut lo, mut hi) = (0.0, 0.5 * std::f64::consts::PI);
    for _ in 0..200 {
        let m: f64 = 0.5 * (lo + hi);
        if m * m.tan() < ratio {
            lo = m;
        } else {
            hi = m;
        }
    }
    let exact = lo / l * (E / RHO).sqrt() / (2.0 * std::f64::consts::PI);
    let modal = MODAL.replace("modes = 4", "modes = 8");
    let report = results("C2", &text(&[LOAD_ONLY, &stub, &modal])).1;
    let f: Vec<f64> = report["frequencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    println!("C2: {f:?}, exact {exact} Hz");
    c.at_most(
        "C2",
        f.iter().fold(f64::INFINITY, |m, v| m.min((v / exact - 1.0).abs())),
        1e-3,
    );
    c.finish();
}

const KEY: &str = "rigid_sets.r.element_set";

fn line(t: &str, region: &str) -> Option<usize> {
    let l = format!("element_set = \"{region}\" # r");
    Some(t.lines().position(|x| x == l).expect("the line of the key") + 1)
}

#[test]
fn y_n_a_region_with_load_only_elements() {
    let mut c = Checks(Vec::new());
    for (region, reference) in [
        ("block", ""),
        ("far", ""),
        ("link", ""),
        ("most", "reference = [0.5, 0.0, 0.0]\n"),
    ] {
        let entry = rigid(region, reference);
        let t = text(&[LOAD_ONLY, &entry, WEIGHT]);
        let (out, r) = run(&format!("Y_{region}"), &t);
        let files = std::fs::read_dir(out).unwrap().count();
        let errs = r.err().unwrap_or_default();
        let ok = errs.len() == 1
            && errs[0].path == KEY
            && errs[0].line == line(&t, region)
            && errs[0].message.contains("are load-only")
            && files == 0;
        c.holds(&format!("Y {region}"), ok, &format!("{files} files, {errs:?}"));
        let without = folder(&format!("N_{region}"), &text(&[&entry, WEIGHT])).0;
        let built = SolidCase::load(without).unwrap().build();
        c.holds(
            &format!("N {region}"),
            built.is_ok(),
            &format!("built without the block's key: {}", built.is_ok()),
        );
    }
    c.finish();
}

#[test]
fn v_validate_case() {
    let mut c = Checks(Vec::new());
    for (region, conflicts) in [("block", 1), ("link", 0)] {
        let t = text(&[LOAD_ONLY, &rigid(region, ""), WEIGHT]);
        let dir = folder(&format!("V_{region}"), &t).0.parent().unwrap().to_path_buf();
        let input = Input {
            text: &t,
            is_json: false,
            solid: true,
            base_dir: &dir,
            root: &dir,
            confine: &|_, _| Ok(()),
        };
        let all = validate(&input).diagnostics;
        let of = |code: &str| -> Vec<&Value> { all.iter().filter(|d| d["code"] == code).collect() };
        let (roles, build) = (of("VC260"), of("VS110"));
        let both = roles
            .iter()
            .all(|d| d["region"] == region && d["paths"] == json!([KEY, "load_only.tip.element_set"]));
        c.holds(
            &format!("V {region}, VC260"),
            roles.len() == conflicts && both,
            &format!("{roles:?}"),
        );
        let ok = build.len() == 1 && build[0]["path"] == KEY && build[0]["line"] == json!(line(&t, region));
        c.holds(&format!("V {region}, VS110"), ok, &format!("{build:?}"));
    }
    c.finish();
}
