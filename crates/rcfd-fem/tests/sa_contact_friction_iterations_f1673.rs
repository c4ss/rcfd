//! F-1673 (ADR 1755): the Newton iterations of a load step with friction hardly grow with the mesh (A1 to A3), the answers are
//! those of the coupled tangent (E), and a run that goes on from its state within a Newton solve keeps its bits (S). A block
//! is pressed on a wider plate and pushed along it. Every value is printed. The finest mesh and E take long and are ignored
//! tests (amendment 1); run them with `--ignored`.

mod common;

use common::Checks;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::contact::friction::{solve_stages, ContactState, Stage};
use rcfd_fem::contact::keep::Keep;
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactResult, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

const E: f64 = 2.0e11;
const SIDE: f64 = 0.02;
const HEIGHT: f64 = 0.01;
/// The pressure on the block and the shear that pushes it, Pa: 400 N and 40 N.
const PRESS: f64 = 1.0e6;
const PUSH: f64 = 1.0e5;

/// Cells of the block and of the plate.
type Cells = ([usize; 3], [usize; 3]);
const COARSE: Cells = ([5, 5, 3], [7, 7, 3]);
const MIDDLE: Cells = ([10, 10, 5], [14, 14, 5]);
const FINE: Cells = ([16, 16, 8], [22, 22, 7]);

/// The block on z = 0 and the plate below it, moved by `shift` of its cell along x and y.
fn mesh(cells: Cells, shift: f64) -> SolidMesh {
    let off = shift * 2.0 * SIDE / cells.1[0] as f64;
    let block = hex_box([0.0; 3], [SIDE, SIDE, HEIGHT], cells.0).unwrap();
    let from = [-0.5 * SIDE - off, -0.5 * SIDE - off, -HEIGHT];
    let plate = hex_box(from, [2.0 * SIDE, 2.0 * SIDE, HEIGHT], cells.1).unwrap();
    let mut nodes = block.nodes().to_vec();
    let first = nodes.len();
    nodes.extend(plate.nodes());
    let mut out = SolidMesh::new(nodes).unwrap();
    let mut before = 0;
    for (part, shift) in [(&block, 0), (&plate, first)] {
        let of = |e: usize| part.element_nodes(e).iter().map(|v| v + shift).collect::<Vec<_>>();
        let nodes: Vec<usize> = (0..part.n_elements()).flat_map(of).collect();
        out.add_block(ElementKind::Hex8, nodes).unwrap();
        let mut take = |set: &str, name: &str| {
            let moved = |f: &FaceRef| FaceRef {
                element: f.element + before,
                face: f.face,
            };
            let faces = part.surface_set(set).unwrap().iter().map(moved).collect();
            out.add_surface_set(name, faces).unwrap();
        };
        if shift == 0 {
            take("zmin", "foot");
            take("zmax", "top");
        } else {
            take("zmax", "floor");
        }
        before += part.n_elements();
    }
    let held = plate.node_set("zmin").unwrap().iter().map(|v| v + first).collect();
    out.add_node_set("held", held).unwrap();
    out.add_element_set("all", (0..out.n_elements()).collect()).unwrap();
    out
}

fn model(mesh: &SolidMesh, tractions: &[Vec3]) -> SolidModel {
    let mut m = SolidModel::new(mesh.clone());
    m.add_material("all", Material::isotropic_elastic(E, 0.3, 1.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("held", c, 0.0)).unwrap();
    }
    for t in tractions {
        m.add_load(Load::traction("top", *t)).unwrap();
    }
    m
}

/// The options of the case file, for contactor cells of the length `size`.
fn options(size: f64) -> ContactOptions {
    ContactOptions::new(1, 1e-6 * size)
        .max_augmentations(400)
        .max_cycles(200)
        .factor(DirectFactor::SupernodalNestedDissection)
        .newton(NewtonOptions::new(1).max_iterations(200))
}

fn size(cells: Cells) -> f64 {
    SIDE / cells.0[0] as f64
}

/// Pressed in `steps` load steps, then pushed at `angle` to x in as many.
fn solved(
    mesh: &SolidMesh,
    cells: Cells,
    angle: f64,
    steps: usize,
    o: &ContactOptions,
    start: Option<&ContactState>,
) -> ContactResult {
    let press = [0.0, 0.0, -PRESS];
    let push = [PUSH * angle.cos(), PUSH * angle.sin(), 0.0];
    let (first, second) = (model(mesh, &[press]), model(mesh, &[press, push]));
    let stages = [Stage::new(&first, steps), Stage::new(&second, steps)];
    let pair = ContactPair::new("foot", Target::Surface("floor".into()), 100.0 * E / size(cells)).friction(0.15);
    solve_stages(&stages, &[pair], o, start).unwrap()
}

/// The mean iterations of a load step, and the most in one Newton solve.
fn iterations(name: &str, r: &ContactResult) -> (f64, usize) {
    let of = |s: &rcfd_fem::contact::ContactStep| s.solves.iter().map(|n| n.residuals.len() - 1).collect::<Vec<_>>();
    let all: Vec<Vec<usize>> = r.steps.iter().map(of).collect();
    for (k, s) in all.iter().enumerate() {
        println!(
            "{name} step {}: {} iterations, by solve {s:?}",
            k + 1,
            s.iter().sum::<usize>()
        );
    }
    let sum: usize = all.iter().flatten().sum();
    let sliding = r.steps.last().unwrap().friction.iter().filter(|f| f.sliding).count();
    let most = *all.iter().flatten().max().unwrap();
    let mean = sum as f64 / all.len() as f64;
    println!("{name}: mean {mean}, most in a solve {most}, {sliding} points slide at the end");
    assert!(sliding > 0, "{name}: no point slides");
    (mean, most)
}

