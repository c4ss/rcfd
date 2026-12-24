//! Face-addressed LDU and CSR sparse matrices.

use crate::rows::{FaceRows, RowFace};
use crate::vecops::{each_entry, rows_per_piece, run_serial_terms, CHUNK};
use rayon::prelude::*;
use rcfd_core::cancel::{point, step};
use std::sync::Arc;

/// Entries from which the product of a CSR matrix pays on several threads (ADR 1473, amendment 4).
const LEAST_TERMS: usize = 240_000;

/// Sparsity pattern of a cell-centred matrix: one off-diagonal pair per
/// internal face. `lower[f]` is the owner row, `upper[f]` the neighbour row
/// (`lower[f] < upper[f]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LduAddressing {
    /// Matrix dimension.
    pub n: usize,
    /// Owner (smaller) cell of each face.
    pub lower: Vec<usize>,
    /// Neighbour (larger) cell of each face.
    pub upper: Vec<usize>,
}

/// LDU matrix: `A[owner][neighbour] = upper_coeff[f]`,
/// `A[neighbour][owner] = lower_coeff[f]`, plus a diagonal.
#[derive(Debug, Clone)]
pub struct LduMatrix {
    /// Shared addressing.
    pub addr: Arc<LduAddressing>,
    /// Diagonal.
    pub diag: Vec<f64>,
    /// Coefficient of row `upper[f]`, column `lower[f]`.
    pub lower: Vec<f64>,
    /// Coefficient of row `lower[f]`, column `upper[f]`.
    pub upper: Vec<f64>,
}

impl LduMatrix {
    /// Zero matrix on the given addressing.
    pub fn zeros(addr: Arc<LduAddressing>) -> Self {
        let (n, nf) = (addr.n, addr.lower.len());
        LduMatrix {
            addr,
            diag: vec![0.0; n],
            lower: vec![0.0; nf],
            upper: vec![0.0; nf],
        }
    }

    /// Whether `lower == upper` (symmetric matrix).
    pub fn is_symmetric(&self) -> bool {
        self.lower == self.upper
    }

    /// Entry `2 f` is `upper[f]`, `2 f + 1` is `lower[f]`, and the diagonal follows (the numbers of [`FaceRows`]).
    #[inline(always)]
    pub(crate) fn entry(&self, k: usize) -> f64 {
        match k.checked_sub(2 * self.upper.len()) {
            Some(i) => self.diag[i],
            None if k % 2 == 0 => self.upper[k / 2],
            None => self.lower[k / 2],
        }
    }

    /// The coefficient of the cell on the other side of a face of a cell.
    #[inline(always)]
    fn coeff(&self, f: RowFace) -> f64 {
        if f.owner {
            self.upper[f.face]
        } else {
            self.lower[f.face]
        }
    }

    /// `y = A x`: a loop over the faces on one thread, over the cells on several (F-1185, ADR 1473 D2: the same bits).
    pub fn matvec(&self, x: &[f64], y: &mut [f64]) {
        if let Some(rows) = FaceRows::for_short_loops(&self.addr) {
            rows.rows(y, |i, y, faces| {
                *y = faces.fold(self.diag[i] * x[i], |s, f| s + self.coeff(f) * x[f.other])
            });
            return;
        }
        self.matvec_by_face(x, y);
    }

    /// The loop for one thread, alone: beside the other one the compiler makes it slower (ADR 1473, amendment 4).
    #[inline(never)]
    fn matvec_by_face(&self, x: &[f64], y: &mut [f64]) {
        for (yi, (d, xi)) in y.iter_mut().zip(self.diag.iter().zip(x)) {
            *yi = d * xi;
        }
        for f in 0..self.upper.len() {
            let (l, u) = (self.addr.lower[f], self.addr.upper[f]);
            y[l] += self.upper[f] * x[u];
            y[u] += self.lower[f] * x[l];
        }
    }

    /// Sum of absolute off-diagonal entries per row.
    pub fn off_diag_abs_sum(&self) -> Vec<f64> {
        let mut s = vec![0.0; self.addr.n];
        if let Some(rows) = FaceRows::for_short_loops(&self.addr) {
            rows.rows(&mut s, |_, s, faces| faces.for_each(|f| *s += self.coeff(f).abs()));
            return s;
        }
        for f in 0..self.upper.len() {
            s[self.addr.lower[f]] += self.upper[f].abs();
            s[self.addr.upper[f]] += self.lower[f].abs();
        }
        s
    }

