//! F-1657 (ADR 1739): the likely error of the stress and the judgement of a place, on uniform stresses, on the hole of Kirsch
//! and on a corner with and without a radius. Every value is printed beside its limit.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::estimate::{energy_error, PatchOptions};
use rcfd_fem::hex20::{upgrade_to_hex20, upgrade_to_hex20_mapped};
use rcfd_fem::mesh::{ElementKind, SolidMesh};
use rcfd_fem::model::{Constraint, Material, SolidModel};
use rcfd_fem::recover::von_mises;
use rcfd_fem::solve::{solve_static, StaticOptions, StaticSolver};
use rcfd_fem::stress_error::{stress_error, Finding, Place, StressError};
use std::f64::consts::PI;

const LIMIT: f64 = 0.1;

fn steel(e: f64, nu: f64) -> Material {
    Material::isotropic_elastic(e, nu, 0.0, 0.0).unwrap()
}

/// The mesh with its nodes at `map` of their places; `kind` Hex8 or Tet4 and what is made of them.
fn moved(kind: ElementKind, lengths: Vec3, divisions: [usize; 3], map: impl Fn(Vec3) -> Vec3) -> SolidMesh {
    let tet = matches!(kind, ElementKind::Tet4 | ElementKind::Tet10);
    let base = match tet {
        true => tet_box([0.0; 3], lengths, divisions).unwrap(),
        false => hex_box([0.0; 3], lengths, divisions).unwrap(),
    };
    let nodes = base.nodes().iter().map(|&x| map(x)).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(base.blocks()[0].kind(), base.blocks()[0].connectivity().to_vec())
        .unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    match kind {
        ElementKind::Tet10 => upgrade_to_tet10(&mesh).unwrap().0,
        ElementKind::Hex20 => upgrade_to_hex20(&mesh).unwrap().0,
        _ => mesh,
    }
}

/// The displacement vector of a field.
fn displacement(model: &SolidModel, u: impl Fn(usize, Vec3) -> Vec3) -> Vec<f64> {
    let nodes = model.mesh().nodes().iter().enumerate();
    nodes.flat_map(|(n, &x)| u(n, x)).collect()
}

/// The largest likely error over the stress there, and the error of the model.
fn worst(e: &StressError) -> (f64, f64) {
    let largest = (0..e.nodal().len())
        .map(|n| e.relative(n).expect("every node is judged"))
        .fold(0.0, f64::max);
    (largest, e.relative_error_of_model())
}