const A: (&str, f64, f64) = ("A", 0.0, 0.0);
/// The plate moved by a third of its cell, the push turned by 30 degrees.
const A3: (&str, f64, f64) = ("A3", 1.0 / 3.0, 30.0 * (PI / 180.0));

/// The most iterations in one solve on each of `meshes`, and the mean of each.
fn meshes(c: &mut Checks, (name, shift, angle): (&str, f64, f64), meshes: &[(&str, Cells)]) -> Vec<f64> {
    let mut means = Vec::new();
    for &(which, cells) in meshes {
        let r = solved(&mesh(cells, shift), cells, angle, 5, &options(size(cells)), None);
        let (mean, most) = iterations(&format!("{name} {which}"), &r);
        c.at_most(&format!("{name} {which}, most in a solve"), most as f64, 12.0);
        means.push(mean);
    }
    means
}

fn coarse_and_middle(case: (&str, f64, f64)) {
    let mut c = Checks::new();
    meshes(&mut c, case, &[("coarse", COARSE), ("middle", MIDDLE)]);
    c.finish();
}

fn fine_over_coarse(case: (&str, f64, f64)) {
    let mut c = Checks::new();
    let means = meshes(&mut c, case, &[("coarse", COARSE), ("fine", FINE)]);
    c.at_most(&format!("{} mean, fine over coarse", case.0), means[1] / means[0], 1.25);
    c.finish();
}

#[test]
fn a_the_iterations_hardly_grow_with_the_mesh() {
    coarse_and_middle(A);
}

#[test]
fn a3_nor_on_a_case_that_no_trial_has_seen() {
    coarse_and_middle(A3);
}

#[test]
#[ignore = "long: the finest mesh of ADR 1755 A1 and A2 (amendment 1); met in runs 52910848030 and 52910850571: 1.14 of 1.25, at most 10 of 12"]
fn a_long_on_the_finest_mesh() {
    fine_over_coarse(A);
}

#[test]
#[ignore = "long: the finest mesh of ADR 1755 A3 (amendment 1); met in runs 52910848030 and 52910850571: 1.20 of 1.25, at most 11 of 12"]
fn a3_long_on_the_finest_mesh() {
    fine_over_coarse(A3);
}

#[test]
#[ignore = "long: ADR 1755 E (amendment 1); met in runs 52910848030 and 52910850571: 1.1e-10 of 1e-8; U1 of ADR 1698 compares the same on smaller models in every run"]
fn e_the_answers_are_those_of_the_coupled_tangent() {
    let mut c = Checks::new();
    let mesh = mesh(MIDDLE, 0.0);
    let mut tight = options(size(MIDDLE));
    tight.penetration_tolerance = 1e-16;
    let run = |o: &ContactOptions, start: Option<&ContactState>| solved(&mesh, MIDDLE, 0.0, 5, o, start);
    let free = run(&tight, None);
    // the faces at the end of the first solve, by their place in the target set, held in both
    let floor = mesh.surface_set("floor").unwrap();
    let place = |f: &FaceRef| floor.iter().position(|g| g == f).unwrap();
    let nodes = &free.steps.last().unwrap().nodes;
    let mut start = free.end.clone();
    start.displacement.fill(0.0);
    start.load.fill(0.0);
    start.normal.iter_mut().flatten().for_each(|v| *v = 0.0);
    start.tangential.iter_mut().flatten().for_each(|v| *v = [0.0; 3]);
    start.faces = vec![nodes.iter().map(|n| n.face.as_ref().map(place)).collect()];
    let ours = run(&tight, Some(&start));
    let coupled = run(&tight.clone().coupled_friction(true), Some(&start));
    iterations("E held bound", &ours);
    iterations("E coupled", &coupled);
    assert_eq!(ours.end.faces, coupled.end.faces, "E: the same faces");
    let (u, v) = (&ours.end.displacement, &coupled.end.displacement);
    let largest = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let far = |a: &[f64]| a.iter().zip(v).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / largest;
    println!("E without held faces: {:e}", far(&free.end.displacement));
    c.at_most("E displacements", far(u), 1e-8);
    c.finish();
}

#[test]
fn s_a_run_goes_on_within_a_newton_solve_with_its_bits() {
    let mesh = mesh(COARSE, 0.0);
    let run = |keep: Keep| solved(&mesh, COARSE, 0.0, 2, &options(size(COARSE)).keep(keep), None);
    let bits = |r: &ContactResult| r.end.displacement.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let states: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
    let kept = states.clone();
    let whole = run(Keep::new(None, Box::new(move |_, bytes| kept.lock().unwrap().push(bytes()))).unwrap());
    let states = std::mem::take(&mut *states.lock().unwrap());
    println!("S: {} states", states.len());
    assert!(states.len() > 50, "S: {} states", states.len());
    let mut other = Vec::new();
    for (k, state) in states.iter().enumerate().step_by(2) {
        let r = run(Keep::new(Some(state), Box::new(|_, _| ())).unwrap());
        // the same way to the end too: every residual of every solve
        if bits(&r) != bits(&whole) || r.steps != whole.steps {
            other.push(k);
        }
    }
    println!("S: other bits from the states {other:?} (limit: none)");
    assert!(other.is_empty(), "S: other bits from the states {other:?}");
}