    /// `H` operator numerator: `b - sum_offdiag A_ij x_j`, per row.
    pub fn h_operator(&self, x: &[f64], b: &[f64]) -> Vec<f64> {
        let mut h = b.to_vec();
        if let Some(rows) = FaceRows::for_short_loops(&self.addr) {
            rows.rows(&mut h, |_, h, faces| {
                faces.for_each(|f| *h -= self.coeff(f) * x[f.other])
            });
            return h;
        }
        for f in 0..self.upper.len() {
            let (l, u) = (self.addr.lower[f], self.addr.upper[f]);
            h[l] -= self.upper[f] * x[u];
            h[u] -= self.lower[f] * x[l];
        }
        h
    }

    /// Implicit under-relaxation (Patankar): enforce diagonal dominance, then
    /// `D/alpha`, `b += (1-alpha)/alpha * D * x_old`.
    pub fn relax(&mut self, alpha: f64, x_old: &[f64], b: &mut [f64]) {
        assert!(alpha > 0.0 && alpha <= 1.0, "relaxation factor must be in (0,1]");
        let mut relaxed = self.off_diag_abs_sum();
        each_entry(&mut relaxed, |i, s| *s = self.diag[i].max(*s) / alpha);
        each_entry(b, |i, b| *b += (relaxed[i] - self.diag[i]) * x_old[i]);
        self.diag = relaxed;
    }

    /// Convert to CSR with sorted columns.
    pub fn to_csr(&self) -> CsrMatrix {
        let one_thread = |m: &LduMatrix| m.csr_rows(&[]);
        FaceRows::of(&self.addr).map_or_else(|| one_thread(self), |rows| rows.csr(self, one_thread))
    }

    /// The matrix with the entries `(row, column, value)` of `extras` added, as CSR (F-1225, ADR 1462 D1): the bits of
    /// [`CsrMatrix::from_triplets`] on the list diagonal, the two entries of each face, `extras`, without a sort of that list.
    pub fn to_csr_with(&self, extras: &[(usize, usize, f64)]) -> CsrMatrix {
        if let Some(rows) = FaceRows::of(&self.addr) {
            let m = rows.csr(self, |m| m.csr_rows(&[]));
            let sorted = |i: usize| m.col[m.row_ptr[i]..m.row_ptr[i + 1]].windows(2).all(|w| w[0] < w[1]);
            // two faces between the same two cells are two entries of a column, which are added below
            if (0..m.n).into_par_iter().with_min_len(CHUNK).all(sorted) {
                return m.with_entries(extras);
            }
        }
        let mut m = self.csr_rows(extras);
        // entries of one column of a row are added in the order of the list
        let (mut to, mut start) = (0, 0);
        for i in 0..m.n {
            let end = m.row_ptr[i + 1];
            let first = to;
            for k in start..end {
                if to > first && m.col[to - 1] == m.col[k] {
                    m.val[to - 1] += m.val[k];
                } else {
                    m.col[to] = m.col[k];
                    m.val[to] = m.val[k];
                    to += 1;
                }
            }
            start = end;
            m.row_ptr[i + 1] = to;
        }
        m.col.truncate(to);
        m.val.truncate(to);
        m
    }

    /// The rows with sorted columns, equal columns beside each other in the order diagonal, faces, `extras`.
    fn csr_rows(&self, extras: &[(usize, usize, f64)]) -> CsrMatrix {
        let n = self.addr.n;
        let mut counts = vec![1usize; n];
        for f in 0..self.upper.len() {
            counts[self.addr.lower[f]] += 1;
            counts[self.addr.upper[f]] += 1;
        }
        for &(r, _, _) in extras {
            counts[r] += 1;
        }
        let mut row_ptr = vec![0usize; n + 1];
        for i in 0..n {
            row_ptr[i + 1] = row_ptr[i] + counts[i];
        }
        let mut fill = row_ptr.clone();
        let mut col = vec![0usize; row_ptr[n]];
        let mut val = vec![0.0; row_ptr[n]];
        for i in 0..n {
            col[fill[i]] = i;
            val[fill[i]] = self.diag[i];
            fill[i] += 1;
        }
        for f in 0..self.upper.len() {
            let (l, u) = (self.addr.lower[f], self.addr.upper[f]);
            col[fill[l]] = u;
            val[fill[l]] = self.upper[f];
            fill[l] += 1;
            col[fill[u]] = l;
            val[fill[u]] = self.lower[f];
            fill[u] += 1;
        }
        for &(r, c, v) in extras {
            col[fill[r]] = c;
            val[fill[r]] = v;
            fill[r] += 1;
        }
        // sort each row by column (ADR 0943 D2b: a stable sort in one reused buffer, the order of before; a row already
        // sorted is left as it is, which the stable sort would also do)
        let mut row: Vec<(usize, f64)> = Vec::new();
        for i in 0..n {
            let (s, e) = (row_ptr[i], row_ptr[i + 1]);
            if col[s..e].windows(2).all(|w| w[0] < w[1]) {
                continue;
            }
            row.clear();
            row.extend(col[s..e].iter().copied().zip(val[s..e].iter().copied()));
            row.sort_by_key(|&(c, _)| c);
            for (k, &(c, v)) in row.iter().enumerate() {
                col[s + k] = c;
                val[s + k] = v;
            }
        }
        CsrMatrix {
            n,
            ncols: n,
            row_ptr,
            col,
            val,
        }
    }
}

