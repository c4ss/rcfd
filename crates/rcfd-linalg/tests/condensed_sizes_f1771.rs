//! F-1771 (ADR 1827, amendment 4), M4: what the symbolic phase of a condensation tells of its memory is what the elimination
//! then takes: the bytes of the factor and the most bytes of its fronts.

use rcfd_linalg::sparse_chol::{CondensedAnalysis, CondensedLdlt};
use rcfd_linalg::CsrMatrix;

/// A grid of springs, held weakly everywhere.
fn grid(side: usize) -> CsrMatrix {
    let n = side * side * side;
    let mut t: Vec<(usize, usize, f64)> = (0..n).map(|i| (i, i, 0.1)).collect();
    for i in 0..n {
        let at = [i % side, i / side % side, i / side / side];
        for (d, step) in [1, side, side * side].into_iter().enumerate() {
            if at[d] + 1 < side {
                let j = i + step;
                t.extend([(i, i, 1.0), (j, j, 1.0), (i, j, -1.0), (j, i, -1.0)]);
            }
        }
    }
    CsrMatrix::from_triplets(n, t)
}

#[test]
fn m4_the_sizes_before_are_those_of_the_elimination() {
    for side in [6, 12, 18] {
        let a = grid(side);
        let layer = side * side;
        let kept: [Vec<usize>; 4] = [
            Vec::new(),
            (0..layer).collect(),
            (a.n / 2..a.n / 2 + layer).collect(),
            (0..a.n).step_by(7).collect(),
        ];
        for kept in kept {
            let analysis = CondensedAnalysis::new(&a, &kept).unwrap();
            let told = [analysis.storage_bytes(), analysis.peak_front_bytes()];
            let f = CondensedLdlt::factor(analysis).unwrap();
            let took = [f.storage_bytes() - 8 * f.schur().len(), f.peak_front_bytes()];
            println!("M4 {} unknowns, {} kept: told {told:?}, took {took:?}", a.n, kept.len());
            assert_eq!(told, took, "M4: {} unknowns, {} kept", a.n, kept.len());
        }
    }
}
