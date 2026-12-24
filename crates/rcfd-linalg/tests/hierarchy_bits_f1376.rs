//! F-1376 (ADR 1467), rows L1 and L2: `CsrMatrix::matmul` and the AMG set-up give the bits of the loops of before (c1a7d72ca),
//! which stand below as they were, without the threads.

use rcfd_linalg::vecops::norm2;
use rcfd_linalg::{Amg, AmgSettings, CsrMatrix};

/// The sparse product of before ADR 1467.
fn product(a: &CsrMatrix, b: &CsrMatrix) -> CsrMatrix {
    let (mut row_ptr, mut cols, mut vals) = (vec![0], Vec::new(), Vec::new());
    let mut marker = vec![usize::MAX; b.ncols];
    let mut acc = vec![0.0; b.ncols];
    let mut row_cols: Vec<usize> = Vec::new();
    for i in 0..a.n {
        row_cols.clear();
        for ka in a.row_ptr[i]..a.row_ptr[i + 1] {
            let (j, av) = (a.col[ka], a.val[ka]);
            for kb in b.row_ptr[j]..b.row_ptr[j + 1] {
                let c = b.col[kb];
                if marker[c] != i {
                    marker[c] = i;
                    acc[c] = 0.0;
                    row_cols.push(c);
                }
                acc[c] += av * b.val[kb];
            }
        }
        row_cols.sort_unstable();
        for &c in &row_cols {
            cols.push(c);
            vals.push(acc[c]);
        }
        row_ptr.push(cols.len());
    }
    CsrMatrix::rect(a.n, b.ncols, row_ptr, cols, vals)
}

// ---- the set-up of a level before ADR 1467

/// Greedy aggregation on the strength graph. Returns `(aggregate_of_node, n_aggregates)`.
fn aggregate(a: &CsrMatrix, strong: &[bool]) -> (Vec<usize>, usize) {
    let n = a.n;
    const NONE: usize = usize::MAX;
    let mut agg = vec![NONE; n];
    let mut count = 0;
    // pass 1: seeds whose strong neighbours are all free
    for i in 0..n {
        if agg[i] != NONE {
            continue;
        }
        let nb = (a.row_ptr[i]..a.row_ptr[i + 1]).filter(|&k| strong[k] && a.col[k] != i);
        if nb.clone().all(|k| agg[a.col[k]] == NONE) {
            agg[i] = count;
            for k in nb {
                agg[a.col[k]] = count;
            }
            count += 1;
        }
    }
    // pass 2: attach remaining nodes to the strongest neighbouring aggregate
    let snapshot = agg.clone();
    for i in 0..n {
        if agg[i] != NONE {
            continue;
        }
        let mut best = (0.0, NONE);
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let j = a.col[k];
            if j != i && snapshot[j] != NONE && a.val[k].abs() > best.0 {
                best = (a.val[k].abs(), snapshot[j]);
            }
        }
        if best.1 != NONE {
            agg[i] = best.1;
        }
    }
    // pass 3: isolated leftovers become singleton aggregates
    for slot in agg.iter_mut() {
        if *slot == NONE {
            *slot = count;
            count += 1;
        }
    }
    (agg, count)
}

/// Estimate the spectral radius of `D^-1 A` by power iteration.
fn spectral_radius_dinv_a(a: &CsrMatrix, diag: &[f64]) -> f64 {
    let n = a.n;
    let mut x: Vec<f64> = (0..n)
        .map(|i| 1.0 + ((i * 2654435761usize) % 1000) as f64 * 1e-3)
        .collect();
    let mut y = vec![0.0; n];
    let mut rho = 1.0;
    for _ in 0..15 {
        let nx = norm2(&x);
        x.iter_mut().for_each(|v| *v /= nx);
        a.matvec(&x, &mut y);
        for i in 0..n {
            y[i] /= diag[i];
        }
        rho = norm2(&y);
        std::mem::swap(&mut x, &mut y);
    }
    // power iteration underestimates; add a safety margin
    rho * 1.1
}