fn below(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

#[test]
fn u1_a_linear_displacement_has_no_error() {
    // inside the box the nodes are off their row
    let shake = |x: Vec3| -> Vec3 {
        let b: f64 = x.iter().map(|v| (PI * v).sin()).product();
        [x[0] + 0.06 * b, x[1] - 0.05 * b, x[2] + 0.04 * b]
    };
    let g = [
        [1.0e-3, 4.0e-4, -2.0e-4],
        [3.0e-4, -5.0e-4, 6.0e-4],
        [1.0e-4, 2.0e-4, 7.0e-4],
    ];
    for kind in [
        ElementKind::Tet4,
        ElementKind::Tet10,
        ElementKind::Hex8,
        ElementKind::Hex20,
    ] {
        let mut model = SolidModel::new(moved(kind, [1.0; 3], [3, 3, 3], shake));
        model.add_material("all", steel(2e11, 0.3)).unwrap();
        let u = displacement(&model, |_, x| {
            std::array::from_fn(|i| (0..3).map(|j| g[i][j] * x[j]).sum())
        });
        let e = stress_error(&model, &u, None, &PatchOptions::new()).unwrap();
        let (nodal, of_model) = worst(&e);
        below(&format!("U1 {} at the nodes", kind.name()), nodal, 1e-10);
        below(&format!("U1 {} of the model", kind.name()), of_model, 1e-10);
    }
}

/// A bar of two materials in a row that carries one stress, and its displacement.
fn joint(nu: [f64; 2]) -> (SolidModel, Vec<f64>) {
    let mut mesh = moved(ElementKind::Hex20, [2.0, 1.0, 1.0], [4, 3, 3], |x| x);
    let (one, two): (Vec<usize>, Vec<usize>) = (0..mesh.n_elements()).partition(|&e| {
        let nodes = mesh.element_nodes(e);
        nodes.iter().all(|&n| mesh.nodes()[n][0] < 1.0 + 1e-9)
    });
    mesh.add_element_set("one", one).unwrap();
    mesh.add_element_set("two", two).unwrap();
    let mut model = SolidModel::new(mesh);
    model.add_material("one", steel(2e11, nu[0])).unwrap();
    model.add_material("two", steel(7e10, nu[1])).unwrap();
    let s = 1e8;
    let u = displacement(&model, |_, x| {
        [s * x[0].min(1.0) / 2e11 + s * (x[0] - 1.0).max(0.0) / 7e10, 0.0, 0.0]
    });
    (model, u)
}

fn node_at(model: &SolidModel, at: Vec3) -> usize {
    let near = |x: &Vec3| (0..3).all(|k| (x[k] - at[k]).abs() < 1e-9);
    model.mesh().nodes().iter().position(near).unwrap()
}

#[test]
fn u2_a_joint_of_two_materials_is_not_smoothed_over() {
    let (model, u) = joint([0.0, 0.0]);
    assert!(
        energy_error(&model, &u, &PatchOptions::new()).is_err(),
        "F-432 refuses it"
    );
    let e = stress_error(&model, &u, None, &PatchOptions::new()).unwrap();
    assert_eq!(e.n_parts(), 2);
    let (nodal, of_model) = worst(&e);
    below("U2 at the nodes", nodal, 1e-10);
    below("U2 of the model", of_model, 1e-10);
}

#[test]
fn u3_two_bodies_without_a_common_node_are_two_parts() {
    let base = hex_box([0.0; 3], [1.0; 3], [3, 3, 3]).unwrap();
    let n = base.nodes().len();
    let mut nodes = base.nodes().to_vec();
    nodes.extend(base.nodes().iter().map(|x| [x[0] + 1.0, x[1], x[2]]));
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let first = base.blocks()[0].connectivity();
    let both = first.iter().copied().chain(first.iter().map(|k| k + n)).collect();
    mesh.add_block(ElementKind::Hex8, both).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    let mut model = SolidModel::new(mesh);
    model.add_material("all", steel(2e11, 0.3)).unwrap();
    let u = displacement(&model, |k, x| match k < n {
        true => [1e-3 * x[0], 0.0, 0.0],
        false => [0.0, -4e-4 * x[1], 0.0],
    });
    let e = stress_error(&model, &u, None, &PatchOptions::new()).unwrap();
    let (nodal, of_model) = worst(&e);
    println!("U3 {} parts", e.n_parts());
    below("U3 at the nodes", nodal, 1e-10);
    below("U3 of the model", of_model, 1e-10);
}

const NU: f64 = 0.3;
const E: f64 = 1000.0;

/// The displacement of the closed form of Kirsch: a hole of radius 1, tension 1 along x, plane strain.
fn kirsch_u(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let (k, mu) = (3.0 - 4.0 * NU, 0.5 * E / (1.0 + NU));
    let f = 1.0 / (8.0 * mu);
    [
        f * (r * (k + 1.0) * t.cos() + 2.0 / r * ((1.0 + k) * t.cos() + (3.0 * t).cos())
            - 2.0 / r.powi(3) * (3.0 * t).cos()),
        f * (r * (k - 3.0) * t.sin() + 2.0 / r * ((1.0 - k) * t.sin() + (3.0 * t).sin())
            - 2.0 / r.powi(3) * (3.0 * t).sin()),
        0.0,
    ]
}

/// Its von Mises stress.
fn kirsch_von_mises(x: Vec3) -> f64 {
    let (q, t) = (1.0 / (x[0] * x[0] + x[1] * x[1]), x[1].atan2(x[0]));
    let (c, s) = ((2.0 * t).cos(), (2.0 * t).sin());
    let radial = 0.5 * (1.0 - q) + 0.5 * (1.0 - 4.0 * q + 3.0 * q * q) * c;
    let hoop = 0.5 * (1.0 + q) - 0.5 * (1.0 + 3.0 * q * q) * c;
    let shear = -0.5 * (1.0 + 2.0 * q - 3.0 * q * q) * s;
    von_mises(&[radial, hoop, NU * (radial + hoop), shear, 0.0, 0.0])
}

/// The solved quarter ring with `n` x `n` cells.
fn hole(n: usize) -> (SolidModel, Vec<f64>) {
    let ring = |p: Vec3| -> Vec3 {
        let (r, t) = (4f64.powf(p[0]), 0.5 * PI * p[1]);
        match p[1] {
            0.0 => [r, 0.0, p[2]],
            1.0 => [0.0, r, p[2]],
            _ => [r * t.cos(), r * t.sin(), p[2]],
        }
    };
    let (mut mesh, _) = upgrade_to_hex20_mapped(&hex_box([0.0; 3], [1.0, 1.0, 0.5], [n, n, 2]).unwrap(), ring).unwrap();
    let outer: Vec<(usize, Vec3)> = mesh
        .nodes()
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, x)| x[0].hypot(x[1]) > 4.0 - 1e-9)
        .collect();
    for (k, _) in &outer {
        mesh.add_node_set(&format!("n{k}"), vec![*k]).unwrap();
    }
    let mut model = SolidModel::new(mesh);
    model.add_material("all", steel(E, NU)).unwrap();
    for (set, component) in [("ymin", 1), ("ymax", 0), ("zmin", 2), ("zmax", 2)] {
        model
            .add_constraint(Constraint::displacement(set, component, 0.0))
            .unwrap();
    }
    for (k, x) in outer {
        let u = kirsch_u(x);
        for c in (0..2).filter(|&c| x[c] != 0.0) {
            model
                .add_constraint(Constraint::displacement(&format!("n{k}"), c, u[c]))
                .unwrap();
        }
    }
    let u = solved(&model);
    (model, u)
}

