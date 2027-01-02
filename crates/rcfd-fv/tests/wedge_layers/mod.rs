//! Layers of wedges on a wall, square or leaning (F-1805, ADR 1861).

use rcfd_core::vec3::Vec3;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;

/// `n` x `n` squares cut into two wedges, in four layers from `wall` (z = 0) to `top`, leaning by `lean` along x per height.
pub fn wedges(n: usize, lean: f64) -> Mesh {
    let (m, layers) = (n + 1, 4);
    let id = |i: usize, j: usize, k: usize| i + m * (j + m * k);
    let points: Vec<Vec3> = (0..m * m * (layers + 1))
        .map(|q| {
            let [i, j, k] = [q % m, q / m % m, q / (m * m)].map(|a| a as f64);
            let z = 0.05 * k;
            [i / n as f64 + lean * z, j / n as f64, z]
        })
        .collect();
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n * n * layers {
        let (i, j, k) = (q % n, q / n % n, q / (n * n));
        for [a, b, c] in [[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]] {
            let low = [a, b, c].map(|(x, y)| id(i + x, j + y, k));
            let high = low.map(|p| p + m * m);
            let side = |x: usize, y: usize| vec![low[x], low[y], high[y], high[x]];
            cells.push(vec![low.to_vec(), high.to_vec(), side(0, 1), side(1, 2), side(2, 0)]);
        }
    }
    let mut seen: BTreeMap<Vec<usize>, (usize, Vec<usize>)> = BTreeMap::new();
    for f in cells.iter().flatten() {
        let mut key = f.clone();
        key.sort_unstable();
        seen.entry(key).or_insert((0, f.clone())).0 += 1;
    }
    let mut sides: [Vec<Vec<usize>>; 3] = Default::default();
    for (key, (count, face)) in seen {
        let level = |k: usize| key.iter().all(|p| p / (m * m) == k);
        if count == 1 {
            sides[if level(0) { 0 } else { 1 + usize::from(!level(layers)) }].push(face);
        }
    }
    let sides: Vec<BoundarySpec> = ["wall", "top", "sides"]
        .into_iter()
        .zip(sides)
        .map(|(name, faces)| BoundarySpec {
            name: name.into(),
            kind: PatchKind::Wall,
            faces,
        })
        .collect();
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}
