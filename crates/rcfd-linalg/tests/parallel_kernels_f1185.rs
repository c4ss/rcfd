//! F-1185 (ADR 1473), rows L1, L2, L3 and N1: the sweeps in tiles, the kernels by cell and the hierarchy set-up give at 1, 2,
//! 3, 4 and 16 threads the bits of the loops of before (a55a05f15), which stand below as they were, without the threads.

use rcfd_linalg::{Amg, AmgSettings, CsrMatrix, Ic0, Ilu0, LduAddressing, LduMatrix, Preconditioner};
use std::sync::Arc;

const THREADS: [usize; 5] = [1, 2, 3, 4, 16];

fn on_threads<R: Send>(n: usize, f: impl FnOnce() -> R + Send) -> R {
    rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .unwrap()
        .install(f)
}

fn same(got: &[f64], want: &[f64], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    let n = got.iter().zip(want).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    assert_eq!(n, 0, "{what}: values with other bits");
}

fn same_csr(got: &CsrMatrix, want: &CsrMatrix, what: &str) {
    assert_eq!((got.n, got.ncols), (want.n, want.ncols), "{what}: size");
    assert!(got.row_ptr == want.row_ptr && got.col == want.col, "{what}: pattern");
    same(&got.val, &want.val, what);
}

// ---- the loops of before

/// `Ic0`: the inverse of the factor's diagonal, the factors of the two sweeps.
fn ic0(m: &LduMatrix) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut r_d = m.diag.clone();
    for f in 0..m.upper.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        r_d[u] -= m.upper[f] * m.upper[f] / r_d[l];
    }
    for d in r_d.iter_mut() {
        *d = 1.0 / *d;
    }
    let fwd = (0..m.upper.len()).map(|f| r_d[m.addr.upper[f]] * m.upper[f]).collect();
    let bwd = (0..m.upper.len()).map(|f| r_d[m.addr.lower[f]] * m.upper[f]).collect();
    (r_d, fwd, bwd)
}

fn ic0_apply(m: &LduMatrix, (r_d, fwd, bwd): &(Vec<f64>, Vec<f64>, Vec<f64>), r: &[f64]) -> Vec<f64> {
    let mut z: Vec<f64> = r_d.iter().zip(r).map(|(d, r)| d * r).collect();
    for f in 0..fwd.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        z[u] -= fwd[f] * z[l];
    }
    for f in (0..bwd.len()).rev() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        z[l] -= bwd[f] * z[u];
    }
    z
}

fn diag_positions(a: &CsrMatrix) -> Vec<usize> {
    let find = |i: usize| (a.row_ptr[i]..a.row_ptr[i + 1]).find(|&k| a.col[k] == i).unwrap();
    (0..a.n).map(find).collect()
}

/// `Ilu0`: the factor and the places of its diagonal.
fn ilu0(a: &CsrMatrix) -> (Vec<f64>, Vec<usize>) {
    let n = a.n;
    let mut lu = a.val.clone();
    let diag_pos = diag_positions(a);
    let mut pos = vec![usize::MAX; n];
    for i in 0..n {
        for j in a.row_ptr[i]..a.row_ptr[i + 1] {
            pos[a.col[j]] = j;
        }
        for jk in a.row_ptr[i]..diag_pos[i] {
            let k = a.col[jk];
            lu[jk] /= lu[diag_pos[k]];
            let lik = lu[jk];
            for jj in diag_pos[k] + 1..a.row_ptr[k + 1] {
                let p = pos[a.col[jj]];
                if p != usize::MAX {
                    lu[p] -= lik * lu[jj];
                }
            }
        }
        for j in a.row_ptr[i]..a.row_ptr[i + 1] {
            pos[a.col[j]] = usize::MAX;
        }
    }
    (lu, diag_pos)
}

fn ilu0_apply(a: &CsrMatrix, (lu, diag_pos): &(Vec<f64>, Vec<usize>), r: &[f64]) -> Vec<f64> {
    let mut z = vec![0.0; a.n];
    for i in 0..a.n {
        let mut s = r[i];
        for j in a.row_ptr[i]..diag_pos[i] {
            s -= lu[j] * z[a.col[j]];
        }
        z[i] = s;
    }
    for i in (0..a.n).rev() {
        let mut s = z[i];
        for j in diag_pos[i] + 1..a.row_ptr[i + 1] {
            s -= lu[j] * z[a.col[j]];
        }
        z[i] = s / lu[diag_pos[i]];
    }
    z
}