#[allow(clippy::type_complexity)]
fn build_level(a: &CsrMatrix, s: &AmgSettings, level: usize) -> Option<(CsrMatrix, CsrMatrix, CsrMatrix)> {
    // the strength threshold is halved on each coarser level: Galerkin operators of smoothed
    // prolongators have many small couplings that would otherwise all count as weak
    let theta = s.theta * 0.5f64.powi(level as i32);
    let n = a.n;
    let diag = a.diag();
    // strength of connection
    let mut strong = vec![false; a.nnz()];
    for i in 0..n {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let j = a.col[k];
            if j == i || a.val[k].abs() >= theta * (diag[i].abs() * diag[j].abs()).sqrt() {
                strong[k] = true;
            }
        }
    }
    let (agg, nc) = aggregate(a, &strong);
    if nc == 0 || nc as f64 > 0.85 * n as f64 {
        return None;
    }
    // filtered matrix: weak connections lumped to the diagonal
    let mut fdiag = diag.clone();
    for i in 0..n {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            if !strong[k] {
                fdiag[i] += a.val[k];
            }
        }
    }
    // A row without any strong coupling and with a zero row sum (Neumann operator) has the filtered diagonal exactly 0
    // (found on a coarse level of a 1000:1 variable-density pressure matrix, ADR 0052): the Jacobi smoothing below would
    // divide by it. Such a row keeps its unfiltered coupling; every other row is untouched.
    let keep_row: Vec<bool> = (0..n).map(|i| fdiag[i] <= 1e-10 * diag[i].abs()).collect();
    for i in 0..n {
        if keep_row[i] {
            fdiag[i] = diag[i];
        }
    }
    // damped Jacobi smoothing of the tentative prolongator
    let mut filtered_val = vec![0.0; a.nnz()];
    for i in 0..n {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            filtered_val[k] = if strong[k] || keep_row[i] { a.val[k] } else { 0.0 };
        }
    }
    let filtered = CsrMatrix {
        n,
        ncols: n,
        row_ptr: a.row_ptr.clone(),
        col: a.col.clone(),
        val: filtered_val,
    };
    let mut fm = filtered.clone();
    for i in 0..n {
        for k in fm.row_ptr[i]..fm.row_ptr[i + 1] {
            if fm.col[k] == i {
                fm.val[k] = fdiag[i];
            }
        }
    }
    let rho = spectral_radius_dinv_a(&fm, &fdiag);
    let omega = (4.0 / 3.0) / rho;
    let mut row_ptr = vec![0usize; n + 1];
    let mut cols: Vec<usize> = Vec::new();
    let mut vals: Vec<f64> = Vec::new();
    let mut entries: Vec<(usize, f64)> = Vec::new();
    for i in 0..n {
        entries.clear();
        entries.push((agg[i], 1.0));
        for k in fm.row_ptr[i]..fm.row_ptr[i + 1] {
            entries.push((agg[fm.col[k]], -omega * fm.val[k] / fdiag[i]));
        }
        entries.sort_by_key(|e| e.0);
        let mut last = usize::MAX;
        for &(c, v) in entries.iter() {
            if c == last {
                *vals.last_mut().expect("entry") += v;
            } else {
                cols.push(c);
                vals.push(v);
                last = c;
            }
        }
        row_ptr[i + 1] = cols.len();
    }
    let p = CsrMatrix::rect(n, nc, row_ptr, cols, vals);
    let r = p.transpose();
    let ap = product(a, &p);
    let ac = product(&r, &ap);
    Some((p, r, ac))
}

// ---- the comparison

fn same(got: &CsrMatrix, want: &CsrMatrix, what: &str) {
    assert_eq!((got.n, got.ncols), (want.n, want.ncols), "{what}: size");
    assert!(got.row_ptr == want.row_ptr && got.col == want.col, "{what}: pattern");
    assert_eq!(got.val.len(), want.val.len());
    let other = |(x, y): (&f64, &f64)| x.to_bits() != y.to_bits() && !(x.is_nan() && y.is_nan());
    let n = got.val.iter().zip(&want.val).filter(|&(x, y)| other((x, y))).count();
    assert_eq!(n, 0, "{what}: values with other bits");
}

fn on_threads(n: usize, f: impl FnOnce() + Send) {
    rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .unwrap()
        .install(f);
}

/// A xorshift generator: the test needs variety, not quality.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    /// Values whose sums depend on the order or cancel, zeros of both signs, numbers whose products are too small.
    fn value(&mut self) -> f64 {
        match self.below(12) {
            0 => 0.0,
            1 => -0.0,
            2 => 1.0,
            3 => -1.0,
            4 => -1e-200,
            5 => 1e-200,
            k => (self.below(2001) as f64 - 1000.0) / 7.0 * 10f64.powi(3 * k as i32 - 24),
        }
    }

    /// `n` rows of up to `most` entries in ascending columns; one row in eight is empty.
    fn matrix(&mut self, n: usize, ncols: usize, most: usize) -> CsrMatrix {
        let (mut row_ptr, mut col, mut val) = (vec![0], Vec::new(), Vec::new());
        for _ in 0..n {
            if self.below(8) > 0 {
                let mut c: Vec<usize> = (0..self.below(most + 1)).map(|_| self.below(ncols)).collect();
                c.sort_unstable();
                c.dedup();
                val.extend(c.iter().map(|_| self.value()));
                col.extend(c);
            }
            row_ptr.push(col.len());
        }
        CsrMatrix::rect(n, ncols, row_ptr, col, val)
    }
}