/// The faces of an LDU addressing as maximal runs of consecutive faces with one owner, with 32-bit indices (ADR 1099).
/// The face order is that of the addressing; a run is a range of consecutive face numbers.
#[derive(Debug, Clone)]
pub(crate) struct OwnerRuns {
    /// Owner of each run.
    pub(crate) owner: Vec<u32>,
    /// One past the last face of each run.
    pub(crate) end: Vec<u32>,
    /// Neighbour of each face.
    pub(crate) nb: Vec<u32>,
}

impl OwnerRuns {
    /// `None` (the caller keeps the wide face loop) if an index does not fit 32 bits or a face has equal ends.
    pub(crate) fn from_faces(lower: &[usize], upper: &[usize]) -> Option<Self> {
        let mut r = OwnerRuns {
            owner: Vec::new(),
            end: Vec::new(),
            nb: Vec::with_capacity(upper.len()),
        };
        for (f, (&l, &u)) in lower.iter().zip(upper).enumerate() {
            // equal ends would let a face of a run write its owner's entry, which the run holds in a register
            if l == u {
                return None;
            }
            if f == 0 || lower[f - 1] != l {
                if f > 0 {
                    r.end.push(u32::try_from(f).ok()?);
                }
                r.owner.push(u32::try_from(l).ok()?);
            }
            r.nb.push(u32::try_from(u).ok()?);
        }
        if !lower.is_empty() {
            r.end.push(u32::try_from(lower.len()).ok()?);
        }
        Some(r)
    }

    /// Runs as `(owner, first face, one past the last face)`.
    pub(crate) fn iter(&self) -> impl DoubleEndedIterator<Item = (usize, usize, usize)> + '_ {
        (0..self.owner.len()).map(move |i| {
            let s = if i == 0 { 0 } else { self.end[i - 1] as usize };
            (self.owner[i] as usize, s, self.end[i] as usize)
        })
    }
}

/// `y = A x` of an [`LduMatrix`] by owner runs with 32-bit indices (ADR 1099), with the bits of [`LduMatrix::matvec`]:
/// every entry receives the same operations in the same order, the owner's sum being held in a register over its run.
/// An addressing without runs (an index above 32 bits, or a face with equal ends) takes `LduMatrix::matvec` itself.
#[derive(Debug, Clone)]
pub struct FusedLdu<'a> {
    m: &'a LduMatrix,
    runs: Option<OwnerRuns>,
}

impl<'a> FusedLdu<'a> {
    /// Build the runs of `m`'s addressing (one pass over the faces).
    pub fn new(m: &'a LduMatrix) -> Self {
        FusedLdu {
            m,
            runs: OwnerRuns::from_faces(&m.addr.lower, &m.addr.upper),
        }
    }

    /// The matrix.
    pub fn matrix(&self) -> &'a LduMatrix {
        self.m
    }

    /// `y = A x`
    pub fn matvec(&self, x: &[f64], y: &mut [f64]) {
        let Some(runs) = &self.runs else {
            self.m.matvec(x, y);
            return;
        };
        let m = self.m;
        for (yi, (d, xi)) in y.iter_mut().zip(m.diag.iter().zip(x)) {
            *yi = d * xi;
        }
        for (l, s, e) in runs.iter() {
            let (xl, mut yl) = (x[l], y[l]);
            for k in s..e {
                let u = runs.nb[k] as usize;
                yl += m.upper[k] * x[u];
                y[u] += m.lower[k] * xl;
            }
            y[l] = yl;
        }
    }
}

/// The right factor of a product (F-1376, ADR 1467 D1).
struct RightFactor<'a> {
    m: &'a CsrMatrix,
    col: Vec<u32>,
    /// By row, `words` words: a bit for each group of `group` columns with an entry in the row. None (`words` is 0) when the
    /// rows of the product have few terms.
    groups: Vec<u64>,
    words: usize,
    /// Columns in a group: a power of 2.
    group: usize,
    /// Terms of the product.
    terms: usize,
}

