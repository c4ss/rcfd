//! F-1771 (ADR 1827, amendment 7): the last factor is used again for a matrix that changed. A block is pressed on a wider plate
//! with friction and pushed along it until a part slides. B3: with at most 3 steps some iterations give the old factor up, and
//! the answer stays; B4: the values of the case file take fewer factors. Every value is printed. The planted faults: an
//! iteration that gives up takes what it has; the steps are made with the old matrix.

mod common;

use common::Checks;
use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_fem::builders::hex_box;
use rcfd_fem::contact::condense::{take_work, Work};
use rcfd_fem::contact::friction::{solve_stages, Stage};
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactResult, KeepFactor, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};

const E: f64 = 2.0e11;
const SIDE: f64 = 0.02;
const HEIGHT: f64 = 0.01;
/// The length of a contactor cell.
const SIZE: f64 = SIDE / 5.0;

/// The block on z = 0 and the plate below it.
fn mesh() -> SolidMesh {
    let block = hex_box([0.0; 3], [SIDE, SIDE, HEIGHT], [5, 5, 3]).unwrap();
    let from = [-0.5 * SIDE, -0.5 * SIDE, -HEIGHT];
    let plate = hex_box(from, [2.0 * SIDE, 2.0 * SIDE, HEIGHT], [7, 7, 3]).unwrap();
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
    out.add_node_set("top", block.node_set("zmax").unwrap().to_vec())
        .unwrap();
    out.add_element_set("all", (0..out.n_elements()).collect()).unwrap();
    out
}

fn model(mesh: &SolidMesh, push: f64) -> SolidModel {
    let mut m = SolidModel::new(mesh.clone());
    m.add_material("all", Material::isotropic_elastic(E, 0.3, 1.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("held", c, 0.0)).unwrap();
    }
    m.add_load(Load::traction("top", [push, 0.0, -1.0e6])).unwrap();
    m
}

/// Pressed in 5 load steps and pushed in 5, with the options of the case file.
fn solved(keep: Option<KeepFactor>) -> (ContactResult, Work) {
    let mesh = mesh();
    let (first, second) = (model(&mesh, 0.0), model(&mesh, 1.0e5));
    let stages = [Stage::new(&first, 5), Stage::new(&second, 5)];
    let pairs = [ContactPair::new("foot", Target::Surface("floor".into()), 100.0 * E / SIZE).friction(0.15)];
    let options = ContactOptions::new(1, 1e-6 * SIZE)
        .max_augmentations(400)
        .max_cycles(200)
        .factor(DirectFactor::SupernodalNestedDissection)
        .newton(NewtonOptions::new(1).max_iterations(200))
        .keep_factor(keep);
    take_work();
    let r = solve_stages(&stages, &pairs, &options, None).unwrap();
    let w = take_work();
    let last = &r.steps.last().unwrap().friction;
    let slide = last.iter().filter(|f| f.sliding).count();
    println!(
        "{keep:?}: {} iterations, {} factors; old factor: used, steps, given up {:?}; {slide} of {} points slide",
        w.solves,
        w.sparse_factors,
        w.old_factor,
        last.len()
    );
    assert!(slide > 0 && slide < last.len(), "{slide} points slide");
    (r, w)
}

/// The largest difference of two rows of vectors over the largest of the second.
fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let far = a.iter().zip(b).map(|(x, y)| norm(sub(*x, *y))).fold(0.0, f64::max);
    far / b.iter().map(|y| norm(*y)).fold(f64::MIN_POSITIVE, f64::max)
}

fn same_answers(c: &mut Checks, row: &str, ours: &ContactResult, today: &ContactResult) {
    assert_eq!(ours.steps.len(), today.steps.len());
    for (k, (a, b)) in ours.steps.iter().zip(&today.steps).enumerate() {
        let moved = |v: &[f64]| v.chunks(3).map(|x| [x[0], x[1], x[2]]).collect::<Vec<Vec3>>();
        let off = [
            ("displacement", apart(&moved(&a.displacement), &moved(&b.displacement))),
            (
                "normal force",
                apart(
                    &a.nodes.iter().map(|n| [n.force, 0.0, 0.0]).collect::<Vec<_>>(),
                    &b.nodes.iter().map(|n| [n.force, 0.0, 0.0]).collect::<Vec<_>>(),
                ),
            ),
            (
                "friction force",
                apart(
                    &a.friction.iter().map(|f| f.force).collect::<Vec<_>>(),
                    &b.friction.iter().map(|f| f.force).collect::<Vec<_>>(),
                ),
            ),
        ];
        for (what, off) in off {
            c.at_most(&format!("{row} step {} {what}", k + 1), off, 1e-6);
        }
    }
}

#[test]
fn b3_an_old_factor_that_takes_too_many_steps_is_given_up() {
    let mut c = Checks::new();
    let (today, _) = solved(None);
    let few = KeepFactor {
        most_steps: 3,
        ..KeepFactor::default()
    };
    let (ours, work) = solved(Some(few));
    c.at_least("B3 given up", work.old_factor[2] as f64, 1.0);
    c.at_least("B3 used", work.old_factor[0] as f64, 1.0);
    same_answers(&mut c, "B3", &ours, &today);
    c.finish();
}

#[test]
fn b4_the_values_of_the_case_file_take_fewer_factors() {
    let mut c = Checks::new();
    let (today, before) = solved(None);
    let (ours, work) = solved(Some(KeepFactor::default()));
    assert_eq!(before.old_factor, [0; 3], "without the setting");
    c.at_least("B4 used", work.old_factor[0] as f64, 1.0);
    // the old matrix would take one step each time
    c.holds(
        "B4 steps",
        work.old_factor[1] > work.old_factor[0],
        &format!("{:?}", work.old_factor),
    );
    c.holds(
        "B4 fewer factors",
        work.sparse_factors < before.sparse_factors,
        &format!("{} and {}", work.sparse_factors, before.sparse_factors),
    );
    same_answers(&mut c, "B4", &ours, &today);
    c.finish();
}
