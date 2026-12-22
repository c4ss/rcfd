//! F-1040 (ADR 1288): `[shell_sections.<name>]` of the solid case file. A curved panel in two element sets, with thickness
//! sections and with a layup, run from case files against the same model made by library calls (L1 to L3, W1, N1), the
//! rotating cross-ply strip of F-591 as a case file (F1, F2, N2), the refusals with their lines (R1 to R3), the exclusion
//! and the rigid sets (X1, X2) and the regions of `validate_case` (V1). Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, IntermediateOutcome, Part2Outcome, SolidCase, SolidOutcome};
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::{factors, BucklingOptions};
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart};
use rcfd_fem::shell::stresses;
use rcfd_fem::solve::{solve_static, StaticOptions, StaticSolver};
use rcfd_fem::{BlockProperty, Constraint, Load, Material, Ply, SolidMesh, SolidModel, SolidResult};
use rcfd_io::gmsh_solid::{read_file, SolidImportOptions};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_post::solid_output::solid_vtu_string;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::PathBuf;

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

fn strip() -> String {
    let (nodes, cells) = grid((0.0, 0.1, 40), (-0.01, 0.02, 4), |_| 0.0);
    let elements: Vec<Element> = cells.into_iter().map(|c| (3, 1, c)).collect();
    msh(&[(2, "strip")], &nodes, &elements)
}

/// The box `[0, 1]^2 x [0, 0.5]` of 2 x 2 x 1 cells, the plate `1 < x < 2` of 4 x 2 cells and with `second` the plate
/// `-1 < x < 0`, all sharing nodes; with `alone` the plate only.
fn plate_with_box(second: bool, alone: bool) -> String {
    let (mut nodes, mut elements): (Vec<Vec3>, Vec<Element>) = (Vec::new(), Vec::new());
    fn put(nodes: &mut Vec<Vec3>, p: Vec3) -> usize {
        nodes.iter().position(|q| *q == p).unwrap_or_else(|| {
            nodes.push(p);
            nodes.len() - 1
        })
    }
    if !alone {
        for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let at = |a: usize, b: usize, c: f64| [0.5 * (i + a) as f64, 0.5 * (j + b) as f64, c];
            let mut ids = Vec::new();
            for z in [0.0, 0.5] {
                for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    ids.push(put(&mut nodes, at(a, b, z)));
                }
            }
            elements.push((5, 3, ids));
        }
    }
    for (group, x0) in [(1, 1.0), (2, -1.0)].into_iter().take(1 + usize::from(second)) {
        let (points, cells) = grid((x0, 1.0, 4), (0.0, 1.0, 2), |_| 0.0);
        let ids: Vec<usize> = points.into_iter().map(|p| put(&mut nodes, p)).collect();
        elements.extend(
            cells
                .into_iter()
                .map(|c| (3, group, c.iter().map(|&n| ids[n]).collect())),
        );
    }
    let mut groups = vec![(2, "plate")];
    if !alone {
        groups.extend([(2, "second"), (3, "box")]);
    }
    if !second {
        groups.retain(|g| g.1 != "second");
        for e in elements.iter_mut().filter(|e| e.1 == 3) {
            e.1 = 2;
        }
    }
    msh(&groups, &nodes, &elements)
}

// ------------------------------------------------------------------------------------------------------------ the cases

