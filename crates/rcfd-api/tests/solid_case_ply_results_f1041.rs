//! F-1041 (ADR 1293): the ply results of a layup in the solid case file. The off-axis coupon of F-428 (P1 to P4), the rotating
//! strip of F-591 (M1), the torque-free centrifugal load of F-709 (Q1, Q2, N1, N2), the curved panel of F-1040 against the
//! library (L1, L2), the arrays of the `.vtu` (V1, V2), the refusals (R1, R2), the warnings (W1) and the bytes with
//! `ply_stresses = false` (B1; the recorded digests are in `solid_case_ply_results_default_bits_f1041.rs`). The numbers are
//! read from the report and the `.vtu`. The helpers are copies of those of `solid_case_shell_sections_f1040.rs`.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, IntermediateOutcome, SolidCase, SolidOutcome};
use rcfd_core::vec3::{cross, dot, Vec3};
use rcfd_fem::buckling::{factors, BucklingOptions};
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::laminate::{failure_index, layup_response, ply_constants, Criterion, PlyStrengths};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::solve::{solve_static, StaticOptions, StaticSolver};
use rcfd_fem::{BlockProperty, Constraint, Load, Material, Ply, SolidMesh, SolidModel, SolidResult};
use rcfd_io::gmsh_solid::{read_file, SolidImportOptions};
use rcfd_linalg::eigen::ResidualTest;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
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
    /// The largest entry of the difference over the largest entry of the reference, at most 1e-12.
    fn same(&mut self, name: &str, got: &[f64], want: &[f64]) {
        let other = got.iter().zip(want).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        println!("  {name}: {} values, {other} with other bits", want.len());
        self.at_most(name, difference(got, want), 1e-12);
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn difference(got: &[f64], want: &[f64]) -> f64 {
    let size = want.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let finite = got.iter().chain(want).all(|x| x.is_finite());
    if got.len() != want.len() || want.is_empty() || size == 0.0 || !finite {
        return f64::NAN;
    }
    let worst = got.iter().zip(want).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    worst / size
}

// -------------------------------------------------------------------------------------------------------- the mesh files

/// An element of a `.msh` file: Gmsh type, physical group (from 1), nodes (from 0).
type Element = (u8, usize, Vec<usize>);

/// A Gmsh 2.2 file with the physical groups `(dimension, name)`.
fn msh(groups: &[(u8, &str)], nodes: &[Vec3], elements: &[Element]) -> String {
    let mut s = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
        groups.len()
    );
    for (i, (d, name)) in groups.iter().enumerate() {
        s += &format!("{d} {} \"{name}\"\n", i + 1);
    }
    s += &format!("$EndPhysicalNames\n$Nodes\n{}\n", nodes.len());
    for (i, p) in nodes.iter().enumerate() {
        s += &format!("{} {:?} {:?} {:?}\n", i + 1, p[0], p[1], p[2]);
    }
    s += &format!("$EndNodes\n$Elements\n{}\n", elements.len());
    for (i, (kind, group, ids)) in elements.iter().enumerate() {
        let ids: Vec<String> = ids.iter().map(|n| (n + 1).to_string()).collect();
        s += &format!("{} {kind} 2 {group} {group} {}\n", i + 1, ids.join(" "));
    }
    s + "$EndElements\n"
}

/// A grid of `nx x ny` quadrilaterals on `[x0, x0 + a] x [y0, y0 + b]` with the height `z(x)`.
fn grid(
    (x0, a, nx): (f64, f64, usize),
    (y0, b, ny): (f64, f64, usize),
    z: fn(f64) -> f64,
) -> (Vec<Vec3>, Vec<Vec<usize>>) {
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let mut nodes = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            let x = x0 + a * i as f64 / nx as f64;
            nodes.push([x, y0 + b * j as f64 / ny as f64, z(x)]);
        }
    }
    let cells =
        (0..ny).flat_map(|j| (0..nx).map(move |i| vec![id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]));
    (nodes, cells.collect())
}

/// The panel of ADR 1288; with `triangles` the cells of `tip` are cut in two.
fn panel(triangles: bool) -> String {
    let (nodes, cells) = grid((0.0, 1.0, 8), (0.0, 0.5, 4), |x| 0.1 * x * x);
    let mut elements = Vec::new();
    for c in cells {
        let tip = nodes[c[0]][0] > 0.49;
        if tip && triangles {
            elements.push((2, 2, vec![c[0], c[1], c[2]]));
            elements.push((2, 2, vec![c[0], c[2], c[3]]));
        } else {
            elements.push((3, 1 + usize::from(tip), c));
        }
    }
    msh(&[(2, "skin"), (2, "tip")], &nodes, &elements)
}

/// A plate `[0, 1]^2` of 2 x 2 quadrilaterals at z = 0 (`plate`) and a box of 4 x 1 x 1 hexahedra from z = 1 (`box`), apart.
fn plate_and_box() -> String {
    let (mut nodes, mut cells, mut n) = (String::new(), String::new(), 0);
    let mut put = |x: f64, y: f64, z: f64| {
        n += 1;
        nodes += &format!("{n} {x:?} {y:?} {z:?}\n");
    };
    for j in 0..3 {
        for i in 0..3 {
            put(0.5 * i as f64, 0.5 * j as f64, 0.0);
        }
    }
    for i in 0..5 {
        for (y, z) in [(0.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)] {
            put(0.25 * i as f64, y, z);
        }
    }
    for (e, a) in [1, 2, 4, 5].into_iter().enumerate() {
        cells += &format!("{} 3 2 1 1 {a} {} {} {}\n", e + 1, a + 1, a + 4, a + 3);
    }
    for i in 0..4 {
        let ids: Vec<String> = (10 + 4 * i..18 + 4 * i).map(|k| k.to_string()).collect();
        cells += &format!("{} 5 2 2 2 {}\n", i + 5, ids.join(" "));
    }
    format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"plate\"\n3 2 \"box\"\n$EndPhysicalNames\n$Nodes\n29\n{nodes}$EndNodes\n$Elements\n8\n{cells}$EndElements\n")
}

/// The facet FM of ADR 0635: a quadrilateral in a plane through the axis.
const ORIGIN: Vec3 = [0.3, -0.2, 0.5];
const SPIN_AXIS: Vec3 = [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];

fn facet_corners() -> Vec<Vec3> {
    let l = 5.0f64.sqrt();
    let e = [2.0 / l, -1.0 / l, 0.0];
    let corner = |r: f64, z: f64| -> Vec3 { [0, 1, 2].map(|k| ORIGIN[k] + r * e[k] + z * SPIN_AXIS[k]) };
    vec![corner(0.5, 0.0), corner(0.7, 0.0), corner(0.7, 0.2), corner(0.5, 0.25)]
}

fn sheet(name: &str, x: (f64, f64, usize), y: (f64, f64, usize)) -> String {
    let (nodes, cells) = grid(x, y, |_| 0.0);
    let elements: Vec<Element> = cells.into_iter().map(|c| (3, 1, c)).collect();
    msh(&[(2, name)], &nodes, &elements)
}