impl<'a> RightFactor<'a> {
    fn new(left: &CsrMatrix, m: &'a CsrMatrix) -> Self {
        /// Mean number of terms of a product's row from which its sums stand by column.
        const MANY_TERMS: usize = 512;
        const MOST_WORDS: usize = 16;
        let (mut groups, mut words, mut group) = (Vec::new(), 0, 8);
        let count = |j: &[usize]| j.iter().map(|&j| m.row_ptr[j + 1] - m.row_ptr[j]).sum::<usize>();
        let terms = left.col.par_chunks(16 * CHUNK).map(count).sum();
        if m.ncols > 0 && terms >= MANY_TERMS * left.n {
            while m.ncols > group * 64 * MOST_WORDS {
                group *= 2;
            }
            words = m.ncols.div_ceil(group * 64);
            groups = vec![0u64; m.n * words];
            let shift = group.trailing_zeros();
            groups.par_chunks_mut(words).enumerate().for_each(|(i, row)| {
                for &c in &m.col[m.row_ptr[i]..m.row_ptr[i + 1]] {
                    let g = c >> shift;
                    row[g / 64] |= 1 << (g % 64);
                }
            });
        }
        RightFactor {
            m,
            col: m.col.par_iter().with_min_len(16 * CHUNK).map(|&c| c as u32).collect(),
            groups,
            words,
            group,
            terms,
        }
    }

    fn row(&self, i: usize) -> (&[u32], &[f64]) {
        let r = self.m.row_ptr[i]..self.m.row_ptr[i + 1];
        (&self.col[r.clone()], &self.m.val[r])
    }
}

/// The work lists of a thread in [`CsrMatrix::matmul`].
#[derive(Default)]
struct Work {
    /// By column, its place in `cols` and `sums` plus 1; 0 between two rows.
    place: Vec<u32>,
    cols: Vec<u32>,
    sums: Vec<f64>,
    groups: Vec<u64>,
    found: Vec<(usize, f64)>,
}

/// Rows of a matrix, one after the other: the entries of each, their columns, their values.
#[derive(Default)]
pub(crate) struct Rows {
    counts: Vec<usize>,
    cols: Vec<usize>,
    vals: Vec<f64>,
}

impl Rows {
    /// Add an entry to the row at the end.
    #[inline]
    pub(crate) fn push(&mut self, c: usize, v: f64) {
        self.cols.push(c);
        self.vals.push(v);
    }

    /// The matrix of `n` rows, each computed alone by `row(i, work lists of the thread, rows)` and joined in order; `terms`
    /// are the terms of all rows, by which the threads are used (F-1185, ADR 1473 D3).
    pub(crate) fn build<W: Default>(
        n: usize,
        ncols: usize,
        terms: usize,
        row: impl Fn(usize, &mut W, &mut Rows) + Sync,
    ) -> CsrMatrix {
        let size = rows_per_piece(n, terms).min(512);
        // the rows see a cancel on every worker thread; the look after the loop ends the work (ADR 1416 D2)
        let token = rcfd_core::cancel::current();
        let block = |b: usize, w: &mut W, out: &mut Rows| {
            for i in b * size..((b + 1) * size).min(n) {
                if token.as_ref().is_some_and(rcfd_core::cancel::Token::is_cancelled) {
                    break;
                }
                let before = out.cols.len();
                row(i, w, out);
                out.counts.push(out.cols.len() - before);
            }
        };
        let blocks = n.div_ceil(size);
        let mut out = Rows::default();
        if run_serial_terms(terms) {
            let mut w = W::default();
            for b in 0..blocks {
                block(b, &mut w, &mut out);
                point();
                // room for the rows to come, as long as these: a list that grows is copied
                let more = out.cols.len() / (b + 1) * (blocks - b - 1);
                out.cols.reserve(more);
                out.vals.reserve(more);
            }
        } else {
            let parts: Vec<Rows> = (0..blocks)
                .into_par_iter()
                .map_init(W::default, |w, b| {
                    let mut out = Rows::default();
                    block(b, w, &mut out);
                    out
                })
                .collect();
            point();
            // the parts are copied side by side
            let nnz = parts.iter().map(|b| b.cols.len()).sum();
            (out.cols, out.vals) = (vec![0; nnz], vec![0.0; nnz]);
            let (mut cs, mut vs, mut to) = (&mut out.cols[..], &mut out.vals[..], Vec::new());
            for part in &parts {
                out.counts.extend(&part.counts);
                let (c, v);
                (c, cs) = cs.split_at_mut(part.cols.len());
                (v, vs) = vs.split_at_mut(part.cols.len());
                to.push((c, v));
            }
            to.into_par_iter().zip(parts).for_each(|((c, v), part)| {
                c.copy_from_slice(&part.cols);
                v.copy_from_slice(&part.vals);
            });
            point();
        }
        let mut row_ptr = Vec::with_capacity(n + 1);
        row_ptr.push(0);
        let mut end = 0;
        row_ptr.extend(out.counts.iter().map(|k| {
            end += k;
            end
        }));
        CsrMatrix {
            n,
            ncols,
            row_ptr,
            col: out.cols,
            val: out.vals,
        }
    }
}

