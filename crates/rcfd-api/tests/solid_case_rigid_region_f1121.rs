//! F-1121 (ADR 1280): `rigid_sets.<name>.element_set` of the solid case file. The block and the bar of ADR 1280, their meshes
//! written as native mesh files, run from case texts: the rigid set the key makes (C1, C2); the bytes against the table
//! written by hand (B1 to B3, N2); the approach of the stiffened region (S1 to S6, M1); the region's mass in the modes at
//! rest and spinning (K1 to K4, N1); the refusals (R1, V1). Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidAnalysis, SolidCase, SolidOutcome};
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::mass::set_mass_properties;
use rcfd_fem::solve::solve_static;
use rcfd_fem::{Constraint, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::f64::consts::PI;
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
    fn within(&mut self, name: &str, value: f64, lo: f64, hi: f64) {
        let ok = (lo..=hi).contains(&value);
        self.holds(name, ok, &format!("{value:.6} (limit [{lo}, {hi}])"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------------- the meshes

/// Hex8 of the unit section, 2 x 2, with the planes `xs`; each element set holds the elements between two planes.
fn mesh(xs: &[f64], sets: &[(&str, usize, usize)]) -> SolidMesh {
    let n = xs.len() - 1;
    let unit = hex_box([0.0; 3], [n as f64, 1.0, 1.0], [n, 2, 2]).unwrap();
    let at = |p: &Vec3| [xs[p[0].round() as usize], p[1], p[2]];
    let mut m = SolidMesh::new(unit.nodes().iter().map(at).collect()).unwrap();
    for b in unit.blocks() {
        m.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for s in unit.node_set_names() {
        m.add_node_set(s, unit.node_set(s).unwrap().to_vec()).unwrap();
    }
    for s in unit.surface_set_names() {
        m.add_surface_set(s, unit.surface_set(s).unwrap().to_vec()).unwrap();
    }
    for &(name, lo, hi) in sets {
        let inside = |e: &usize| {
            let nodes = unit.element_nodes(*e);
            let x = nodes.iter().map(|&a| unit.nodes()[a][0]).sum::<f64>() / nodes.len() as f64;
            x > lo as f64 && x < hi as f64
        };
        m.add_element_set(name, (0..unit.n_elements()).filter(inside).collect())
            .unwrap();
    }
    m
}

const L: f64 = 0.0625;

fn block_mesh() -> SolidMesh {
    mesh(
        &[0.0, L, L + 0.5, L + 1.0],
        &[("layer", 0, 1), ("inner", 1, 2), ("outer", 2, 3), ("region", 1, 3)],
    )
}

/// The block with a further layer and a further cube (B3).
fn two_mesh() -> SolidMesh {
    mesh(
        &[0.0, L, L + 0.5, L + 1.0, 1.125, 2.0],
        &[
            ("layer", 0, 1),
            ("inner", 1, 2),
            ("outer", 2, 3),
            ("region", 1, 3),
            ("rest", 3, 5),
        ],
    )
}

fn bar_mesh() -> SolidMesh {
    mesh(
        &[0.0, 0.5, 1.5, 2.5, 3.5, 4.5, 5.0],
        &[("root", 0, 1), ("region", 1, 5), ("tip", 5, 6)],
    )
}

// ------------------------------------------------------------------------------------------------------- the cases

const E0: f64 = 2e11;
const RHO: f64 = 7850.0;
const RHO_OUTER: f64 = 2700.0;

fn material(name: &str, e: f64, nu: f64, rho: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\ndensity = {rho:?}\n\n"
    )
}

const FILE: &str = "title = \"rigid region\"\n\n[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n";
const PULL: &str = "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 5.0e5, 1.0e6]\n\n";

/// The block with the region at `f` times the modulus, the rigid tables and the analysis tables.
fn block(f: f64, rigid: &str, analysis: &str) -> String {
    format!(
        "{FILE}{}{}{}[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{rigid}\n{analysis}",
        material("layer", E0, 0.3, RHO),
        material("inner", f * E0, 0.3, RHO),
        material("outer", f * E0, 0.3, RHO_OUTER),
    )
}

const KEY: &str = "[rigid_sets.r]\nelement_set = \"region\"\n";

fn by_box(name: &str, hi: f64) -> String {
    format!("[node_sets.{name}]\nbox_min = [0.05, -1.0, -1.0]\nbox_max = [{hi:?}, 2.0, 2.0]\n\n")
}

fn by_hand(name: &str, set: &str, at: Vec3) -> String {
    format!("[rigid_sets.{name}]\nset = \"{set}\"\nreference = {at:?}\n\n")
}

fn dir_of(tag: &str, m: &SolidMesh) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1121").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let native = NativeMesh {
        solid: Some(m.clone()),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    dir
}

fn try_run(tag: &str, m: &SolidMesh, text: &str) -> (PathBuf, Result<CaseRun, Vec<Diagnostic>>) {
    let dir = dir_of(tag, m);
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    let out = dir.join("out");
    let r = run_solid_case_any(&case, Some(&out));
    (out, r)
}

fn run(tag: &str, m: &SolidMesh, text: &str) -> CaseRun {
    try_run(tag, m, text).1.unwrap_or_else(|d| panic!("{tag}: {d:?}"))
}

/// The files of a run by name; the report without its `outputs` (they hold the folder).
fn files(tag: &str, m: &SolidMesh, text: &str) -> Vec<(String, Vec<u8>)> {
    let (out, r) = try_run(tag, m, text);
    r.unwrap_or_else(|d| panic!("{tag}: {d:?}"));
    let mut all: Vec<(String, Vec<u8>)> = std::fs::read_dir(out)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let mut bytes = std::fs::read(&p).unwrap();
            if name == "report.json" {
                let mut v: Value = serde_json::from_slice(&bytes).unwrap();
                v.as_object_mut().unwrap().remove("outputs");
                bytes = serde_json::to_vec(&v).unwrap();
            }
            (name, bytes)
        })
        .collect();
    all.sort();
    assert!(!all.is_empty(), "{tag}: no file");
    all
}

fn same(c: &mut Checks, name: &str, a: &[(String, Vec<u8>)], b: &[(String, Vec<u8>)]) {
    let list: Vec<String> = a.iter().map(|(n, v)| format!("{n} {} bytes", v.len())).collect();
    c.holds(name, a == b, &format!("{} equal: {}", list.join(", "), a == b));
}

fn static_run(tag: &str, m: &SolidMesh, text: &str) -> (Vec<f64>, f64) {
    let CaseRun::Solid(r) = run(tag, m, text) else {
        panic!("{tag}: not a plain run")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("{tag}: not static")
    };
    let u: Vec<f64> = (0..m.nodes().len())
        .flat_map(|n| result.displacement(n).to_vec())
        .collect();
    let f = nodal_load_vector(&r.setup.model, &[]).unwrap();
    let compliance = f.iter().zip(&u).map(|(a, b)| a * b).sum();
    (u, compliance)
}

fn eigenvalues(tag: &str, m: &SolidMesh, text: &str) -> Vec<f64> {
    let CaseRun::Solid(r) = run(tag, m, text) else {
        panic!("{tag}: not a plain run")
    };
    let SolidOutcome::Modal(modal) = &r.outcome else {
        panic!("{tag}: not modal")
    };
    modal.eigenvalues.clone()
}

/// The eigenvalues at the speed of index `i` of a `[rotating]` run, from the report's Campbell table, ascending.
fn spinning(tag: &str, m: &SolidMesh, text: &str, i: usize) -> Vec<f64> {
    let CaseRun::Intermediate(r) = run(tag, m, text) else {
        panic!("{tag}: not a run of ADR 0863")
    };
    let mut v: Vec<f64> = r.report["campbell"]["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (2.0 * PI * t["frequencies_hz"][i].as_f64().unwrap()).powi(2))
        .collect();
    v.sort_by(f64::total_cmp);
    v
}

fn far(a: &[f64], b: &[f64]) -> f64 {
    let top = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / top
}

/// The nodes and the reference of the one rigid set of a built case.
fn rigid_set(tag: &str, text: &str) -> (Vec<usize>, Vec3, Vec3) {
    let dir = dir_of(tag, &block_mesh());
    let setup = SolidCase::parse_toml_in(text, &dir).unwrap().build().unwrap();
    let centre = set_mass_properties(&setup.model, "region").unwrap().centre;
    let found: Vec<(Vec<usize>, Vec3)> = setup
        .model
        .constraints()
        .iter()
        .filter_map(|c| match c {
            Constraint::RigidSet { set, reference, .. } => {
                Some((setup.model.mesh().node_set(set).unwrap().to_vec(), *reference))
            }
            _ => None,
        })
        .collect();
    assert_eq!(found.len(), 1, "{tag}: rigid sets");
    (found[0].0.clone(), found[0].1, centre)
}

/// The centre of mass of the region, by the library call a hand-written table would take it from.
fn centre(test: &str) -> Vec3 {
    let dir = dir_of(&format!("centre_{test}"), &block_mesh());
    let setup = SolidCase::parse_toml_in(&block(1.0, "", PULL), &dir)
        .unwrap()
        .build()
        .unwrap();
    set_mass_properties(&setup.model, "region").unwrap().centre
}

const POINT: &str = "reference = [0.25, 0.5, 0.75]\n";

#[test]
fn c1_c2_the_rigid_set_of_the_key() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let want: Vec<usize> = (0..m.nodes().len()).filter(|&i| m.nodes()[i][0] > 0.05).collect();
    let (nodes, at, _) = rigid_set("c1", &block(1.0, KEY, PULL));
    c.holds(
        "C1 nodes",
        nodes == want && want.len() == 27,
        &format!("{} nodes, those of the region in ascending order", nodes.len()),
    );
    let x = (RHO * 0.3125 + RHO_OUTER * 0.8125) / (RHO + RHO_OUTER);
    let d = (at[0] - x).abs().max((at[1] - 0.5).abs()).max((at[2] - 0.5).abs());
    c.at_most(&format!("C1 reference {at:?}"), d, 1e-12);
    let (_, at, centre) = rigid_set("c2", &block(1.0, &format!("{KEY}{POINT}"), PULL));
    c.holds(
        "C2",
        at == [0.25, 0.5, 0.75],
        &format!("reference {at:?}, centre of mass {centre:?}"),
    );
    c.finish();
}

#[test]
#[ignore = "ADR 1280 addendum 1: record of the set-up defect Q1; the corrected check follows below"]
fn b1_b2_b3_n2_the_bytes_of_the_table_written_by_hand() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let hand = by_box("zone", 1.07)
        + &by_hand(
            "r",
            "zone",
            centre("b1_b2_b3_n2_the_bytes_of_the_table_written_by_hand"),
        );
    let spin = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\nmodes = 3\n";
    let analyses = [
        ("static", PULL.to_string()),
        ("modal", "[analysis]\ntype = \"modal\"\nmodes = 3\n".into()),
        ("prestressed_modal", format!("{PULL}[prestressed_modal]\nmodes = 3\n")),
        ("rotating", spin.into()),
        (
            "harmonic",
            format!("{PULL}[harmonic]\nmodes = 4\nfrequencies = [100.0, 1000.0]\n"),
        ),
        (
            "transient",
            format!("{PULL}[transient]\ntime_step = 1.0e-5\nsteps = 5\n"),
        ),
    ];
    for (name, tables) in &analyses {
        let a = files(&format!("b1_{name}_key"), &m, &block(1.0, KEY, tables));
        let b = files(&format!("b1_{name}_hand"), &m, &block(1.0, &hand, tables));
        same(&mut c, &format!("B1 {name}"), &a, &b);
    }
    let a = files("b2_key", &m, &block(1.0, &format!("{KEY}{POINT}"), PULL));
    let point = by_box("zone", 1.07) + &by_hand("r", "zone", [0.25, 0.5, 0.75]);
    let b = files("b2_hand", &m, &block(1.0, &point, PULL));
    same(&mut c, "B2", &a, &b);
    let two = two_mesh();
    let rest = material("rest", E0, 0.3, RHO) + PULL;
    for (end, region) in [("a", "b"), ("b", "a")] {
        let face = by_hand(end, "xmax", [2.0, 0.5, 0.5]);
        let key = format!("{face}[rigid_sets.{region}]\nelement_set = \"region\"\n");
        let hand = format!(
            "{}{face}{}",
            by_box("zone", 1.07),
            by_hand(
                region,
                "zone",
                centre("b1_b2_b3_n2_the_bytes_of_the_table_written_by_hand")
            )
        );
        let a = files(&format!("b3_{region}_key"), &two, &block(1.0, &key, &rest));
        let b = files(&format!("b3_{region}_hand"), &two, &block(1.0, &hand, &rest));
        same(&mut c, &format!("B3 the region as '{region}'"), &a, &b);
    }
    // N2: the region without its last node, as a node set of the mesh.
    let mut less = block_mesh();
    let mut nodes: Vec<usize> = (0..27 + 9).filter(|&i| less.nodes()[i][0] > 0.05).collect();
    nodes.pop();
    less.add_node_set("less", nodes).unwrap();
    let a = files("n2_key", &less, &block(1.0, KEY, PULL));
    let b = files(
        "n2_hand",
        &less,
        &block(
            1.0,
            &by_hand(
                "r",
                "less",
                centre("b1_b2_b3_n2_the_bytes_of_the_table_written_by_hand"),
            ),
            PULL,
        ),
    );
    c.holds("N2", a != b, &format!("bytes differ: {}", a != b));
    c.finish();
}

