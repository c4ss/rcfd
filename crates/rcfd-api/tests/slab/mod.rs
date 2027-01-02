//! Boxes of bricks, or of the same bricks cut into tetrahedra, for the gas on tetrahedra (F-1830, F-1835).

use rcfd_core::vec3::Vec3;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeSet;

/// A box of `n` bricks a side, or with `cut` the same with every brick cut into six tetrahedra and the inner points shifted by up to
/// `cut` of a brick.
pub fn slab(size: [f64; 3], n: [usize; 3], cut: Option<f64>) -> Mesh {
    let id = |p: [usize; 3]| p[0] + (n[0] + 1) * (p[1] + (n[1] + 1) * p[2]);
    let of = |q: usize| {
        [
            q % (n[0] + 1),
            q / (n[0] + 1) % (n[1] + 1),
            q / ((n[0] + 1) * (n[1] + 1)),
        ]
    };
    let points: Vec<Vec3> = (0..(n[0] + 1) * (n[1] + 1) * (n[2] + 1))
        .map(|q| {
            let at = of(q);
            let inner = (0..3).all(|d| at[d] > 0 && at[d] < n[d]);
            [0, 1, 2].map(|d| {
                let shift = match cut {
                    Some(part) if inner => part * ((7 * q + 13 * d) as f64).sin(),
                    _ => 0.0,
                };
                size[d] / n[d] as f64 * (at[d] as f64 + shift)
            })
        })
        .collect();
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n[0] * n[1] * n[2] {
        let at = [q % n[0], q / n[0] % n[1], q / (n[0] * n[1])];
        if cut.is_some() {
            for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                let (mut p, mut v) = (at, vec![id(at)]);
                for d in order {
                    p[d] += 1;
                    v.push(id(p));
                }
                let side = |out: usize| (0..4).filter(|&i| i != out).map(|i| v[i]).collect();
                cells.push((0..4).map(side).collect());
            }
        } else {
            let corner = |k: usize| id([at[0] + (k & 1), at[1] + (k >> 1 & 1), at[2] + (k >> 2)]);
            let quads = [
                [0, 2, 6, 4],
                [1, 3, 7, 5],
                [0, 1, 5, 4],
                [2, 3, 7, 6],
                [0, 1, 3, 2],
                [4, 5, 7, 6],
            ];
            cells.push(quads.iter().map(|f| f.map(corner).to_vec()).collect());
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let on = |side: usize, p: usize| of(p)[side / 2] == if side % 2 == 0 { 0 } else { n[side / 2] };
    let sides: Vec<BoundarySpec> = (0..6)
        .map(|side| {
            let faces: BTreeSet<Vec<usize>> = (cells.iter().flatten())
                .filter(|f| f.iter().all(|&p| on(side, p)))
                .cloned()
                .collect();
            BoundarySpec {
                name: names[side].into(),
                kind: PatchKind::Wall,
                faces: faces.into_iter().collect(),
            }
        })
        .collect();
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}
