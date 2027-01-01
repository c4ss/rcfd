//! F-1780 (ADR 1836): with friction every pass but the last of a load step ends at a share of its first residual. F1 to F4: a
//! block is pressed on a wider plate and pushed along it, where nothing slides, a part slides, all points slide, and where a
//! part of the metal yields. G1: the answers; G2, G3: the factorisations; G4: a share so loose that the step has to go back to
//! tight passes. Every value is printed. The planted faults: a loose pass ends a load step; the way back is left out.

mod common;

use common::Checks;
use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_fem::builders::hex_box;
use rcfd_fem::contact::condense::take_work;
use rcfd_fem::contact::friction::{solve_stages, Stage};
use rcfd_fem::contact::watch::noting;
use rcfd_fem::contact::yielding::{self, Curve, Hardening, Law};
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactResult, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::recover::{von_mises, IntegrationPointField};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use std::cell::RefCell;
use std::rc::Rc;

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

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    friction: f64,
    /// The pressure on the block and the shear that pushes it, Pa.
    press: f64,
    push: f64,
    /// How far its top is moved instead, m.
    moved: Option<f64>,
    strength: Option<f64>,
}

const F1: Case = Case {
    name: "F1 nothing slides",
    friction: 1.0,
    press: 1.0e6,
    push: 1.0e5,
    moved: None,
    strength: None,
};
const F2: Case = Case {
    name: "F2 a part slides",
    friction: 0.15,
    ..F1
};
const F3: Case = Case {
    name: "F3 all points slide",
    push: 0.0,
    moved: Some(1.0e-4),
    ..F2
};
const F4: Case = Case {
    name: "F4 metal yields",
    press: 1.0e8,
    push: 1.0e7,
    strength: Some(1.5e8),
    ..F2
};

/// The model with the loads of one stage.
fn model(mesh: &SolidMesh, case: &Case, pushed: bool) -> SolidModel {
    let mut m = SolidModel::new(mesh.clone());
    m.add_material("all", Material::isotropic_elastic(E, 0.3, 1.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("held", c, 0.0)).unwrap();
    }
    if let Some(way) = case.moved {
        let way = if pushed { way } else { 0.0 };
        m.add_constraint(Constraint::displacement("top", 0, way)).unwrap();
    }
    m.add_load(Load::traction("top", [0.0, 0.0, -case.press])).unwrap();
    if pushed && case.push > 0.0 {
        m.add_load(Load::traction("top", [case.push, 0.0, 0.0])).unwrap();
    }
    m
}

struct Answer {
    contact: ContactResult,
    mises: f64,
    factors: usize,
    passes: usize,
    notes: Vec<String>,
}

/// Pressed in 5 load steps and pushed in 5, with the options of the case file.
fn solved(case: &Case, share: Option<f64>) -> Answer {
    let mesh = mesh();
    let (first, second) = (model(&mesh, case, false), model(&mesh, case, true));
    let stages = [Stage::new(&first, 5), Stage::new(&second, 5)];
    let pairs = [ContactPair::new("foot", Target::Surface("floor".into()), 100.0 * E / SIZE).friction(case.friction)];
    let options = ContactOptions::new(1, 1e-6 * SIZE)
        .max_augmentations(400)
        .max_cycles(200)
        .factor(DirectFactor::SupernodalNestedDissection)
        .newton(NewtonOptions::new(1).max_iterations(200))
        .loose_passes(share);
    let notes = Rc::new(RefCell::new(Vec::new()));
    let told = notes.clone();
    take_work();
    let (contact, end) = noting(
        move |text| told.borrow_mut().push(text.to_string()),
        || match case.strength {
            None => (solve_stages(&stages, &pairs, &options, None).unwrap(), second.clone()),
            Some(strength) => {
                let law = Law {
                    strength: Curve::constant(strength),
                    hardening: Curve::constant(2.0e9),
                    rule: Hardening::Isotropic,
                };
                let r = yielding::solve_stages(&stages, &pairs, &options, &[(0, law)], None, false).unwrap();
                let yields = r.yielded.stages.last().unwrap().iter().filter(|s| **s > 0.0).count();
                println!(
                    "{}: {yields} of {} points have yielded",
                    case.name,
                    r.yielded.cells.len()
                );
                assert!(
                    yields > 0 && yields < r.yielded.cells.len(),
                    "{}: {yields} points",
                    case.name
                );
                let mut end = second.clone();
                end.set_plastic_strain(r.yielded.plastic.clone()).unwrap();
                (r.contact, end)
            }
        },
    );
    let factors = take_work().sparse_factors;
    let passes = contact.steps.iter().map(|s| s.solves.len()).sum();
    let field = IntegrationPointField::from_result(&end, &contact.result).unwrap();
    let last = &contact.steps.last().unwrap().friction;
    let slide = last.iter().filter(|f| f.sliding).count();
    println!(
        "{}, share {share:?}: {factors} factorisations, {passes} passes, {slide} of {} points slide",
        case.name,
        last.len()
    );
    let wanted = match case.name {
        "F1 nothing slides" => slide == 0,
        "F3 all points slide" => slide == last.len(),
        _ => slide > 0 && slide < last.len(),
    };
    assert!(wanted, "{}: {slide} of {} points slide", case.name, last.len());
    let notes = notes.borrow().clone();
    Answer {
        contact,
        mises: field.stress().iter().map(von_mises).fold(0.0, f64::max),
        factors,
        passes,
        notes,
    }
}