#[test]
#[ignore = "ADR 1280 addendum 1: record of the set-up defect Q1 and Q5; the corrected check follows below"]
fn s1_to_s4_m1_the_stiffened_block_approaches_the_rigid_one() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let (rigid, c_rigid) = static_run("s_rigid", &m, &block(1.0, KEY, PULL));
    let mut d = Vec::new();
    let mut delta = Vec::new();
    for f in [1.0, 1e3, 1e6, 1e9] {
        let (u, compliance) = static_run(&format!("s_{f:e}"), &m, &block(f, "", PULL));
        d.push(far(&u, &rigid));
        delta.push(compliance / c_rigid - 1.0);
        println!(
            "S f = {f:e}: d = {:.6e}, delta = {:.6e}",
            d[d.len() - 1],
            delta[delta.len() - 1]
        );
    }
    c.holds(
        "S1",
        d[1] > d[2] && d[2] > d[3],
        &format!("d falls: {:.6e} > {:.6e} > {:.6e}", d[1], d[2], d[3]),
    );
    c.at_most("S2 d(1e3)", d[1], 2e-2);
    c.at_most("S2 d(1e6)", d[2], 2e-5);
    c.at_most("S2 d(1e9)", d[3], 4e-6);
    c.within("S3 order", (d[1] / d[2]).log10() / 3.0, 0.9, 1.5);
    c.holds(
        "S4",
        delta[..3].iter().all(|&x| x > 0.0),
        &format!("delta at 1, 1e3, 1e6: {:?} (limit > 0)", &delta[..3]),
    );
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 1\nresidual_test = \"backward\"\ntolerance = 1.0e-12\n";
    let top = eigenvalues("m1_rigid", &m, &block(1.0, KEY, modal))[0];
    let e: Vec<f64> = [1e3, 1e6]
        .iter()
        .map(|&f| 1.0 - eigenvalues(&format!("m1_{f:e}"), &m, &block(f, "", modal))[0] / top)
        .collect();
    c.holds(
        "M1 from below",
        e.iter().all(|&x| x > 0.0),
        &format!(
            "e(1e3) = {:.6e}, e(1e6) = {:.6e}, rigid eigenvalue {top:.6e} (limit > 0)",
            e[0], e[1]
        ),
    );
    c.within("M1 order", (e[0] / e[1]).log10() / 3.0, 0.9, 1.5);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the bar

