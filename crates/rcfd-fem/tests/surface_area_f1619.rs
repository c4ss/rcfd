//! F-1619 (ADR 1700 K): the nodal loads of a unit traction on the faces of a prism of 6 and of 15 nodes: their sum is the
//! area of the face and their mean position its centre, for a triangle and for a quadrilateral.

use rcfd_fem::loads::traction_forces;
use rcfd_fem::mesh::{ElementKind, FaceRef, SolidMesh};
use rcfd_fem::wedge::upgrade_to_wedge15;

#[test]
fn k_area_and_centre_of_the_faces_of_a_prism() {
    // a right triangle with legs 3 and 4, drawn out by 2 along z
    let corners = [[0.0, 0.0], [3.0, 0.0], [0.0, 4.0]];
    let nodes = [0.0, 2.0].iter().flat_map(|&z| corners.map(|[x, y]| [x, y, z]));
    let mut mesh = SolidMesh::new(nodes.collect()).unwrap();
    mesh.add_block(ElementKind::Wedge6, (0..6).collect()).unwrap();
    let faces = ElementKind::Wedge6.faces();
    for f in 0..faces.len() {
        mesh.add_surface_set(&format!("f{f}"), vec![FaceRef { element: 0, face: f }])
            .unwrap();
    }
    let quadratic = upgrade_to_wedge15(&mesh).unwrap().0;
    for m in [&mesh, &quadratic] {
        for (f, face) in faces.iter().enumerate() {
            let at = |k: usize| mesh.nodes()[face[k]];
            let mean = [0, 1, 2].map(|c| (0..face.len()).map(|k| at(k)[c]).sum::<f64>() / face.len() as f64);
            let length = |a: [f64; 3], b: [f64; 3]| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt();
            let want = match face.len() {
                3 => 6.0,
                _ => length(at(0), at(1)) * length(at(1), at(2)),
            };
            let forces = traction_forces(m, &format!("f{f}"), [1.0, 0.0, 0.0]).unwrap();
            let area: f64 = forces.iter().map(|p| p.force[0]).sum();
            assert!((area - want).abs() <= 1e-12 * want, "face {f}: {area} against {want}");
            for (c, want) in mean.into_iter().enumerate() {
                let x = forces.iter().map(|p| p.force[0] * m.nodes()[p.node][c]).sum::<f64>() / area;
                assert!(
                    (x - want).abs() <= 1e-12 * 4.0,
                    "face {f}, centre {c}: {x} against {want}"
                );
            }
        }
    }
}
