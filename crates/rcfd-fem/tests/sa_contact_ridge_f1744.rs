//! F-1744 (ADR 1800): a contact over an edge inside the surface keeps the normals of its faces. An elastic block with a roof
//! on it, held against sideways motion, under a rigid one of the same shape. Each column of the lower block is as high as
//! any other, so with the slope `s` of the roof the pressure is `E d / H (1 + s^2 / 2)` at every node, once its two ends bear
//! the shear of that state, and the plane below the edge, where the shear changes its sign, the jump.

use rcfd_fem::builders::hex_box;
use rcfd_fem::contact::{self, ContactOptions, ContactPair, ContactSet, Target};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};

const HEIGHT: f64 = 2.0;
const YOUNG: f64 = 2.0e11;
const DOWN: f64 = 1.0e-4;

/// Two blocks of 6 by 4 cells of 1 m, one on the other, with the edge of the roof at `x = 3`; the upper one goes `aside` along x.
fn model(slope: f64, aside: f64) -> SolidModel {
    let block = |z: f64, high: f64, layers: usize| {
        let mesh = hex_box([0.0, 0.0, z], [6.0, 4.0, high], [6, 4, layers]).unwrap();
        let bend = |x: &[f64; 3]| [x[0], x[1], x[2] - slope * (x[0] - 3.0).abs()];
        let mut roof = SolidMesh::new(mesh.nodes().iter().map(bend).collect()).unwrap();
        for b in mesh.blocks() {
            roof.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
        }
        for set in ["zmin", "zmax", "xmin", "xmax"] {
            roof.add_surface_set(set, mesh.surface_set(set).unwrap().to_vec())
                .unwrap();
            roof.add_node_set(set, mesh.node_set(set).unwrap().to_vec()).unwrap();
        }
        roof
    };
    let (lower, upper) = (block(0.0, HEIGHT, 2), block(HEIGHT, 1.0, 1));
    let mut mesh = assemble_parts(&[("low", &lower), ("up", &upper)]).unwrap();
    let split = lower.nodes().len();
    mesh.add_element_set("every", (0..mesh.n_elements()).collect()).unwrap();
    mesh.add_node_set("lower", (0..split).collect()).unwrap();
    mesh.add_node_set("upper", (split..mesh.nodes().len()).collect())
        .unwrap();
    let mut model = SolidModel::new(mesh);
    let metal = Material::isotropic_elastic(YOUNG, 0.0, 0.0, 0.0).unwrap();
    model.add_material("every", metal).unwrap();
    for (set, k, value) in [
        ("lower", 0, 0.0),
        ("lower", 1, 0.0),
        ("low.zmin", 2, 0.0),
        ("upper", 0, aside),
        ("upper", 1, 0.0),
        ("upper", 2, -DOWN),
    ] {
        model.add_constraint(Constraint::displacement(set, k, value)).unwrap();
    }
    let shear = 0.5 * YOUNG * DOWN * slope / HEIGHT;
    for end in ["low.xmin", "low.xmax"] {
        model.add_load(Load::traction(end, [0.0, 0.0, -shear])).unwrap();
    }
    // the plane at `x = 3`, 4 by 2 faces of 1 m
    let half = |at: f64, end: f64| if at == 0.0 || (at - end).abs() < 1e-9 { 0.5 } else { 1.0 };
    let jump = lower.nodes().iter().enumerate().filter(|(_, x)| x[0] == 3.0);
    let jump = jump.map(|(v, x)| (v, [0.0, 0.0, 2.0 * shear * half(x[1], 4.0) * half(x[2], HEIGHT)]));
    model.add_load(Load::nodal_forces(jump.collect())).unwrap();
    model
}

/// The largest error of the pressure at a node, as a share of the right one.
fn off(slope: f64) -> f64 {
    let model = model(slope, 0.0);
    let pair = ContactPair::new("up.zmin", Target::Surface("low.zmax".into()), 100.0 * YOUNG);
    let options = ContactOptions::new(1, 1e-8).small_sliding(true);
    let r = contact::solve(&model, &[], &[], std::slice::from_ref(&pair), &options).unwrap();
    let set = ContactSet::new(&model, &[pair], &options).unwrap();
    let right = YOUNG * DOWN / HEIGHT * (1.0 + 0.5 * slope * slope);
    let told = set.nodal_pressures(&r.nodes).unwrap();
    told.iter().map(|p| (p / right - 1.0).abs()).fold(0.0, f64::max)
}

#[test]
fn e1_an_edge_inside_the_surface_stays_an_edge() {
    // the angle between the two faces of the roof, degrees
    for angle in [31.0f64, 45.0, 90.0, 120.0] {
        let off = off((angle.to_radians() / 2.0).tan());
        println!("E1 {angle} degrees: pressure off by {off:.3e} (limit <= 1e-3)");
        assert!(off <= 1e-3, "{angle} degrees: {off:.3e}");
    }
}

#[test]
fn e2_a_flat_edge_is_taken_as_round() {
    for (angle, limit) in [(0.0f64, 1e-3), (5.0, 2e-3), (10.0, 5e-3), (20.0, 2e-2), (29.0, 4e-2)] {
        let off = off((angle.to_radians() / 2.0).tan());
        println!("E2 {angle} degrees: pressure off by {off:.3e} (limit <= {limit:.0e})");
        assert!(off <= limit, "{angle} degrees: {off:.3e}");
    }
}

/// A solve that ends without the gap tolerance while the whole contact slides names the friction.
#[test]
fn e3_a_solve_that_does_not_end_names_the_friction() {
    let solve = |aside: f64| {
        let pair = ContactPair::new("up.zmin", Target::Surface("low.zmax".into()), YOUNG).friction(0.2);
        let options = ContactOptions::new(1, 1e-30).small_sliding(true).max_augmentations(2);
        let said = contact::solve(&model(0.0, aside), &[], &[], &[pair], &options).unwrap_err();
        println!("E3 aside {aside}: {said}");
        said.to_string()
    };
    let slides = solve(0.05);
    assert!(slides.contains("the gap tolerance") && slides.contains("friction may not stop the body"));
    assert!(!solve(0.0).contains("friction"));
}