/// Compressed sparse row matrix (square).
#[derive(Debug, Clone, PartialEq)]
pub struct CsrMatrix {
    /// Number of rows.
    pub n: usize,
    /// Number of columns (equal to `n` for square matrices).
    pub ncols: usize,
    /// Row pointers (length n+1).
    pub row_ptr: Vec<usize>,
    /// Column indices, sorted within rows.
    pub col: Vec<usize>,
    /// Values.
    pub val: Vec<f64>,
}

impl CsrMatrix {
    /// Build from (row, col, value) triplets; duplicates are summed.
    pub fn from_triplets(n: usize, mut t: Vec<(usize, usize, f64)>) -> Self {
        t.sort_by_key(|&(r, c, _)| (r, c));
        let mut row_ptr = vec![0usize; n + 1];
        let mut col = Vec::new();
        let mut val: Vec<f64> = Vec::new();
        let mut last: Option<(usize, usize)> = None;
        for (r, c, v) in t {
            if last == Some((r, c)) {
                *val.last_mut().expect("non-empty") += v;
            } else {
                col.push(c);
                val.push(v);
                row_ptr[r + 1] += 1;
                last = Some((r, c));
            }
        }
        for i in 0..n {
            row_ptr[i + 1] += row_ptr[i];
        }
        CsrMatrix {
            n,
            ncols: n,
            row_ptr,
            col,
            val,
        }
    }

    /// Rectangular matrix from raw CSR arrays (columns sorted within rows).
    pub fn rect(n: usize, ncols: usize, row_ptr: Vec<usize>, col: Vec<usize>, val: Vec<f64>) -> Self {
        CsrMatrix {
            n,
            ncols,
            row_ptr,
            col,
            val,
        }
    }

    /// Transpose (columns of the result are sorted).
    pub fn transpose(&self) -> CsrMatrix {
        let mut counts = vec![0usize; self.ncols + 1];
        for &c in &self.col {
            counts[c + 1] += 1;
        }
        point();
        for i in 0..self.ncols {
            counts[i + 1] += counts[i];
        }
        let mut fill = counts.clone();
        let mut col = vec![0usize; self.nnz()];
        let mut val = vec![0.0; self.nnz()];
        for i in 0..self.n {
            step(i);
            for k in self.row_ptr[i]..self.row_ptr[i + 1] {
                let c = self.col[k];
                col[fill[c]] = i;
                val[fill[c]] = self.val[k];
                fill[c] += 1;
            }
        }
        CsrMatrix {
            n: self.ncols,
            ncols: self.n,
            row_ptr: counts,
            col,
            val,
        }
    }

    /// Sparse product `self * other`, parallel over row blocks; each row is
    /// accumulated in a fixed order, so the result is deterministic.
    pub fn matmul(&self, other: &CsrMatrix) -> CsrMatrix {
        assert_eq!(self.ncols, other.n, "dimension mismatch in matmul");
        assert!(
            u32::try_from(other.ncols).is_ok(),
            "matmul: more columns than 32 bits number"
        );
        let right = RightFactor::new(self, other);
        point();
        Rows::build(self.n, other.ncols, right.terms, |i, w: &mut Work, out| {
            if right.words > 0 {
                self.product_row_by_column(&right, i, w, out);
            } else {
                self.product_row_as_met(&right, i, w, out);
            }
        })
    }

    /// Row `i` of `self` times a matrix, its sums in the order their columns are met: for rows of few terms.
    fn product_row_as_met(&self, right: &RightFactor, i: usize, w: &mut Work, out: &mut Rows) {
        w.place.resize(right.m.ncols, 0);
        w.sums.clear();
        w.cols.clear();
        let row = self.row_ptr[i]..self.row_ptr[i + 1];
        for (&j, &av) in self.col[row.clone()].iter().zip(&self.val[row]) {
            let (cols, vals) = right.row(j);
            for (&c, &v) in cols.iter().zip(vals) {
                let p = &mut w.place[c as usize];
                if *p == 0 {
                    w.cols.push(c);
                    w.sums.push(0.0 + av * v);
                    *p = w.cols.len() as u32;
                } else {
                    w.sums[*p as usize - 1] += av * v;
                }
            }
        }
        w.cols.sort_unstable();
        for &c in &w.cols {
            let p = std::mem::take(&mut w.place[c as usize]);
            out.push(c as usize, w.sums[p as usize - 1]);
        }
    }

