//! F-1810 (ADR 1866, amendment 1), T2 and T3: the time of the solves with a condensed factor in a file that the system has in
//! its memory, over that with the factor in memory.

use rcfd_linalg::factor_file::{FactorFolder, FactorStore};
use rcfd_linalg::sparse_chol::{CondensedAnalysis, CondensedLdlt};
use rcfd_linalg::CsrMatrix;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// T2.
const TIME: f64 = 1.5;
const SOLVES: usize = 30;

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

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1810").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn store(path: &Path, free: fn(&Path) -> Option<u64>) -> FactorStore {
    let path = path.to_path_buf();
    FactorStore::File(FactorFolder { path, free })
}

#[test]
fn t2_t3_the_time_of_the_solves() {
    let dir = folder("time");
    let mut ratio = f64::INFINITY;
    for side in [20, 30, 40, 50] {
        let a = grids(side, 1);
        let kept: Vec<usize> = (0..side * side).collect();
        let b: Vec<f64> = (0..a.n).map(|i| (i % 97) as f64 - 48.0).collect();
        let (told, small) = {
            let of = CondensedAnalysis::new(&a, &kept).unwrap();
            (of.file_bytes(), of.small_bytes())
        };
        let mut best = [f64::INFINITY; 2];
        for _ in 0..2 {
            for (best, in_file) in best.iter_mut().zip([false, true]) {
                let to = if in_file {
                    store(&dir, |_| None)
                } else {
                    FactorStore::Memory
                };
                let f = CondensedLdlt::factor_in(CondensedAnalysis::new(&a, &kept).unwrap(), &to).unwrap();
                let begun = Instant::now();
                for _ in 0..SOLVES {
                    let (c, inner) = f.try_condense(&b).unwrap();
                    std::hint::black_box(f.try_expand(inner, &c).unwrap());
                }
                *best = best.min(begun.elapsed().as_secs_f64() / SOLVES as f64);
                if let (Some((_, seconds)), Some(reads)) = (f.in_file(), f.file_reads()) {
                    println!(
                        "T3 {} unknowns: {told} bytes in the file, {small} beside it; a solve reads {} times for {:.2} ms, \
                         added up over {} threads",
                        a.n,
                        reads / SOLVES as u64,
                        1e3 * seconds / SOLVES as f64,
                        rayon::current_num_threads()
                    );
                }
            }
        }
        ratio = best[1] / best[0];
        println!(
            "T2 {} unknowns: a solve takes {:.2} ms in memory and {:.2} ms with the file, {ratio:.2}",
            a.n,
            1e3 * best[0],
            1e3 * best[1]
        );
    }
    assert!(ratio <= TIME, "T2: {ratio} (limit {TIME})");
}