fn gauss_seidel(a: &CsrMatrix, b: &[f64], x: &mut [f64], forward: bool) {
    let dpos = diag_positions(a);
    let mut row = |i: usize| {
        let mut s = b[i];
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            if k != dpos[i] {
                s -= a.val[k] * x[a.col[k]];
            }
        }
        x[i] = s / a.val[dpos[i]];
    };
    if forward {
        (0..a.n).for_each(&mut row);
    } else {
        (0..a.n).rev().for_each(&mut row);
    }
}

fn csr_product(a: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let sum = |i: usize| (a.row_ptr[i]..a.row_ptr[i + 1]).fold(0.0, |s, k| s + a.val[k] * x[a.col[k]]);
    (0..a.n).map(sum).collect()
}

/// One cycle on the levels of a hierarchy, whose bits `hierarchy_bits_f1376` compares.
fn cycle(amg: &Amg, l: usize, b: &[f64], x: &mut [f64]) {
    let a = amg.level_operator(l);
    let Some(p) = amg.level_prolongator(l) else {
        // the dense solve, the one level of the hierarchy of the coarsest matrix
        Amg::new(a, AmgSettings::default()).vcycle(b, x);
        return;
    };
    gauss_seidel(a, b, x, true);
    let res: Vec<f64> = csr_product(a, x).iter().zip(b).map(|(ax, b)| b - ax).collect();
    let rc = csr_product(&p.transpose(), &res);
    let mut xc = vec![0.0; rc.len()];
    for _ in 0..if l + 2 < amg.n_levels() { 2 } else { 1 } {
        cycle(amg, l + 1, &rc, &mut xc);
    }
    for (x, c) in x.iter_mut().zip(csr_product(p, &xc)) {
        *x += c;
    }
    gauss_seidel(a, b, x, false);
}

fn ldu_product(m: &LduMatrix, x: &[f64]) -> Vec<f64> {
    let mut y: Vec<f64> = m.diag.iter().zip(x).map(|(d, x)| d * x).collect();
    for f in 0..m.upper.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        y[l] += m.upper[f] * x[u];
        y[u] += m.lower[f] * x[l];
    }
    y
}

fn magnitudes(m: &LduMatrix) -> Vec<f64> {
    let mut s = vec![0.0; m.addr.n];
    for f in 0..m.upper.len() {
        s[m.addr.lower[f]] += m.upper[f].abs();
        s[m.addr.upper[f]] += m.lower[f].abs();
    }
    s
}

fn h_operator(m: &LduMatrix, x: &[f64], b: &[f64]) -> Vec<f64> {
    let mut h = b.to_vec();
    for f in 0..m.upper.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        h[l] -= m.upper[f] * x[u];
        h[u] -= m.lower[f] * x[l];
    }
    h
}

fn relax(m: &LduMatrix, alpha: f64, x: &[f64], b: &mut [f64]) -> Vec<f64> {
    let (mut diag, sums) = (m.diag.clone(), magnitudes(m));
    for i in 0..diag.len() {
        let d = diag[i].max(sums[i]);
        let d_relaxed = d / alpha;
        b[i] += (d_relaxed - diag[i]) * x[i];
        diag[i] = d_relaxed;
    }
    diag
}

fn triplets(m: &LduMatrix) -> Vec<(usize, usize, f64)> {
    let mut t: Vec<_> = m.diag.iter().enumerate().map(|(i, &d)| (i, i, d)).collect();
    for f in 0..m.upper.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        t.push((l, u, m.upper[f]));
        t.push((u, l, m.lower[f]));
    }
    t
}

// ---- the matrices

/// A xorshift generator: the test needs variety, not quality.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        self.below(1 << 30) as f64 / (1 << 30) as f64
    }
    fn vector(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.unit() - 0.5).collect()
    }
    /// `0..n` in some order.
    fn order(&mut self, n: usize) -> Vec<usize> {
        let mut p: Vec<usize> = (0..n).collect();
        (1..n).rev().for_each(|i| p.swap(i, self.below(i + 1)));
        p
    }
}

type Faces = Vec<(usize, usize)>;