    /// Row `i` of `self` times a matrix, with a sum for every column: for rows of many terms. The columns without a term
    /// are those whose sum is still -0: a term plus +0 is never -0, and neither is a sum of such terms. The sum has the bits
    /// of one that starts at +0.
    fn product_row_by_column(&self, right: &RightFactor, i: usize, w: &mut Work, out: &mut Rows) {
        const UNUSED: f64 = -0.0;
        let (words, group) = (right.words, right.group);
        w.sums.resize(right.m.ncols.next_multiple_of(group), UNUSED);
        // one place more than columns, for the write after the last
        w.found.resize(w.sums.len() + 1, (0, 0.0));
        w.groups.clear();
        w.groups.resize(words, 0);
        let row = self.row_ptr[i]..self.row_ptr[i + 1];
        let sums = &mut w.sums[..];
        for (&j, &av) in self.col[row.clone()].iter().zip(&self.val[row]) {
            for (g, r) in w.groups.iter_mut().zip(&right.groups[j * words..(j + 1) * words]) {
                *g |= r;
            }
            let (cols, vals) = right.row(j);
            for (&c, &v) in cols.iter().zip(vals) {
                sums[c as usize] += av * v + 0.0;
            }
        }
        let (found, mut len) = (&mut w.found[..], 0);
        for (u, &g) in w.groups.iter().enumerate() {
            let mut set = g;
            while set != 0 {
                let first = group * (64 * u + set.trailing_zeros() as usize);
                set &= set - 1;
                let sums = &mut sums[first..first + group];
                for (k, s) in sums.iter().enumerate() {
                    // no branch: which columns are filled cannot be foretold
                    found[len] = (first + k, *s);
                    len += usize::from(s.to_bits() != UNUSED.to_bits());
                }
                sums.fill(UNUSED);
            }
        }
        out.cols.extend(found[..len].iter().map(|e| e.0));
        out.vals.extend(found[..len].iter().map(|e| e.1));
    }

    /// The matrix, its rows sorted, with the entries `extras` added in their order.
    fn with_entries(self, extras: &[(usize, usize, f64)]) -> CsrMatrix {
        let mut e = extras.to_vec();
        e.sort_by_key(|&(r, c, _)| (r, c)); // stable
        let mut out = Rows::default();
        out.cols.reserve(self.nnz() + e.len());
        out.vals.reserve(self.nnz() + e.len());
        let mut row_ptr = Vec::with_capacity(self.n + 1);
        row_ptr.push(0);
        let (mut e, mut from) = (&e[..], 0);
        for i in 0..self.n {
            let end = self.row_ptr[i + 1];
            let first = out.cols.len() + self.row_ptr[i] - from;
            while let Some(&(r, c, v)) = e.first().filter(|e| e.0 == i) {
                // everything up to the column `c` of this row, then the entry
                let to =
                    self.row_ptr[i].max(from) + self.col[self.row_ptr[i].max(from)..end].partition_point(|&k| k <= c);
                out.cols.extend_from_slice(&self.col[from..to]);
                out.vals.extend_from_slice(&self.val[from..to]);
                from = to;
                if out.cols.len() > first && out.cols.last() == Some(&c) {
                    *out.vals.last_mut().expect("as many as columns") += v;
                } else {
                    out.push(c, v);
                }
                debug_assert_eq!(r, i);
                e = &e[1..];
            }
            row_ptr.push(out.cols.len() + end - from);
        }
        out.cols.extend_from_slice(&self.col[from..]);
        out.vals.extend_from_slice(&self.val[from..]);
        CsrMatrix {
            n: self.n,
            ncols: self.ncols,
            row_ptr,
            col: out.cols,
            val: out.vals,
        }
    }

    /// Number of stored entries.
    pub fn nnz(&self) -> usize {
        self.val.len()
    }

    /// `y = A x`, parallel over fixed row chunks (each row is summed sequentially).
    pub fn matvec(&self, x: &[f64], y: &mut [f64]) {
        self.matvec_with(&self.val, x, y);
    }

