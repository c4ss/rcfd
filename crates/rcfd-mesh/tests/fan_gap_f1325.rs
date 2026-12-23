//! F-1325 (ADR 1399): row W, the window of first cell heights against the division of the generators.

use rcfd_mesh::fan_gap::first_cell_window;
use rcfd_mesh::fan_mesh::graded_cells;

/// Whether the generator divides `len` with a stack at `ends` ends.
fn divides(len: f64, n: usize, ends: usize, h: f64, g: f64, nb: usize) -> bool {
    let wall = Some((h, g, nb));
    graded_cells(len, n, if ends == 2 { wall } else { None }, wall).is_ok()
}

/// 400 heights over eight decades, up to ten times the length.
fn heights(len: f64) -> impl Iterator<Item = f64> {
    (0..400).map(move |q| len * 1e-7 * 10f64.powf(8.0 * q as f64 / 399.0))
}

#[test]
fn w_the_window_is_where_the_generator_divides() {
    let (len, g) = (1e-3, 1.2);
    let (mut inside, mut outside) = (0, 0);
    for ends in [1, 2] {
        for nb in [1, 3, 5] {
            for middle in [1, 2, 3, 6] {
                let n = ends * nb + middle;
                let (lo, hi) = first_cell_window(len, n, ends, g, nb).unwrap();
                let edge = |h: f64| [lo, hi].iter().any(|e| (h - e).abs() <= 1e-9 * e);
                let near = [lo, hi].into_iter().flat_map(|e| [e * (1.0 - 1e-6), e * (1.0 + 1e-6)]);
                for h in heights(len).chain(near).filter(|h| *h > 0.0 && !edge(*h)) {
                    let want = lo < h && h < hi;
                    assert_eq!(
                        divides(len, n, ends, h, g, nb),
                        want,
                        "{ends} ends, n_bl {nb}, {middle} between, height {h:e}, window {lo:e} to {hi:e}"
                    );
                    if want {
                        inside += 1;
                    } else {
                        outside += 1;
                    }
                }
            }
        }
    }
    println!("W {inside} heights inside, {outside} outside, no disagreement");
    assert!(inside > 1000 && outside > 1000);
}

#[test]
fn w_no_height_divides_seven_cells_with_more_than_three_a_wall() {
    for nb in [4, 5] {
        assert!(first_cell_window(1e-3, 7, 2, 1.2, nb).is_none());
        assert!(heights(1e-3).all(|h| !divides(1e-3, 7, 2, h, 1.2, nb)));
    }
    assert!(heights(1e-3).any(|h| divides(1e-3, 7, 2, h, 1.2, 3)));
}
