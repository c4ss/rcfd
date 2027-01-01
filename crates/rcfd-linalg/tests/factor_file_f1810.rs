//! F-1810 (ADR 1866): a condensed factor in a file. B1: every number is that of the factor in memory; M4: the columns for
//! changes of a dense factor against their count; F1: no file stays; F2: no room and a file cut short; F3: no folder.

use rcfd_linalg::factor_file::{FactorFolder, FactorStore};
use rcfd_linalg::skyline::SkylineError;
use rcfd_linalg::sparse_chol::{CondensedAnalysis, CondensedLdlt, PackedLdlt, UnitColumns, UpdatedLdlt};
use rcfd_linalg::CsrMatrix;
use std::path::{Path, PathBuf};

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

fn files(dir: &Path) -> Vec<String> {
    let names = std::fs::read_dir(dir).unwrap();
    names
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn b1_the_numbers_of_a_file_are_those_of_memory() {
    let dir = folder("b1");
    for (side, parts) in [(3, 1), (9, 1), (8, 2), (7, 5), (20, 1), (13, 2)] {
        let a = grids(side, parts);
        let one = side * side * side;
        let faces: Vec<usize> = (0..parts).flat_map(|p| p * one..p * one + side * side).collect();
        for kept in [faces, Vec::new(), (0..a.n).step_by(11).collect()] {
            let analysis = || CondensedAnalysis::new(&a, &kept).unwrap();
            let memory = CondensedLdlt::factor(analysis()).unwrap();
            let file = CondensedLdlt::factor_in(analysis(), &store(&dir, |_| Some(u64::MAX))).unwrap();
            let name = format!("B1 {} unknowns in {parts} parts, {} kept", a.n, kept.len());
            assert_eq!(bits(memory.schur()), bits(file.schur()), "{name}: matrix");
            for turn in 0..3 {
                let b: Vec<f64> = (0..a.n).map(|i| ((i * 31 + turn * 7) % 97) as f64 - 48.0).collect();
                let (c, inner) = memory.condense(&b);
                let (d, other) = file.try_condense(&b).unwrap();
                assert_eq!(bits(&c), bits(&d), "{name}: right-hand side");
                assert_eq!(bits(&inner), bits(&other), "{name}: with the pivots");
                let x = memory.expand(inner, &c);
                assert_eq!(bits(&x), bits(&file.try_expand(other, &d).unwrap()), "{name}: solution");
            }
            let (bytes, seconds) = file.in_file().unwrap();
            let (told, small) = (analysis().file_bytes(), analysis().small_bytes());
            println!(
                "{name}: {bytes} bytes in the file, {small} beside it, {seconds:.4} s of reading, every bit the same"
            );
            assert_eq!(bytes as usize, told, "{name}");
            assert!(side < 13 || bytes > 0, "{name}: nothing is in the file");
            assert_eq!(file.storage_bytes() + told, memory.storage_bytes(), "{name}");
            assert!(memory.in_file().is_none());
        }
    }
}

#[test]
fn m4_the_columns_for_changes_are_within_their_count() {
    for m in [40, 200, 401] {
        let mut a = vec![0.0; m * (m + 1) / 2];
        let mut at = 0;
        for c in 0..m {
            for r in c..m {
                a[at] = if r == c { m as f64 } else { 1.0 / (1 + r - c) as f64 };
                at += 1;
            }
        }
        let of = PackedLdlt::factor(m, a).unwrap();
        let mut units = UnitColumns::default();
        let mut most = 0;
        let d = m / 10;
        for k in 0..12 {
            // the first rows have the longest columns
            let first = k * d % (m - d);
            let rows: Vec<usize> = (first..first + d).collect();
            UpdatedLdlt::new(&of, &mut units, &rows, vec![0.0; d * d]).unwrap();
            most = most.max(units.bytes());
        }
        let told = UnitColumns::most_bytes(m);
        println!(
            "M4 order {m}: {most} bytes held, {told} counted, {:.3}",
            most as f64 / told as f64
        );
        assert!(most <= told && 2 * most > told, "M4 {m}");
    }
}

#[test]
fn f1_no_file_stays() {
    let dir = folder("f1");
    let a = grids(8, 2);
    let kept: Vec<usize> = (0..64).collect();
    let analysis = || CondensedAnalysis::new(&a, &kept).unwrap();
    let f = CondensedLdlt::factor_in(analysis(), &store(&dir, |_| None)).unwrap();
    f.try_condense(&vec![1.0; a.n]).unwrap();
    println!("F1 while it is used: {:?}", files(&dir));
    drop(f);
    assert_eq!(files(&dir), Vec::<String>::new(), "after the factor");
    // a matrix that is not positive ends the factor on its way
    let t = (0..a.n).flat_map(|i| (a.row_ptr[i]..a.row_ptr[i + 1]).map(move |p| (i, p)));
    let t: Vec<(usize, usize, f64)> = t
        .map(|(i, p)| (i, a.col[p], if i == 700 && a.col[p] == i { -50.0 } else { a.val[p] }))
        .collect();
    let b = CsrMatrix::from_triplets(a.n, t);
    let e = CondensedLdlt::factor_in(CondensedAnalysis::new(&b, &kept).unwrap(), &store(&dir, |_| None));
    let e = e.err().unwrap();
    println!("F1 {e}");
    assert!(!matches!(e, SkylineError::FactorFile { .. }));
    assert_eq!(files(&dir), Vec::<String>::new(), "after an error");
}

#[test]
fn f2_f3_an_error_names_the_folder_and_the_need() {
    let dir = folder("f2");
    let a = grids(12, 2);
    let kept: Vec<usize> = (0..144).collect();
    let analysis = || CondensedAnalysis::new(&a, &kept).unwrap();
    let need = format!("{:.3} GB", analysis().file_bytes() as f64 * 1e-9);
    let names = |what: &str, e: SkylineError, path: &Path, more: &str| {
        println!("{what}: {e}");
        let said = e.to_string();
        let all = [path.display().to_string(), need.clone(), more.to_string()];
        assert!(all.iter().all(|w| said.contains(w.as_str())), "{what}: {said}");
        assert!(matches!(e, SkylineError::FactorFile { .. }), "{what}");
    };
    let e = CondensedLdlt::factor_in(analysis(), &store(&dir, |_| Some(1000)))
        .err()
        .unwrap();
    names("F2 no room", e, &dir, "0.000 GB free");
    assert_eq!(files(&dir), Vec::<String>::new());

    let f = CondensedLdlt::factor_in(analysis(), &store(&dir, |_| None)).unwrap();
    f.cut_file(f.in_file().unwrap().0 - 8).unwrap();
    let e = f.try_condense(&vec![1.0; a.n]).err().unwrap();
    names("F2 cut short", e, &dir, "could not be read");
    let e = f
        .try_expand(vec![1.0; a.n - kept.len()], &vec![1.0; kept.len()])
        .err()
        .unwrap();
    names("F2 cut short, the way up", e, &dir, "could not be read");

    let none = dir.join("not there");
    let e = CondensedLdlt::factor_in(analysis(), &store(&none, |_| None))
        .err()
        .unwrap();
    names("F3 no folder", e, &none, "could not be made");
}
