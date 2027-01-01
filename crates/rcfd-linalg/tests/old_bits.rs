//! Run only: the bits of the solves with a condensed and with a dense factor in memory, to hold two versions against each other.
use rcfd_linalg::sparse_chol::{CondensedAnalysis, CondensedLdlt, PackedLdlt};
use rcfd_linalg::CsrMatrix;

/// `parts` grids of springs that share nothing, held weakly everywhere, each stiffer than the one before.
fn grids(side: usize, parts: usize) -> CsrMatrix {
    let one = side * side * side;
    let mut t = Vec::new();
    for part in 0..parts {
        let stiff = 1.0 + 0.37 * part as f64;
        for i in 0..one {
            let at = [i % side, i / side % side, i / side / side];
            let a = part * one + i;
            t.push((a, a, 0.1));
            for (d, step) in [1, side, side * side].into_iter().enumerate() {
                if at[d] + 1 < side {
                    let (b, k) = (a + step, stiff / (1.0 + (a % 7) as f64));
                    t.extend([(a, a, k), (b, b, k), (a, b, -k), (b, a, -k)]);
                }
            }
        }
    }
    CsrMatrix::from_triplets(one * parts, t)
}

fn hash(v: &[f64]) -> u64 {
    v.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ x.to_bits()).wrapping_mul(0x0100_0000_01b3))
}

#[test]
fn bits() {
    for threads in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            for (side, parts) in [(3, 1), (9, 2), (14, 3), (24, 1), (36, 1)] {
                let a = grids(side, parts);
                let one = side * side * side;
                let faces: Vec<usize> = (0..parts).flat_map(|p| p * one..p * one + side * side).collect();
                for kept in [faces, Vec::new(), (0..a.n).step_by(37).collect()] {
                    let f = CondensedLdlt::factor(CondensedAnalysis::new(&a, &kept).unwrap()).unwrap();
                    for turn in 0..2 {
                        let b: Vec<f64> = (0..a.n).map(|i| ((i * 31 + turn * 7) % 97) as f64 - 48.3).collect();
                        let (c, inner) = f.condense(&b);
                        let (hc, hi) = (hash(&c), hash(&inner));
                        let x = f.expand(inner, &c);
                        println!("BITS {threads} {side} {parts} {} {turn} {hc:016x} {hi:016x} {:016x}", kept.len(), hash(&x));
                    }
                }
            }
            for m in [1, 7, 63, 64, 65, 127, 129, 600, 1999] {
                let mut a = Vec::new();
                for c in 0..m {
                    a.extend((c..m).map(|r| if r == c { m as f64 } else { 1.0 / (1 + (r * 7 + c * 3) % 11) as f64 }));
                }
                let f = PackedLdlt::factor(m, a).unwrap();
                let b: Vec<f64> = (0..m).map(|i| ((i * 31) % 97) as f64 - 48.3).collect();
                println!("BITS {threads} dense {m} {:016x}", hash(&f.solve(&b)));
            }
        });
    }
}