/// A folder with the mesh files of the cases.
fn project(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1041_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("p", panel(false)),
        ("strip", sheet("strip", (0.0, 0.1, 40), (-0.01, 0.02, 4))),
        ("coupon", sheet("coupon", (0.0, 0.1, 10), (0.0, 0.02, 2))),
        (
            "facet",
            msh(&[(2, "facet")], &facet_corners(), &[(3, 1, vec![0, 1, 2, 3])]),
        ),
        ("box", plate_and_box()),
    ] {
        std::fs::write(dir.join(format!("{name}.msh")), text).unwrap();
    }
    dir
}

/// The mesh `name` by the importer with the shell groups `groups`.
fn shells(dir: &Path, name: &str, groups: &[&str]) -> SolidMesh {
    let shell_groups = groups.iter().map(|g| g.to_string()).collect();
    let options = SolidImportOptions { shell_groups };
    read_file(dir.join(format!("{name}.msh")), &options).unwrap().0
}

// ------------------------------------------------------------------------------------------------------------ the cases

fn mesh_table(file: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n")
}

const STEEL: &str = "\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n";
const ALUMINIUM: &str = "\n[materials.aluminium]\nyoungs_modulus = 7.0e10\npoisson_ratio = 0.33\ndensity = 2700.0\n";
const PLY: &str = "\n[orthotropic_materials.ud]\nyoungs_moduli = [10.0e9, 4.0e9, 4.0e9]\npoisson_ratios = [0.35, 0.35, 0.45]\nshear_moduli = [1.6e9, 1.6e9, 1.4e9]\ndensity = 1400.0\nexpansion = [2.0e-5, 6.0e-5, 6.0e-5]\n";
const ROOT: &str = "\n[node_sets.root]\nbox_min = [-1.0e-6, -9.0, -9.0]\nbox_max = [1.0e-6, 9.0, 9.0]\n\n[constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n";
const EDGE: &str = "\n[node_sets.edge]\nbox_min = [0.999999, -9.0, -9.0]\nbox_max = [1.000001, 9.0, 9.0]\n";
const GRAVITY: &str = "\n[loads.gravity]\nkind = \"gravity\"\nacceleration = [1.0, -2.0, -9.81]\n";
const SPIN: &str =
    "\n[loads.spin]\nkind = \"centrifugal\"\naxis = [0.2, 0.3, 1.0]\norigin = [0.1, 0.05, -0.1]\nspeed = 20.0\n";
const PULL: &str = "\n[loads.pull]\nkind = \"nodal_force\"\nset = \"edge\"\nforce = [5.0, -3.0, 20.0]\n";
const PUSH: &str = "\n[loads.push]\nkind = \"nodal_force\"\nset = \"edge\"\nforce = [-10.0, 0.0, 0.0]\n";
const ORIENTATION: &str = "orientation = [1.0, 1.0, 0.0]\n";

fn thick(name: &str, set: &str, t: &str, material: &str) -> String {
    format!("\n[shell_sections.{name}]\nelement_set = \"{set}\"\nthickness = {t}\nmaterial = \"{material}\"\n")
}

/// The model part of the case of a panel: mesh, materials, sections and the held root.
fn panel_case(layup: bool) -> String {
    let (file, skin) = if layup {
        let ply = |m: &str, a: f64| format!("  {{ material = \"{m}\", thickness = \"2 mm\", angle = {a:?} }},\n");
        let plies = ply("ud", 0.0) + &ply("ud", 30.0) + &ply("aluminium", -45.0) + &ply("ud", 90.0);
        let skin = format!("\n[shell_sections.a]\nelement_set = \"skin\"\nplies = [\n{plies}]\n{ORIENTATION}");
        ("p.msh", PLY.to_string() + &skin)
    } else {
        ("t.msh", thick("a", "skin", "\"8 mm\"", "steel"))
    };
    let steel = if layup { "" } else { STEEL };
    mesh_table(file) + steel + ALUMINIUM + &skin + &thick("b", "tip", "0.005", "aluminium") + ROOT + EDGE
}

fn run(dir: &Path, name: &str, text: &str) -> CaseRun {
    let path = dir.join(format!("{name}.toml"));
    std::fs::write(&path, text).unwrap();
    run_solid_case_any(&path, None).unwrap_or_else(|e| panic!("{name}: {e:?}\n{text}"))
}

fn report(run: &CaseRun) -> &Value {
    match run {
        CaseRun::Solid(r) => &r.report,
        CaseRun::Intermediate(r) => &r.report,
        CaseRun::Part2(r) => &r.report,
        _ => panic!("another analysis"),
    }
}

fn static_result(run: &CaseRun) -> &SolidResult {
    match run {
        CaseRun::Solid(r) => match &r.outcome {
            SolidOutcome::Static { result, .. } => result,
            SolidOutcome::Modal(_) => panic!("a modal result"),
        },
        _ => panic!("another analysis"),
    }
}

// ---------------------------------------------------------------------------------------------------- the library twins

fn steel() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap()
}

fn aluminium() -> Material {
    Material::isotropic_elastic(7.0e10, 0.33, 2700.0, 0.0).unwrap()
}