/// The faces of a grid by owner and neighbour, the cells numbered by `id`.
fn grid(n: [usize; 3], id: impl Fn(usize) -> usize) -> (usize, Faces) {
    let mut faces = Vec::new();
    for c in 0..n[0] * n[1] * n[2] {
        let at = [c % n[0], c / n[0] % n[1], c / n[0] / n[1]];
        for (d, step) in [1, n[0], n[0] * n[1]].into_iter().enumerate() {
            if at[d] + 1 < n[d] {
                let (a, b) = (id(c), id(c + step));
                faces.push((a.min(b), a.max(b)));
            }
        }
    }
    faces.sort_unstable();
    (n[0] * n[1] * n[2], faces)
}

/// A diagonally dominant matrix on `faces`.
fn matrix(rng: &mut Rng, (n, faces): &(usize, Faces), symmetric: bool) -> LduMatrix {
    let upper: Vec<f64> = faces.iter().map(|_| -0.5 - rng.unit()).collect();
    let lower: Vec<f64> = if symmetric {
        upper.clone()
    } else {
        faces.iter().map(|_| rng.unit() - 0.7).collect()
    };
    let mut diag: Vec<f64> = (0..*n).map(|_| 0.01 + 0.1 * rng.unit()).collect();
    for (f, &(l, u)) in faces.iter().enumerate() {
        diag[l] += upper[f].abs().max(lower[f].abs());
        diag[u] += upper[f].abs().max(lower[f].abs());
    }
    LduMatrix {
        addr: Arc::new(LduAddressing {
            n: *n,
            lower: faces.iter().map(|f| f.0).collect(),
            upper: faces.iter().map(|f| f.1).collect(),
        }),
        diag,
        lower,
        upper,
    }
}

/// Name, matrix, and whether the face loops of `Ic0` are sweeps over the cells.
fn matrices(rng: &mut Rng) -> Vec<(&'static str, LduMatrix, bool)> {
    let plane = grid([260, 230, 1], |c| c);
    let cube = grid([42, 40, 38], |c| c);
    let n = 42 * 40 * 38;
    let order = rng.order(n);
    let shuffled = grid([42, 40, 38], |c| order[c]);
    let mut random = Vec::new();
    for i in 1..40_000 {
        for _ in 0..4 {
            random.push((rng.below(i), i));
        }
    }
    random.sort_unstable();
    random.dedup();
    let mut periodic = cube.clone();
    periodic.1.extend((0..n).filter(|c| c % 42 == 0).map(|c| (c, c + 41)));
    periodic.1.sort_unstable();
    let mut backward = cube.clone();
    backward.1.reverse();
    let some = rng.order(cube.1.len());
    let mixed = (cube.0, some.iter().map(|&f| cube.1[f]).collect());
    let sweeps = [
        ("plane", plane, true),
        ("cube", cube, true),
        ("cells renumbered at random", shuffled, true),
        ("random", (40_000, random), true),
        ("periodic links", periodic, true),
        ("faces backward", backward, false),
        ("faces in some order", mixed, false),
    ];
    sweeps
        .map(|(name, faces, s)| (name, matrix(rng, &faces, true), s))
        .into()
}

/// `a` without the entries for which `drop(row, column)`.
fn without(a: &CsrMatrix, mut drop: impl FnMut(usize, usize) -> bool) -> CsrMatrix {
    let mut t = Vec::new();
    for i in 0..a.n {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            if a.col[k] == i || !drop(i, a.col[k]) {
                t.push((i, a.col[k], a.val[k]));
            }
        }
    }
    CsrMatrix::from_triplets(a.n, t)
}

// ---- the comparisons

fn compare_ilu0(rng: &mut Rng, a: &CsrMatrix, name: &str) {
    let want = ilu0(a);
    let r = rng.vector(a.n);
    let z = ilu0_apply(a, &want, &r);
    for t in THREADS {
        on_threads(t, || {
            // twice, the second time with the pattern kept
            for _ in 0..2 {
                let m = Ilu0::new(a);
                let mut got = vec![f64::NAN; a.n];
                m.apply(&r, &mut got);
                same(&got, &z, &format!("Ilu0, {name}, {t} threads"));
            }
        });
    }
}