const BAR_E: f64 = 1e9;
const NU: f64 = 0.3;
const TRACTION: f64 = 1e6;

fn modulus() -> f64 {
    BAR_E * (1.0 - NU) / ((1.0 + NU) * (1.0 - 2.0 * NU))
}

fn bar(f: f64, rho: f64, rigid: &str, analysis: &str) -> String {
    format!(
        "{FILE}{}{}{}[constraints.a]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
         [constraints.b]\nset = \"all\"\ncomponents = [\"y\", \"z\"]\n\n{rigid}\n{analysis}",
        material("root", BAR_E, NU, 1e-8 * RHO),
        material("region", f * BAR_E, NU, rho),
        material("tip", BAR_E, NU, 1e-8 * RHO),
    )
}

/// The closed form of the bar at the nodes, `over_f` = 1/f, 0 for the rigid region.
fn bar_exact(m: &SolidMesh, over_f: f64) -> Vec<f64> {
    m.nodes()
        .iter()
        .flat_map(|p| {
            let region = (p[0] - 0.5).clamp(0.0, 4.0);
            [TRACTION / modulus() * (p[0] - region + region * over_f), 0.0, 0.0]
        })
        .collect()
}

#[test]
#[ignore = "ADR 1280 addendum 1: record of the set-up defect Q1; the corrected check follows below"]
fn s5_s6_the_bar_against_its_closed_form() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh();
    let load = format!("[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{TRACTION:?}, 0.0, 0.0]\n");
    let (rigid, _) = static_run("s6", &m, &bar(1.0, RHO, KEY, &load));
    c.at_most("S6 the rigid bar", far(&rigid, &bar_exact(&m, 0.0)), 1e-9);
    let mut d = Vec::new();
    for f in [1.0, 1e3, 1e6, 1e9] {
        let (u, _) = static_run(&format!("s5_{f:e}"), &m, &bar(f, RHO, "", &load));
        c.at_most(&format!("S5 f = {f:e}"), far(&u, &bar_exact(&m, 1.0 / f)), 1e-6);
        d.push(far(&u, &rigid));
    }
    c.holds(
        "S5 falls",
        d[1] > d[2] && d[2] > d[3],
        &format!("distance to the rigid bar {:.6e} > {:.6e} > {:.6e}", d[1], d[2], d[3]),
    );
    c.finish();
}