fn ud() -> Material {
    let axes = MaterialAxes::fixed([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap();
    let (e, nu, g) = ([10.0e9, 4.0e9, 4.0e9], [0.35, 0.35, 0.45], [1.6e9, 1.6e9, 1.4e9]);
    Material::orthotropic(e, nu, g, 1400.0, [2.0e-5, 6.0e-5, 6.0e-5], axes).unwrap()
}

fn ply(m: Material, t: f64, degrees: f64) -> Ply {
    Ply::new(m, t, degrees * PI / 180.0).unwrap()
}

/// The nodes with `|x - at| <= 1e-6`.
fn nodes_at(mesh: &SolidMesh, at: f64) -> Vec<usize> {
    let near = |n: &usize| (mesh.nodes()[*n][0] - at).abs() <= 1e-6;
    (0..mesh.nodes().len()).filter(near).collect()
}

fn set_property(mesh: &mut SolidMesh, set: &str, p: &BlockProperty, orientation: Option<Vec3>) {
    let mut blocks: Vec<usize> = mesh
        .element_set(set)
        .unwrap()
        .iter()
        .map(|&e| mesh.block_of(e))
        .collect();
    blocks.dedup();
    for b in blocks {
        mesh.set_block_property(b, p.clone()).unwrap();
        if let Some(r) = orientation {
            mesh.set_shell_orientation(b, r).unwrap();
        }
    }
}

/// The model of a panel by library calls, without a load.
fn twin(dir: &Path, layup: bool) -> SolidModel {
    let mut mesh = shells(dir, if layup { "p" } else { "t" }, &["skin", "tip"]);
    if layup {
        let t = 0.002;
        let plies = vec![
            ply(ud(), t, 0.0),
            ply(ud(), t, 30.0),
            ply(aluminium(), t, -45.0),
            ply(ud(), t, 90.0),
        ];
        let layup = BlockProperty::layup(plies).unwrap();
        set_property(&mut mesh, "skin", &layup, Some([1.0, 1.0, 0.0]));
    } else {
        set_property(&mut mesh, "skin", &BlockProperty::shell(0.008).unwrap(), None);
    }
    set_property(&mut mesh, "tip", &BlockProperty::shell(0.005).unwrap(), None);
    for (name, x) in [("edge", 1.0), ("root", 0.0)] {
        let nodes = nodes_at(&mesh, x);
        mesh.add_node_set(name, nodes).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    // the material of a layup's elements is not read: steel here, another stand-in in the case
    m.add_material("skin", steel()).unwrap();
    m.add_material("tip", aluminium()).unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
    }
    m
}

fn loaded(m: &SolidModel, loads: &[&str]) -> SolidModel {
    let mut m = m.clone();
    for l in loads {
        m.add_load(match *l {
            GRAVITY => Load::gravity([1.0, -2.0, -9.81]),
            SPIN => Load::centrifugal([0.2, 0.3, 1.0], [0.1, 0.05, -0.1], 20.0),
            PULL => Load::nodal_force("edge", [5.0, -3.0, 20.0]),
            PUSH => Load::nodal_force("edge", [-10.0, 0.0, 0.0]),
            _ => panic!("no such load"),
        })
        .unwrap();
    }
    m
}

fn direct() -> StaticOptions {
    StaticOptions::with_solver(StaticSolver::Direct)
}

// ------------------------------------------------------------------------------------------------------------ the output

const STRENGTHS: &str =
    "\n[orthotropic_materials.ud.strengths]\nxt = \"150 MPa\"\nxc = 110.0e6\nyt = 60.0e6\nyc = 90.0e6\ns = 50.0e6\n";
const XT: f64 = 150e6;
const XC: f64 = 110e6;
const YT: f64 = 60e6;
const YC: f64 = 90e6;
const S: f64 = 50e6;
const OUTPUT: &str = "\n[output]\nvtu = \"out.vtu\"\nreport = \"out.json\"\n";

/// Runs a static case and gives its report and the cell arrays of its `.vtu`, both read from the files.
fn outputs(dir: &Path, name: &str, text: &str) -> (Value, BTreeMap<String, Vec<f64>>) {
    run(dir, name, &(text.to_string() + OUTPUT));
    let report = serde_json::from_str(&std::fs::read_to_string(dir.join("out.json")).unwrap()).unwrap();
    let vtu = std::fs::read_to_string(dir.join("out.vtu")).unwrap();
    let cells = vtu
        .split_once("<CellData>")
        .map_or("", |(_, t)| t.split_once("</CellData>").unwrap().0);
    let mut arrays = BTreeMap::new();
    for part in cells.split("<DataArray ").skip(1) {
        let name = part.split_once("Name=\"").unwrap().1.split_once('"').unwrap().0;
        let body = part.split_once('>').unwrap().1.split_once("</DataArray>").unwrap().0;
        let values = body.split_whitespace().map(|x| x.parse().unwrap()).collect();
        arrays.insert(name.to_string(), values);
    }
    (report, arrays)
}

/// The names of the arrays that a shell file does not have by itself.
fn added(arrays: &BTreeMap<String, Vec<f64>>) -> BTreeSet<String> {
    let own = [
        "membrane_force",
        "moment",
        "shear_force",
        "stress_top",
        "stress_bottom",
        "shell_axes",
    ];
    arrays.keys().filter(|k| !own.contains(&k.as_str())).cloned().collect()
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// The largest of values that must all be finite.
fn worst(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter().fold(0.0, |m: f64, x| {
        if x.is_finite() && !m.is_nan() {
            m.max(x)
        } else {
            f64::NAN
        }
    })
}

// ------------------------------------------------------------------------------------------------------------ the coupon

const SIGMA: f64 = 1.0e6;

fn box_set(name: &str, p: Vec3) -> String {
    let (lo, hi) = (p.map(|x| x - 1.0e-6), p.map(|x| x + 1.0e-6));
    format!("\n[node_sets.{name}]\nbox_min = {lo:?}\nbox_max = {hi:?}\n")
}

/// The coupon at `degrees` under the edge stress `sigma`, `n` equal plies in 2 mm.
fn coupon(degrees: f64, sigma: f64, n: usize, more: &str) -> String {
    let ply = format!(
        "  {{ material = \"ud\", thickness = {:?}, angle = {degrees:?} }},\n",
        0.002 / n as f64
    );
    let mut s = mesh_table("coupon.msh") + PLY + STRENGTHS;
    s += &format!(
        "\n[shell_sections.c]\nelement_set = \"coupon\"\nply_stresses = true\n{more}plies = [\n{}]\n",
        ply.repeat(n)
    );
    s += "\n[constraints.flat]\nset = \"coupon\"\ncomponents = [\"z\"]\nrotations = [\"x\", \"y\"]\n";
    s += "\n[node_sets.left]\nbox_min = [-1.0e-6, -1.0, -1.0]\nbox_max = [1.0e-6, 1.0, 1.0]\n";
    s += "\n[constraints.left]\nset = \"left\"\ncomponents = [\"x\"]\n";
    s += &box_set("first", [0.0; 3]);
    s += "\n[constraints.first]\nset = \"first\"\ncomponents = [\"y\"]\n";
    let f = sigma * 0.02 * 0.002;
    for (name, y, w) in [("low", 0.0, 0.25), ("mid", 0.01, 0.5), ("high", 0.02, 0.25)] {
        s += &box_set(name, [0.1, y, 0.0]);
        s += &format!(
            "\n[loads.{name}]\nkind = \"nodal_force\"\nset = \"{name}\"\nforce = [{:?}, 0.0, 0.0]\n",
            w * f
        );
    }
    s
}

/// D3 by hand: index and reserve factor of maximum stress, Tsai-Hill and Tsai-Wu.
fn by_hand(s: [f64; 3]) -> [(f64, f64); 3] {
    let x = if s[0] < 0.0 { XC } else { XT };
    let y = if s[1] < 0.0 { YC } else { YT };
    let most = (s[0].abs() / x).max(s[1].abs() / y).max(s[2].abs() / S);
    let hill = (s[0] / x).powi(2) - s[0] * s[1] / (x * x) + (s[1] / y).powi(2) + (s[2] / S).powi(2);
    let (f11, f22) = (1.0 / (XT * XC), 1.0 / (YT * YC));
    let a = f11 * s[0] * s[0] + f22 * s[1] * s[1] + (s[2] / S).powi(2) - (f11 * f22).sqrt() * s[0] * s[1];
    let b = (1.0 / XT - 1.0 / XC) * s[0] + (1.0 / YT - 1.0 / YC) * s[1];
    let root = (-b + (b * b + 4.0 * a).sqrt()) / (2.0 * a);
    [(most, 1.0 / most), (hill, hill.powf(-0.5)), (a + b, root)]
}

const NAMES: [&str; 3] = ["max_stress", "tsai_hill", "tsai_wu"];

#[test]
fn p1_p2_p3_p4_the_off_axis_coupon_of_f428() {
    let mut c = Checks(Vec::new());
    let dir = project("coupon");
    for deg in [15.0f64, 30.0, 45.0, 60.0] {
        let (r, arrays) = outputs(&dir, "coupon", &coupon(deg, SIGMA, 1, ""));
        let (s, co) = (deg * PI / 180.0).sin_cos();
        let want = [SIGMA * co * co, SIGMA * s * s, -SIGMA * s * co];
        let mut errors = Vec::new();
        for face in ["bottom", "top"] {
            let v = &arrays[&format!("ply_1_stress_{face}")];
            assert_eq!(v.len(), 60);
            errors.extend(v.iter().enumerate().map(|(i, x)| (x - want[i % 3]).abs() / SIGMA));
        }
        let p = &r["ply_results"];
        for (k, name) in ["sigma_1", "sigma_2", "tau_12"].iter().enumerate() {
            for end in ["min", "max"] {
                errors.push((number(&p["stress"][name][end]["value"]) - want[k]).abs() / SIGMA);
            }
        }
        c.at_most(&format!("P1 {deg} deg ply stresses"), worst(errors), 1e-10);

        let (c2, s2) = (co * co, s * s);
        let strength =
            (c2 * c2 / (XT * XT) + (1.0 / (S * S) - 1.0 / (XT * XT)) * s2 * c2 + s2 * s2 / (YT * YT)).powf(-0.5);
        let hill = &arrays["ply_1_tsai_hill_reserve"];
        assert_eq!(hill.len(), 40);
        let reported = number(&p["failure"]["tsai_hill"]["reserve_factor_min"]["value"]);
        let all = hill
            .iter()
            .chain([&reported])
            .map(|x| (x * SIGMA / strength - 1.0).abs());
        println!(
            "  {deg} deg: Tsai-Hill failure stress {:?} Pa, closed form {strength:?} Pa",
            reported * SIGMA
        );
        c.at_most(&format!("P2 {deg} deg Tsai-Hill failure stress"), worst(all), 1e-10);

        let hand = by_hand(want);
        let mut errors = Vec::new();
        for k in [0, 2] {
            let f = &p["failure"][NAMES[k]];
            errors.push((number(&f["index_max"]["value"]) / hand[k].0 - 1.0).abs());
            errors.push((number(&f["reserve_factor_min"]["value"]) / hand[k].1 - 1.0).abs());
        }
        println!("  {deg} deg by hand: {hand:?}");
        c.at_most(
            &format!("P3 {deg} deg maximum stress and Tsai-Wu"),
            worst(errors),
            1e-10,
        );
    }
    let mut met = 0;
    for sigma in [SIGMA, -SIGMA] {
        let (r, _) = outputs(&dir, "coupon", &coupon(30.0, sigma, 1, ""));
        for name in NAMES {
            let reserve = number(&r["ply_results"]["failure"][name]["reserve_factor_min"]["value"]);
            let (at, _) = outputs(&dir, "coupon", &coupon(30.0, reserve * sigma, 1, ""));
            let index = number(&at["ply_results"]["failure"][name]["index_max"]["value"]);
            println!("  P4 {sigma:e} Pa {name}: R = {reserve:?}, index at R times the load {index:?}");
            met += usize::from((index - 1.0).abs() <= 1e-10);
        }
    }
    c.holds(
        "P4 failure at the reserve factor times the load",
        met == 6,
        &format!("{met} of 6"),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------- the strip

const OMEGA0: f64 = 535.0652;

fn strip_case(more: &str, load: &str) -> String {
    let ply = |a: f64| format!("  {{ material = \"ud\", thickness = 0.0005, angle = {a:?} }},\n");
    let plies = ply(0.0) + &ply(90.0) + &ply(90.0) + &ply(0.0);
    mesh_table("strip.msh")
        + PLY
        + &format!("\n[shell_sections.strip]\nelement_set = \"strip\"\n{more}plies = [\n{plies}]\n")
        + ROOT
        + "\n[constraints.twist]\nset = \"strip\"\nrotations = [\"x\"]\n"
        + &format!("\n[loads.spin]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = {OMEGA0:?}\n{load}")
}

#[test]
fn m1_the_radial_membrane_force_of_the_strip_of_f591() {
    let mut c = Checks(Vec::new());
    let dir = project("strip");
    let (_, arrays) = outputs(&dir, "strip", &strip_case("ply_stresses = true\n", ""));
    let (l, h, m0) = (0.1, 0.1 / 40.0, 1400.0 * 0.002);
    let w2 = OMEGA0 * OMEGA0;
    // the force per length along x of one element, from its ply stresses
    let of_plies = |e: usize| -> f64 {
        let part = |k: usize, axis: usize| {
            let face = |f: &str| arrays[&format!("ply_{k}_stress_{f}")][3 * e + axis];
            0.0005 * 0.5 * (face("bottom") + face("top"))
        };
        part(1, 0) + part(2, 1) + part(3, 1) + part(4, 0)
    };
    let of_shell = |e: usize| arrays["membrane_force"][3 * e];
    let error = |of: &dyn Fn(usize) -> f64| {
        worst((0..40).map(|i| {
            let mean = (0..4).map(|j| of(j * 40 + i)).sum::<f64>() / 4.0;
            let r = (i as f64 + 0.5) * h;
            let want = m0 * w2 * (l * l - r * r - h * h / 12.0) / 2.0;
            (mean - want).abs() / (m0 * w2 * l * l / 2.0)
        }))
    };
    c.at_most("M1 column mean of N_xx, membrane_force", error(&of_shell), 1e-8);
    c.at_most("M1 column mean of N_xx, ply stresses", error(&of_plies), 1e-8);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- the torque-free load

fn facet_case(load: &str) -> String {
    let ply = |m: &str, a: f64| format!("  {{ material = \"{m}\", thickness = 0.025, angle = {a:?} }},\n");
    let heavy = PLY.replace(".ud]", ".heavy]").replace("1400.0", "2800.0");
    let mut s = mesh_table("facet.msh") + PLY + &heavy;
    s += &format!(
        "\n[shell_sections.f]\nelement_set = \"facet\"\nplies = [\n{}{}]\n",
        ply("ud", 0.0),
        ply("heavy", 90.0)
    );
    for (k, name) in [(0, "a"), (3, "b")] {
        s += &box_set(name, facet_corners()[k]);
        s += &format!("\n[constraints.{name}]\nset = \"{name}\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n");
    }
    s + &format!(
        "\n[loads.spin]\nkind = \"centrifugal\"\naxis = {SPIN_AXIS:?}\norigin = {ORIGIN:?}\nspeed = 50.0\n{load}"
    )
}

/// The torque of the load of a run about its axis over `m1 A rho_c Omega^2`.
fn torque_ratio(run: &CaseRun) -> f64 {
    let CaseRun::Solid(r) = run else {
        panic!("another analysis")
    };
    let m = &r.setup.model;
    let f = nodal_load_vector(m, &[]).unwrap();
    let dofs = m.dof_map();
    let mut torque = 0.0;
    for (n, x) in m.mesh().nodes().iter().enumerate() {
        let at = |c: usize| f[dofs.equation(n, c).unwrap()];
        let arm = [0, 1, 2].map(|k| x[k] - ORIGIN[k]);
        torque += dot(cross(SPIN_AXIS, arm), [at(0), at(1), at(2)]) + dot(SPIN_AXIS, [at(3), at(4), at(5)]);
    }
    // the facet spans 0.5 < r < 0.7 and 0 < z < 0.25 - 0.25 (r - 0.5); the integral of r over it
    let int_r = |r: f64| 0.375 * r * r / 2.0 - 0.25 * r * r * r / 3.0;
    let m1 = 0.025 * 0.0125 * (2800.0 - 1400.0);
    torque.abs() / (m1 * (int_r(0.7) - int_r(0.5)) * 50.0 * 50.0)
}

#[test]
fn q1_n1_the_torque_of_the_load_on_a_meridian_facet() {
    let mut c = Checks(Vec::new());
    let dir = project("facet");
    let with = run(&dir, "on", &facet_case("torque_free = true\n"));
    c.at_most("Q1 torque with torque_free", torque_ratio(&with), 1e-12);
    println!("  report: layup_torque_free = {}", report(&with)["layup_torque_free"]);
    let without = torque_ratio(&run(&dir, "off", &facet_case("")));
    c.holds(
        "N1 torque without the key",
        without >= 0.1,
        &format!("{without:.6e} (limit >= 0.1)"),
    );
    c.finish();
}

const FREE: &str = "torque_free = true\n";

/// Panel P of ADR 1288 with keys of ADR 1293 in its layup section.
fn layup_panel(keys: &str) -> String {
    panel_case(true).replace("[shell_sections.a]\n", &format!("[shell_sections.a]\n{keys}"))
}

#[test]
fn q2_n2_the_panel_with_torque_free_equals_the_library() {
    let mut c = Checks(Vec::new());
    let dir = project("q2");
    let mut free = twin(&dir, true);
    free.set_layup_first_moment_force(true);
    let all = GRAVITY.to_string() + PULL + SPIN;
    let want = solve_static(&loaded(&free, &[GRAVITY, PULL, SPIN]), &direct()).unwrap();
    let on = run(&dir, "static", &(panel_case(true) + &all + FREE));
    let got = static_result(&on).displacement_values().to_vec();
    c.same("Q2 static displacement", &got, want.displacement_values());
    let off = run(&dir, "off", &(panel_case(true) + &all));
    let d = difference(static_result(&off).displacement_values(), &got);
    c.holds(
        "N2 with and without the key",
        d >= 1e-9,
        &format!("{d:.6e} (limit >= 1e-9)"),
    );

    let table = "\n[buckling]\nfactors = 2\ntolerance = 1.0e-10\n";
    let case = run(&dir, "buckling", &(panel_case(true) + PUSH + SPIN + FREE + table));
    let m = loaded(&free, &[PUSH, SPIN]);
    let state = Prestress::from_static(&m, &solve_static(&m, &direct()).unwrap()).unwrap();
    let options = BucklingOptions::new(2)
        .tolerance(1e-10)
        .residual_test(ResidualTest::Backward);
    let want = factors(&m, &state, &options).unwrap();
    let CaseRun::Intermediate(r) = &case else {
        panic!("not buckling")
    };
    let IntermediateOutcome::Buckling(b) = &r.outcome else {
        panic!("not buckling")
    };
    c.holds(
        "Q2 buckling factors found",
        want.factors.len() == 2,
        &format!("{:?}", want.factors),
    );
    c.same("Q2 buckling factors", &b.factors, &want.factors);

    let table = "\n[prestressed_modal]\nmodes = 4\ntolerance = 1.0e-10\nresidual_test = \"backward\"\n";
    let case = run(&dir, "prestressed", &(panel_case(true) + GRAVITY + SPIN + FREE + table));
    let m = loaded(&free, &[GRAVITY, SPIN]);
    let state = Prestress::from_static(&m, &solve_static(&m, &direct()).unwrap()).unwrap();
    let options = ModalOptions::new(4)
        .tolerance(1e-10)
        .residual_test(ResidualTest::Backward);
    let want = prestressed_modes(&m, &state, &options).unwrap();
    let CaseRun::Intermediate(r) = &case else {
        panic!("not pre-stressed")
    };
    let IntermediateOutcome::PrestressedModal(p) = &r.outcome else {
        panic!("not pre-stressed")
    };
    c.same("Q2 pre-stressed eigenvalues", &p.eigenvalues, &want.eigenvalues);
    c.finish();
}

// --------------------------------------------------------------------------------------------------- against the library

/// The stress, index and reserve factor at a face of a ply of an element: `(element, ply from 1, face)`.
type Place = (u64, u64, usize);
type Values = BTreeMap<Place, ([f64; 3], Option<[(f64, f64); 3]>)>;

/// The ply results of Panel P under its three loads by library calls; strengths on the plies of `ud`.
fn library_plies(dir: &Path) -> Values {
    let m = loaded(&twin(dir, true), &[GRAVITY, PULL, SPIN]);
    let u = solve_static(&m, &direct()).unwrap();
    let strengths = PlyStrengths::new(XT, XC, YT, YC, S).unwrap();
    let of_ud = ply_constants(&ply(ud(), 0.002, 0.0), 0).unwrap();
    let criteria = [Criterion::MaxStress, Criterion::TsaiHill, Criterion::tsai_wu()];
    let mut out = Values::new();
    for e in layup_response(&m, u.displacement_values()).unwrap() {
        for p in &e.plies {
            for face in 0..2 {
                let failure = (p.ply != 2).then(|| {
                    criteria.map(|k| {
                        let f = failure_index(k, &strengths, &of_ud, p.stress[face], p.strain[face]);
                        (f.index, f.reserve)
                    })
                });
                out.insert((e.element as u64, p.ply as u64 + 1, face), (p.stress[face], failure));
            }
        }
    }
    out
}

#[test]
fn l1_l2_the_panel_against_the_library() {
    let mut c = Checks(Vec::new());
    let dir = project("panel");
    let text = layup_panel("ply_stresses = true\n") + STRENGTHS + GRAVITY + SPIN + PULL;
    let (r, arrays) = outputs(&dir, "panel", &text);
    let want = library_plies(&dir);
    assert_eq!(want.len(), 16 * 4 * 2);

    // L1: every added array
    let nan = |components: usize| vec![f64::NAN; 32 * components];
    let mut expected: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (&(e, k, face), (stress, failure)) in &want {
        let e = e as usize;
        let name = format!("ply_{k}_stress_{}", ["bottom", "top"][face]);
        expected.entry(name).or_insert_with(|| nan(3))[3 * e..3 * e + 3].copy_from_slice(stress);
        for (name, f) in NAMES.iter().zip(failure.iter().flatten()) {
            expected
                .entry(format!("ply_{k}_{name}_index"))
                .or_insert_with(|| nan(2))[2 * e + face] = f.0;
            expected
                .entry(format!("ply_{k}_{name}_reserve"))
                .or_insert_with(|| nan(2))[2 * e + face] = f.1;
            let least = &mut expected.entry(format!("{name}_reserve_min")).or_insert_with(|| nan(1))[e];
            if least.is_nan() || f.1 < *least {
                *least = f.1;
                expected.entry(format!("{name}_critical_ply")).or_insert_with(|| nan(1))[e] = k as f64;
            }
        }
    }
    let names: BTreeSet<String> = expected.keys().cloned().collect();
    c.holds(
        "L1 the arrays",
        added(&arrays) == names,
        &format!("{} arrays", names.len()),
    );
    let finite = |v: &[f64]| v.iter().copied().filter(|x| !x.is_nan()).collect::<Vec<f64>>();
    for (name, want) in &expected {
        let got = &arrays[name];
        let places = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| a.is_nan() == b.is_nan());
        c.holds(
            &format!("L1 {name} NaN places"),
            places,
            &format!("{} values", finite(want).len()),
        );
        c.same(&format!("L1 {name}"), &finite(got), &finite(want));
    }

    // L2: every extreme of the report
    let p = &r["ply_results"];
    let (mut met, mut all) = (0, 0);
    let mut check = |at: &Value, ply: Option<u64>, of: &dyn Fn(&Place) -> Option<f64>, largest: bool| {
        all += 1;
        let values = want.keys().filter(|k| ply.is_none_or(|p| p == k.1)).filter_map(of);
        let best = values.fold(f64::NAN, |b, x| if largest { b.max(x) } else { b.min(x) });
        let face = ["bottom", "top"].iter().position(|f| at["face"] == *f);
        let there = (at["element"].as_u64(), at["ply"].as_u64(), face);
        let (Some(e), Some(k), Some(f)) = there else {
            println!("  L2 no place: {at}");
            return;
        };
        let near = |x: f64| (number(&at["value"]) - x).abs() <= 1e-12 * x.abs();
        let own = ply.is_none_or(|p| p == k) && at["section"] == "a" && at["element_set"] == "skin";
        if near(best) && of(&(e, k, f)).is_some_and(near) && own {
            met += 1;
        } else {
            println!("  L2 MISSED {at}, by search {best}");
        }
    };
    let plies = p["sections"]["a"]["plies"].as_array().unwrap();
    let blocks = [(p, None)]
        .into_iter()
        .chain(plies.iter().zip(1..).map(|(v, k)| (v, Some(k))));
    for (block, ply) in blocks {
        for (i, name) in ["sigma_1", "sigma_2", "tau_12"].iter().enumerate() {
            let of = |k: &Place| Some(want[k].0[i]);
            check(&block["stress"][name]["min"], ply, &of, false);
            check(&block["stress"][name]["max"], ply, &of, true);
        }
        if ply == Some(3) {
            c.holds(
                "L2 no failure block for the ply without strengths",
                block.get("failure").is_none(),
                "",
            );
            continue;
        }
        for (i, name) in NAMES.iter().enumerate() {
            let f = &block["failure"][name];
            check(&f["index_max"], ply, &|k| want[k].1.map(|v| v[i].0), true);
            check(&f["reserve_factor_min"], ply, &|k| want[k].1.map(|v| v[i].1), false);
        }
    }
    // 5 blocks of 6 stresses, 4 of 6 failure values
    c.holds(
        "L2 extremes at their places",
        met == all && all == 54,
        &format!("{met} of {all}"),
    );
    println!("  L2 Tsai-Wu: {}", p["failure"]["tsai_wu"]);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- the arrays by name

/// The names of D5 for the written plies and the criteria.
fn names(plies: &[usize], bare: &[usize], criteria: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for c in criteria {
        out.extend([format!("{c}_reserve_min"), format!("{c}_critical_ply")]);
    }
    for k in plies {
        out.extend(["bottom", "top"].map(|f| format!("ply_{k}_stress_{f}")));
        for c in criteria.iter().filter(|_| !bare.contains(k)) {
            out.extend(["index", "reserve"].map(|w| format!("ply_{k}_{c}_{w}")));
        }
    }
    out
}

fn warnings(r: &Value) -> Vec<String> {
    let list = r["warnings"].as_array().cloned().unwrap_or_default();
    list.iter().map(|v| v.as_str().unwrap().to_string()).collect()
}

#[test]
fn v1_the_arrays_of_the_vtu() {
    let mut c = Checks(Vec::new());
    let dir = project("arrays");
    let of_aluminium = STRENGTHS.replace("orthotropic_materials.ud", "materials.aluminium");
    let on = "ply_stresses = true\n";
    let few = on.to_string() + "criteria = [\"tsai_hill\"]\nvtu_plies = [1, 3]\n";
    let mut met = 0;
    for (row, text, want) in [
        (
            "default",
            layup_panel(on) + STRENGTHS,
            names(&[1, 2, 3, 4], &[3], &NAMES),
        ),
        (
            "chosen",
            layup_panel(&few) + STRENGTHS + &of_aluminium,
            names(&[1, 3], &[], &["tsai_hill"]),
        ),
        (
            "none",
            layup_panel(&(on.to_string() + "vtu_plies = []\n")) + STRENGTHS,
            names(&[], &[], &NAMES),
        ),
    ] {
        let (r, arrays) = outputs(&dir, "arrays", &(text + GRAVITY));
        let ok = added(&arrays) == want && warnings(&r).is_empty();
        println!("  V1 {row}: {} arrays {:?} {ok}", want.len(), warnings(&r));
        met += usize::from(ok);
    }
    // 20 plies, the uppermost of a material with a tenth of the strengths, so that it is the critical one
    let base = coupon(15.0, SIGMA, 20, "");
    let i = base.rfind("\"ud\"").unwrap();
    let weak = PLY.replace(".ud]", ".weak]")
        + "\n[orthotropic_materials.weak.strengths]\nxt = 1.5e7\nxc = 1.1e7\nyt = 6.0e6\nyc = 9.0e6\ns = 5.0e6\n";
    let text = base[..i].to_string() + "\"weak\"" + &base[i + 4..] + &weak;
    let (r, arrays) = outputs(&dir, "many", &text);
    let first: Vec<usize> = (1..=16).collect();
    let warned = warnings(&r);
    let critical = &r["ply_results"]["failure"]["tsai_hill"]["reserve_factor_min"]["ply"];
    let ok = added(&arrays) == names(&first, &[], &NAMES)
        && warned.len() == 1
        && warned[0].contains("4 are left out")
        && warned[0].contains("vtu_plies")
        && arrays["tsai_hill_critical_ply"].iter().all(|&k| k == 20.0)
        && *critical == 20
        && r["ply_results"]["sections"]["c"]["plies"].as_array().unwrap().len() == 20;
    println!(
        "  V1 20 plies: {} arrays, critical ply {critical}, {warned:?} {ok}",
        added(&arrays).len()
    );
    met += usize::from(ok);
    c.holds("V1 the added arrays", met == 4, &format!("{met} of 4"));
    c.finish();
}

#[test]
fn v2_shells_beside_solids() {
    let mut c = Checks(Vec::new());
    let dir = project("beside");
    let (_, arrays) = outputs(&dir, "box", &box_case("ply_stresses = true\n"));
    let vtu = std::fs::read_to_string(dir.join("out.vtu")).unwrap();
    let types = vtu.split_once("Name=\"types\"").unwrap().1.split_once('>').unwrap().1;
    let types: Vec<&str> = types.split_once('<').unwrap().0.split_whitespace().collect();
    // VTK_QUAD is 9, VTK_HEXAHEDRON 12
    let count = |t: &str| types.iter().filter(|x| **x == t).count();
    let right = |name: &str| {
        let v = &arrays[name];
        v.len() == 24
            && v.chunks(3).zip(&types).all(|(s, t)| {
                if *t == "9" {
                    s.iter().all(|x| x.is_finite())
                } else {
                    s.iter().all(|x| x.is_nan())
                }
            })
    };
    let expected = names(&[1, 2], &[1, 2], &[]);
    let ok = count("9") == 4 && count("12") == 4 && added(&arrays) == expected && expected.iter().all(|n| right(n));
    c.holds("V2 shells beside solids", ok, &format!("types {types:?}, {expected:?}"));
    c.finish();
}

/// V2 as first written (amendment 2): it takes the first four cells for the plate, and the importer puts the box first.
#[test]
#[ignore = "ADR 1293 amendment 2: the record of run 1 of V2; the test assumed another order of the cells"]
fn v2_run_1_with_the_plate_first() {
    let mut c = Checks(Vec::new());
    let dir = project("run1");
    let (_, arrays) = outputs(&dir, "box", &box_case("ply_stresses = true\n"));
    let on_plate = |name: &str| {
        // four quadrilaterals of the plate, then four hexahedra
        let v = &arrays[name];
        let cells: Vec<bool> = v.chunks(3).map(|s| s.iter().all(|x| x.is_finite())).collect();
        cells == [true, true, true, true, false, false, false, false] && v[12..].iter().all(|x| x.is_nan())
    };
    let ok = added(&arrays) == names(&[1, 2], &[1, 2], &[])
        && [
            "ply_1_stress_bottom",
            "ply_1_stress_top",
            "ply_2_stress_bottom",
            "ply_2_stress_top",
        ]
        .into_iter()
        .all(on_plate);
    c.holds("V2 shells beside solids", ok, &format!("{:?}", added(&arrays)));
    c.finish();
}

/// The plate, a layup with `keys` in its section, and the box beside it, apart, each held at x = 0.
fn box_case(keys: &str) -> String {
    let ply = |a: f64| format!("  {{ material = \"ud\", thickness = 0.005, angle = {a:?} }},\n");
    let mut s = mesh_table("box.msh") + PLY;
    s += "\n[materials.of_box]\nelement_set = \"box\"\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\ndensity = 1000.0\n";
    s += &format!(
        "\n[shell_sections.a]\nelement_set = \"plate\"\n{keys}plies = [\n{}{}]\n",
        ply(0.0),
        ply(90.0)
    );
    for (name, lo, hi, more) in [
        ("root", -0.5, 0.5, "rotations = [\"x\", \"y\", \"z\"]\n"),
        ("foot", 0.5, 9.0, ""),
    ] {
        s += &format!("\n[node_sets.{name}]\nbox_min = [-1.0e-6, -9.0, {lo:?}]\nbox_max = [1.0e-6, 9.0, {hi:?}]\n");
        s += &format!("\n[constraints.{name}]\nset = \"{name}\"\ncomponents = [\"x\", \"y\", \"z\"]\n{more}");
    }
    s + GRAVITY
}

// ---------------------------------------------------------------------------------------------------------- the refusals

/// The diagnostics of a text that must be refused, at parsing or at the build.
fn refused(dir: &Path, text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, dir) {
        Err(d) => d,
        Ok(case) => case.build().err().unwrap_or_default(),
    }
}

/// Counts the texts refused at `path`, on the line that starts with `line`, with `word` in the message.
fn count(c: &mut Checks, row: &str, dir: &Path, list: &[(&str, String, &str, &str, &str)], expected: usize) {
    let mut met = 0;
    for (name, text, path, line, word) in list {
        let ds = refused(dir, text);
        let hit = ds.iter().find(|d| d.path == *path && d.message.contains(word));
        let on = |d: &Diagnostic| {
            let line = d.line.and_then(|l| text.lines().nth(l - 1));
            line.unwrap_or("no line").to_string()
        };
        let ok = hit.is_some_and(|d| on(d).starts_with(line));
        met += usize::from(ok);
        match hit {
            Some(d) => println!("  {row} {name}: {} | {} | {} {ok}", d.path, on(d), d.message),
            None => println!("  {row} {name}: MISSED {ds:?}"),
        }
    }
    let ok = met == expected && list.len() == expected;
    c.holds(
        &format!("{row} refused at the key and the line"),
        ok,
        &format!("{met} of {}", list.len()),
    );
}

#[test]
fn r1_strengths_that_the_criteria_cannot_use() {
    let mut c = Checks(Vec::new());
    let dir = project("r1");
    let base = layup_panel("ply_stresses = true\n") + GRAVITY;
    assert!(refused(&dir, &(base.clone() + STRENGTHS)).is_empty());
    let with = |a: &str, b: &str| {
        assert!(STRENGTHS.contains(a));
        base.clone() + &STRENGTHS.replace(a, b)
    };
    let (xt, ud) = ("xt = \"150 MPa\"", "orthotropic_materials.ud.strengths");
    let inline = "\nstrengths = { xt = 0.0, xc = 1.0e8, yt = 1.0e8, yc = 1.0e8, s = 1.0e8 }";
    let inline = base.replace(
        "[orthotropic_materials.ud]",
        &format!("[orthotropic_materials.ud]{inline}"),
    );
    let aluminium = STRENGTHS.replace("orthotropic_materials.ud", "materials.aluminium");
    let spare = PLY.replace(".ud]", ".spare]") + &STRENGTHS.replace(".ud.", ".spare.");
    let at = |k: &str| format!("{ud}.{k}");
    let (of_xt, of_yc, of_s, of_xz) = (at("xt"), at("yc"), at("s"), at("xz"));
    let list = [
        ("xt = 0", with(xt, "xt = 0.0"), &of_xt[..], "xt = 0.0", "positive"),
        (
            "yc negative",
            with("yc = 90.0e6", "yc = -90.0e6"),
            &of_yc,
            "yc = -90",
            "positive",
        ),
        (
            "s missing",
            with("s = 50.0e6\n", ""),
            &of_s,
            "[orthotropic_materials.ud.strengths]",
            "required",
        ),
        ("s = inf", with("s = 50.0e6", "s = inf"), &of_s, "s = inf", ""),
        ("xt = 1e200", with(xt, "xt = 1.0e200"), &of_xt, "xt = 1.0e200", "square"),
        ("inline", inline, &of_xt, "strengths = {", "positive"),
        (
            "isotropic ply",
            base.clone() + &aluminium.replace("yt = 60.0e6", "yt = -1.0"),
            "materials.aluminium.strengths.yt",
            "yt = -1.0",
            "positive",
        ),
        ("unknown key", with(xt, "xt = 1.0e8\nxz = 1.0e8"), &of_xz, "xz = ", ""),
        (
            "no ply",
            base.clone() + &spare,
            "orthotropic_materials.spare.strengths",
            "[orthotropic_materials.spare.strengths]",
            "no ply",
        ),
    ];
    count(&mut c, "R1", &dir, &list, 9);
    c.finish();
}

#[test]
fn r2_the_other_refusals() {
    let mut c = Checks(Vec::new());
    let dir = project("r2");
    let a = |keys: &str| layup_panel(&format!("ply_stresses = true\n{keys}\n")) + STRENGTHS + GRAVITY;
    let alone = |key: &str| layup_panel(&format!("{key}\n")) + STRENGTHS + GRAVITY;
    let criteria = "shell_sections.a.criteria";
    let plies = "shell_sections.a.vtu_plies";
    let homogeneous = panel_case(true).replace("[shell_sections.b]\n", "[shell_sections.b]\nply_stresses = true\n");
    let bare =
        mesh_table("p.msh") + STEEL + &thick("a", "skin", "0.01", "steel") + &thick("b", "tip", "0.01", "steel") + ROOT;
    let second = SPIN.replace("loads.spin", "loads.other");
    let list = [
        (
            "homogeneous",
            homogeneous + GRAVITY,
            "shell_sections.b.ply_stresses",
            "ply_stresses",
            "layup",
        ),
        (
            "criteria alone",
            alone("criteria = [\"tsai_wu\"]"),
            criteria,
            "criteria",
            "ply_stresses",
        ),
        (
            "vtu_plies alone",
            alone("vtu_plies = [1]"),
            plies,
            "vtu_plies",
            "ply_stresses",
        ),
        (
            "unknown criterion",
            a("criteria = [\"hashin\"]"),
            criteria,
            "criteria",
            "'hashin'",
        ),
        (
            "criterion twice",
            a("criteria = [\"tsai_wu\", \"tsai_wu\"]"),
            criteria,
            "criteria",
            "twice",
        ),
        ("no criterion", a("criteria = []"), criteria, "criteria", "at least one"),
        (
            "ply without strengths",
            a("criteria = [\"tsai_wu\"]"),
            criteria,
            "criteria",
            "ply 3 from the bottom",
        ),
        ("ply 0", a("vtu_plies = [0]"), plies, "vtu_plies", "0 is no ply"),
        ("ply 5 of 4", a("vtu_plies = [1, 5]"), plies, "vtu_plies", "5 is no ply"),
        ("ply twice", a("vtu_plies = [2, 2]"), plies, "vtu_plies", "twice"),
        (
            "gravity",
            panel_case(true) + GRAVITY + FREE,
            "loads.gravity.torque_free",
            "torque_free",
            "kind = gravity",
        ),
        (
            "no layup",
            bare + SPIN + FREE,
            "loads.spin.torque_free",
            "torque_free",
            "layup",
        ),
        (
            "one of two",
            panel_case(true) + SPIN + FREE + &second,
            "loads.spin.torque_free",
            "torque_free",
            "'other'",
        ),
    ];
    count(&mut c, "R2", &dir, &list, 13);
    c.finish();
}

// ------------------------------------------------------------------------------------------- the warnings and the bytes

#[test]
fn w1_what_has_no_effect_is_named() {
    let mut c = Checks(Vec::new());
    let dir = project("w1");
    let on = layup_panel("ply_stresses = true\n") + STRENGTHS;
    let modal = "\n[analysis]\ntype = \"modal\"\nmodes = 2\ntolerance = 1.0e-8\nresidual_test = \"backward\"\n";
    let buckling = "\n[buckling]\nfactors = 1\ntolerance = 1.0e-8\n";
    let prestressed = "\n[prestressed_modal]\nmodes = 2\ntolerance = 1.0e-8\nresidual_test = \"backward\"\n";
    let mut met = 0;
    for (row, text, word) in [
        ("modal", on.clone() + modal, "shell_sections.a.ply_stresses"),
        (
            "buckling",
            on.clone() + PUSH + buckling,
            "shell_sections.a.ply_stresses",
        ),
        (
            "prestressed",
            on.clone() + GRAVITY + prestressed,
            "shell_sections.a.ply_stresses",
        ),
        ("symmetric", strip_case("", FREE), "torque_free"),
    ] {
        let case = run(&dir, "w1", &text);
        let w = warnings(report(&case));
        println!("  W1 {row}: {w:?}");
        met += usize::from(w.len() == 1 && w[0].contains(word) && report(&case).get("ply_results").is_none());
    }
    c.holds("W1 named", met == 4, &format!("{met} of 4"));
    let (r, _) = outputs(&dir, "both", &(on + GRAVITY + SPIN + FREE));
    let w = warnings(&r);
    c.holds(
        "W1 none where both apply",
        w.is_empty() && r["layup_torque_free"] == true,
        &format!("{w:?}"),
    );
    c.finish();
}

#[test]
fn b1_the_bytes_with_the_keys_off() {
    let mut c = Checks(Vec::new());
    let dir = project("b1");
    let bytes = |text: &str| {
        run(&dir, "b1", &(text.to_string() + OUTPUT));
        ["out.vtu", "out.json"].map(|f| std::fs::read(dir.join(f)).unwrap())
    };
    let off = "ply_stresses = false\n";
    for (row, without, with) in [
        (
            "panel P",
            panel_case(true) + SPIN,
            layup_panel(off) + SPIN + "torque_free = false\n",
        ),
        ("strip", strip_case("", ""), strip_case(off, "torque_free = false\n")),
        ("plate and box", box_case(""), box_case(off)),
    ] {
        let (a, b) = (bytes(&without), bytes(&with));
        c.holds(
            &format!("B1 {row}"),
            a == b,
            &format!("{} and {} bytes", a[0].len(), a[1].len()),
        );
    }
    c.finish();
}