#[test]
fn l1_the_sweeps_have_the_bits_of_the_loops_of_before() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut plane = None;
    for (name, m, sweeps) in &matrices(&mut rng) {
        let r = rng.vector(m.addr.n);
        let z = ic0_apply(m, &ic0(m), &r);
        for t in THREADS {
            on_threads(t, || {
                let p = Ic0::new(m);
                assert!(*sweeps || !p.in_tiles(), "{name}: the face loops are no sweeps");
                let mut got = vec![f64::NAN; m.addr.n];
                p.apply(&r, &mut got);
                same(&got, &z, &format!("Ic0, {name}, {t} threads"));
            });
        }
        let faces = m.addr.lower.iter().zip(&m.addr.upper).map(|(&l, &u)| (l, u)).collect();
        let a = matrix(&mut rng, &(m.addr.n, faces), false).to_csr();
        compare_ilu0(&mut rng, &a, name);
        if *name == "plane" {
            plane = Some(a);
        }
    }
    // rows that read a row which does not read them: entries left out on one side only, and few enough that a sweep in
    // tiles would seem to pay; then the first pattern again, whose size and row lengths the others share or nearly share
    let a = plane.unwrap();
    let mut few = Rng(7);
    for (name, above) in [
        ("entries above the diagonal alone", false),
        ("entries below the diagonal alone", true),
    ] {
        let b = without(&a, |i, j| (j > i) == above && few.below(3) == 0);
        compare_ilu0(&mut rng, &b, name);
    }
    compare_ilu0(&mut rng, &a, "plane again");
    // the same size and the same row lengths with other columns
    let shift = |k: usize| {
        let step = if k == 0 { 230 } else { 231 };
        let mut t: Vec<_> = (0..a.n).map(|i| (i, i, 4.5 + rng.unit())).collect();
        for i in 0..a.n - 231 {
            t.push((i, i + step, -1.0));
            t.push((i + step, i, -0.9));
            t.push((i, i + 1, -0.8));
            t.push((i + 1, i, -1.1));
        }
        // rows of one length: what a row lacks stands far off its diagonal
        let mut len = vec![0; a.n];
        t.iter().for_each(|e| len[e.0] += 1);
        (CsrMatrix::from_triplets(a.n, t), len)
    };
    let mut shift = shift;
    let two = [shift(0).0, shift(1).0];
    for t in [2, 4] {
        on_threads(t, || {
            for a in [&two[0], &two[1], &two[0]] {
                let r: Vec<f64> = (0..a.n).map(|i| (i as f64).sin()).collect();
                let mut got = vec![0.0; a.n];
                Ilu0::new(a).apply(&r, &mut got);
                same(&got, &ilu0_apply(a, &ilu0(a), &r), "two patterns in turns");
            }
        });
    }
}

#[test]
fn l1_a_cycle_has_the_bits_of_the_loops_of_before() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    for (name, m, _) in matrices(&mut rng).into_iter().filter(|m| !m.0.contains("faces")) {
        let a = m.to_csr();
        let s = AmgSettings::default();
        let b = rng.vector(a.n);
        let want = on_threads(1, || {
            let amg = Amg::new(&a, s);
            let mut x = vec![0.0; a.n];
            cycle(&amg, 0, &b, &mut x);
            x
        });
        for t in THREADS {
            on_threads(t, || {
                let amg = Amg::new(&a, s);
                // twice, from other vectors of work
                for _ in 0..2 {
                    let mut x = vec![f64::NAN; a.n];
                    amg.apply(&b, &mut x);
                    same(&x, &want, &format!("cycle, {name}, {t} threads"));
                }
            });
        }
    }
}