#[test]
#[ignore = "ADR 1280 addendum 1: record of the set-up defect Q2; the corrected check follows below"]
fn k1_k2_n1_the_mass_of_the_region_of_the_bar() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh();
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 1\n";
    let hand = modulus() / (0.5 * 4.0 * RHO);
    let rest = eigenvalues("k1", &m, &bar(1.0, RHO, KEY, modal))[0];
    c.at_most(
        &format!("K1 {rest:.9e} against {hand:.9e}"),
        (rest / hand - 1.0).abs(),
        1e-6,
    );
    let w = 100.0;
    let spin =
        format!("[rotating]\naxis = [0.0, 0.0, 1.0]\norigin = [-1.0, 0.0, 0.0]\nspeeds = [0.0, {w:?}]\nmodes = 1\n");
    let got = spinning("k2", &m, &bar(1.0, RHO, KEY, &spin), 1)[0];
    let want = hand + 6.0 * w * w;
    c.at_most(
        &format!("K2 {got:.9e} against {want:.9e}"),
        (got / want - 1.0).abs(),
        1e-6,
    );
    let half = eigenvalues("n1", &m, &bar(1.0, 0.5 * RHO, KEY, modal))[0];
    c.holds(
        "N1",
        half / rest >= 1.9,
        &format!("half the density: ratio {:.6} (limit >= 1.9)", half / rest),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the box

fn box_on_springs(rigid: &str, analysis: &str) -> String {
    let mut t = format!(
        "title = \"box on springs\"\n\n[mesh]\nelement = \"hex8\"\norigin = [-1.5, -1.0, -0.5]\nlengths = [3.0, 2.0, 1.0]\n\
         divisions = [3, 2, 1]\n\n{}{rigid}\n",
        material("all", E0, 0.3, RHO)
    );
    for (axis, k) in [("x", 1e6), ("y", 2e6), ("z", 3e6)] {
        t += &format!("[supports.{axis}]\nset = \"all\"\ncomponent = \"{axis}\"\nstiffness = {k:?}\n\n");
    }
    t + analysis
}

#[test]
#[ignore = "ADR 1280 addendum 1: record of the set-up defect Q3; the corrected check follows below"]
fn k3_k4_the_mass_and_inertia_of_the_rigid_box() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh(); // written beside the case, not read
    let mass = RHO * 6.0;
    let (iy, iz) = (mass * 10.0 / 12.0, mass * 13.0 / 12.0);
    let (x, y, z) = (24e6 / mass, 48e6 / mass, 72e6 / mass);
    let (ry, rz) = (96e6 / iy, 76e6 / iz);
    let w = 10.0;
    let w2 = w * w;
    let key = "[rigid_sets.r]\nelement_set = \"all\"\n";
    let spin = format!("[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, {w:?}]\nmodes = 5\n");
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 5\n";
    let runs = [
        (
            "K3 rest",
            eigenvalues("k3", &m, &box_on_springs(key, modal)),
            [x, y, rz, z, ry],
            1e-6,
        ),
        (
            "K3 spinning",
            spinning("k3w", &m, &box_on_springs(key, &spin), 1),
            [x - w2, y - w2, rz - w2, z, ry - 0.1 * w2],
            1e-6,
        ),
        (
            "K4 elastic, spinning",
            spinning("k4", &m, &box_on_springs("", &spin), 1),
            [x - w2, y - w2, rz, z, ry + 0.8 * w2],
            1e-3,
        ),
    ];
    for (name, got, want, limit) in runs {
        assert_eq!(got.len(), 5, "{name}");
        for (g, h) in got.iter().zip(want) {
            c.at_most(&format!("{name}: {g:.6} against {h:.6}"), (g / h - 1.0).abs(), limit);
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the refusals

fn line_of(text: &str, what: &str) -> usize {
    1 + text.lines().position(|l| l.starts_with(what)).unwrap()
}

#[test]
#[ignore = "ADR 1280 addendum 1: record of the set-up defect Q4; the corrected check follows below"]
fn r1_v1_the_refusals() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let table = |keys: &str| block(1.0, &format!("[rigid_sets.r]\n{keys}\n"), PULL);
    let bare = table("element_set = \"region\"").replace("density = 7850.0\n", "");
    let seeds = [
        (
            table("element_set = 3"),
            "element_set",
            "element_set",
            "expected string",
        ),
        (table("element_set = \"\""), "element_set", "element_set", "required"),
        (
            table("set = \"xmax\"\nelement_set = \"region\""),
            "element_set",
            "element_set",
            "does not apply with set",
        ),
        (
            table("element_set = \"nowhere\""),
            "element_set",
            "element_set",
            "element set 'nowhere' does not exist (element sets: ",
        ),
        (
            table("element_set = \"region\"\nreference = [1.0, 2.0]"),
            "reference",
            "reference",
            "expected 3 values",
        ),
        (
            bare,
            "reference",
            "[rigid_sets.r]",
            "centre of mass of element set 'region'",
        ),
        (
            table("element_sets = \"region\""),
            "element_sets",
            "element_sets",
            "unknown setting",
        ),
    ];
    for (i, (text, key, at, says)) in seeds.iter().enumerate() {
        let (_, r) = try_run(&format!("r1_{i}"), &m, text);
        let d = r.map(|_| ()).expect_err("refused");
        let ok = d.len() == 1
            && d[0].path == format!("rigid_sets.r.{key}")
            && d[0].line == Some(line_of(text, at))
            && d[0].message.contains(says);
        c.holds(&format!("R1.{}", i + 1), ok, &format!("{d:?}"));
    }
    let errors = |tag: &str, text: &str| -> Vec<Value> {
        let dir = dir_of(tag, &m);
        let input = Input {
            text,
            is_json: false,
            solid: true,
            base_dir: &dir,
            root: &dir,
            confine: &|_, _| Ok(()),
        };
        let all = validate(&input).diagnostics;
        all.into_iter().filter(|d| d["severity"] == "error").collect()
    };
    let good = errors("v1_good", &table("element_set = \"region\""));
    c.holds("V1 the block", good.is_empty(), &format!("errors {good:?}"));
    let bad = errors("v1_bad", &table("element_set = \"nowhere\""));
    let at = bad.iter().any(|d| d["path"] == "rigid_sets.r.element_set");
    c.holds("V1 an unknown set", at, &format!("errors {bad:?}"));
    c.finish();
}

// ------------------------------------------------------------------- the corrected set-ups (ADR 1280, addendum 1)

/// The block with one material (Q1).
fn block_of_one(rigid: &str, analysis: &str) -> String {
    format!(
        "{FILE}{}[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{rigid}\n{analysis}",
        material("all", E0, 0.3, RHO),
    )
}

/// The displacement and the compliance of the built case, solved with its own options (Q1).
fn solved(tag: &str, m: &SolidMesh, text: &str) -> (Vec<f64>, f64) {
    let dir = dir_of(tag, m);
    let setup = SolidCase::parse_toml_in(text, &dir).unwrap().build().unwrap();
    let SolidAnalysis::Static(options) = &setup.analysis else {
        panic!("{tag}: not static")
    };
    let r = solve_static(&setup.model, options).unwrap_or_else(|e| panic!("{tag}: {e}"));
    let u: Vec<f64> = (0..m.nodes().len()).flat_map(|n| r.displacement(n).to_vec()).collect();
    let f = nodal_load_vector(&setup.model, &[]).unwrap();
    let compliance = f.iter().zip(&u).map(|(a, b)| a * b).sum();
    (u, compliance)
}

#[test]
#[ignore = "ADR 1280 addendum 2: record; [transient] takes no rigid set, by hand either; the corrected check follows"]
fn b1_b2_b3_b4_n2_the_bytes_of_the_table_written_by_hand_corrected() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let hand = by_box("zone", 1.07)
        + &by_hand(
            "r",
            "zone",
            centre("b1_b2_b3_b4_n2_the_bytes_of_the_table_written_by_hand_corrected"),
        );
    let spin = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\nmodes = 3\n";
    let analyses = [
        ("modal", "[analysis]\ntype = \"modal\"\nmodes = 3\n".into()),
        ("prestressed_modal", format!("{PULL}[prestressed_modal]\nmodes = 3\n")),
        ("rotating", spin.into()),
        (
            "harmonic",
            format!("{PULL}[harmonic]\nmodes = 4\nfrequencies = [100.0, 1000.0]\n"),
        ),
        (
            "transient",
            format!("{PULL}[transient]\ntime_step = 1.0e-5\nsteps = 5\n"),
        ),
    ];
    for (name, tables) in &analyses {
        let a = files(&format!("c_b1_{name}_key"), &m, &block(1.0, KEY, tables));
        let b = files(&format!("c_b1_{name}_hand"), &m, &block(1.0, &hand, tables));
        same(&mut c, &format!("B1 {name}"), &a, &b);
    }
    let a = files("c_b2_key", &m, &block_of_one(&format!("{KEY}{POINT}"), PULL));
    let point = by_box("zone", 1.07) + &by_hand("r", "zone", [0.25, 0.5, 0.75]);
    let b = files("c_b2_hand", &m, &block_of_one(&point, PULL));
    same(&mut c, "B2", &a, &b);
    let dir = dir_of("centre_one", &m);
    let one = SolidCase::parse_toml_in(&block_of_one("", PULL), &dir).unwrap();
    let middle = set_mass_properties(&one.build().unwrap().model, "region")
        .unwrap()
        .centre;
    let a = files("c_b1_static_key", &m, &block_of_one(KEY, PULL));
    let zone = by_box("zone", 1.07) + &by_hand("r", "zone", middle);
    let b = files("c_b1_static_hand", &m, &block_of_one(&zone, PULL));
    same(&mut c, "B1 static", &a, &b);
    let (a, _) = solved("b4_key", &m, &block(1.0, KEY, PULL));
    let (b, _) = solved("b4_hand", &m, &block(1.0, &hand, PULL));
    let equal = a.iter().zip(&b).filter(|(x, y)| x.to_bits() == y.to_bits()).count();
    c.holds(
        "B4",
        equal == a.len(),
        &format!("{equal} of {} displacements bit-equal", a.len()),
    );
    let two = two_mesh();
    for (end, region) in [("a", "b"), ("b", "a")] {
        let face = by_hand(end, "xmax", [2.0, 0.5, 0.5]);
        let key = format!("{face}[rigid_sets.{region}]\nelement_set = \"region\"\n");
        let hand = format!("{}{face}{}", by_box("zone", 1.07), by_hand(region, "zone", middle));
        let a = files(&format!("c_b3_{region}_key"), &two, &block_of_one(&key, PULL));
        let b = files(&format!("c_b3_{region}_hand"), &two, &block_of_one(&hand, PULL));
        same(&mut c, &format!("B3 the region as '{region}'"), &a, &b);
    }
    // N2: the region without its last node, as a node set of the mesh.
    let mut less = block_mesh();
    let mut nodes: Vec<usize> = (0..27 + 9).filter(|&i| less.nodes()[i][0] > 0.05).collect();
    nodes.pop();
    less.add_node_set("less", nodes).unwrap();
    let a = files("c_n2_key", &less, &block_of_one(KEY, PULL));
    let b = files("c_n2_hand", &less, &block_of_one(&by_hand("r", "less", middle), PULL));
    c.holds("N2", a != b, &format!("bytes differ: {}", a != b));
    c.finish();
}

#[test]
#[ignore = "ADR 1280 addendum 3: record; the mesh has no element set 'all'; the corrected checks follow"]
fn b1_b2_b3_b4_n2_the_bytes_of_the_table_written_by_hand_corrected_2() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let hand = by_box("zone", 1.07)
        + &by_hand(
            "r",
            "zone",
            centre("b1_b2_b3_b4_n2_the_bytes_of_the_table_written_by_hand_corrected_2"),
        );
    let spin = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\nmodes = 3\n";
    let analyses = [
        ("modal", "[analysis]\ntype = \"modal\"\nmodes = 3\n".into()),
        ("prestressed_modal", format!("{PULL}[prestressed_modal]\nmodes = 3\n")),
        ("rotating", spin.into()),
        (
            "harmonic",
            format!("{PULL}[harmonic]\nmodes = 4\nfrequencies = [100.0, 1000.0]\n"),
        ),
    ];
    for (name, tables) in &analyses {
        let a = files(&format!("c2_b1_{name}_key"), &m, &block(1.0, KEY, tables));
        let b = files(&format!("c2_b1_{name}_hand"), &m, &block(1.0, &hand, tables));
        same(&mut c, &format!("B1 {name}"), &a, &b);
    }
    let march = format!("{PULL}[transient]\ntime_step = 1.0e-5\nsteps = 5\n");
    let refusal = |tag: &str, rigid: &str| -> Vec<(String, String)> {
        let (_, r) = try_run(tag, &m, &block(1.0, rigid, &march));
        let d = r.map(|_| ()).expect_err("refused");
        d.into_iter().map(|d| (d.path, d.message)).collect()
    };
    let (a, b) = (
        refusal("c2_b1_transient_key", KEY),
        refusal("c2_b1_transient_hand", &hand),
    );
    c.holds("B1 transient", a == b, &format!("refusals {a:?} equal: {}", a == b));
    let a = files("c2_b2_key", &m, &block_of_one(&format!("{KEY}{POINT}"), PULL));
    let point = by_box("zone", 1.07) + &by_hand("r", "zone", [0.25, 0.5, 0.75]);
    let b = files("c2_b2_hand", &m, &block_of_one(&point, PULL));
    same(&mut c, "B2", &a, &b);
    let dir = dir_of("centre_one", &m);
    let one = SolidCase::parse_toml_in(&block_of_one("", PULL), &dir).unwrap();
    let middle = set_mass_properties(&one.build().unwrap().model, "region")
        .unwrap()
        .centre;
    let a = files("c2_b1_static_key", &m, &block_of_one(KEY, PULL));
    let zone = by_box("zone", 1.07) + &by_hand("r", "zone", middle);
    let b = files("c2_b1_static_hand", &m, &block_of_one(&zone, PULL));
    same(&mut c, "B1 static", &a, &b);
    let (a, _) = solved("c2_b4_key", &m, &block(1.0, KEY, PULL));
    let (b, _) = solved("c2_b4_hand", &m, &block(1.0, &hand, PULL));
    let equal = a.iter().zip(&b).filter(|(x, y)| x.to_bits() == y.to_bits()).count();
    c.holds(
        "B4",
        equal == a.len(),
        &format!("{equal} of {} displacements bit-equal", a.len()),
    );
    let two = two_mesh();
    for (end, region) in [("a", "b"), ("b", "a")] {
        let face = by_hand(end, "xmax", [2.0, 0.5, 0.5]);
        let key = format!("{face}[rigid_sets.{region}]\nelement_set = \"region\"\n");
        let hand = format!("{}{face}{}", by_box("zone", 1.07), by_hand(region, "zone", middle));
        let a = files(&format!("c2_b3_{region}_key"), &two, &block_of_one(&key, PULL));
        let b = files(&format!("c2_b3_{region}_hand"), &two, &block_of_one(&hand, PULL));
        same(&mut c, &format!("B3 the region as '{region}'"), &a, &b);
    }
    // N2: the region without its last node, as a node set of the mesh.
    let mut less = block_mesh();
    let mut nodes: Vec<usize> = (0..27 + 9).filter(|&i| less.nodes()[i][0] > 0.05).collect();
    nodes.pop();
    less.add_node_set("less", nodes).unwrap();
    let a = files("c2_n2_key", &less, &block_of_one(KEY, PULL));
    let b = files("c2_n2_hand", &less, &block_of_one(&by_hand("r", "less", middle), PULL));
    c.holds("N2", a != b, &format!("bytes differ: {}", a != b));
    c.finish();
}