    /// [`CsrMatrix::matvec`] with the values `val` in place of the matrix's own.
    pub(crate) fn matvec_with(&self, val: &[f64], x: &[f64], y: &mut [f64]) {
        if self.nnz() < LEAST_TERMS || run_serial_terms(self.nnz()) {
            // ADR 0943 D2a: the same row sums on the calling thread
            for (i, yi) in y.iter_mut().enumerate() {
                let mut s = 0.0;
                for j in self.row_ptr[i]..self.row_ptr[i + 1] {
                    s += val[j] * x[self.col[j]];
                }
                *yi = s;
            }
            return;
        }
        let size = rows_per_piece(self.n, self.nnz());
        y.par_chunks_mut(size).enumerate().for_each(|(ci, yc)| {
            for (k, yi) in yc.iter_mut().enumerate() {
                let i = ci * size + k;
                let mut s = 0.0;
                for j in self.row_ptr[i]..self.row_ptr[i + 1] {
                    s += val[j] * x[self.col[j]];
                }
                *yi = s;
            }
        });
    }

    /// Diagonal entries (0 where absent).
    pub fn diag(&self) -> Vec<f64> {
        (0..self.n)
            .map(|i| {
                (self.row_ptr[i]..self.row_ptr[i + 1])
                    .find(|&j| self.col[j] == i)
                    .map_or(0.0, |j| self.val[j])
            })
            .collect()
    }

    /// `r = b - A x`
    pub fn residual(&self, b: &[f64], x: &[f64], r: &mut [f64]) {
        self.matvec(x, r);
        each_entry(r, |i, r| *r = b[i] - *r);
    }
}

