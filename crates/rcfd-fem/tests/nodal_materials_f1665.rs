//! F-1665 (ADR 1747), check I: the averages of each material at a node with the index of the material.

use rcfd_fem::builders::hex_box;
use rcfd_fem::recover::{nodal_average, nodal_average_by_material, nodal_average_per_material, IntegrationPointField};
use rcfd_fem::{Material, SolidMesh, SolidModel};

/// A distorted box whose element sets `sets` split it along x, each with its Young's modulus.
fn model(sets: &[(&str, f64)]) -> SolidModel {
    let flat = hex_box([0.0; 3], [2.0, 1.0, 1.0], [6, 2, 2]).unwrap();
    let moved = |p: &[f64; 3]| {
        let w = 0.1 * p[0] * (2.0 - p[0]) * (p[1] + 0.5 * p[2]);
        [p[0] + w, p[1] * (1.0 + 0.2 * p[0]), p[2] * (1.0 + 0.1 * p[1] * p[1])]
    };
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(moved).collect()).unwrap();
    for b in flat.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    let middle = |e: usize| flat.element_nodes(e).iter().map(|&n| flat.nodes()[n][0]).sum::<f64>() / 8.0;
    let part = |e: usize| (middle(e) / 2.0 * sets.len() as f64) as usize;
    for (k, (set, _)) in sets.iter().enumerate() {
        let of = (0..flat.n_elements()).filter(|&e| part(e) == k).collect();
        mesh.add_element_set(set, of).unwrap();
    }
    let mut model = SolidModel::new(mesh);
    for (set, e) in sets {
        let m = Material::isotropic_elastic(*e, 0.3, 7850.0, 0.0).unwrap();
        model.add_material(set, m).unwrap();
    }
    model
}

#[test]
fn i_each_average_has_the_index_of_its_material() {
    // the third material equals the first, so it counts as the first
    let sets = [("a", 2e11), ("b", 7e10), ("c", 2e11)];
    let model = model(&sets);
    let bend = |p: &[f64; 3]| {
        [
            1e-6 * p[1] * p[2] + 3e-7 * p[0],
            2e-6 * p[0] * p[1],
            -1e-6 * p[2] * p[0],
        ]
    };
    let u: Vec<f64> = model.mesh().nodes().iter().flat_map(bend).collect();
    let field = IntegrationPointField::compute(&model, &u).unwrap();
    let by = nodal_average_by_material(&model, &field, field.stress()).unwrap();
    let per = nodal_average_per_material(&model, &field, field.stress()).unwrap();
    let bits = |v: &[f64; 6]| v.map(f64::to_bits);
    let over = sets.map(|(set, _)| nodal_average(&model, &field, field.stress(), Some(set)).unwrap());
    let (mut shared, mut worst) = (0, 0.0f64);
    for (n, at) in by.iter().enumerate() {
        assert!(at.iter().map(|a| bits(&a.1)).eq(per[n].iter().map(bits)), "node {n}");
        // a and c do not touch, so each average is that over one set
        let want: Vec<(usize, [f64; 6])> = [(0, 0), (0, 2), (1, 1)]
            .iter()
            .filter_map(|&(index, set)| over[set][n].map(|s| (index, s)))
            .collect();
        assert_eq!(at.len(), want.len(), "node {n}");
        for (a, w) in at.iter().zip(&want) {
            assert_eq!(a.0, w.0, "node {n}");
            let scale = w.1.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            let far = a.1.iter().zip(&w.1).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
            worst = worst.max(far / scale);
        }
        shared += usize::from(at.len() > 1);
    }
    println!("I: {worst:e}, limit 1e-14; {shared} shared nodes");
    assert!(worst <= 1e-14, "{worst:e}");
    assert_eq!(shared, 18);
}