fn solved(model: &SolidModel) -> Vec<f64> {
    let r = solve_static(model, &StaticOptions::with_solver(StaticSolver::SparseDirect)).unwrap();
    r.displacement_values().to_vec()
}

fn judged(model: &SolidModel, u: &[f64]) -> (StressError, Place) {
    let e = stress_error(model, u, None, &PatchOptions::new()).unwrap();
    let node = e.largest_stress().unwrap();
    let place = e.place(model, node, LIMIT).unwrap();
    (e, place)
}

#[test]
fn k1_to_k4_the_hole_of_kirsch() {
    let mut last = f64::INFINITY;
    for n in [3, 6, 12, 24] {
        let (model, u) = hole(n);
        let (e, place) = judged(&model, &u);
        let x = model.mesh().nodes()[place.node];
        let exact = kirsch_von_mises(x);
        let (likely, off) = (
            place.relative.unwrap(),
            (place.von_mises - exact).abs() / place.von_mises,
        );
        println!(
            "K n {n}: at {x:?} {} (exact {exact}), true error {off:e}, likely {likely:e}, model {:e}, change {}, {:?}",
            place.von_mises,
            e.relative_error_of_model(),
            place.change_within_cell,
            place.findings
        );
        if n == 6 {
            let (_, f432) = energy_error(&model, &u, &PatchOptions::new()).unwrap();
            let d = (e.relative_error_of_model() / f432.relative() - 1.0).abs();
            below("E1 against F-432", d, 1e-12);
        }
        assert!(likely < last, "K1: {likely:e} after {last:e}");
        below("K2 true over likely", off / likely, 2.0);
        last = likely;
        let coarse = place.findings.contains(&Finding::Coarse);
        assert!(n != 3 || coarse, "K4: the coarsest mesh is not named");
        assert!(n != 24 || place.findings.is_empty(), "K4: {:?}", place.findings);
    }
    below("K3 on the finest mesh", last, 0.05);
}

fn put_set(mesh: &mut SolidMesh, name: &str, on: impl Fn(&Vec3) -> bool) {
    let nodes = mesh.nodes().iter().enumerate();
    let set = nodes.filter(|(_, x)| on(x)).map(|(n, _)| n).collect();
    mesh.add_node_set(name, set).unwrap();
}

/// An L with arms of width 1 to 3: the end of the one on rollers, that of the other pushed; the judged largest stress.
fn bent(mut mesh: SolidMesh) -> (SolidModel, Place) {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    put_set(&mut mesh, "held", |x| near(x[1], 3.0));
    put_set(&mut mesh, "line", |x| near(x[1], 3.0) && near(x[0], 0.0));
    put_set(&mut mesh, "pushed", |x| near(x[0], 3.0));
    put_set(&mut mesh, "sides", |x| near(x[2], 0.0) || near(x[2], 0.5));
    let mut model = SolidModel::new(mesh);
    model.add_material("all", steel(E, NU)).unwrap();
    for (set, component, value) in [
        ("held", 1, 0.0),
        ("line", 0, 0.0),
        ("pushed", 1, 0.01),
        ("sides", 2, 0.0),
    ] {
        model
            .add_constraint(Constraint::displacement(set, component, value))
            .unwrap();
    }
    let u = solved(&model);
    let place = judged(&model, &u).1;
    println!("C at {:?}: {place:?}", model.mesh().nodes()[place.node]);
    (model, place)
}

