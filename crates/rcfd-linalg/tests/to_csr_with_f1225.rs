//! F-1225 (ADR 1462), row L1: `LduMatrix::to_csr_with` gives the bits of `CsrMatrix::from_triplets` on the list diagonal,
//! faces, extra entries: repeated faces, repeated entries, entries on the diagonal, zeros of both signs, no entries.

use rcfd_linalg::{CsrMatrix, LduAddressing, LduMatrix};
use std::sync::Arc;

/// A xorshift generator: the test needs variety, not quality.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    /// Values whose sums depend on the order, and zeros of both signs.
    fn value(&mut self) -> f64 {
        match self.below(8) {
            0 => 0.0,
            1 => -0.0,
            k => (self.below(2001) as f64 - 1000.0) / 7.0 * 10f64.powi(3 * k as i32 - 12),
        }
    }
}

fn by_list(a: &LduMatrix, extras: &[(usize, usize, f64)]) -> CsrMatrix {
    let mut t: Vec<(usize, usize, f64)> = a.diag.iter().enumerate().map(|(i, &d)| (i, i, d)).collect();
    for f in 0..a.upper.len() {
        t.push((a.addr.lower[f], a.addr.upper[f], a.upper[f]));
        t.push((a.addr.upper[f], a.addr.lower[f], a.lower[f]));
    }
    t.extend_from_slice(extras);
    CsrMatrix::from_triplets(a.addr.n, t)
}

fn bits(m: &CsrMatrix) -> (usize, usize, &[usize], &[usize], Vec<u64>) {
    (
        m.n,
        m.ncols,
        &m.row_ptr,
        &m.col,
        m.val.iter().map(|v| v.to_bits()).collect(),
    )
}

#[test]
fn l1_the_csr_by_row_has_the_bits_of_the_sorted_list() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut repeated = 0;
    for case in 0..200 {
        let n = 2 + rng.below(30);
        let faces: Vec<(usize, usize)> = (0..rng.below(4 * n))
            .map(|_| {
                let (i, j) = (rng.below(n), rng.below(n - 1));
                let j = if j >= i { j + 1 } else { j };
                (i.min(j), i.max(j))
            })
            .collect();
        let a = LduMatrix {
            addr: Arc::new(LduAddressing {
                n,
                lower: faces.iter().map(|f| f.0).collect(),
                upper: faces.iter().map(|f| f.1).collect(),
            }),
            diag: (0..n).map(|_| rng.value()).collect(),
            lower: faces.iter().map(|_| rng.value()).collect(),
            upper: faces.iter().map(|_| rng.value()).collect(),
        };
        let m = if case % 5 == 0 { 0 } else { rng.below(3 * n) };
        let extras: Vec<(usize, usize, f64)> = (0..m).map(|_| (rng.below(n), rng.below(n), rng.value())).collect();
        let (got, want) = (a.to_csr_with(&extras), by_list(&a, &extras));
        assert_eq!(bits(&got), bits(&want), "case {case}, n {n}");
        repeated += n + 2 * faces.len() + m - want.val.len();
    }
    println!("L1 200 matrices equal; {repeated} entries were added to another of their column");
    assert!(repeated > 1000);
}
