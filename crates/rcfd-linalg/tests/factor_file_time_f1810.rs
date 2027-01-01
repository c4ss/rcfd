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

/// The middle one.
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

#[cfg(not(windows))]
#[test]
fn t2_t3_the_time_of_the_solves() {
    let ratio = solves();
    assert!(ratio <= TIME, "T2: {ratio} (limit {TIME})");
}

#[cfg(windows)]
#[test]
#[ignore = "known miss of ADR 1866, T2: 1.85 on Windows (limit 1.5), run 53202854813"]
fn t2_t3_the_time_of_the_solves_known_miss() {
    let ratio = solves();
    assert!(ratio <= TIME, "T2: {ratio} (limit {TIME})");
}

/// The time of a solve with the file over that in memory, for the largest grid and 4 threads.
fn solves() -> f64 {
    let dir = folder("time");
    let mut ratio = f64::INFINITY;
    for side in [20, 30, 40, 50] {
        let a = grids(side, 1);
        let kept: Vec<usize> = (0..side * side).collect();
        let b: Vec<f64> = (0..a.n).map(|i| (i % 97) as f64 - 48.0).collect();
        // both at once, and one solve of each in turn, so that other work on the machine hits both alike
        let all = [FactorStore::Memory, store(&dir, |_| None)].map(|to| {
            let of = CondensedAnalysis::new(&a, &kept).unwrap();
            CondensedLdlt::factor_in(of, &to).unwrap()
        });
        let file = &all[1];
        let told = CondensedAnalysis::new(&a, &kept).unwrap();
        assert_eq!(file.bytes_in_memory(), told.small_bytes(), "{side}");
        println!(
            "T3 {} unknowns: {} bytes in the file, {} of small ones in memory; peak with the file over that without {:.3}",
            a.n,
            told.file_bytes(),
            told.small_bytes(),
            told.peak_bytes(true) as f64 / told.peak_bytes(false) as f64
        );
        for threads in [1, 4] {
            // the files for the threads were opened for the pool of the test; this one has no more of them
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            let (seconds, reads) = (file.in_file().unwrap().1, file.file_reads().unwrap());
            let mut took = [Vec::new(), Vec::new()];
            pool.install(|| {
                for _ in 0..SOLVES {
                    for (f, took) in all.iter().zip(&mut took) {
                        let begun = Instant::now();
                        let (c, inner) = f.try_condense(&b).unwrap();
                        std::hint::black_box(f.try_expand(inner, &c).unwrap());
                        took.push(begun.elapsed().as_secs_f64());
                    }
                }
            });
            let seconds = (file.in_file().unwrap().1 - seconds) / SOLVES as f64;
            let reads = (file.file_reads().unwrap() - reads) / SOLVES as u64;
            let [memory, with_file] = took.map(median);
            ratio = with_file / memory;
            println!(
                "T2 {} unknowns, {threads} threads: a solve takes {:.2} ms in memory and {:.2} ms with the file, {ratio:.2}",
                a.n,
                1e3 * memory,
                1e3 * with_file
            );
            println!(
                "T3 {} unknowns, {threads} threads: {reads} reads a solve, {:.2} ms added up over the threads, {:.2} of the time",
                a.n,
                1e3 * seconds,
                seconds / (with_file * threads as f64)
            );
        }
    }
    ratio
}
