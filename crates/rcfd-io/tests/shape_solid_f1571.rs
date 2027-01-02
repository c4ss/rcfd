//! F-1571 (ADR 1675, amendment 3), V18: a round bore of a solid mesh whose result moves it by harmonics, taken through the
//! `.vtu` writer, has the roundness of the closed form.

use rcfd_fem::mesh::FaceRef;
use rcfd_fem::{ElementKind, SolidMesh};
use rcfd_io::named_surface::{displacement, of_solid};
use rcfd_io::vtk::{fe_vtu_string, FeArray, FeCellBlock, VTK_HEXAHEDRON};
use rcfd_mesh::shape_report::{check_closed, shape_report, ShapeOptions};
use std::f64::consts::PI;

const TURN: usize = 180;
const LEVELS: usize = 5;
const BORE: f64 = 20.0;
const SECOND: f64 = 0.05;
const THIRD: f64 = 0.03;

fn harmonics(a: f64) -> f64 {
    SECOND * (2.0 * a).cos() + THIRD * (3.0 * a).cos()
}

/// A ring from 20 to 35, 50 high, one Hex8 through the wall, with the surface set `bore`.
fn ring() -> SolidMesh {
    let mut nodes = Vec::new();
    for k in 0..LEVELS {
        for r in [BORE, 35.0] {
            nodes.extend((0..TURN).map(|j| {
                let a = 2.0 * PI * j as f64 / TURN as f64;
                [r * a.cos(), r * a.sin(), 50.0 * k as f64 / (LEVELS - 1) as f64]
            }));
        }
    }
    let id = |k: usize, wall: usize, j: usize| (2 * k + wall) * TURN + j % TURN;
    let mut cells = Vec::new();
    for k in 0..LEVELS - 1 {
        for j in 0..TURN {
            let level = |k| [id(k, 0, j), id(k, 1, j), id(k, 1, j + 1), id(k, 0, j + 1)];
            cells.extend(level(k));
            cells.extend(level(k + 1));
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Hex8, cells).unwrap();
    let inside = |n: &usize| (n / TURN) % 2 == 0;
    let mut bore: Vec<FaceRef> = mesh
        .face_incidence()
        .values()
        .filter(|f| f.len() == 1)
        .map(|f| f[0])
        .filter(|&f| mesh.face_nodes(f).iter().all(inside))
        .collect();
    bore.sort();
    assert_eq!(bore.len(), TURN * (LEVELS - 1));
    mesh.add_surface_set("bore", bore).unwrap();
    mesh
}

#[test]
fn v18_the_roundness_of_the_deformed_bore_of_a_solid_result() {
    let mesh = ring();
    let mut u = Vec::new();
    for p in mesh.nodes() {
        let (r, a) = (p[0].hypot(p[1]), p[1].atan2(p[0]));
        let d = if r < 30.0 { harmonics(a) } else { 0.0 };
        u.extend([d * a.cos(), d * a.sin(), 0.0]);
    }
    let cells: Vec<usize> = (0..mesh.n_elements())
        .flat_map(|e| mesh.element_nodes(e).to_vec())
        .collect();
    let block = FeCellBlock {
        cell_type: VTK_HEXAHEDRON,
        connectivity: &cells,
    };
    let array = |name, values| FeArray {
        name,
        components: 3,
        values,
    };
    // another array first: the reader goes by the name
    let other = vec![7.0; u.len()];
    let arrays = [array("velocity", &other[..]), array("displacement", &u[..])];
    let vtu = fe_vtu_string(mesh.nodes(), &[block], &arrays, &[]).unwrap();
    let read = displacement(&vtu).unwrap();
    assert_eq!(read, u, "the writer's digits give the same numbers");

    let s = of_solid(&mesh, Some(&read)).unwrap();
    check_closed(&s.surface, &s.patches).unwrap();
    let tag = s.patches.iter().position(|n| n == "bore").unwrap() as u32;
    assert!(s.patches.iter().any(|n| n == "rest"));
    let opt = ShapeOptions {
        round: vec![tag],
        ..Default::default()
    };
    let r = shape_report(&s.surface, &s.patches, &opt).unwrap();
    let b = &r.round[0];

    // slope 0 at sin a = 0 and where 12 T c^2 + 4 S c - 3 T = 0, c = cos a
    let (p, q, w) = (12.0 * THIRD, 4.0 * SECOND, -3.0 * THIRD);
    let root = (q * q - 4.0 * p * w).sqrt();
    let flat = [(-q + root) / (2.0 * p), (-q - root) / (2.0 * p)];
    let mut at = vec![0.0, PI];
    at.extend(flat.iter().filter(|c| c.abs() <= 1.0).map(|c| c.acos()));
    let v: Vec<f64> = at.into_iter().map(harmonics).collect();
    let exact = v.iter().copied().fold(f64::MIN, f64::max) - v.iter().copied().fold(f64::MAX, f64::min);
    assert_eq!(b.sections.len(), LEVELS);
    for q in &b.sections {
        println!("V18: roundness {} against {exact}, limit 1 percent", q.roundness);
        assert!((q.roundness / exact - 1.0).abs() <= 0.01);
        assert!((q.diameter / 40.0 - 1.0).abs() <= 0.01);
    }
}

#[test]
fn a_result_of_another_mesh_is_refused() {
    let e = of_solid(&ring(), Some(&[0.0; 9])).unwrap_err().to_string();
    println!("{e}");
    assert!(e.contains("9 values") && e.contains("not of this case"));
    let e = displacement("<VTKFile><PointData></PointData></VTKFile>").unwrap_err();
    assert!(e.to_string().contains("displacement"));
}