#[test]
fn b1_modes_and_motion_corrected_3() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let hand = by_box("zone", 1.07) + &by_hand("r", "zone", centre("b1_modes_and_motion_corrected_3"));
    let spin = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\nmodes = 3\n";
    let analyses = [
        ("modal", "[analysis]\ntype = \"modal\"\nmodes = 3\n".into()),
        ("prestressed_modal", format!("{PULL}[prestressed_modal]\nmodes = 3\n")),
        ("rotating", spin.into()),
        (
            "harmonic",
            format!("{PULL}[harmonic]\nmodes = 4\nfrequencies = [100.0, 1000.0]\n"),
        ),
    ];
    for (name, tables) in &analyses {
        let a = files(&format!("c3_b1_{name}_key"), &m, &block(1.0, KEY, tables));
        let b = files(&format!("c3_b1_{name}_hand"), &m, &block(1.0, &hand, tables));
        same(&mut c, &format!("B1 {name}"), &a, &b);
    }
    let march = format!("{PULL}[transient]\ntime_step = 1.0e-5\nsteps = 5\n");
    let refusal = |tag: &str, rigid: &str| -> Vec<(String, String)> {
        let (_, r) = try_run(tag, &m, &block(1.0, rigid, &march));
        let d = r.map(|_| ()).expect_err("refused");
        d.into_iter().map(|d| (d.path, d.message)).collect()
    };
    let (a, b) = (
        refusal("c3_b1_transient_key", KEY),
        refusal("c3_b1_transient_hand", &hand),
    );
    c.holds("B1 transient", a == b, &format!("refusals {a:?} equal: {}", a == b));
    c.finish();
}