/// G1: the largest difference of two rows of vectors over the largest of the second.
fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let far = a.iter().zip(b).map(|(x, y)| norm(sub(*x, *y))).fold(0.0, f64::max);
    far / b.iter().map(|y| norm(*y)).fold(f64::MIN_POSITIVE, f64::max)
}

fn same_answers(c: &mut Checks, name: &str, ours: &Answer, today: &Answer) {
    for (k, (a, b)) in ours.contact.steps.iter().zip(&today.contact.steps).enumerate() {
        let three = |v: &[f64]| v.chunks(3).map(|x| [x[0], x[1], x[2]]).collect::<Vec<Vec3>>();
        let off = [
            ("displacement", apart(&three(&a.displacement), &three(&b.displacement))),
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
            (
                "slip",
                apart(
                    &a.friction.iter().map(|f| f.slip).collect::<Vec<_>>(),
                    &b.friction.iter().map(|f| f.slip).collect::<Vec<_>>(),
                ),
            ),
        ];
        for (what, off) in off {
            c.at_most(&format!("G1 {name} step {} {what}", k + 1), off, 1e-6);
        }
    }
    let off = (ours.mises / today.mises - 1.0).abs();
    c.at_most(&format!("G1 {name} largest von Mises stress"), off, 1e-6);
}

/// G1, G2, G3.
#[test]
fn g1_g2_g3_loose_passes_give_the_same_answers_with_fewer_factorisations() {
    let mut c = Checks::new();
    let (mut before, mut after) = (0, 0);
    for case in [F1, F2, F3, F4] {
        let (today, ours) = (solved(&case, None), solved(&case, Some(0.1)));
        println!(
            "{}: passes {} and {}, notes {:?}",
            case.name, today.passes, ours.passes, ours.notes
        );
        same_answers(&mut c, case.name, &ours, &today);
        c.at_least(
            &format!("G3 {}, tight over loose", case.name),
            today.factors as f64 / ours.factors as f64,
            1.0,
        );
        before += today.factors;
        after += ours.factors;
    }
    c.at_least("G2 all cases, tight over loose", before as f64 / after as f64, 1.5);
    c.finish();
}

/// G4.
#[test]
fn g4_passes_that_are_too_loose_go_back_to_tight_ones() {
    let mut c = Checks::new();
    let mut back = 0;
    for case in [F2, F3] {
        let (today, ours) = (solved(&case, None), solved(&case, Some(0.99)));
        same_answers(&mut c, &format!("{} at 0.99", case.name), &ours, &today);
        let told = ours.notes.iter().filter(|n| n.contains("tight ones")).count();
        println!("G4 {}: {told} load steps went back: {:?}", case.name, ours.notes);
        back += told;
    }
    c.holds("G4 went back", back > 0, &format!("{back} load steps"));
    c.finish();
}