/// 2D five-point Poisson-like SPD test matrix.
#[cfg(test)]
pub(crate) fn poisson_2d(nx: usize, ny: usize) -> LduMatrix {
    // cell id = i + nx*j, owner<neighbour ordered by owner
    let mut lower = Vec::new();
    let mut upper = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = i + nx * j;
            if i + 1 < nx {
                lower.push(c);
                upper.push(c + 1);
            }
            if j + 1 < ny {
                lower.push(c);
                upper.push(c + nx);
            }
        }
    }
    let addr = Arc::new(LduAddressing {
        n: nx * ny,
        lower,
        upper,
    });
    let mut m = LduMatrix::zeros(addr.clone());
    for f in 0..addr.lower.len() {
        m.lower[f] = -1.0;
        m.upper[f] = -1.0;
        m.diag[addr.lower[f]] += 1.0;
        m.diag[addr.upper[f]] += 1.0;
    }
    // Dirichlet-like: add 1 on the diagonal of boundary-adjacent cells so the matrix is SPD
    for j in 0..ny {
        for i in 0..nx {
            if i == 0 || i == nx - 1 {
                m.diag[i + nx * j] += 2.0;
            }
            if j == 0 || j == ny - 1 {
                m.diag[i + nx * j] += 2.0;
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1D Poisson on n cells: diag 2, off-diagonals -1.
    pub fn laplace_1d(n: usize) -> LduMatrix {
        let addr = Arc::new(LduAddressing {
            n,
            lower: (0..n - 1).collect(),
            upper: (1..n).collect(),
        });
        let mut m = LduMatrix::zeros(addr);
        m.diag.iter_mut().for_each(|d| *d = 2.0);
        m.lower.iter_mut().for_each(|c| *c = -1.0);
        m.upper.iter_mut().for_each(|c| *c = -1.0);
        m
    }

    #[test]
    fn ldu_and_csr_agree() {
        let mut m = laplace_1d(6);
        // make it asymmetric
        m.upper[2] = -0.5;
        m.diag[3] = 7.0;
        assert!(!m.is_symmetric());
        let c = m.to_csr();
        assert_eq!(c.nnz(), 6 + 2 * 5);
        let x: Vec<f64> = (0..6).map(|i| (i as f64 + 1.0).sin()).collect();
        let (mut y1, mut y2) = (vec![0.0; 6], vec![0.0; 6]);
        m.matvec(&x, &mut y1);
        c.matvec(&x, &mut y2);
        for (a, b) in y1.iter().zip(&y2) {
            assert!((a - b).abs() < 1e-14);
        }
        assert_eq!(c.diag()[3], 7.0);
        // columns sorted
        for i in 0..6 {
            assert!(c.col[c.row_ptr[i]..c.row_ptr[i + 1]].windows(2).all(|w| w[0] < w[1]));
        }
        let mut r = vec![0.0; 6];
        c.residual(&y1, &x, &mut r);
        assert!(r.iter().all(|v| v.abs() < 1e-14));
    }

    #[test]
    fn owner_runs_refuse_wide_indices() {
        // ADR 1099 K6: an index above 32 bits gives no runs (the wide path), never a truncated one
        let max = u32::MAX as usize;
        assert!(OwnerRuns::from_faces(&[0], &[max + 1]).is_none());
        assert!(OwnerRuns::from_faces(&[max + 1], &[0]).is_none());
        let r = OwnerRuns::from_faces(&[0, 0, 3], &[max, 2, 5]).expect("fits");
        assert_eq!(r.nb, vec![u32::MAX, 2, 5]);
        assert_eq!(r.iter().collect::<Vec<_>>(), vec![(0, 0, 2), (3, 2, 3)]);
    }

    #[test]
    fn owner_runs_refuse_self_faces() {
        assert!(OwnerRuns::from_faces(&[0, 1], &[1, 1]).is_none());
        assert!(OwnerRuns::from_faces(&[], &[]).expect("empty").iter().next().is_none());
    }

    #[test]
    fn fused_ldu_wide_path_matches_matvec_bits() {
        // a face with equal ends takes the wide path, LduMatrix::matvec itself
        let addr = Arc::new(LduAddressing {
            n: 4,
            lower: vec![0, 1, 2, 1],
            upper: vec![1, 1, 3, 3],
        });
        let mut m = LduMatrix::zeros(addr);
        m.diag = vec![2.1, 3.3, 1.7, 4.9];
        m.lower = vec![-0.31, 0.77, -1.13, 0.19];
        m.upper = vec![-0.57, 0.23, 0.41, -0.83];
        let f = FusedLdu::new(&m);
        assert!(f.runs.is_none());
        let x = [0.3, -1.7, 2.9, 0.11];
        let (mut y1, mut y2) = ([0.0; 4], [0.0; 4]);
        m.matvec(&x, &mut y1);
        f.matvec(&x, &mut y2);
        assert_eq!(y1.map(f64::to_bits), y2.map(f64::to_bits));
        // Ic0 on the same addressing (no runs) against the face loops of before ADR 1099
        use crate::precond::{Ic0, Preconditioner};
        m.lower = m.upper.clone();
        m.diag = vec![9.1, 8.3, 7.7, 9.9];
        let (lo, up) = (&m.addr.lower, &m.addr.upper);
        let mut r_d = m.diag.clone();
        for k in 0..4 {
            r_d[up[k]] -= m.upper[k] * m.upper[k] / r_d[lo[k]];
        }
        r_d.iter_mut().for_each(|d| *d = 1.0 / *d);
        let mut z1 = [0.0; 4];
        for i in 0..4 {
            z1[i] = r_d[i] * x[i];
        }
        for k in 0..4 {
            z1[up[k]] -= r_d[up[k]] * m.upper[k] * z1[lo[k]];
        }
        for k in (0..4).rev() {
            z1[lo[k]] -= r_d[lo[k]] * m.upper[k] * z1[up[k]];
        }
        let mut z2 = [0.0; 4];
        Ic0::new(&m).apply(&x, &mut z2);
        assert_eq!(z1.map(f64::to_bits), z2.map(f64::to_bits));
    }

    #[test]
    fn triplets_sum_duplicates() {
        let c = CsrMatrix::from_triplets(2, vec![(0, 0, 1.0), (0, 0, 2.0), (1, 0, 5.0), (0, 1, -1.0)]);
        assert_eq!(c.val, vec![3.0, -1.0, 5.0]);
        assert_eq!(c.row_ptr, vec![0, 2, 3]);
    }

    #[test]
    fn h_operator_and_relax() {
        let m = laplace_1d(3);
        let x = vec![1.0, 2.0, 3.0];
        let b = vec![0.0, 0.0, 0.0];
        // H_i = b_i - sum_j!=i a_ij x_j
        assert_eq!(m.h_operator(&x, &b), vec![2.0, 4.0, 2.0]);
        let mut m2 = m.clone();
        let mut b2 = b.clone();
        m2.relax(0.5, &x, &mut b2);
        // interior row: diag 2 (offdiag sum 2) -> 2/0.5 = 4, b += (4-2)*x
        assert_eq!(m2.diag, vec![4.0, 4.0, 4.0]);
        assert_eq!(b2, vec![2.0, 4.0, 6.0]);
        // the relaxed system keeps x as its solution if x solved the original with source b
        let mut ax = vec![0.0; 3];
        m.matvec(&x, &mut ax);
        let mut ax2 = vec![0.0; 3];
        m2.matvec(&x, &mut ax2);
        for i in 0..3 {
            assert!(((ax2[i] - b2[i]) - (ax[i] - b[i])).abs() < 1e-14);
        }
    }

    #[test]
    fn poisson_matrix_is_spd_like() {
        let m = poisson_2d(4, 4);
        assert!(m.is_symmetric());
        let x: Vec<f64> = (0..16).map(|i| ((i * 5 + 1) % 7) as f64 - 3.0).collect();
        let mut y = vec![0.0; 16];
        m.matvec(&x, &mut y);
        let xtax: f64 = x.iter().zip(&y).map(|(a, b)| a * b).sum();
        assert!(xtax > 0.0);
    }
}
