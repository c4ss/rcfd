//! F-1770 (ADR 1826), the cutting of cells. E: the worst cell after a pocket of cylinder and plane is cut out of eight
//! meshes that do not follow it, and no edge goes through a surface; I: the same mesh a thousand times as large gives the
//! same cells.

use rcfd_core::vec3::Vec3;
use rcfd_mesh::body_split::{sides, split, CutSurface, Split, Tets};
use rcfd_mesh::remesh::mean_ratio;

/// A unit cube of `n` x `n` x `n` boxes of six tetrahedra, its inner nodes shifted by up to 0.2 of a box.
fn free(n: usize, mut seed: u64, size: f64) -> Tets {
    let mut shift = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        0.4 * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5)
    };
    let id = |p: [usize; 3]| p[0] + (n + 1) * (p[1] + (n + 1) * p[2]);
    let mut m = Tets::default();
    for k in 0..=n {
        for j in 0..=n {
            for i in 0..=n {
                let c = [i, j, k].map(|i| if i == 0 || i == n { i as f64 } else { i as f64 + shift() });
                m.points.push(c.map(|c| size * c / n as f64));
            }
        }
    }
    for c in 0..n * n * n {
        let first = [c % n, c / n % n, c / n / n];
        for [a, b, c] in [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]] {
            let mut p = first;
            let mut cell = [id(p), 0, 0, 0];
            for (k, axis) in [a, b, c].into_iter().enumerate() {
                p[axis] += 1;
                cell[k + 1] = id(p);
            }
            if mean_ratio(&cell.map(|n| m.points[n])) < 0.0 {
                cell.swap(2, 3);
            }
            m.cells.push(cell);
            m.body.push(0);
        }
    }
    m
}

fn pocket(size: f64) -> Vec<CutSurface> {
    vec![
        CutSurface::Cylinder {
            origin: [0.51 * size, 0.47 * size, 0.0],
            axis: [0.0, 0.0, 1.0],
            radius: 0.31 * size,
        },
        CutSurface::Plane {
            origin: [0.0, 0.0, 0.43 * size],
            normal: [0.0, 0.0, 1.0],
        },
    ]
}

fn cut(n: usize, seed: u64, size: f64) -> Split {
    let m = free(n, seed, size);
    let all = vec![true; m.cells.len()];
    split(m, all, &pocket(size)).unwrap()
}

fn volume(p: [Vec3; 4]) -> f64 {
    let d = |i: usize, k: usize| p[i][k] - p[0][k];
    (d(1, 0) * (d(2, 1) * d(3, 2) - d(2, 2) * d(3, 1)) - d(1, 1) * (d(2, 0) * d(3, 2) - d(2, 2) * d(3, 0))
        + d(1, 2) * (d(2, 0) * d(3, 1) - d(2, 1) * d(3, 0)))
        / 6.0
}

#[test]
fn e_the_worst_cell_of_meshes_that_do_not_follow_the_surfaces() {
    for n in [8, 12] {
        for seed in 1..=4 {
            let s = cut(n, seed, 1.0);
            let q: Vec<f64> = s
                .mesh
                .cells
                .iter()
                .map(|c| mean_ratio(&c.map(|n| s.mesh.points[n])))
                .collect();
            let worst = q.iter().copied().fold(1.0, f64::min);
            let bad = q.iter().filter(|q| **q < 0.1).count();
            let total: f64 = s.mesh.cells.iter().map(|c| volume(c.map(|n| s.mesh.points[n]))).sum();
            println!(
                "E {n} seed {seed}: worst {worst:.4} (limit >= 0.15), {bad} below 0.1, {} moved, {} cut, {} repairs, volume off {:.1e}",
                s.moved, s.cut, s.repaired, (total - 1.0).abs()
            );
            assert!(worst >= 0.15 && bad == 0);
            assert!((total - 1.0).abs() <= 1e-12);
            let cells: Vec<&[usize]> = s.mesh.cells.iter().map(|c| c.as_slice()).collect();
            let near = vec![1e-10; s.mesh.points.len()];
            let edges = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
            let side = sides(&s.mesh.points, &near, &cells, &edges, &pocket(1.0)).expect("no edge goes through");
            assert_eq!(side, s.inside);
        }
    }
}

#[test]
fn i_a_thousand_times_as_large() {
    let (a, b) = (cut(8, 1, 1.0), cut(8, 1, 1000.0));
    assert_eq!(a.mesh.cells, b.mesh.cells);
    assert_eq!(a.inside, b.inside);
    let off = a
        .mesh
        .points
        .iter()
        .zip(&b.mesh.points)
        .flat_map(|(a, b)| (0..3).map(|k| (1000.0 * a[k] - b[k]).abs()));
    let off = off.fold(0.0, f64::max) / 1000.0;
    println!("I places {off:.1e} (limit <= 1e-12)");
    assert!(off <= 1e-12);
}
