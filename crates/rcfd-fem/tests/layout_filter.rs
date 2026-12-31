//! F-1663 (ADR 1745): the filter and the smallest wall (F1, W2), and the spread of a force (F2).

use rcfd_fem::layout::filter::{project, radius_of_wall, Filter};
use rcfd_fem::layout::{spread_force, Grid};

fn numbers(n: usize, seed: usize) -> Vec<f64> {
    (0..n)
        .map(|i| ((i * 7919 + seed * 104_729) % 1009) as f64 / 1009.0)
        .collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

#[test]
fn f1_the_transpose_of_the_filter() {
    let grid = Grid {
        n: [11, 9, 13],
        cell: [1.0, 1.2, 0.8],
        origin: [0.0; 3],
    };
    // the faces at xmin go on
    let filter = Filter::new(&grid, 3.3, |_, side| side == 0);
    let (a, b) = (numbers(grid.cells(), 1), numbers(grid.cells(), 2));
    let (one, other) = (dot(&a, &filter.apply(&b)), dot(&filter.apply_transposed(&a), &b));
    let off = (one / other - 1.0).abs();
    println!("F1 the two products differ by {off:.2e}");
    assert!(off <= 1e-12, "{off:e}");
    // a full block stays full inside and at a face where it goes on, and not at a face where it ends
    let full = filter.apply(&vec![1.0; grid.cells()]);
    assert!((full[grid.cell_index([0, 4, 6])] - 1.0).abs() < 1e-12);
    assert!(full[grid.cell_index([10, 4, 6])] < 0.8);
}

/// A plate of `thick` in the middle of the block or at its lower face, in cells; the cells of the part and of the part
/// without its skin over the thickness.
fn plate(first: usize, thick: usize, wall: f64) -> (usize, usize) {
    let grid = Grid {
        n: [40, 40, 60],
        cell: [1.0; 3],
        origin: [0.0; 3],
    };
    let filter = Filter::new(&grid, radius_of_wall(wall, 0.65), |_, side| side < 4);
    let x: Vec<f64> = (0..grid.cells())
        .map(|c| {
            if (first..first + thick).contains(&grid.at(c)[2]) {
                1.0
            } else {
                0.0
            }
        })
        .collect();
    let y = filter.apply(&x);
    let count = |threshold: f64| {
        (0..60)
            .filter(|&k| project(y[grid.cell_index([20, 20, k])], threshold, 32.0) > 0.5)
            .count()
    };
    (count(0.5), count(0.65))
}

/// The numbers `x` of the thinnest plate that keeps its middle have a thickness of `2 * 0.3646 / 0.6868 = 1.0617` walls.
#[test]
fn w2_the_smallest_wall() {
    for source in [9usize, 13] {
        let wall = 0.99 * source as f64 / 1.0617;
        for first in [25, 0] {
            let (part, thin) = plate(first, source, wall);
            println!("W2 wall {wall:.2}, plate from cell {first}: part {part} cells, without its skin {thin}");
            assert!(thin >= 1, "the wall keeps its middle");
            assert!((part as f64 - wall).abs() <= 1.0, "{part} cells for a wall of {wall}");
            let (_, thin) = plate(first, source - 1, wall);
            assert_eq!(thin, 0, "a plate below the wall has no middle, first {first}");
        }
    }
}

#[test]
fn f2_force_and_moment_of_a_spread_force() {
    let places: Vec<[f64; 3]> = (0..40)
        .map(|i| {
            let n = numbers(3, i);
            [n[0], 2.0 * n[1], 0.3 * n[2] + 5.0]
        })
        .collect();
    let (force, at, moment) = ([10.0, -20.0, 5.0], [3.0, 1.0, 2.0], [4.0, 0.0, -7.0]);
    let forces = spread_force(&places, force, Some(at), moment).unwrap();
    let mut sum = [0.0; 3];
    let mut about = [0.0; 3];
    for (p, f) in places.iter().zip(&forces) {
        let r = [p[0] - at[0], p[1] - at[1], p[2] - at[2]];
        for a in 0..3 {
            let (b, c) = ((a + 1) % 3, (a + 2) % 3);
            sum[a] += f[a];
            about[a] += r[b] * f[c] - r[c] * f[b];
        }
    }
    let off = |x: [f64; 3], y: [f64; 3]| (0..3).map(|a| (x[a] - y[a]).abs()).fold(0.0, f64::max) / 20.0;
    println!(
        "F2 force off by {:.2e}, moment by {:.2e}",
        off(sum, force),
        off(about, moment)
    );
    assert!(off(sum, force) <= 1e-12 && off(about, moment) <= 1e-12);
    let line = [[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
    assert!(spread_force(&line, force, None, [0.0; 3]).is_ok());
    let e = spread_force(&line, force, None, moment).unwrap_err().to_string();
    assert!(e.contains("on one line"), "{e}");
}