/// The mesh with the element set `all` (addendum 3).
fn with_all(mut m: SolidMesh) -> SolidMesh {
    let all = (0..m.n_elements()).collect();
    m.add_element_set("all", all).unwrap();
    m
}

#[test]
fn b1_static_b2_b3_b4_n2_corrected_3() {
    let mut c = Checks(Vec::new());
    let m = with_all(block_mesh());
    let hand = by_box("zone", 1.07) + &by_hand("r", "zone", centre("b1_static_b2_b3_b4_n2_corrected_3"));
    let a = files("c3_b2_key", &m, &block_of_one(&format!("{KEY}{POINT}"), PULL));
    let point = by_box("zone", 1.07) + &by_hand("r", "zone", [0.25, 0.5, 0.75]);
    let b = files("c3_b2_hand", &m, &block_of_one(&point, PULL));
    same(&mut c, "B2", &a, &b);
    let dir = dir_of("c3_centre_one", &m);
    let one = SolidCase::parse_toml_in(&block_of_one("", PULL), &dir).unwrap();
    let middle = set_mass_properties(&one.build().unwrap().model, "region")
        .unwrap()
        .centre;
    let a = files("c3_b1_static_key", &m, &block_of_one(KEY, PULL));
    let zone = by_box("zone", 1.07) + &by_hand("r", "zone", middle);
    let b = files("c3_b1_static_hand", &m, &block_of_one(&zone, PULL));
    same(&mut c, "B1 static", &a, &b);
    let (a, _) = solved("c3_b4_key", &m, &block(1.0, KEY, PULL));
    let (b, _) = solved("c3_b4_hand", &m, &block(1.0, &hand, PULL));
    let equal = a.iter().zip(&b).filter(|(x, y)| x.to_bits() == y.to_bits()).count();
    c.holds(
        "B4",
        equal == a.len(),
        &format!("{equal} of {} displacements bit-equal", a.len()),
    );
    let two = with_all(two_mesh());
    for (end, region) in [("a", "b"), ("b", "a")] {
        let face = by_hand(end, "xmax", [2.0, 0.5, 0.5]);
        let key = format!("{face}[rigid_sets.{region}]\nelement_set = \"region\"\n");
        let hand = format!("{}{face}{}", by_box("zone", 1.07), by_hand(region, "zone", middle));
        let a = files(&format!("c3_b3_{region}_key"), &two, &block_of_one(&key, PULL));
        let b = files(&format!("c3_b3_{region}_hand"), &two, &block_of_one(&hand, PULL));
        same(&mut c, &format!("B3 the region as '{region}'"), &a, &b);
    }
    // N2: the region without its last node, as a node set of the mesh.
    let mut less = with_all(block_mesh());
    let mut nodes: Vec<usize> = (0..27 + 9).filter(|&i| less.nodes()[i][0] > 0.05).collect();
    nodes.pop();
    less.add_node_set("less", nodes).unwrap();
    let a = files("c3_n2_key", &less, &block_of_one(KEY, PULL));
    let b = files("c3_n2_hand", &less, &block_of_one(&by_hand("r", "less", middle), PULL));
    c.holds("N2", a != b, &format!("bytes differ: {}", a != b));
    c.finish();
}