#[test]
fn l1_the_product_has_the_bits_of_the_loop_of_before() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut few, mut many, mut not_finite, mut zeros) = (0, 0, 0, 0);
    for case in 0..300 {
        // the rows of the product have few terms in one half of the cases and many in the other
        let ncols = [1, 7, 64, 65, 500, 1024, 5000][case % 7];
        let (na, nb) = (1 + rng.below(40), 1 + rng.below(200));
        let (ma, mb) = if case % 2 == 0 { (6, 12) } else { (200, 600) };
        let (mut a, b) = (rng.matrix(na, nb, ma), rng.matrix(nb, ncols, mb));
        if case % 5 == 0 && !a.val.is_empty() {
            let k = rng.below(a.val.len());
            a.val[k] = [f64::INFINITY, f64::NEG_INFINITY, f64::NAN][case % 3];
        }
        let want = product(&a, &b);
        let terms: usize = a.col.iter().map(|&j| b.row_ptr[j + 1] - b.row_ptr[j]).sum();
        if terms >= 512 * a.n {
            many += 1;
        } else {
            few += 1;
        }
        not_finite += usize::from(want.val.iter().any(|v| !v.is_finite()));
        zeros += want.val.iter().filter(|v| **v == 0.0).count();
        same(&a.matmul(&b), &want, &format!("case {case}"));
    }
    println!("{few} products of few terms, {many} of many, {not_finite} not finite, {zeros} zeros stored");
    assert!(few > 50 && many > 50 && not_finite > 10 && zeros > 100);
    // enough rows for the threads
    let (a, b) = (rng.matrix(40_000, 3000, 8), rng.matrix(3000, 2500, 40));
    let (c, d) = (rng.matrix(33_000, 400, 60), rng.matrix(400, 900, 120));
    let want = [product(&a, &b), product(&c, &d)];
    for threads in [1, 2] {
        on_threads(threads, || {
            same(&a.matmul(&b), &want[0], "few terms, 40 000 rows");
            same(&c.matmul(&d), &want[1], "many terms, 33 000 rows");
        });
    }
}

/// The 7-point operator on `n` cells a side with the coefficients `k` by direction; `closed`: no cell is tied to a value.
fn grid(n: [usize; 3], k: [f64; 3], closed: bool) -> CsrMatrix {
    let id = |c: [usize; 3]| c[0] + n[0] * (c[1] + n[1] * c[2]);
    let mut t = Vec::new();
    for z in 0..n[2] {
        for y in 0..n[1] {
            for x in 0..n[0] {
                let c = [x, y, z];
                let mut diag = 0.0;
                for d in 0..3 {
                    // a coefficient that changes from cell to cell keeps the sums from being round numbers
                    let q = k[d] * (1.0 + 0.1 * ((x + 2 * y + 3 * z) as f64).sin());
                    for step in [-1i64, 1] {
                        let to = c[d] as i64 + step;
                        if to >= 0 && (to as usize) < n[d] {
                            let mut e = c;
                            e[d] = to as usize;
                            t.push((id(c), id(e), -q));
                            diag += q;
                        } else if !closed {
                            diag += 2.0 * q;
                        }
                    }
                }
                t.push((id(c), id(c), diag));
            }
        }
    }
    CsrMatrix::from_triplets(n[0] * n[1] * n[2], t)
}

#[test]
fn l2_the_hierarchy_has_the_bits_of_the_set_up_of_before() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let n = 3000;
    let mut t: Vec<(usize, usize, f64)> = Vec::new();
    for i in 0..n {
        let mut diag = 1e-3;
        for _ in 0..6 {
            let j = (i + 1 + rng.below(60)) % n;
            let q = 10f64.powi(rng.below(4) as i32) / 7.0;
            t.push((i, j, -q));
            diag += q;
        }
        t.push((i, i, diag));
    }
    let cases = [
        ("cube", grid([24, 24, 24], [1.0; 3], false)),
        ("stretched, 34 000 rows", grid([40, 34, 25], [1.0, 40.0, 0.01], false)),
        ("rows of zero sum", grid([20, 20, 10], [1.0, 3.0, 0.2], true)),
        ("random", CsrMatrix::from_triplets(n, t)),
    ];
    let s = AmgSettings::default();
    for (name, a) in &cases {
        let mut levels = Vec::new();
        let mut cur = a.clone();
        while cur.n > s.max_coarse {
            let Some((p, _, ac)) = build_level(&cur, &s, levels.len()) else {
                break;
            };
            levels.push((cur, Some(p)));
            cur = ac;
        }
        levels.push((cur, None));
        println!("{name}: rows {:?}", levels.iter().map(|l| l.0.n).collect::<Vec<_>>());
        assert!(levels.len() >= 3, "{name}: too few levels to show anything");
        for threads in [1, 2] {
            on_threads(threads, || {
                let amg = Amg::new(a, s);
                assert_eq!(amg.n_levels(), levels.len(), "{name}");
                for (l, (op, p)) in levels.iter().enumerate() {
                    same(amg.level_operator(l), op, &format!("{name}, operator {l}"));
                    match (amg.level_prolongator(l), p) {
                        (Some(x), Some(y)) => same(x, y, &format!("{name}, prolongator {l}")),
                        (x, y) => assert!(x.is_none() && y.is_none(), "{name}, prolongator {l}"),
                    }
                }
            });
        }
    }
}