fn folder(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1040_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A folder with the mesh files of the cases: `t`, `p`, `strip`, `box`, `two`, `alone` as `.msh`, `t` and `box` also as
/// native files with the shell blocks in them.
fn project(tag: &str) -> PathBuf {
    let dir = folder(tag);
    for (name, text) in [
        ("t", panel(true)),
        ("p", panel(false)),
        ("strip", strip()),
        ("box", plate_with_box(false, false)),
        ("two", plate_with_box(true, false)),
        ("alone", plate_with_box(false, true)),
    ] {
        std::fs::write(dir.join(format!("{name}.msh")), text).unwrap();
    }
    for (name, groups) in [("t", vec!["skin", "tip"]), ("box", vec!["plate"])] {
        let mut mesh = shells(&dir, name, &groups);
        if name == "t" {
            let some: Vec<usize> = mesh.element_set("skin").unwrap()[..5].to_vec();
            mesh.add_element_set("some", some).unwrap();
            let both: Vec<usize> = (0..mesh.n_elements()).collect();
            mesh.add_element_set("both", both).unwrap();
        }
        let native = NativeMesh {
            solid: Some(mesh),
            ..Default::default()
        };
        write_file(dir.join(format!("{name}.rcfdmesh")), &native).unwrap();
    }
    dir
}

/// The mesh `name` by the importer with the shell groups `groups`.
fn shells(dir: &std::path::Path, name: &str, groups: &[&str]) -> SolidMesh {
    let shell_groups = groups.iter().map(|g| g.to_string()).collect();
    let options = SolidImportOptions { shell_groups };
    read_file(dir.join(format!("{name}.msh")), &options).unwrap().0
}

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

fn run(dir: &std::path::Path, name: &str, text: &str) -> CaseRun {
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
fn twin(dir: &std::path::Path, layup: bool) -> SolidModel {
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

const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ROTATING: &str = "\n[rotating]\naxis = [0.0, 0.0, 1.0]\norigin = [-0.2, 0.0, 0.0]\nspeeds = [0.0, 20.0, 40.0]\nmodes = 4\ntolerance = 1.0e-10\n";
const SPEEDS: [f64; 3] = [0.0, 20.0, 40.0];

/// L1 or L2, the static part of L3, and W1.
/// `test` is the residual measure of the modal, pre-stressed and rotating analyses, in the case and in the library.
fn panel_against_library(row: &str, layup: bool, test: ResidualTest) {
    let mut c = Checks(Vec::new());
    let dir = project(&row.replace(' ', "_"));
    let base = panel_case(layup);
    let word = if test == ResidualTest::Backward {
        "backward"
    } else {
        "relative"
    };
    let measure = format!("residual_test = \"{word}\"\n");
    let free = twin(&dir, layup);
    let mut reports = Vec::new();

    // static; the loads in ascending order of their names, as the case adds them
    let case = run(
        &dir,
        "static",
        &(base.clone() + GRAVITY + SPIN + PULL + "\n[output]\nvtu = \"static.vtu\"\nreport = \"static.json\"\n"),
    );
    let m = loaded(&free, &[GRAVITY, PULL, SPIN]);
    let want = solve_static(&m, &direct()).unwrap();
    let got = static_result(&case);
    c.same(
        &format!("{row} static displacement"),
        got.displacement_values(),
        want.displacement_values(),
    );
    c.same(
        &format!("{row} static reactions"),
        got.reactions().unwrap(),
        want.reactions().unwrap(),
    );
    let vtu = std::fs::read_to_string(dir.join("static.vtu")).unwrap();
    let same = vtu == solid_vtu_string(&m, &want).unwrap();
    c.holds(
        &format!("L3 ({row}) .vtu bytes"),
        same,
        &format!("{} bytes, equal {same}", vtu.len()),
    );
    let (got, by_hand) = report_numbers(report(&case), &m, &want);
    c.same(&format!("L3 ({row}) numbers of the report"), &got, &by_hand);
    reports.push(report(&case).clone());

    // modal
    let analysis = "\n[analysis]\ntype = \"modal\"\nmodes = 6\ntolerance = 1.0e-10\n";
    let case = run(&dir, "modal", &(base.clone() + analysis + &measure));
    let want = modal_analysis(&free, &ModalOptions::new(6).tolerance(1e-10).residual_test(test)).unwrap();
    let CaseRun::Solid(r) = &case else { panic!("not modal") };
    let SolidOutcome::Modal(got) = &r.outcome else {
        panic!("not modal")
    };
    println!("  {row} modal frequencies {:?}", want.frequencies);
    c.same(&format!("{row} modal eigenvalues"), &got.eigenvalues, &want.eigenvalues);
    c.same(&format!("{row} modal modes"), &got.modes.concat(), &want.modes.concat());
    reports.push(report(&case).clone());

    // buckling
    let case = run(
        &dir,
        "buckling",
        &(base.clone() + PUSH + "\n[buckling]\nfactors = 2\ntolerance = 1.0e-10\n"),
    );
    let m = loaded(&free, &[PUSH]);
    let state = Prestress::from_static(&m, &solve_static(&m, &direct()).unwrap()).unwrap();
    let options = BucklingOptions::new(2)
        .tolerance(1e-10)
        .residual_test(ResidualTest::Backward);
    let want = factors(&m, &state, &options).unwrap();
    let CaseRun::Intermediate(r) = &case else {
        panic!("not buckling")
    };
    let IntermediateOutcome::Buckling(got) = &r.outcome else {
        panic!("not buckling")
    };
    println!("  {row} buckling factors {:?}", want.factors);
    c.holds(
        &format!("{row} buckling factors found"),
        want.factors.len() == 2,
        &want.factors.len().to_string(),
    );
    c.same(&format!("{row} buckling factors"), &got.factors, &want.factors);
    c.same(
        &format!("{row} buckling modes"),
        &got.modes.concat(),
        &want.modes.concat(),
    );
    reports.push(report(&case).clone());

    // pre-stressed modal
    let table = "\n[prestressed_modal]\nmodes = 4\ntolerance = 1.0e-10\n";
    let case = run(&dir, "prestressed", &(base.clone() + GRAVITY + SPIN + table + &measure));
    let m = loaded(&free, &[GRAVITY, SPIN]);
    let state = Prestress::from_static(&m, &solve_static(&m, &direct()).unwrap()).unwrap();
    let want = prestressed_modes(&m, &state, &ModalOptions::new(4).tolerance(1e-10).residual_test(test)).unwrap();
    let CaseRun::Intermediate(r) = &case else {
        panic!("not pre-stressed")
    };
    let IntermediateOutcome::PrestressedModal(got) = &r.outcome else {
        panic!("not pre-stressed")
    };
    println!("  {row} pre-stressed frequencies {:?}", want.frequencies);
    c.same(
        &format!("{row} pre-stressed eigenvalues"),
        &got.eigenvalues,
        &want.eigenvalues,
    );
    c.same(
        &format!("{row} pre-stressed modes"),
        &got.modes.concat(),
        &want.modes.concat(),
    );
    reports.push(report(&case).clone());

    // rotating
    let mut options = RotatingOptions::new(4).modal(ModalOptions::new(4).tolerance(1e-10).residual_test(test));
    options.static_options = direct();
    let case = run(&dir, "rotating", &(base.clone() + ROTATING + &measure));
    let part = RotatingPart::new(&free, AXIS, [-0.2, 0.0, 0.0], &options).unwrap();
    let want = part.campbell(&SPEEDS).unwrap();
    let CaseRun::Intermediate(r) = &case else {
        panic!("not rotating")
    };
    let IntermediateOutcome::Rotating(got) = &r.outcome else {
        panic!("not rotating")
    };
    let values = |t: &rcfd_fem::rotating::CampbellTable| -> (Vec<f64>, Vec<f64>) {
        let e = t.tracks.iter().flat_map(|t| t.eigenvalues.iter().flatten().copied());
        let v = t
            .tracks
            .iter()
            .flat_map(|t| t.modes.iter().flatten().flatten().copied());
        (e.collect(), v.collect())
    };
    let (a, b) = (values(got), values(&want));
    println!("  {row} rotating eigenvalues {:?}", b.0);
    c.holds(
        &format!("{row} rotating values found"),
        b.0.len() == 12,
        &b.0.len().to_string(),
    );
    c.same(&format!("{row} rotating eigenvalues"), &a.0, &b.0);
    c.same(&format!("{row} rotating modes"), &a.1, &b.1);
    reports.push(report(&case).clone());

    // rotating with the Coriolis matrix
    let case = run(&dir, "coriolis", &(base + ROTATING + &measure + "coriolis = true\n"));
    let part = RotatingPart::new(
        &free,
        AXIS,
        [-0.2, 0.0, 0.0],
        &options.clone().coriolis(true).shells(true),
    )
    .unwrap();
    let CaseRun::Part2(r) = &case else {
        panic!("not coriolis")
    };
    let Part2Outcome::Coriolis { speeds: got, .. } = &r.outcome else {
        panic!("not coriolis")
    };
    let of = |s: &rcfd_fem::gyro::SplitModes| s.modes.iter().map(|m| m.frequency).collect::<Vec<f64>>();
    let want: Vec<f64> = SPEEDS.iter().flat_map(|&w| of(&part.split_modes(w).unwrap())).collect();
    println!("  {row} split frequencies {want:?}");
    c.same(
        &format!("{row} split frequencies"),
        &got.iter().flat_map(of).collect::<Vec<f64>>(),
        &want,
    );
    reports.push(report(&case).clone());

    // W1: elements, thickness, plies and mass per area by hand
    let hand = if layup {
        [("a", 16, 0, 0.008, 4, 13.8), ("b", 16, 0, 0.005, 0, 13.5)]
    } else {
        [("a", 16, 0, 0.008, 0, 62.8), ("b", 0, 32, 0.005, 0, 13.5)]
    };
    let right = |r: &Value| {
        hand.iter().all(|&(name, quads, triangles, t, plies, mass)| {
            let s = &r["shell_sections"][name];
            let near = |k: &str, v: f64| s[k].as_f64().is_some_and(|x| (x / v - 1.0).abs() < 1e-12);
            s["shell4"] == quads
                && s["shell3"] == triangles
                && s["plies"] == plies
                && near("thickness", t)
                && near("mass_per_area", mass)
        })
    };
    let n = reports.iter().filter(|r| right(r)).count();
    println!("  W1 {row}: {}", reports[0]["shell_sections"]);
    c.holds(
        &format!("W1 ({row}) reports with the sections"),
        n == 6,
        &format!("{n} of 6"),
    );
    c.finish();
}

/// The numbers of the static report and the same from the library result.
fn report_numbers(r: &Value, m: &SolidModel, want: &SolidResult) -> (Vec<f64>, Vec<f64>) {
    let (mut got, mut hand) = (Vec::new(), Vec::new());
    let mut put = |v: &Value, x: f64| {
        got.push(v.as_f64().unwrap_or(f64::NAN));
        hand.push(x);
    };
    let n = m.mesh().nodes().len();
    let u: Vec<&[f64]> = (0..n).map(|a| &want.displacement(a)[..3]).collect();
    let size = |a: &usize| (u[*a][0] * u[*a][0] + u[*a][1] * u[*a][1] + u[*a][2] * u[*a][2]).sqrt();
    let most = (0..n).max_by(|a, b| size(a).total_cmp(&size(b))).unwrap();
    let d = &r["displacement"];
    put(&d["max_magnitude"], size(&most));
    put(&d["max_magnitude_node"], most as f64);
    for k in 0..3 {
        put(&d["min"][k], u.iter().map(|v| v[k]).fold(f64::INFINITY, f64::min));
        put(&d["max"][k], u.iter().map(|v| v[k]).fold(f64::NEG_INFINITY, f64::max));
        let dofs = want.dofs();
        let re = want.reactions().unwrap();
        let root = m.mesh().node_set("root").unwrap();
        let sum: f64 = root.iter().map(|&a| re[dofs.equation(a, k).unwrap()]).sum();
        put(&r["reactions"]["root"][k], sum);
    }
    let all = stresses(m, want.displacement_values()).unwrap();
    let big = |f: &dyn Fn(&rcfd_fem::shell::ShellStresses) -> f64| {
        all.iter()
            .map(|(e, s)| (f(s), *e))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .unwrap()
    };
    let abs = |v: &[f64]| v.iter().map(|x| x.abs()).fold(0.0, f64::max);
    // von Mises of a plane stress state
    let mises = |s: &[f64; 3]| (s[0] * s[0] - s[0] * s[1] + s[1] * s[1] + 3.0 * s[2] * s[2]).sqrt();
    for (key, (v, e)) in [
        ("membrane_force_max", big(&|s| abs(&s.membrane))),
        ("moment_max", big(&|s| abs(&s.bending))),
        ("shear_force_max", big(&|s| abs(&s.shear))),
        ("face_von_mises_max", big(&|s| mises(&s.top).max(mises(&s.bottom)))),
    ] {
        put(&r["shell_resultants"][key]["value"], v);
        put(&r["shell_resultants"][key]["element"], e as f64);
    }
    // each number against its own size
    let scale = |v: Vec<f64>, by: &[f64]| {
        v.iter()
            .zip(by)
            .map(|(x, s)| if *s == 0.0 { 1.0 + x } else { x / s })
            .collect()
    };
    (scale(got, &hand), scale(hand.clone(), &hand))
}

#[test]
fn l1_thickness_sections_equal_the_library() {
    panel_against_library("L1", false, ResidualTest::Relative);
}

#[test]
fn l2_a_layup_with_an_orientation_equals_the_library() {
    panel_against_library("L2", true, ResidualTest::Backward);
}

/// Run 1 of L2 as first written (amendment 2): with the relative residual the modal analysis of panel P stops above 1e-10,
/// in the library as in the case.
#[test]
#[ignore = "ADR 1288 amendment 2: the record of run 1 of L2; the relative residual of 1e-10 is not reached on this panel"]
fn l2_run_1_with_the_relative_residual() {
    let dir = project("L2r");
    let library = modal_analysis(&twin(&dir, true), &ModalOptions::new(6).tolerance(1e-10));
    println!("the library alone: {:?}", library.err().map(|e| e.to_string()));
    panel_against_library("L2 run 1", true, ResidualTest::Relative);
}

#[test]
fn n1_w1_without_orientation_and_without_the_table() {
    let mut c = Checks(Vec::new());
    let dir = project("n1");
    let text = panel_case(true) + GRAVITY + SPIN + PULL;
    assert!(text.contains(ORIENTATION));
    let case = run(&dir, "n1", &text.replace(ORIENTATION, ""));
    let want = solve_static(&loaded(&twin(&dir, true), &[GRAVITY, PULL, SPIN]), &direct()).unwrap();
    let d = difference(static_result(&case).displacement_values(), want.displacement_values());
    c.holds("N1 without orientation", d >= 1e-6, &format!("{d:.6e} (limit >= 1e-6)"));
    let solid = "[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [2, 1, 1]\n".to_string() + STEEL;
    let held = "\n[constraints.held]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
    let case = run(&dir, "w1", &(solid + held + GRAVITY));
    let r = report(&case);
    let none = r.get("shell_sections").is_none() && r.get("shell_resultants").is_none() && r.get("stress").is_some();
    c.holds("W1 no key without the table", none, &none.to_string());
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------- the strip

const OMEGA0: f64 = 535.0652;
const F0: f64 = 85.1583;
const SOUTHWELL: f64 = 1.1933364;

fn strip_case(more: &str) -> String {
    let ply = |a: f64| format!("  {{ material = \"ud\", thickness = 0.0005, angle = {a:?} }},\n");
    let plies = ply(0.0) + &ply(90.0) + &ply(90.0) + &ply(0.0);
    let half = 0.5 * OMEGA0;
    mesh_table("strip.msh")
        + PLY
        + &format!("\n[shell_sections.strip]\nelement_set = \"strip\"\nplies = [\n{plies}]\n")
        + ROOT
        + "\n[constraints.twist]\nset = \"strip\"\nrotations = [\"x\"]\n"
        + &format!("\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, {half:?}, {OMEGA0:?}]\nmodes = 4\ntolerance = 1.0e-12\nresidual_test = \"backward\"\n{more}")
}

/// The Campbell table of a strip case: per speed, the frequency of the mode with the largest kinetic share in `u_z`, and
/// whether that share is more than a half.
fn flap(
    dir: &std::path::Path,
    name: &str,
    text: &str,
    part: &RotatingPart,
    model: &SolidModel,
) -> (Vec<f64>, usize, Vec<f64>) {
    let case = run(dir, name, text);
    let CaseRun::Intermediate(r) = &case else {
        panic!("not rotating")
    };
    let IntermediateOutcome::Rotating(t) = &r.outcome else {
        panic!("not rotating")
    };
    let dofs = model.dof_map();
    let mut found = Vec::new();
    let mut clear = 0;
    for j in 0..3 {
        let share = |phi: &Vec<f64>| {
            let mut y = vec![0.0; phi.len()];
            part.mass().matvec(phi, &mut y);
            let (mut z, mut all) = (0.0, 0.0);
            for (e, (a, b)) in phi.iter().zip(&y).enumerate() {
                all += a * b;
                if dofs.node_component(e).unwrap().1 == 2 {
                    z += a * b;
                }
            }
            z / all
        };
        let shares: Vec<(f64, f64)> = t
            .tracks
            .iter()
            .filter_map(|k| Some((share(k.modes[j].as_ref()?), k.frequencies[j]?)))
            .collect();
        let best = shares.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        println!("  {name} speed {j}: (u_z share, Hz) {shares:?}");
        clear += usize::from(best.0 > 0.5);
        found.push(best.1);
    }
    (
        found,
        clear,
        t.tracks
            .iter()
            .flat_map(|k| k.eigenvalues.iter().flatten().copied())
            .collect(),
    )
}

#[test]
fn f1_f2_n2_the_rotating_strip_of_f591() {
    let mut c = Checks(Vec::new());
    let dir = project("strip");
    let mut mesh = shells(&dir, "strip", &["strip"]);
    let plies = [0.0, 90.0, 90.0, 0.0].map(|a| ply(ud(), 0.0005, a));
    set_property(&mut mesh, "strip", &BlockProperty::layup(plies.to_vec()).unwrap(), None);
    let root = nodes_at(&mesh, 0.0);
    mesh.add_node_set("root", root).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("strip", steel()).unwrap();
    for k in 0..6 {
        m.add_constraint(Constraint::displacement("root", k, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("strip", 3, 0.0)).unwrap();
    let modal = ModalOptions::new(4)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward);
    let mut options = RotatingOptions::new(4).modal(modal);
    options.static_options = direct();
    let part = RotatingPart::new(&m, AXIS, [0.0; 3], &options).unwrap();

    let (f, clear, eigenvalues) = flap(&dir, "strip", &strip_case(""), &part, &m);
    for (j, ratio) in [(1, 0.5), (2, 1.0)] {
        let want = F0 * (1.0f64 + SOUTHWELL * ratio * ratio).sqrt();
        println!("  F1 at {ratio} omega_0: {} Hz, Southwell {want} Hz", f[j]);
        c.at_most(&format!("F1 flap at {ratio} omega_0"), (f[j] / want - 1.0).abs(), 2e-2);
    }
    let table = part.campbell(&[0.0, 0.5 * OMEGA0, OMEGA0]).unwrap();
    let want: Vec<f64> = table
        .tracks
        .iter()
        .flat_map(|k| k.eigenvalues.iter().flatten().copied())
        .collect();
    c.same("F2 eigenvalues against the library", &eigenvalues, &want);
    c.holds("F2 the flap mode is clear", clear == 3, &format!("{clear} of 3"));

    let (f, _, _) = flap(&dir, "soft", &strip_case("stress_stiffening = false\n"), &part, &m);
    let off = (f[2] / (F0 * (1.0 + SOUTHWELL).sqrt()) - 1.0).abs();
    c.holds(
        "N2 without stress stiffening",
        off > 0.2,
        &format!("{off:.6e} (limit > 0.2)"),
    );
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------- the refusals

/// The diagnostics of a text that must be refused, at parsing or at the build.
fn refused(dir: &std::path::Path, text: &str) -> Vec<Diagnostic> {
    match SolidCase::parse_toml_in(text, dir) {
        Err(d) => d,
        Ok(case) => case.build().err().unwrap_or_default(),
    }
}

/// Counts the texts refused at `path`, on the line that starts with `line`, with `word` in the message.
fn count(c: &mut Checks, row: &str, dir: &std::path::Path, list: &[(&str, String, &str, &str, &str)], expected: usize) {
    let mut met = 0;
    for (name, text, path, line, word) in list {
        let ds = refused(dir, text);
        let hit = ds.iter().find(|d| d.path == *path && d.message.contains(word));
        let on = |d: &Diagnostic| {
            d.line
                .and_then(|l| text.lines().nth(l - 1))
                .unwrap_or("no line")
                .to_string()
        };
        let ok = hit.is_some_and(|d| on(d).starts_with(line));
        met += usize::from(ok);
        match hit {
            Some(d) => println!(
                "  {row} {name}: {} | {} | {} {}",
                d.path,
                on(d),
                d.message,
                if ok { "" } else { "MISSED" }
            ),
            None => println!("  {row} {name}: MISSED {ds:?}"),
        }
    }
    c.holds(
        &format!("{row} refused at the key and the line"),
        met == expected && list.len() == expected,
        &format!("{met} of {}", list.len()),
    );
}

#[test]
fn r1_the_refusals_of_the_acceptance() {
    let mut c = Checks(Vec::new());
    let dir = project("r1");
    let skin = |t: &str| mesh_table("t.msh") + STEEL + &thick("a", "skin", t, "steel");
    let boxed = |file: &str, set: &str| mesh_table(file) + STEEL + &thick("a", set, "0.01", "steel");
    let plies = |m: &str, t: &str| {
        let head = mesh_table("p.msh") + PLY + "\n[shell_sections.a]\nelement_set = \"skin\"\n";
        head + &format!("plies = [{{ material = \"{m}\", thickness = {t}, angle = 0.0 }}]\n")
    };
    let set = "shell_sections.a.element_set";
    let native = mesh_table("t.rcfdmesh") + STEEL;
    let list = [
        (
            "no section, a table for the other set",
            native.clone() + &thick("a", "skin", "0.01", "steel"),
            "mesh.file",
            "file =",
            "no section",
        ),
        ("no section, no table", native, "mesh.file", "file =", "no section"),
        ("solid set, .msh", boxed("box.msh", "box"), set, "element_set =", "box"),
        (
            "solid set, native",
            boxed("box.rcfdmesh", "box"),
            set,
            "element_set =",
            "Hex8",
        ),
        (
            "unknown set, .msh",
            boxed("t.msh", "wing"),
            set,
            "element_set =",
            "wing",
        ),
        (
            "unknown set, native",
            boxed("t.rcfdmesh", "wing"),
            set,
            "element_set =",
            "does not exist",
        ),
        (
            "thickness 0",
            skin("0.0"),
            "shell_sections.a.thickness",
            "thickness =",
            "positive",
        ),
        (
            "thickness -1 mm",
            skin("\"-1 mm\""),
            "shell_sections.a.thickness",
            "thickness =",
            "positive",
        ),
        (
            "ply thickness 0",
            plies("ud", "0.0"),
            "shell_sections.a.plies",
            "plies =",
            "positive",
        ),
        (
            "unknown ply material",
            plies("kevlar", "0.001"),
            "shell_sections.a.plies",
            "plies =",
            "does not exist",
        ),
        (
            "shared nodes, .msh",
            boxed("box.msh", "plate"),
            set,
            "element_set =",
            "joint",
        ),
        (
            "shared nodes, native",
            boxed("box.rcfdmesh", "plate"),
            set,
            "element_set =",
            "joint",
        ),
    ];
    count(&mut c, "R1", &dir, &list, 12);
    c.finish();
}

#[test]
fn r2_the_other_refusals_of_the_table() {
    let mut c = Checks(Vec::new());
    let dir = project("r2");
    let head = mesh_table("p.msh") + STEEL + PLY;
    let section = |keys: &str| head.clone() + "\n[shell_sections.a]\n" + keys;
    let one = |more: &str| format!("plies = [{{ material = \"ud\", thickness = 0.001, angle = 0.0 }}]\n{more}");
    let on = |keys: &str| section(&format!("element_set = \"skin\"\n{keys}"));
    let native = mesh_table("t.rcfdmesh") + STEEL;
    let rubber = "\n[materials.rubber]\nkind = \"hyperelastic\"\nmu = 1.0e6\nkappa = 1.0e9\n";
    let twice = "\n[materials.ud]\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\n";
    let hyper = "plies = [{ material = \"rubber\", thickness = 0.001, angle = 0.0 }]\n";
    let whole = "thickness = 0.01\nmaterial = \"steel\"\n";
    let flat = mesh_table("strip.msh")
        + PLY
        + "\n[shell_sections.a]\nelement_set = \"strip\"\n"
        + &one("orientation = [0.0, 0.0, 1.0]\n");
    let bar = "[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [2, 1, 1]\n".to_string()
        + STEEL
        + "\n[constraints.held]\nset = \"xmin\"\n";
    let triangles = mesh_table("t.msh") + PLY + "\n[shell_sections.a]\nelement_set = \"tip\"\n" + &one("");
    let second =
        mesh_table("t.msh") + STEEL + "element_set = \"skin\"\n" + ALUMINIUM + &thick("a", "skin", "0.01", "aluminium");
    let (set, plies, orientation) = (
        "shell_sections.a.element_set",
        "shell_sections.a.plies",
        "shell_sections.a.orientation",
    );
    let rotations = "constraints.held.rotations";
    let list = [
        (
            "unknown key",
            on("layers = 3\n"),
            "shell_sections.a.layers",
            "layers =",
            "unknown",
        ),
        ("no element_set", section(whole), set, "[shell_sections.a]", "required"),
        ("both forms", on(&one(whole)), plies, "plies =", "not both"),
        (
            "neither form",
            on(""),
            "shell_sections.a.thickness",
            "[shell_sections.a]",
            "required",
        ),
        (
            "thickness alone",
            on("thickness = 0.01\n"),
            "shell_sections.a.material",
            "[shell_sections.a]",
            "required",
        ),
        (
            "material alone",
            on("material = \"steel\"\n"),
            "shell_sections.a.thickness",
            "[shell_sections.a]",
            "required",
        ),
        (
            "a ply without angle",
            on("plies = [{ material = \"ud\", thickness = 0.001 }]\n"),
            plies,
            "plies =",
            "angle",
        ),
        (
            "a name in both tables",
            on(&one("")) + twice,
            plies,
            "plies =",
            "[materials]",
        ),
        (
            "orthotropic, homogeneous",
            on("thickness = 0.01\nmaterial = \"ud\"\n"),
            "shell_sections.a.material",
            "material =",
            "orthotropic",
        ),
        (
            "a hyperelastic ply",
            on(hyper) + rubber,
            plies,
            "plies =",
            "hyperelastic",
        ),
        (
            "orientation of two",
            on(&one("orientation = [1.0, 0.0]\n")),
            orientation,
            "orientation =",
            "3 numbers",
        ),
        (
            "orientation of zeros",
            on(&one("orientation = [0.0, 0.0, 0.0]\n")),
            orientation,
            "orientation =",
            "zero",
        ),
        ("orientation along the normal", flat, orientation, "orientation =", ""),
        (
            "in two sections",
            native.clone() + &thick("0", "both", "0.01", "steel") + &thick("a", "skin", "0.01", "steel"),
            set,
            "element_set = \"skin\"",
            "also in",
        ),
        (
            "a part of a block",
            native + &thick("a", "some", "0.01", "steel"),
            set,
            "element_set =",
            "whole block",
        ),
        ("a layup on triangles", triangles, plies, "plies =", "triangles"),
        (
            "a second material",
            second,
            set,
            "element_set = \"skin\"",
            "also have the material",
        ),
        (
            "rotations of a solid",
            bar.clone() + "rotations = [\"x\"]\n",
            rotations,
            "rotations =",
            "no rotations",
        ),
        (
            "rotations of nothing known",
            bar.clone() + "rotations = [\"r\"]\n",
            rotations,
            "rotations =",
            "expected",
        ),
        (
            "rotations with a value",
            bar + "rotations = [\"x\"]\nvalue = 0.1\n",
            "constraints.held.value",
            "value =",
            "components",
        ),
    ];
    count(&mut c, "R2", &dir, &list, 20);
    c.finish();
}

#[test]
fn r3_the_tables_that_do_not_run_with_shells() {
    let mut c = Checks(Vec::new());
    let dir = project("r3");
    let table = |name: &'static str, entry: &str, word: &'static str| {
        let line = if entry.is_empty() {
            format!("[{name}]")
        } else {
            format!("[{name}.{entry}]")
        };
        (name, panel_case(false) + "\n" + &line + "\n", line, word)
    };
    let own = "ADR 1288";
    let rows = [
        table("harmonic", "", "F-982"),
        table("transient", "", "F-982"),
        table("direct_harmonic", "", "F-982"),
        table("radiated_sound", "", "F-982"),
        table("fatigue", "", "F-982"),
        table("random_vibration", "", "F-983"),
        table("load_only", "a", own),
        table("nonlinear", "", own),
        table("time_stepping", "", own),
        table("cyclic", "", own),
        table("cyclic_modal", "", own),
        table("reduction", "", own),
        table("superelements", "a", own),
    ];
    let list: Vec<(&str, String, &str, &str, &str)> = rows
        .iter()
        .map(|(n, text, line, word)| (*n, text.clone(), *n, line.as_str(), *word))
        .collect();
    count(&mut c, "R3", &dir, &list, 13);
    c.finish();
}

// ------------------------------------------------------------------------------------------------ exclusion, rigid sets

#[test]
fn x1_excluded_solids_and_shells() {
    let mut c = Checks(Vec::new());
    let dir = project("x1");
    let hold = "\n[node_sets.near]\nbox_min = [0.999999, -9.0, -1.0e-6]\nbox_max = [1.000001, 9.0, 1.0e-6]\n\n[constraints.near]\nset = \"near\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n";
    let text = mesh_table("two.msh")
        + "excluded_sets = [\"box\", \"second\"]\n"
        + STEEL
        + "\n[materials.of_box]\nelement_set = \"box\"\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\n"
        + ALUMINIUM
        + &thick("a", "plate", "0.01", "steel")
        + &thick("b", "second", "0.02", "aluminium")
        + hold
        + GRAVITY;
    let case = run(&dir, "x1", &text);
    let CaseRun::Solid(r) = &case else { panic!("not static") };
    let got = static_result(&case);

    let mut mesh = shells(&dir, "alone", &["plate"]);
    set_property(&mut mesh, "plate", &BlockProperty::shell(0.01).unwrap(), None);
    let near = nodes_at(&mesh, 1.0);
    mesh.add_node_set("near", near).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("plate", steel()).unwrap();
    for k in 0..6 {
        m.add_constraint(Constraint::displacement("near", k, 0.0)).unwrap();
    }
    let m = loaded(&m, &[GRAVITY]);
    let want = solve_static(&m, &direct()).unwrap();
    let nodes = r.setup.model.mesh().nodes();
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for (n, p) in m.mesh().nodes().iter().enumerate() {
        let of = nodes
            .iter()
            .position(|q| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-9))
            .unwrap();
        a.extend_from_slice(got.displacement(of));
        b.extend_from_slice(want.displacement(n));
    }
    c.holds(
        "X1 nodes",
        nodes.len() == m.mesh().nodes().len(),
        &nodes.len().to_string(),
    );
    c.at_most("X1 displacement against the plate alone", difference(&a, &b), 1e-8);
    c.finish();
}

#[test]
fn x2_rigid_sets_of_shells() {
    let mut c = Checks(Vec::new());
    let dir = project("x2");
    let base = panel_case(false) + GRAVITY + PULL;
    let edge = "\n[rigid_sets.end]\nset = \"edge\"\nreference = [1.0, 0.25, 0.1]\n";
    let tip = "\n[rigid_sets.end]\nelement_set = \"tip\"\nreference = [0.75, 0.25, 0.05]\n";
    let case = run(&dir, "edge", &(base.clone() + edge));
    let mut m = twin(&dir, false);
    m.add_constraint(Constraint::rigid_set("edge", [1.0, 0.25, 0.1]))
        .unwrap();
    let want = solve_static(&loaded(&m, &[GRAVITY, PULL]), &direct()).unwrap();
    c.same(
        "X2 the edge rigid",
        static_result(&case).displacement_values(),
        want.displacement_values(),
    );

    let case = run(&dir, "tip", &(base.clone() + tip));
    // the nodes of the elements of `tip` are the node set the importer gives it
    let mut m = twin(&dir, false);
    m.add_constraint(Constraint::rigid_set("tip", [0.75, 0.25, 0.05]))
        .unwrap();
    let want = solve_static(&loaded(&m, &[GRAVITY, PULL]), &direct()).unwrap();
    c.same(
        "X2 the element set rigid",
        static_result(&case).displacement_values(),
        want.displacement_values(),
    );

    let ds = refused(&dir, &(base + "\n[rigid_sets.end]\nelement_set = \"tip\"\n"));
    println!("  X2 without reference: {ds:?}");
    let ok = ds
        .iter()
        .any(|d| d.path.starts_with("rigid_sets.end.") && d.line.is_some());
    c.holds("X2 refused without reference", ok, &ok.to_string());
    c.finish();
}

// --------------------------------------------------------------------------------------------------------- validate_case

#[test]
fn v1_validate_case_knows_the_sets_of_the_sections() {
    let mut c = Checks(Vec::new());
    let dir = project("v1");
    let confine = |_: &str, _: &str| -> Result<(), String> { Ok(()) };
    let check = |text: &str| {
        validate(&Input {
            text,
            is_json: false,
            solid: true,
            base_dir: &dir,
            root: &dir,
            confine: &confine,
        })
    };
    let node = |g: &Value, id: &str| -> Value {
        let nodes = g["nodes"].as_array().unwrap();
        nodes.iter().find(|n| n["id"] == id).cloned().unwrap_or_default()
    };
    let text = panel_case(false) + GRAVITY;
    let r = check(&text);
    let skin = node(&r.setup_graph, "element_set:skin");
    println!("  V1 {skin}");
    let ok = skin["state"] == "mesh" && skin["roles"]["solid"] == "deformable";
    c.holds("V1 skin is a deformable element set", ok, &ok.to_string());
    let idle: Vec<&Value> = r
        .diagnostics
        .iter()
        .filter(|d| d["code"] == "VC210" && d["message"].as_str().unwrap_or("").contains("element set"))
        .filter(|d| ["skin", "tip"].iter().any(|s| d["region"] == *s))
        .collect();
    c.holds("V1 no VC210 for the sets", idle.is_empty(), &format!("{idle:?}"));
    let errors: Vec<&Value> = r.diagnostics.iter().filter(|d| d["severity"] == "error").collect();
    c.holds("V1 no error", errors.is_empty(), &format!("{errors:?}"));
    let rigid = "\n[rigid_sets.end]\nelement_set = \"tip\"\nreference = [0.75, 0.25, 0.05]\n";
    let tip = node(&check(&(text + rigid)).setup_graph, "element_set:tip");
    println!("  V1 {tip}");
    c.holds(
        "V1 a rigid shell set is rigid",
        tip["roles"]["solid"] == "rigid",
        &tip["roles"].to_string(),
    );
    c.finish();
}