#[test]
fn s1_to_s4_m1_the_stiffened_block_approaches_the_rigid_one_corrected() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let (rigid, c_rigid) = solved("c_s_rigid", &m, &block(1.0, KEY, PULL));
    let mut d = Vec::new();
    let mut delta = Vec::new();
    for f in [1.0, 1e3, 1e6, 1e9] {
        let (u, compliance) = solved(&format!("c_s_{f:e}"), &m, &block(f, "", PULL));
        d.push(far(&u, &rigid));
        delta.push(compliance / c_rigid - 1.0);
        println!(
            "S f = {f:e}: d = {:.6e}, delta = {:.6e}",
            d[d.len() - 1],
            delta[delta.len() - 1]
        );
    }
    c.holds(
        "S1",
        d[1] > d[2] && d[2] > d[3],
        &format!("d falls: {:.6e} > {:.6e} > {:.6e}", d[1], d[2], d[3]),
    );
    c.at_most("S2 d(1e3)", d[1], 2e-2);
    c.at_most("S2 d(1e6)", d[2], 2e-5);
    c.at_most("S2 d(1e9)", d[3], 4e-6);
    c.within("S3 order", (d[1] / d[2]).log10() / 3.0, 0.9, 1.5);
    c.holds(
        "S4",
        delta[..3].iter().all(|&x| x > 0.0),
        &format!("delta at 1, 1e3, 1e6: {:?} (limit > 0)", &delta[..3]),
    );
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 1\nresidual_test = \"backward\"\ntolerance = 1.0e-12\n";
    let top = eigenvalues("c_m1_rigid", &m, &block(1.0, KEY, modal))[0];
    let e: Vec<f64> = [1e2, 1e4]
        .iter()
        .map(|&f| 1.0 - eigenvalues(&format!("c_m1_{f:e}"), &m, &block(f, "", modal))[0] / top)
        .collect();
    c.holds(
        "M1 from below",
        e.iter().all(|&x| x > 0.0),
        &format!(
            "e(1e2) = {:.6e}, e(1e4) = {:.6e}, rigid eigenvalue {top:.6e} (limit > 0)",
            e[0], e[1]
        ),
    );
    c.within("M1 order", (e[0] / e[1]).log10() / 2.0, 0.9, 1.5);
    c.finish();
}

#[test]
fn s5_s6_the_bar_against_its_closed_form_corrected() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh();
    let load = format!("[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{TRACTION:?}, 0.0, 0.0]\n");
    let (rigid, _) = solved("c_s6", &m, &bar(1.0, RHO, KEY, &load));
    c.at_most("S6 the rigid bar", far(&rigid, &bar_exact(&m, 0.0)), 1e-9);
    let mut d = Vec::new();
    for f in [1.0, 1e3, 1e6, 1e9] {
        let (u, _) = solved(&format!("c_s5_{f:e}"), &m, &bar(f, RHO, "", &load));
        c.at_most(&format!("S5 f = {f:e}"), far(&u, &bar_exact(&m, 1.0 / f)), 1e-6);
        d.push(far(&u, &rigid));
    }
    c.holds(
        "S5 falls",
        d[1] > d[2] && d[2] > d[3],
        &format!("distance to the rigid bar {:.6e} > {:.6e} > {:.6e}", d[1], d[2], d[3]),
    );
    c.finish();
}

/// The bar with 0.01 of the region's density elsewhere (Q2).
fn bar_with_masses(rho: f64, analysis: &str) -> String {
    let light = format!("density = {:?}\n", 1e-8 * RHO);
    let text = bar(1.0, rho, KEY, analysis);
    assert_eq!(text.matches(&light).count(), 2);
    text.replace(&light, &format!("density = {:?}\n", 0.01 * RHO))
}

/// The lower root of the 2 x 2 problem of ADR 1280, addendum 1, at the speed `w`.
fn bar_eigenvalue(w: f64) -> f64 {
    let k = modulus() / 0.5;
    let (m, a) = (4.0 * RHO, 0.005 * RHO);
    let mass = [m + 2.0 * a / 3.0, a / 6.0, a / 3.0];
    let f2 = a * (5.5 / 6.0 + 2.0);
    let f1 = 3.5 * m + a * (1.0 / 6.0 + 0.5) + a * (5.5 / 3.0 + 1.0);
    let w2 = w * w;
    let stiff = [
        2.0 * k + w2 * (2.0 * (f1 + 2.0 * f2) - mass[0]),
        -k + w2 * (-2.0 * f2 - mass[1]),
        k + w2 * (2.0 * f2 - mass[2]),
    ];
    // p l^2 - 2 q l + s = 0, the lower root as s / (q + sqrt(q^2 - p s))
    let p = mass[0] * mass[2] - mass[1] * mass[1];
    let q = 0.5 * (stiff[0] * mass[2] + stiff[2] * mass[0]) - stiff[1] * mass[1];
    let s = stiff[0] * stiff[2] - stiff[1] * stiff[1];
    s / (q + (q * q - p * s).sqrt())
}

