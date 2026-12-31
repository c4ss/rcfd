//! F-1669 (ADR 1751), check L1: the solve with a packed dense factor by blocks against the passes written out plainly, and the
//! change of low rank against a new factor.

use rcfd_linalg::sparse_chol::{packed_place, PackedLdlt, UnitColumns, UpdatedLdlt};

const ROUNDING: f64 = 1e-12;
const UPDATED: f64 = 1e-9;

/// Numbers in 0 to 1 that look random and are the same in every run.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A positive definite matrix by rows: every entry filled, and entries on the diagonal over three decades.
fn matrix(m: usize, r: &mut Numbers) -> Vec<Vec<f64>> {
    let mut a = vec![vec![0.0; m]; m];
    for i in 0..m {
        for j in 0..i {
            let v = (r.next() - 0.5) / m as f64;
            (a[i][j], a[j][i]) = (v, v);
        }
        a[i][i] = 1.0 + 1000.0 * r.next().powi(8);
    }
    a
}

fn packed(a: &[Vec<f64>]) -> Vec<f64> {
    let m = a.len();
    let mut p = vec![0.0; m * (m + 1) / 2];
    for i in 0..m {
        for j in 0..=i {
            p[packed_place(i, j, m)] = a[i][j];
        }
    }
    p
}

/// `L D L^T` and its two passes, entry by entry.
fn plain(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let m = a.len();
    let (mut l, mut d) = (vec![vec![0.0; m]; m], vec![0.0; m]);
    for j in 0..m {
        d[j] = a[j][j] - (0..j).map(|k| l[j][k] * l[j][k] * d[k]).sum::<f64>();
        for i in j + 1..m {
            l[i][j] = (a[i][j] - (0..j).map(|k| l[i][k] * l[j][k] * d[k]).sum::<f64>()) / d[j];
        }
    }
    let mut x = b.to_vec();
    for i in 0..m {
        x[i] -= (0..i).map(|k| l[i][k] * x[k]).sum::<f64>();
    }
    x.iter_mut().zip(&d).for_each(|(x, d)| *x /= d);
    for i in (0..m).rev() {
        x[i] -= (i + 1..m).map(|k| l[k][i] * x[k]).sum::<f64>();
    }
    x
}

fn far(a: &[f64], b: &[f64]) -> f64 {
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / size
}

#[test]
fn l1_the_solve_by_blocks_and_the_change_of_low_rank() {
    let mut r = Numbers(1751);
    let mut missed = Vec::new();
    for (m, d) in [
        (1, 1),
        (50, 7),
        (63, 1),
        (64, 16),
        (65, 65),
        (128, 40),
        (300, 75),
        (700, 175),
    ] {
        let a = matrix(m, &mut r);
        let b: Vec<f64> = (0..m).map(|_| r.next() - 0.5).collect();
        let factor = PackedLdlt::factor(m, packed(&a)).unwrap();
        let solve = far(&factor.solve(&b), &plain(&a, &b));
        // d rows spread over all, the last one among them, with a change as large as the largest entries
        let rows: Vec<usize> = (0..d).map(|k| (k + 1) * m / d - 1).collect();
        let mut change = vec![0.0; d * d];
        for k in 0..d {
            let n: Vec<f64> = (0..d)
                .map(|i| if i.abs_diff(k) < 4 { r.next() - 0.5 } else { 0.0 })
                .collect();
            // some points close, and some that were closed open again
            let sign = if k % 3 == 0 { -0.02 } else { 500.0 };
            for i in 0..d {
                for j in 0..d {
                    change[i * d + j] += sign * n[i] * n[j];
                }
            }
        }
        let mut other = a.clone();
        for (i, &p) in rows.iter().enumerate() {
            for (j, &q) in rows.iter().enumerate() {
                other[p][q] += change[i * d + j];
            }
        }
        let new = PackedLdlt::factor(m, packed(&other)).unwrap().solve(&b);
        let near = |units: &mut UnitColumns| {
            let near = UpdatedLdlt::new(&factor, units, &rows, change.clone());
            near.unwrap().solve(&b)
        };
        let mut units = UnitColumns::default();
        let updated = near(&mut units);
        assert_eq!(updated, near(&mut units), "the same with the columns there");
        // some of the columns are there from another set of rows
        let mut others = UnitColumns::default();
        let some: Vec<usize> = (0..m).step_by(5).collect();
        UpdatedLdlt::new(&factor, &mut others, &some, vec![0.0; some.len() * some.len()]).unwrap();
        let update = far(&updated, &new).max(far(&near(&mut others), &new));
        println!("L1 order {m}, {d} rows changed: solve {solve:.1e} (limit {ROUNDING:e}), update {update:.1e} (limit {UPDATED:e})");
        if solve > ROUNDING || update > UPDATED {
            missed.push(m);
        }
    }
    assert!(missed.is_empty(), "missed: {missed:?}");
}

#[test]
fn l1_a_change_that_leaves_no_inverse_is_refused() {
    let factor = PackedLdlt::factor(2, vec![1.0, 0.0, 1.0]).unwrap();
    let mut units = UnitColumns::default();
    assert!(UpdatedLdlt::new(&factor, &mut units, &[1], vec![-1.0]).is_none());
    let near = UpdatedLdlt::new(&factor, &mut units, &[1], vec![1.0]).unwrap();
    assert_eq!(near.solve(&[3.0, 4.0]), [3.0, 2.0]);
}
