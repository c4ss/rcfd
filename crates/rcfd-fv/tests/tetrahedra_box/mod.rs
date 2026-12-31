//! A box of tetrahedra for the checks of ADR 1670: every brick cut into six about its diagonal, the inner points shifted.

use rcfd_core::vec3::Vec3;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeSet;

/// `n` bricks a side on the unit cube; patches `xmin` .. `zmax`.
pub fn tetrahedra(n: usize) -> Mesh {
    let h = 1.0 / n as f64;
    let id = |i: usize, j: usize, k: usize| i + (n + 1) * (j + (n + 1) * k);
    let mut points: Vec<Vec3> = Vec::new();
    for q in 0..(n + 1).pow(3) {
        let at = [q % (n + 1), q / (n + 1) % (n + 1), q / (n + 1).pow(2)];
        let inner = at.iter().all(|&a| a > 0 && a < n);
        let shift = |d: usize| {
            if inner {
                0.12 * h * ((7 * q + 13 * d) as f64).sin()
            } else {
                0.0
            }
        };
        points.push([0, 1, 2].map(|d| at[d] as f64 * h + shift(d)));
    }
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n.pow(3) {
        let at = [q % n, q / n % n, q / (n * n)];
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let mut p = at;
            let mut v = vec![id(p[0], p[1], p[2])];
            for d in order {
                p[d] += 1;
                v.push(id(p[0], p[1], p[2]));
            }
            cells.push(
                (0..4)
                    .map(|out| (0..4).filter(|&i| i != out).map(|i| v[i]).collect())
                    .collect(),
            );
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let on = |side: usize, p: usize| points[p][side / 2] == if side % 2 == 0 { 0.0 } else { n as f64 * h };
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