#[test]
fn k1_k2_n1_the_mass_of_the_region_of_the_bar_corrected() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh();
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 1\n";
    let hand = bar_eigenvalue(0.0);
    let rest = eigenvalues("c_k1", &m, &bar_with_masses(RHO, modal))[0];
    c.at_most(
        &format!("K1 {rest:.9e} against {hand:.9e}"),
        (rest / hand - 1.0).abs(),
        1e-6,
    );
    let w = 100.0;
    let spin =
        format!("[rotating]\naxis = [0.0, 0.0, 1.0]\norigin = [-1.0, 0.0, 0.0]\nspeeds = [0.0, {w:?}]\nmodes = 1\n");
    let got = spinning("c_k2", &m, &bar_with_masses(RHO, &spin), 1)[0];
    let want = bar_eigenvalue(w);
    c.at_most(
        &format!("K2 {got:.9e} against {want:.9e}"),
        (got / want - 1.0).abs(),
        1e-6,
    );
    let half = eigenvalues("c_n1", &m, &bar_with_masses(0.5 * RHO, modal))[0];
    c.holds(
        "N1",
        half / rest >= 1.9,
        &format!("half the density: ratio {:.6} (limit >= 1.9)", half / rest),
    );
    c.finish();
}

#[test]
fn k3_k4_the_mass_and_inertia_of_the_rigid_box_corrected() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh(); // written beside the case, not read
    let mass = RHO * 6.0;
    let (iy, iz) = (mass * 10.0 / 12.0, mass * 13.0 / 12.0);
    let (x, y, z) = (24e6 / mass, 48e6 / mass, 72e6 / mass);
    let (ry, rz) = (96e6 / iy, 76e6 / iz);
    let w = 10.0;
    let w2 = w * w;
    let key = "[rigid_sets.r]\nelement_set = \"all\"\n";
    let spin = format!("[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, {w:?}]\nmodes = 5\n");
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 5\n";
    // Q3: the modulus of the rigid box has no effect on the result
    let soft = |t: &str| box_on_springs(key, t).replace(&format!("{E0:?}"), "2.0e6");
    let exact = format!("{spin}residual_test = \"backward\"\ntolerance = 1.0e-12\n");
    let runs = [
        (
            "K3 rest",
            eigenvalues("c_k3", &m, &soft(modal)),
            [x, y, rz, z, ry],
            1e-6,
        ),
        (
            "K3 spinning",
            spinning("c_k3w", &m, &soft(&spin), 1),
            [x - w2, y - w2, rz - w2, z, ry - 0.1 * w2],
            1e-6,
        ),
        (
            "K4 elastic, spinning",
            spinning("c_k4", &m, &box_on_springs("", &exact), 1),
            [x - w2, y - w2, rz, z, ry + 0.8 * w2],
            1e-3,
        ),
    ];
    for (name, got, want, limit) in runs {
        assert_eq!(got.len(), 5, "{name}");
        for (g, h) in got.iter().zip(want) {
            c.at_most(&format!("{name}: {g:.6} against {h:.6}"), (g / h - 1.0).abs(), limit);
        }
    }
    c.finish();
}

/// The line of a key from the header of the rigid table on (Q4).
fn line_in_table(text: &str, what: &str) -> usize {
    let head = line_of(text, "[rigid_sets.r]");
    head + text.lines().skip(head - 1).position(|l| l.starts_with(what)).unwrap()
}

#[test]
fn r1_v1_the_refusals_corrected() {
    let mut c = Checks(Vec::new());
    let m = block_mesh();
    let table = |keys: &str| block(1.0, &format!("[rigid_sets.r]\n{keys}\n"), PULL);
    let bare = table("element_set = \"region\"").replace("density = 7850.0\n", "");
    let seeds = [
        (
            table("element_set = 3"),
            "element_set",
            "element_set",
            "expected string",
        ),
        (table("element_set = \"\""), "element_set", "element_set", "required"),
        (
            table("set = \"xmax\"\nelement_set = \"region\""),
            "element_set",
            "element_set",
            "does not apply with set",
        ),
        (
            table("element_set = \"nowhere\""),
            "element_set",
            "element_set",
            "element set 'nowhere' does not exist (element sets: ",
        ),
        (
            table("element_set = \"region\"\nreference = [1.0, 2.0]"),
            "reference",
            "reference",
            "expected 3 values",
        ),
        (
            bare,
            "reference",
            "[rigid_sets.r]",
            "centre of mass of element set 'region'",
        ),
        (
            table("element_sets = \"region\""),
            "element_sets",
            "element_sets",
            "unknown setting",
        ),
    ];
    for (i, (text, key, at, says)) in seeds.iter().enumerate() {
        let (_, r) = try_run(&format!("c_r1_{i}"), &m, text);
        let d = r.map(|_| ()).expect_err("refused");
        let ok = d.len() == 1
            && d[0].path == format!("rigid_sets.r.{key}")
            && d[0].line == Some(line_in_table(text, at))
            && d[0].message.contains(says);
        c.holds(&format!("R1.{}", i + 1), ok, &format!("{d:?}"));
    }
    let errors = |tag: &str, text: &str| -> Vec<Value> {
        let dir = dir_of(tag, &m);
        let input = Input {
            text,
            is_json: false,
            solid: true,
            base_dir: &dir,
            root: &dir,
            confine: &|_, _| Ok(()),
        };
        let all = validate(&input).diagnostics;
        all.into_iter().filter(|d| d["severity"] == "error").collect()
    };
    let good = errors("c_v1_good", &table("element_set = \"region\""));
    c.holds("V1 the block", good.is_empty(), &format!("errors {good:?}"));
    let bad = errors("c_v1_bad", &table("element_set = \"nowhere\""));
    let at = bad.iter().any(|d| d["path"] == "rigid_sets.r.element_set");
    c.holds("V1 an unknown set", at, &format!("errors {bad:?}"));
    c.finish();
}