/// The L with a corner, `n` cells over its width.
fn sharp(n: usize) -> SolidMesh {
    let whole = hex_box([0.0; 3], [3.0, 3.0, 0.5], [3 * n, 3 * n, 2]).unwrap();
    let mut number = vec![usize::MAX; whole.nodes().len()];
    let (mut nodes, mut cells) = (Vec::new(), Vec::new());
    for cell in whole.blocks()[0].connectivity().chunks(8) {
        if (0..2).all(|k| cell.iter().all(|&n| whole.nodes()[n][k] > 1.0 - 1e-9)) {
            continue;
        }
        for &k in cell {
            if number[k] == usize::MAX {
                number[k] = nodes.len();
                nodes.push(whole.nodes()[k]);
            }
            cells.push(number[k]);
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Hex8, cells).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    upgrade_to_hex20(&mesh).unwrap().0
}

/// The same arms round an inner radius of 0.5, 8 cells over the turn and the width: `p` = (along, from outside to inside, z).
fn round(p: Vec3) -> Vec3 {
    let (s, q) = (p[0], p[1]);
    if s <= 6.0 {
        return [q, 3.0 - 1.5 * s / 6.0, p[2]];
    }
    if s >= 14.0 {
        return [1.5 + 1.5 * (s - 14.0) / 6.0, q, p[2]];
    }
    let (r, t) = (1.5 - q, PI * (1.0 + (s - 6.0) / 16.0));
    [1.5 + r * t.cos(), 1.5 + r * t.sin(), p[2]]
}

fn turn_of(place: &Place) -> Option<f64> {
    place.findings.iter().find_map(|f| match f {
        Finding::InnerEdge { turn, .. } => Some(*turn),
        _ => None,
    })
}

#[test]
fn c1_a_corner_without_a_radius_is_named() {
    for n in [2, 4, 8] {
        let (model, place) = bent(sharp(n));
        let x = model.mesh().nodes()[place.node];
        println!("C1 n {n}: at {x:?} {place:?}");
        let edge = place.findings.iter().find_map(|f| match f {
            Finding::InnerEdge { turn, position } => Some((*turn, *position)),
            _ => None,
        });
        let (turn, at) = edge.expect("C1: the corner is not named");
        assert_eq!([at[0], at[1]], [1.0, 1.0], "C1: another edge is named");
        below("C1 turn off 90 degrees", (turn - 90.0).abs(), 1e-9);
    }
}

#[test]
fn c2_the_corner_with_a_radius_is_not() {
    let (lengths, divisions) = ([20.0, 1.0, 0.5], [20, 8, 2]);
    let flat = moved(ElementKind::Hex8, lengths, divisions, round);
    let curved = upgrade_to_hex20_mapped(&hex_box([0.0; 3], lengths, divisions).unwrap(), round)
        .unwrap()
        .0;
    for (name, mesh) in [("Hex8", flat), ("Hex20", curved)] {
        let (model, place) = bent(mesh);
        let x = model.mesh().nodes()[place.node];
        println!("C2 {name}: at {x:?} {place:?}");
        // the largest stress stands on the inner radius, so the check looks at the right place
        assert!((x[0] - 1.5).hypot(x[1] - 1.5) < 0.6, "C2 {name}: at {x:?}");
        assert_eq!(turn_of(&place), None, "C2 {name}");
    }
}

#[test]
fn m1_the_edge_of_a_joint_is_named() {
    let (model, u) = joint([0.3, 0.2]);
    let e = stress_error(&model, &u, None, &PatchOptions::new()).unwrap();
    let named = |at: Vec3| {
        let place = e.place(&model, node_at(&model, at), LIMIT).unwrap();
        println!("M1 {at:?}: {place:?}");
        place.findings.contains(&Finding::MaterialEdge)
    };
    assert!(named([1.0, 0.0, 1.0 / 3.0]), "on the surface");
    assert!(!named([1.0, 1.0 / 3.0, 1.0 / 3.0]), "inside the joint");
    assert!(!named([0.5, 0.0, 1.0 / 3.0]), "beside the joint");
}