#[test]
fn l2_the_kernels_by_cell_have_the_bits_of_the_loops_over_the_faces() {
    let mut rng = Rng(0xDEAD_BEEF_CAFE_F00D);
    let mut all: Vec<(&str, LduMatrix)> = Vec::new();
    for (name, m, _) in matrices(&mut rng) {
        let faces = m.addr.lower.iter().zip(&m.addr.upper).map(|(&l, &u)| (l, u)).collect();
        all.push((name, matrix(&mut rng, &(m.addr.n, faces), false)));
    }
    // two faces between the same two cells
    let mut twice = grid([42, 40, 38], |c| c);
    twice
        .1
        .extend((0..500).map(|k| (100 * k, 100 * k + 1)).filter(|f| f.1 % 42 != 0));
    all.push(("two faces between two cells", matrix(&mut rng, &twice, false)));
    type Want = (Vec<f64>, [Vec<f64>; 6], CsrMatrix);
    let want: Vec<Want> = all
        .iter()
        .map(|(_, m)| {
            let (x, b) = (rng.vector(m.addr.n), rng.vector(m.addr.n));
            let mut rhs = b.clone();
            let diag = relax(m, 0.7, &x, &mut rhs);
            let csr = on_threads(1, || m.to_csr()); // the loop of before
            let w = [ldu_product(m, &x), magnitudes(m), h_operator(m, &x, &b), diag, rhs, b];
            (x, w, csr)
        })
        .collect::<Vec<_>>();
    let extras: Vec<(usize, usize, f64)> = (0..3000)
        .map(|k| {
            (
                rng.below(30_000),
                if k % 3 == 0 { k } else { rng.below(30_000) },
                rng.unit() - 0.5,
            )
        })
        .flat_map(|e| [e, (e.0, e.1, 0.3 * e.2)])
        .collect();
    for t in THREADS {
        on_threads(t, || {
            // the second time every addressing is one of those kept, or has made way for another
            for k in (0..all.len()).chain([1, 0, 1, 0]) {
                let ((name, m), (x, w, csr)) = (&all[k], &want[k]);
                let what = |s: &str| format!("{s}, {name}, {t} threads");
                let mut y = vec![f64::NAN; m.addr.n];
                m.matvec(x, &mut y);
                same(&y, &w[0], &what("product"));
                if let Some(rows) = rcfd_linalg::rows::LduRows::new(m) {
                    y.fill(f64::NAN);
                    rows.matvec(x, &mut y);
                    same(&y, &w[0], &what("product by row"));
                }
                same(&m.off_diag_abs_sum(), &w[1], &what("magnitudes"));
                same(&m.h_operator(x, &w[5]), &w[2], &what("H operator"));
                let (mut r, mut rhs) = (m.clone(), w[5].clone());
                r.relax(0.7, x, &mut rhs);
                same(&r.diag, &w[3], &what("relaxation, diagonal"));
                same(&rhs, &w[4], &what("relaxation, right-hand side"));
                let got = m.to_csr();
                same_csr(&got, csr, &what("CSR"));
                // its entries are those of the matrix
                same(&csr_product(&got, x), &csr_product(csr, x), &what("CSR product"));
                let mut e = triplets(m);
                e.extend(&extras);
                same_csr(
                    &m.to_csr_with(&extras),
                    &CsrMatrix::from_triplets(m.addr.n, e),
                    &what("CSR with entries"),
                );
            }
        });
    }
    // the CSR of a pair of cells by hand: the owner's row holds `upper`, the neighbour's `lower`
    let (_, m) = &all[1];
    let got = on_threads(4, || m.to_csr());
    for f in 0..m.upper.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        for (i, j, v) in [(l, u, m.upper[f]), (u, l, m.lower[f])] {
            let k = (got.row_ptr[i]..got.row_ptr[i + 1]).find(|&k| got.col[k] == j).unwrap();
            assert_eq!(got.val[k].to_bits(), v.to_bits(), "face {f}");
        }
    }
}

#[test]
fn l3_a_hierarchy_with_long_rows_has_the_bits_of_one_thread() {
    let mut rng = Rng(0x0123_4567_89AB_CDEF);
    let a = matrix(&mut rng, &grid([90, 84, 80], |c| c), true).to_csr();
    let one = on_threads(1, || Amg::new(&a, AmgSettings::default()));
    let third = one.level_operator(2);
    println!("third level: {} rows, {} entries", third.n, third.nnz());
    assert!(third.n < 8000 && third.nnz() > 200_000, "few rows of many terms");
    for t in THREADS {
        on_threads(t, || {
            let amg = Amg::new(&a, AmgSettings::default());
            assert_eq!(amg.level_sizes(), one.level_sizes(), "{t} threads");
            for l in 0..one.n_levels() {
                let what = format!("level {l}, {t} threads");
                same_csr(amg.level_operator(l), one.level_operator(l), &what);
                if let (Some(x), Some(y)) = (amg.level_prolongator(l), one.level_prolongator(l)) {
                    same_csr(x, y, &what);
                }
            }
        });
    }
}

#[test]
fn n1_grids_are_swept_in_tiles_on_four_threads_and_not_on_one() {
    let mut rng = Rng(3);
    for n in [[400, 400, 1], [60, 60, 60]] {
        let m = matrix(&mut rng, &grid(n, |c| c), true);
        let a = m.to_csr();
        for (t, tiles) in [(1, false), (4, true)] {
            on_threads(t, || {
                assert_eq!(Ic0::new(&m).in_tiles(), tiles, "Ic0, {n:?}, {t} threads");
                assert_eq!(Ilu0::new(&a).in_tiles(), tiles, "Ilu0, {n:?}, {t} threads");
            });
        }
    }
}
