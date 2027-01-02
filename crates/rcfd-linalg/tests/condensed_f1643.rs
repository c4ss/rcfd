//! F-1643 (ADR 1724), S1: `CondensedLdlt` on random sparse matrices and kept sets: its Schur complement against the dense
//! one, and its solve, with the dense factor of the rest, against `SupernodalLdlt`.

use rcfd_linalg::sparse_chol::{
    packed_place, packed_times, CondensedAnalysis, CondensedLdlt, PackedLdlt, SupernodalLdlt,
};
use rcfd_linalg::CsrMatrix;

/// S1.
const LIMIT: f64 = 1e-12;

/// A fixed sequence of numbers in `[0, 1)`.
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

/// A grid of springs of random stiffness with some long ones, held weakly everywhere.
fn matrix(side: usize, r: &mut Numbers) -> CsrMatrix {
    let n = side * side * side;
    let mut t: Vec<(usize, usize, f64)> = (0..n).map(|i| (i, i, 0.01 + r.next())).collect();
    let mut spring = |i: usize, j: usize, k: f64| {
        t.extend([(i, i, k), (j, j, k), (i, j, -k), (j, i, -k)]);
    };
    for i in 0..n {
        let at = [i % side, i / side % side, i / side / side];
        for (d, step) in [1, side, side * side].into_iter().enumerate() {
            if at[d] + 1 < side {
                spring(i, i + step, 0.1 + r.next());
            }
        }
        if r.next() < 0.02 {
            let j = (r.next() * n as f64) as usize;
            if j != i {
                spring(i, j, r.next());
            }
        }
    }
    CsrMatrix::from_triplets(n, t)
}

/// `K_cc - K_ci K_ii^-1 K_ic` by elimination in a dense matrix, packed.
fn dense_schur(a: &CsrMatrix, kept: &[usize]) -> Vec<f64> {
    let inside = (0..a.n).filter(|i| kept.binary_search(i).is_err());
    let order: Vec<usize> = inside.chain(kept.iter().copied()).collect();
    let mut place = vec![0; a.n];
    order.iter().enumerate().for_each(|(q, &i)| place[i] = q);
    let mut d = vec![vec![0.0; a.n]; a.n];
    for i in 0..a.n {
        for p in a.row_ptr[i]..a.row_ptr[i + 1] {
            d[place[i]][place[a.col[p]]] = a.val[p];
        }
    }
    let stop = a.n - kept.len();
    for k in 0..stop {
        let row = d[k].clone();
        for r in d.iter_mut().skip(k + 1) {
            let f = r[k] / row[k];
            if f != 0.0 {
                r.iter_mut().zip(&row).skip(k).for_each(|(x, y)| *x -= f * y);
            }
        }
    }
    let m = kept.len();
    (0..m)
        .flat_map(|c| (c..m).map(move |r| (r, c)))
        .map(|(r, c)| d[stop + r][stop + c])
        .collect()
}

fn far(a: &[f64], b: &[f64]) -> f64 {
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / size
}

#[test]
fn s1_the_condensed_factor_is_the_dense_schur_complement_and_solves_the_whole() {
    let mut r = Numbers(1724);
    let mut missed = Vec::new();
    for (side, share) in [(3, 0.3), (6, 0.1), (8, 0.02), (8, 0.3), (9, 0.6), (5, 0.0), (4, 1.0)] {
        let a = matrix(side, &mut r);
        let kept: Vec<usize> = (0..a.n).filter(|_| r.next() < share).collect();
        let m = kept.len();
        let f = CondensedLdlt::factor(CondensedAnalysis::new(&a, &kept).unwrap()).unwrap();
        let s = if m > 0 {
            far(f.schur(), &dense_schur(&a, &kept))
        } else {
            0.0
        };
        let b: Vec<f64> = (0..a.n).map(|_| r.next() - 0.5).collect();
        let (g, inner) = f.condense(&b);
        let l = PackedLdlt::factor(m, f.schur().to_vec()).unwrap();
        let x = f.expand(inner, &l.solve(&g));
        let u = far(&x, &SupernodalLdlt::factor(&a).unwrap().solve(&b));
        let direct: Vec<f64> = (0..m)
            .map(|i| {
                (0..m)
                    .map(|j| f.schur()[packed_place(i.max(j), i.min(j), m)] * g[j])
                    .sum()
            })
            .collect();
        let p = if m > 0 {
            far(&packed_times(f.schur(), &g), &direct)
        } else {
            0.0
        };
        println!(
            "S1 {} unknowns, {m} kept: S {s:.1e}, solution {u:.1e}, product {p:.1e}",
            a.n
        );
        if s > LIMIT || u > LIMIT || p > LIMIT {
            missed.push((side, m));
        }
    }
    assert!(missed.is_empty(), "missed: {missed:?}");
}

#[test]
fn s1_a_part_that_is_not_held_is_refused() {
    // two springs in a row without a hold: singular when neither end is kept
    let spring = |i: usize, j: usize| [(i, i, 1.0), (j, j, 1.0), (i, j, -1.0), (j, i, -1.0)];
    let mut t: Vec<(usize, usize, f64)> = spring(0, 1).into_iter().chain(spring(1, 2)).collect();
    t.push((3, 3, 1.0));
    let a = CsrMatrix::from_triplets(4, t);
    let factor = |kept: &[usize]| CondensedLdlt::factor(CondensedAnalysis::new(&a, kept).unwrap());
    assert!(factor(&[3]).is_err());
    assert_eq!(factor(&[0]).unwrap().kept(), 1);
}
