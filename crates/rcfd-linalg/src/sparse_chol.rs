//! Fill-reducing ordering, elimination tree and sparse `L D L^T` with inertia (F-431, ADR 0447). Declared by ADR 0440
//! (F-408, the scaffold of ADR 0311); filled by ADR 0447 (the plan's ADR 0334).
//!
//! - [`minimum_degree_order`]: approximate minimum degree on the quotient graph (Amestoy, Davis and Duff, SIAM J. Matrix
//!   Anal. Appl. 17 (1996) 886; element absorption, mass elimination and supervariables after George and Liu, SIAM Review 31
//!   (1989) 1, and Liu, ACM Trans. Math. Softw. 11 (1985) 141), ADR 0447 D1.
//! - [`elimination_tree`] and [`factor_count`]: the elimination tree and the column counts of `L` from the row subtrees
//!   (Liu, ACM Trans. Math. Softw. 12 (1986) 127; SIAM J. Matrix Anal. Appl. 11 (1990) 134), ADR 0447 D2.
//! - [`SparseLdlt`]: the up-looking `L D L^T` by rows (Davis, ACM Trans. Math. Softw. 31 (2005) 587), factor once and solve
//!   many, the pivot test and the refusals of the envelope solver (ADR 0274 D4), the inertia, ADR 0447 D3.
//!
//! - [`nested_dissection_order`] and [`nested_dissection_order_with_points`]: nested dissection by level structures or by
//!   coordinates (George, SIAM J. Numer. Anal. 10 (1973) 345; George and Liu, SIAM J. Numer. Anal. 15 (1978) 1053), ADR 0503
//!   D1 and D1b.
//! - [`SupernodalLdlt`]: the multifrontal `L D L^T` by fundamental supernodes (Duff and Reid, ACM Trans. Math. Softw. 9
//!   (1983) 302; Liu, SIAM Review 34 (1992) 82; Liu, Ng and Peyton, SIAM J. Matrix Anal. Appl. 14 (1993) 242), ADR 0503 D2
//!   and D3.
//! - [`ComplexSupernodalLdlt`]: the same kernel in complex symmetric arithmetic without conjugation (ADR 0509 D1, D2), for
//!   the direct harmonic solve.
//!
//! Every operation of the orderings and of [`SparseLdlt`] is sequential in a fixed order, so the bits of the ordering, the
//! factor and a solution do not depend on the number of threads. [`SupernodalLdlt`] splits only the update of a large
//! front's later columns over the rayon pool, each entry with a fixed summation order (ADR 0503 D3), so its bits do not
//! depend on the number of threads either; nor do those of [`ComplexSupernodalLdlt`].

use crate::complex::C64;
use crate::cskyline::{ComplexCsr, ComplexSkylineError};
use crate::factor_file::{FactorFile, FactorStore, SMALL};
use crate::matrix::CsrMatrix;
use crate::reorder::inverse_permutation;
use crate::skyline::{check_permutation, validate, PivotRule, SkylineError};
use rcfd_core::cancel::point;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, Sub, SubAssign};
use std::sync::Arc;

/// The work package that fills this module; `None` once it has landed.
pub const PENDING: Option<&'static str> = None;

const NONE: usize = usize::MAX;

/// Order in which the unknowns are eliminated by [`SparseLdlt`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SparseOrdering {
    /// Approximate minimum degree ([`minimum_degree_order`]).
    #[default]
    MinimumDegree,
    /// The input order.
    Natural,
    /// A given permutation: `order[i]` = original index eliminated at position `i`.
    Given(Vec<usize>),
    /// Nested dissection by level structures ([`nested_dissection_order`], ADR 0503 D1).
    NestedDissection,
}

/// Options of [`SparseLdlt::factor_with`].
#[derive(Debug, Clone, PartialEq)]
pub struct SparseOptions {
    /// Elimination order.
    pub ordering: SparseOrdering,
    /// Pivot acceptance (as the envelope solver's).
    pub pivots: PivotRule,
    /// Relative symmetry tolerance `delta`: `|a_rc - a_cr| <= delta sqrt(|a_rr a_cc|)`.
    pub symmetry_tolerance: f64,
}

impl Default for SparseOptions {
    fn default() -> Self {
        SparseOptions {
            ordering: SparseOrdering::MinimumDegree,
            pivots: PivotRule::Positive,
            symmetry_tolerance: 1e-12,
        }
    }
}

// ------------------------------------------------------------------------------------------------------- ordering (D1)

/// Status of an index of the quotient graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    /// An uneliminated principal variable.
    Variable,
    /// A variable merged into a supervariable or eliminated with a pivot (its `members` owner lists it).
    Merged,
    /// An element (an eliminated pivot) that is live.
    Element,
    /// An element absorbed into another.
    Absorbed,
}

/// Degree lists: one doubly linked list per degree, insertion at the head.
struct Buckets {
    head: Vec<usize>,
    next: Vec<usize>,
    prev: Vec<usize>,
    degree: Vec<usize>,
}

impl Buckets {
    fn new(n: usize) -> Buckets {
        Buckets {
            head: vec![NONE; n + 1],
            next: vec![NONE; n],
            prev: vec![NONE; n],
            degree: vec![0; n],
        }
    }
    fn insert(&mut self, i: usize, d: usize) {
        self.degree[i] = d;
        let h = self.head[d];
        self.next[i] = h;
        self.prev[i] = NONE;
        if h != NONE {
            self.prev[h] = i;
        }
        self.head[d] = i;
    }
    fn remove(&mut self, i: usize) {
        let (p, q) = (self.prev[i], self.next[i]);
        if p != NONE {
            self.next[p] = q;
        } else {
            self.head[self.degree[i]] = q;
        }
        if q != NONE {
            self.prev[q] = p;
        }
        self.next[i] = NONE;
        self.prev[i] = NONE;
    }
}

/// The symmetric adjacency of the stored pattern of `a` (both triangles, no diagonal), sorted rows.
fn adjacency(a: &CsrMatrix) -> Vec<Vec<usize>> {
    let n = a.n;
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for r in 0..n {
        for k in a.row_ptr[r]..a.row_ptr[r + 1] {
            let c = a.col[k];
            if c != r && c < n {
                adj[r].push(c);
                adj[c].push(r);
            }
        }
    }
    for row in adj.iter_mut() {
        row.sort_unstable();
        row.dedup();
    }
    adj
}

/// Approximate minimum degree order of the pattern of the square matrix `a` (both triangles are read): `order[i]` = original
/// index eliminated at position `i` (ADR 0447 D1).
pub fn minimum_degree_order(a: &CsrMatrix) -> Vec<usize> {
    let n = a.n;
    let mut vars = adjacency(a);
    let mut elems: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut clique: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut clique_weight = vec![0usize; n];
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut nv = vec![1usize; n];
    let mut status = vec![Status::Variable; n];
    let mut buckets = Buckets::new(n);
    for (i, v) in vars.iter().enumerate() {
        buckets.insert(i, v.len());
    }
    // Markers by generation (no reset): `mark` for the members of L_p and the set comparisons, `wmark` for w(e).
    let mut mark = vec![0u64; n];
    let mut gen = 0u64;
    let mut wmark = vec![0u64; n];
    let mut wgen = 0u64;
    let mut w = vec![0usize; n];
    let mut ext = vec![0usize; n];
    let mut hash = vec![0usize; n];
    let mut order = Vec::with_capacity(n);
    let mut eliminated = 0usize;
    let mut mindeg = 0usize;
    let mut stack = Vec::new();
    while eliminated < n {
        point();
        // 1. the pivot of least approximate degree
        while buckets.head[mindeg] == NONE {
            mindeg += 1;
        }
        let p = buckets.head[mindeg];
        buckets.remove(p);
        // 2. L_p = (A_p U the cliques of E_p) \ {p}; the elements of E_p are absorbed
        gen += 1;
        mark[p] = gen;
        let mut lp = Vec::new();
        for &i in &vars[p] {
            if status[i] == Status::Variable && mark[i] != gen {
                mark[i] = gen;
                lp.push(i);
            }
        }
        let ep = std::mem::take(&mut elems[p]);
        for &e in &ep {
            if status[e] != Status::Element {
                continue;
            }
            for &i in &clique[e] {
                if status[i] == Status::Variable && mark[i] != gen {
                    mark[i] = gen;
                    lp.push(i);
                }
            }
            status[e] = Status::Absorbed;
            clique[e] = Vec::new();
        }
        vars[p] = Vec::new();
        status[p] = Status::Element;
        eliminated += nv[p];
        for &i in &lp {
            buckets.remove(i);
        }
        // 3. w(e) = |L_e \ L_p| (weighted) for the live elements adjacent to L_p
        wgen += 1;
        for &i in &lp {
            for &e in &elems[i] {
                if status[e] != Status::Element {
                    continue;
                }
                if wmark[e] != wgen {
                    wmark[e] = wgen;
                    w[e] = clique_weight[e];
                }
                w[e] -= nv[i];
            }
        }
        // 4. prune E_i and A_i, the external part, mass elimination
        let mut kept = Vec::with_capacity(lp.len());
        for &i in &lp {
            let mut sum = 0usize;
            let mut h = 0usize;
            let mut ei = std::mem::take(&mut elems[i]);
            ei.retain(|&e| {
                if status[e] != Status::Element {
                    return false;
                }
                if w[e] == 0 {
                    // aggressive absorption: L_e lies inside L_p
                    status[e] = Status::Absorbed;
                    clique[e] = Vec::new();
                    return false;
                }
                sum += w[e];
                h = h.wrapping_add(e);
                true
            });
            ei.push(p);
            h = h.wrapping_add(p);
            elems[i] = ei;
            let mut ai = std::mem::take(&mut vars[i]);
            ai.retain(|&j| status[j] == Status::Variable && mark[j] != gen);
            for &j in &ai {
                sum += nv[j];
                h = h.wrapping_add(j);
            }
            vars[i] = ai;
            if sum == 0 {
                // mass elimination: i is adjacent to p's clique only
                status[i] = Status::Merged;
                eliminated += nv[i];
                nv[i] = 0;
                elems[i] = Vec::new();
                members[p].push(i);
            } else {
                ext[i] = sum;
                hash[i] = h % n.max(1);
                kept.push(i);
            }
        }
        // 5. supervariables among the rest of L_p: equal hash, then equal sets
        let mut by_hash = kept.clone();
        by_hash.sort_unstable_by_key(|&i| (hash[i], i));
        let mut s = 0;
        while s < by_hash.len() {
            let mut e_ = s + 1;
            while e_ < by_hash.len() && hash[by_hash[e_]] == hash[by_hash[s]] {
                e_ += 1;
            }
            for a_ in s..e_ {
                let i = by_hash[a_];
                if status[i] != Status::Variable {
                    continue;
                }
                gen += 1;
                for &x in vars[i].iter().chain(&elems[i]) {
                    mark[x] = gen;
                }
                for &j in &by_hash[a_ + 1..e_] {
                    if status[j] != Status::Variable
                        || vars[j].len() != vars[i].len()
                        || elems[j].len() != elems[i].len()
                        || !vars[j].iter().chain(&elems[j]).all(|&x| mark[x] == gen)
                    {
                        continue;
                    }
                    nv[i] += nv[j];
                    nv[j] = 0;
                    status[j] = Status::Merged;
                    vars[j] = Vec::new();
                    elems[j] = Vec::new();
                    members[i].push(j);
                }
            }
            s = e_;
        }
        // 6. the approximate external degrees, the new element
        kept.retain(|&i| status[i] == Status::Variable);
        let lpw: usize = kept.iter().map(|&i| nv[i]).sum();
        let left = n - eliminated;
        for &i in &kept {
            let d = (ext[i] + lpw - nv[i]).min(left - nv[i]);
            buckets.insert(i, d);
            if d < mindeg {
                mindeg = d;
            }
        }
        clique_weight[p] = lpw;
        clique[p] = kept;
        // 7. the order: p, then its members (recursively, in merge order)
        stack.push(p);
        while let Some(v) = stack.pop() {
            order.push(v);
            for &m in members[v].iter().rev() {
                stack.push(m);
            }
            members[v] = Vec::new();
        }
    }
    debug_assert_eq!(order.len(), n);
    order
}

// ------------------------------------------------------------------------------------------------- symbolic (D2)

/// The strict lower triangle of `P A P^T` by rows: for each position `k`, the positions `j < k` with their values (the entry
/// `(order[k], order[j])` if stored, else its transpose), sorted; and the diagonal.
struct Permuted<T = f64> {
    ptr: Vec<usize>,
    idx: Vec<usize>,
    val: Vec<T>,
    diag: Vec<T>,
}

fn stored(row_ptr: &[usize], col: &[usize], r: usize, c: usize) -> bool {
    let (s, e) = (row_ptr[r], row_ptr[r + 1]);
    col[s..e].binary_search(&c).is_ok()
}

fn permuted_lower(a: &CsrMatrix, order: &[usize]) -> Permuted {
    permuted_lower_parts(a.n, &a.row_ptr, &a.col, &a.val, order, 0.0)
}

/// [`permuted_lower`] of a square matrix given by its arrays, of either scalar (ADR 0509 D1), or of the indices of the
/// stored entries (the value map of ADR 0566 D1): values are copied, `zero` where nothing is stored.
fn permuted_lower_parts<T: Copy>(
    n: usize,
    row_ptr: &[usize],
    col: &[usize],
    values: &[T],
    order: &[usize],
    zero: T,
) -> Permuted<T> {
    let inv = inverse_permutation(order);
    let mut count = vec![0usize; n + 1];
    let mut diag = vec![zero; n];
    let take = |r: usize, k: usize| -> Option<(usize, usize)> {
        let c = col[k];
        let (i, j) = (inv[r], inv[c]);
        if j < i {
            Some((i, j))
        } else if j > i && !stored(row_ptr, col, c, r) {
            Some((j, i))
        } else {
            None
        }
    };
    for r in 0..n {
        for k in row_ptr[r]..row_ptr[r + 1] {
            if col[k] == r {
                diag[inv[r]] = values[k];
            } else if let Some((i, _)) = take(r, k) {
                count[i + 1] += 1;
            }
        }
    }
    for i in 0..n {
        count[i + 1] += count[i];
    }
    let ptr = count.clone();
    let mut fill = count;
    let mut idx = vec![0usize; ptr[n]];
    let mut val = vec![zero; ptr[n]];
    for r in 0..n {
        for k in row_ptr[r]..row_ptr[r + 1] {
            if col[k] == r {
                continue;
            }
            if let Some((i, j)) = take(r, k) {
                idx[fill[i]] = j;
                val[fill[i]] = values[k];
                fill[i] += 1;
            }
        }
    }
    for i in 0..n {
        let (s, e) = (ptr[i], ptr[i + 1]);
        let mut pairs: Vec<(usize, T)> = idx[s..e].iter().copied().zip(val[s..e].iter().copied()).collect();
        pairs.sort_unstable_by_key(|&(j, _)| j);
        for (q, (j, v)) in pairs.into_iter().enumerate() {
            idx[s + q] = j;
            val[s + q] = v;
        }
    }
    Permuted { ptr, idx, val, diag }
}

/// The elimination tree and the column counts of `L` (strict lower) of the permuted matrix, by the row subtrees.
fn symbolic<T>(c: &Permuted<T>) -> (Vec<usize>, Vec<usize>) {
    let n = c.diag.len();
    let mut parent = vec![NONE; n];
    let mut counts = vec![0usize; n];
    let mut flag = vec![NONE; n];
    for k in 0..n {
        flag[k] = k;
        for &j in &c.idx[c.ptr[k]..c.ptr[k + 1]] {
            let mut i = j;
            while flag[i] != k {
                if parent[i] == NONE {
                    parent[i] = k;
                }
                counts[i] += 1;
                flag[i] = k;
                i = parent[i];
            }
        }
    }
    (parent, counts)
}

fn order_of(a: &CsrMatrix, ordering: &SparseOrdering) -> Result<Vec<usize>, SkylineError> {
    Ok(match ordering {
        SparseOrdering::MinimumDegree => minimum_degree_order(a),
        SparseOrdering::Natural => (0..a.n).collect(),
        SparseOrdering::NestedDissection => nested_dissection_order(a),
        SparseOrdering::Given(o) => {
            check_permutation(o, a.n)?;
            o.clone()
        }
    })
}

/// The elimination tree of `P A P^T` (`order[i]` = original index at position `i`): `parent[j]` is the position of the
/// least `k > j` with `l_kj != 0`, `None` for a root (ADR 0447 D2). The pattern of both triangles is used.
///
/// # Panics
/// If `order` is not a permutation of `0..a.n` or `a` is not square.
pub fn elimination_tree(a: &CsrMatrix, order: &[usize]) -> Vec<Option<usize>> {
    assert_eq!(a.n, a.ncols, "square matrix");
    check_permutation(order, a.n).expect("a permutation");
    let (parent, _) = symbolic(&permuted_lower(a, order));
    parent.into_iter().map(|p| (p != NONE).then_some(p)).collect()
}

/// The number of entries of the strict lower factor `L` of `P A P^T` (ADR 0447 D2), from the pattern only.
///
/// # Panics
/// If `order` is not a permutation of `0..a.n` or `a` is not square.
pub fn factor_count(a: &CsrMatrix, order: &[usize]) -> usize {
    assert_eq!(a.n, a.ncols, "square matrix");
    check_permutation(order, a.n).expect("a permutation");
    symbolic(&permuted_lower(a, order)).1.iter().sum()
}

// -------------------------------------------------------------------------------------------------- numeric (D3)

/// Sparse `L D L^T` factor of a symmetric matrix after a fill-reducing ordering.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseLdlt {
    n: usize,
    order: Vec<usize>,
    parent: Vec<usize>,
    col_ptr: Vec<usize>,
    row_idx: Vec<usize>,
    values: Vec<f64>,
    d: Vec<f64>,
}

impl SparseLdlt {
    /// Factorise a symmetric positive definite matrix with the default options (approximate minimum degree, positive
    /// pivots, symmetry tolerance 1e-12).
    pub fn factor(a: &CsrMatrix) -> Result<SparseLdlt, SkylineError> {
        Self::factor_with(a, &SparseOptions::default())
    }

    /// Factorise `a` with the given options. The matrix is validated first (square, finite, symmetric within the
    /// tolerance; the envelope solver's refusals); the lower triangle is used, a missing lower entry taken from the upper.
    pub fn factor_with(a: &CsrMatrix, opts: &SparseOptions) -> Result<SparseLdlt, SkylineError> {
        validate(a, opts.symmetry_tolerance)?;
        let n = a.n;
        let order = order_of(a, &opts.ordering)?;
        let c = permuted_lower(a, &order);
        let (parent, counts) = symbolic(&c);
        let mut col_ptr = vec![0usize; n + 1];
        for j in 0..n {
            col_ptr[j + 1] = col_ptr[j] + counts[j];
        }
        let nnz = col_ptr[n];
        let mut row_idx = vec![0usize; nnz];
        let mut values = vec![0.0; nnz];
        let mut fill = vec![0usize; n];
        let mut d = vec![0.0; n];
        let mut y = vec![0.0; n];
        let mut flag = vec![NONE; n];
        let mut pattern = vec![0usize; n];
        for k in 0..n {
            point();
            // the row subtree of k in topological order: pattern[top..n]
            let mut top = n;
            flag[k] = k;
            let (s, e) = (c.ptr[k], c.ptr[k + 1]);
            for q in s..e {
                let mut i = c.idx[q];
                y[i] += c.val[q];
                let mut len = 0;
                while flag[i] != k {
                    pattern[len] = i;
                    len += 1;
                    flag[i] = k;
                    i = parent[i];
                }
                while len > 0 {
                    top -= 1;
                    len -= 1;
                    pattern[top] = pattern[len];
                }
            }
            let a_kk = c.diag[k];
            let mut dk = a_kk;
            let mut sabs = 0.0;
            let width = n - top;
            for t in top..n {
                let i = pattern[t];
                let yi = y[i];
                y[i] = 0.0;
                let (p0, p1) = (col_ptr[i], col_ptr[i] + fill[i]);
                for p in p0..p1 {
                    y[row_idx[p]] -= values[p] * yi;
                }
                let l = yi / d[i];
                let prod = l * yi;
                dk -= prod;
                sabs += prod.abs();
                row_idx[p1] = k;
                values[p1] = l;
                fill[i] += 1;
            }
            let theta = (width as f64 + 1.0) * f64::EPSILON * (a_kk.abs() + sabs);
            let refused = match opts.pivots {
                PivotRule::Positive => dk <= theta,
                PivotRule::NonZero => dk.abs() <= theta,
            };
            if refused || !dk.is_finite() {
                return Err(SkylineError::Pivot {
                    row: order[k],
                    position: k,
                    pivot: dk,
                    threshold: theta,
                });
            }
            d[k] = dk;
        }
        Ok(SparseLdlt {
            n,
            order,
            parent,
            col_ptr,
            row_idx,
            values,
            d,
        })
    }

    /// Dimension.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Elimination order: `order()[i]` = original index at position `i`.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Pivots `d_i` in elimination order.
    pub fn pivots(&self) -> &[f64] {
        &self.d
    }

    /// The elimination tree: the parent position of each position (`None` for a root).
    pub fn parent(&self) -> Vec<Option<usize>> {
        self.parent.iter().map(|&p| (p != NONE).then_some(p)).collect()
    }

    /// Entries of the strict lower factor `L` (`nnz(L)`).
    pub fn factor_entries(&self) -> usize {
        self.values.len()
    }

    /// Column `j` of `L` (positions in elimination order, increasing): its row positions and values.
    pub fn column(&self, j: usize) -> (&[usize], &[f64]) {
        let (s, e) = (self.col_ptr[j], self.col_ptr[j + 1]);
        (&self.row_idx[s..e], &self.values[s..e])
    }

    /// Counts of negative and positive pivots (by Sylvester's law of inertia, of eigenvalues when the factorisation is
    /// exact).
    pub fn inertia(&self) -> (usize, usize) {
        let neg = self.d.iter().filter(|&&v| v < 0.0).count();
        (neg, self.n - neg)
    }

    /// Bytes of the factor's arrays, 8 each: values and row indices of `L`, column pointers, `D`, order and parent.
    pub fn storage_bytes(&self) -> usize {
        8 * (2 * self.values.len() + (self.n + 1) + 3 * self.n)
    }

    /// Solve `A x = b`.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let mut x = vec![0.0; self.n];
        self.solve_into(b, &mut x);
        x
    }

    /// Solve `A x = b` for each right-hand side.
    pub fn solve_many(&self, bs: &[Vec<f64>]) -> Vec<Vec<f64>> {
        bs.iter().map(|b| self.solve(b)).collect()
    }

    /// Solve `A x = b` into `x`.
    pub fn solve_into(&self, b: &[f64], x: &mut [f64]) {
        assert_eq!(b.len(), self.n, "right-hand side length");
        assert_eq!(x.len(), self.n, "solution length");
        let mut z: Vec<f64> = self.order.iter().map(|&o| b[o]).collect();
        point();
        for j in 0..self.n {
            let zj = z[j];
            for p in self.col_ptr[j]..self.col_ptr[j + 1] {
                z[self.row_idx[p]] -= self.values[p] * zj;
            }
        }
        for (zj, dj) in z.iter_mut().zip(&self.d) {
            *zj /= dj;
        }
        for j in (0..self.n).rev() {
            let mut s = z[j];
            for p in self.col_ptr[j]..self.col_ptr[j + 1] {
                s -= self.values[p] * z[self.row_idx[p]];
            }
            z[j] = s;
        }
        for (i, &o) in self.order.iter().enumerate() {
            x[o] = z[i];
        }
    }
}

// ------------------------------------------------------------------------------------- nested dissection (ADR 0503 D1)

/// Parts of at most this many vertices are leaves of the nested dissections, ordered by minimum degree (ADR 0503 D1).
pub const ND_LEAF: usize = 16;

/// How a part is split (ADR 0503 D1 or D1b).
enum Splitter<'a> {
    Levels,
    Points(&'a [[f64; 3]]),
}

/// A part split into `(P1, P2, separator)`, each sorted.
type Split = (Vec<usize>, Vec<usize>, Vec<usize>);

/// The work of a nested dissection: the adjacency, the positions and the markers.
struct Dissection<'a> {
    adj: Vec<Vec<usize>>,
    splitter: Splitter<'a>,
    pos: Vec<usize>,
    in_set: Vec<u64>,
    set_gen: u64,
    seen: Vec<u64>,
    seen_gen: u64,
    side: Vec<bool>,
}

impl Dissection<'_> {
    /// Mark the vertices of `set` as the current part.
    fn enter(&mut self, set: &[usize]) {
        self.set_gen += 1;
        for &v in set {
            self.in_set[v] = self.set_gen;
        }
    }

    /// Breadth-first search inside the current part from `root`: the vertices in visit order with their levels.
    fn bfs(&mut self, root: usize) -> Vec<(usize, usize)> {
        self.seen_gen += 1;
        let g = self.seen_gen;
        self.seen[root] = g;
        let mut out = vec![(root, 0usize)];
        let mut head = 0;
        while head < out.len() {
            let (u, l) = out[head];
            head += 1;
            for &w in &self.adj[u] {
                if self.in_set[w] == self.set_gen && self.seen[w] != g {
                    self.seen[w] = g;
                    out.push((w, l + 1));
                }
            }
        }
        out
    }

    /// Give the vertices of `set` (sorted) the positions `start..` in the order of minimum degree on the induced pattern.
    fn leaf(&mut self, set: &[usize], start: usize) {
        let m = set.len();
        let mut t = Vec::with_capacity(m);
        for (i, &v) in set.iter().enumerate() {
            t.push((i, i, 1.0));
            for &w in &self.adj[v] {
                if let Ok(j) = set.binary_search(&w) {
                    t.push((i, j, 1.0));
                }
            }
        }
        let local = minimum_degree_order(&CsrMatrix::from_triplets(m, t));
        for (q, &i) in local.iter().enumerate() {
            self.pos[set[i]] = start + q;
        }
    }

    /// D1 steps 3 and 4: the least-ratio level of a level structure rooted at a pseudo-peripheral vertex; `None` for a leaf.
    fn split_levels(&mut self, set: &[usize]) -> Option<Split> {
        let ecc = |l: &[(usize, usize)]| l.last().map_or(0, |&(_, h)| h);
        let mut levels = self.bfs(set[0]);
        loop {
            let h = ecc(&levels);
            let next = levels
                .iter()
                .filter(|&&(_, l)| l == h)
                .map(|&(v, _)| v)
                .min()
                .expect("a last level");
            let cand = self.bfs(next);
            if ecc(&cand) > h {
                levels = cand;
            } else {
                break;
            }
        }
        let h = ecc(&levels);
        if h < 2 {
            return None;
        }
        let mut cnt = vec![0u128; h + 1];
        for &(_, l) in &levels {
            cnt[l] += 1;
        }
        let total = set.len() as u128;
        // (|L_l|, below, above, l) of least |L_l| / (below above); ties: least |below - above|, then least l
        let mut best: Option<(u128, u128, u128, usize)> = None;
        let mut below = cnt[0];
        for l in 1..h {
            let above = total - below - cnt[l];
            let better = match best {
                None => true,
                Some((bs, bb, ba, _)) => {
                    let (lhs, rhs) = (cnt[l] * bb * ba, bs * below * above);
                    lhs < rhs || (lhs == rhs && below.abs_diff(above) < bb.abs_diff(ba))
                }
            };
            if better {
                best = Some((cnt[l], below, above, l));
            }
            below += cnt[l];
        }
        let (_, _, _, l) = best.expect("an interior level");
        levels.sort_unstable_by_key(|&(v, _)| v);
        let pick = |keep: &dyn Fn(usize) -> bool| -> Vec<usize> {
            levels.iter().filter(|&&(_, x)| keep(x)).map(|&(v, _)| v).collect()
        };
        Some((pick(&|x| x < l), pick(&|x| x > l), pick(&|x| x == l)))
    }

    /// D1b: the median plane of the axis of largest extent, the smaller one-sided boundary as the separator; `None` for a
    /// leaf.
    fn split_points(&mut self, set: &[usize], p: &[[f64; 3]]) -> Option<Split> {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for &v in set {
            for d in 0..3 {
                lo[d] = lo[d].min(p[v][d]);
                hi[d] = hi[d].max(p[v][d]);
            }
        }
        let mut axis = 0;
        for d in 1..3 {
            if hi[d] - lo[d] > hi[axis] - lo[axis] {
                axis = d;
            }
        }
        let key = |v: usize| p[v][axis];
        let mut sorted = set.to_vec();
        sorted.sort_unstable_by(|&a, &b| key(a).total_cmp(&key(b)).then(a.cmp(&b)));
        let v = key(sorted[set.len() / 2]);
        let mut in_a: Vec<bool> = set.iter().map(|&x| key(x) < v).collect();
        if !in_a.iter().any(|&b| b) {
            in_a = set.iter().map(|&x| key(x) <= v).collect();
        }
        if in_a.iter().all(|&b| b) {
            return None;
        }
        for (&x, &a) in set.iter().zip(&in_a) {
            self.side[x] = a;
        }
        let g = self.set_gen;
        let touches = |x: usize, want: bool, s: &Self| s.adj[x].iter().any(|&w| s.in_set[w] == g && s.side[w] == want);
        let mut on_sep_a = vec![false; set.len()];
        let mut on_sep_b = vec![false; set.len()];
        let (mut na, mut nb) = (0usize, 0usize);
        for (q, (&x, &a)) in set.iter().zip(&in_a).enumerate() {
            if a && touches(x, false, self) {
                on_sep_a[q] = true;
                na += 1;
            } else if !a && touches(x, true, self) {
                on_sep_b[q] = true;
                nb += 1;
            }
        }
        let on_sep = if na < nb { on_sep_a } else { on_sep_b };
        let (mut p1, mut p2, mut sep) = (Vec::new(), Vec::new(), Vec::new());
        for (q, (&x, &a)) in set.iter().zip(&in_a).enumerate() {
            if on_sep[q] {
                sep.push(x);
            } else if a {
                p1.push(x);
            } else {
                p2.push(x);
            }
        }
        Some((p1, p2, sep))
    }

    /// The work list of D1 step 5.
    fn run(mut self) -> Vec<usize> {
        let n = self.pos.len();
        let mut tasks: Vec<(Vec<usize>, usize)> = vec![((0..n).collect(), n)];
        while let Some((set, end)) = tasks.pop() {
            point();
            let start = end - set.len();
            if set.is_empty() {
                continue;
            }
            if set.len() <= ND_LEAF {
                self.leaf(&set, start);
                continue;
            }
            self.enter(&set);
            let reached = self.bfs(set[0]);
            if reached.len() < set.len() {
                let mut p1: Vec<usize> = reached.iter().map(|&(v, _)| v).collect();
                p1.sort_unstable();
                let g = self.seen_gen;
                let p2: Vec<usize> = set.iter().copied().filter(|&v| self.seen[v] != g).collect();
                let e1 = start + p1.len();
                tasks.push((p1, e1));
                tasks.push((p2, end));
                continue;
            }
            let split = match self.splitter {
                Splitter::Levels => self.split_levels(&set),
                Splitter::Points(p) => self.split_points(&set, p),
            };
            match split {
                None => self.leaf(&set, start),
                Some((p1, p2, sep)) => {
                    let s0 = end - sep.len();
                    for (q, &v) in sep.iter().enumerate() {
                        self.pos[v] = s0 + q;
                    }
                    let e1 = start + p1.len();
                    tasks.push((p1, e1));
                    tasks.push((p2, s0));
                }
            }
        }
        let mut order = vec![0usize; n];
        for (v, &p) in self.pos.iter().enumerate() {
            order[p] = v;
        }
        order
    }
}

fn dissect(a: &CsrMatrix, splitter: Splitter<'_>) -> Vec<usize> {
    let n = a.n;
    Dissection {
        adj: adjacency(a),
        splitter,
        pos: vec![0; n],
        in_set: vec![0; n],
        set_gen: 0,
        seen: vec![0; n],
        seen_gen: 0,
        side: vec![false; n],
    }
    .run()
}

/// Nested dissection of the pattern of the square matrix `a` (both triangles are read) by level structures: each part is
/// split by the level of least `|L_l| / (|below| |above|)` of a level structure rooted at a pseudo-peripheral vertex, the
/// separator numbered last; parts of at most [`ND_LEAF`] vertices are ordered by minimum degree (ADR 0503 D1). `order[i]` =
/// original index eliminated at position `i`.
pub fn nested_dissection_order(a: &CsrMatrix) -> Vec<usize> {
    dissect(a, Splitter::Levels)
}

/// Nested dissection of the pattern of `a` by the coordinates `points[i]` of each unknown: each part is split at the median
/// of its axis of largest extent, the smaller one-sided boundary is the separator (ADR 0503 D1b).
///
/// # Panics
/// If `points.len() != a.n` or a coordinate is not finite.
pub fn nested_dissection_order_with_points(a: &CsrMatrix, points: &[[f64; 3]]) -> Vec<usize> {
    assert_eq!(points.len(), a.n, "one point per unknown");
    assert!(points.iter().flatten().all(|x| x.is_finite()), "finite points");
    dissect(a, Splitter::Points(points))
}

// --------------------------------------------------------------------------------- supernodal (ADR 0503 D2, D3)

/// Panel width of the supernodal partial factorisation (ADR 0503 D3).
const NB: usize = 32;

/// The later-column update of a panel is split over the rayon pool from this many multiply-adds (ADR 0503 D3).
const SPLIT_WORK: usize = 1 << 20;

/// The scalar of the supernodal kernel (ADR 0509 D1): `f64` or [`C64`] (complex symmetric, no conjugation).
trait FrontScalar:
    Copy
    + Send
    + Sync
    + PartialEq
    + std::fmt::Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + AddAssign
    + SubAssign
    + DivAssign
{
    /// Zero.
    const ZERO: Self;
}

impl FrontScalar for f64 {
    const ZERO: f64 = 0.0;
}

impl FrontScalar for C64 {
    const ZERO: C64 = C64::ZERO;
}

/// Offset of column `c` in a front of order `m` packed by lower columns.
fn off(c: usize, m: usize) -> usize {
    c * (2 * m - c + 1) / 2
}

/// The dot product with the fixed summation order of ADR 0503 D3: four partial sums, `(s0 + s1) + (s2 + s3)`, the rest in
/// order.
fn dot4<T: FrontScalar>(a: &[T], b: &[T]) -> T {
    let n4 = a.len() / 4 * 4;
    let mut s = [T::ZERO; 4];
    for (x, y) in a[..n4].chunks_exact(4).zip(b[..n4].chunks_exact(4)) {
        s[0] += x[0] * y[0];
        s[1] += x[1] * y[1];
        s[2] += x[2] * y[2];
        s[3] += x[3] * y[3];
    }
    let mut t = (s[0] + s[1]) + (s[2] + s[3]);
    for q in n4..a.len() {
        t += a[q] * b[q];
    }
    t
}

/// The elimination tree, the column counts and the row counts of `L` of the permuted matrix (ADR 0503 D2).
fn symbolic_rows<T>(c: &Permuted<T>) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let n = c.diag.len();
    let mut parent = vec![NONE; n];
    let mut counts = vec![0usize; n];
    let mut rows = vec![0usize; n];
    let mut flag = vec![NONE; n];
    for k in 0..n {
        flag[k] = k;
        for &j in &c.idx[c.ptr[k]..c.ptr[k + 1]] {
            let mut i = j;
            while flag[i] != k {
                if parent[i] == NONE {
                    parent[i] = k;
                }
                counts[i] += 1;
                rows[k] += 1;
                flag[i] = k;
                i = parent[i];
            }
        }
    }
    (parent, counts, rows)
}

/// The trapezoids of the supernodes one after the other in one piece of memory (F-1680, ADR 1764): the system gives that
/// back when the factor goes, which it does not do with the many small pieces of its supernodes.
#[derive(Debug, Clone, PartialEq)]
struct Trapezoids<T> {
    all: Vec<T>,
    /// Where each begins, and the end of the last.
    start: Vec<usize>,
}

impl<T: Copy> Trapezoids<T> {
    /// Without a number yet, with room for `entries`.
    fn with_room(entries: usize) -> Trapezoids<T> {
        Trapezoids {
            all: Vec::with_capacity(entries),
            start: vec![0],
        }
    }

    fn push(&mut self, one: &[T]) {
        self.all.extend_from_slice(one);
        self.start.push(self.all.len());
    }
}

impl<T> std::ops::Index<usize> for Trapezoids<T> {
    type Output = [T];
    fn index(&self, s: usize) -> &[T] {
        &self.all[self.start[s]..self.start[s + 1]]
    }
}

/// The supernodes, fronts and values of a supernodal factor of either scalar (ADR 0503 D2, D3; ADR 0509 D1).
#[derive(Debug, Clone, PartialEq)]
struct Supernodal<T> {
    /// First column of each supernode, and `n` at the end.
    sn_ptr: Vec<usize>,
    /// The supernode of each column.
    col_sn: Vec<usize>,
    /// The rows of each supernode's front: its columns, then the rows below them.
    rows: Vec<Vec<usize>>,
    /// The packed lower trapezoid of each supernode (the first `n_s` columns of its front; the diagonal slot holds `d`).
    values: Trapezoids<T>,
    d: Vec<T>,
    max_front: usize,
    split_fronts: usize,
    peak_front_bytes: usize,
}

/// The column structure of the strict lower triangle of `C`, rows increasing.
struct Columns<T> {
    ptr: Vec<usize>,
    idx: Vec<usize>,
    val: Vec<T>,
}

fn columns_of<T: Copy>(c: &Permuted<T>, zero: T) -> Columns<T> {
    let n = c.diag.len();
    let mut ptr = vec![0usize; n + 1];
    for &j in &c.idx {
        ptr[j + 1] += 1;
    }
    for j in 0..n {
        ptr[j + 1] += ptr[j];
    }
    let mut fill = ptr.clone();
    let mut idx = vec![0usize; c.idx.len()];
    let mut val = vec![zero; c.idx.len()];
    for k in 0..n {
        for q in c.ptr[k]..c.ptr[k + 1] {
            let j = c.idx[q];
            idx[fill[j]] = k;
            val[fill[j]] = c.val[q];
            fill[j] += 1;
        }
    }
    Columns { ptr, idx, val }
}

/// A refused pivot: its elimination position, the pivot, the threshold and the scale of the test.
type Refusal<T> = (usize, T, f64, f64);

/// The partial factorisation of a front's first `ns` columns in panels (ADR 0503 D3 step 2): the pivots go to `d[f..]`;
/// `test(a_kk, d_k, w_k)` returns the threshold and the scale when it refuses the pivot, and the refusal is returned with
/// the front position of the pivot. Returns whether a panel's later-column update was split over the pool.
#[allow(clippy::too_many_arguments)]
fn partial_factor<T: FrontScalar, P: Fn(T, T, usize) -> Option<(f64, f64)>>(
    front: &mut [T],
    m: usize,
    ns: usize,
    f: usize,
    diag: &[T],
    wrow: &[usize],
    test: &P,
    d: &mut [T],
) -> Result<bool, Refusal<T>> {
    let mut split = false;
    let mut wtmp = vec![T::ZERO; m];
    let mut p0 = 0;
    while p0 < ns {
        point();
        let p1 = (p0 + NB).min(ns);
        let nb = p1 - p0;
        let tail = m - p1;
        let mut lp = vec![T::ZERO; tail * nb];
        let mut wp = vec![T::ZERO; tail * nb];
        for k in p0..p1 {
            let ok = off(k, m);
            let dk = front[ok];
            let g = f + k;
            if let Some((threshold, scale)) = test(diag[g], dk, wrow[g]) {
                return Err((k, dk, threshold, scale));
            }
            d[g] = dk;
            for t in 1..m - k {
                let w = front[ok + t];
                wtmp[t] = w;
                front[ok + t] = w / dk;
            }
            for i in p1..m {
                lp[(i - p1) * nb + (k - p0)] = front[ok + (i - k)];
                wp[(i - p1) * nb + (k - p0)] = wtmp[i - k];
            }
            for j in k + 1..p1 {
                let wjk = wtmp[j - k];
                let oj = off(j, m);
                let (left, right) = front.split_at_mut(oj);
                let colk = &left[ok + (j - k)..ok + (m - k)];
                for (x, &lik) in right[..m - j].iter_mut().zip(colk) {
                    *x -= lik * wjk;
                }
            }
        }
        if tail > 0 {
            let mut cols: Vec<(usize, &mut [T])> = Vec::with_capacity(tail);
            let mut rest = &mut front[off(p1, m)..];
            for j in p1..m {
                let (col, more) = rest.split_at_mut(m - j);
                cols.push((j, col));
                rest = more;
            }
            let update = |(j, col): (usize, &mut [T])| {
                let wj = &wp[(j - p1) * nb..(j - p1 + 1) * nb];
                for (t, x) in col.iter_mut().enumerate() {
                    let i = j + t;
                    *x -= dot4(&lp[(i - p1) * nb..(i - p1 + 1) * nb], wj);
                }
            };
            if tail * (tail + 1) / 2 * nb >= SPLIT_WORK {
                use rayon::prelude::*;
                split = true;
                cols.into_par_iter().for_each(update);
            } else {
                cols.into_iter().for_each(update);
            }
        }
        p0 = p1;
    }
    Ok(split)
}

/// The largest front of the trial of [`FrontWork::seconds`], 256 MB.
const TRIAL_FRONT: usize = 8000;

/// Multiply-adds of the first `ns` columns of a front of order `m`, `c^2/2` for a column of `c` entries below the diagonal.
fn panel_work(m: usize, ns: usize) -> f64 {
    (0..ns).map(|q| 0.5 * ((m - 1 - q) as f64).powi(2)).sum()
}

/// What the numeric phase of [`SupernodalLdlt`] has to do (F-1632, ADR 1713 amendment 4). A front is set up from its children
/// once, and each panel of it changes every later entry, whether the panel has one column or [`NB`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrontWork {
    /// The orders of the fronts in which 1/6, 1/2 and 5/6 of the multiply-adds are reached, from small to large.
    pub orders: [usize; 3],
    /// Entries of all fronts.
    pub entries: f64,
    /// Entries changed by all panels.
    pub updates: f64,
    /// The same, each times the columns of its panel.
    pub products: f64,
}

impl FrontWork {
    /// That of `fronts`: the order and the count of eliminated columns of each.
    fn of(mut fronts: Vec<(usize, usize)>) -> FrontWork {
        fronts.sort_unstable();
        let operations: f64 = fronts.iter().map(|&(m, ns)| panel_work(m, ns)).sum();
        let order = |sixths: f64| {
            let mut left = sixths / 6.0 * operations;
            let at = fronts.iter().find(|&&(m, ns)| {
                left -= panel_work(m, ns);
                left <= 0.0
            });
            at.or(fronts.last()).map_or(1, |f| f.0)
        };
        let mut w = FrontWork {
            orders: [order(1.0), order(3.0), order(5.0)],
            entries: 0.0,
            updates: 0.0,
            products: 0.0,
        };
        for (m, ns) in fronts {
            w.entries += off(m, m) as f64;
            for p0 in (0..ns).step_by(NB) {
                let nb = (ns - p0).min(NB);
                let update = (off(m, m) - off(p0 + nb, m)) as f64;
                w.updates += update;
                w.products += update * nb as f64;
            }
        }
        w
    }

    /// The time of the numeric phase on this machine now, s, about, from a trial of about `trial` seconds: the set-up of the
    /// middle one of `orders`, and panels of two columns and full panels in each.
    pub fn seconds(&self, trial: f64) -> f64 {
        let orders = self.orders.map(|m| m.clamp(1, TRIAL_FRONT));
        let each = trial / 7.0;
        let m = orders[1];
        let (child, local): (Vec<f64>, Vec<usize>) = (vec![1.0; off(m - 1, m - 1)], (1..m).collect());
        let set_up = repeated(each, || {
            let t0 = std::time::Instant::now();
            let mut front = vec![0.0; off(m, m)];
            extend_add(&mut front, m, &child, &local);
            let rest = front.split_off(off(1, m));
            front.shrink_to_fit();
            let took = t0.elapsed().as_secs_f64();
            std::hint::black_box((front, rest));
            took
        });
        let kernel = orders.map(|m| {
            let (thin, full) = (panel_seconds(m, 2, each), panel_seconds(m, NB, each));
            let column = (full - thin).max(0.0) / (NB - 2) as f64;
            self.updates * (thin - 2.0 * column).max(0.0) + self.products * column
        });
        self.entries * set_up / off(m, m) as f64 + kernel.iter().sum::<f64>() / 3.0
    }
}

/// The time of a panel of `nb` columns in a front of order `m`, s for each entry that it changes.
fn panel_seconds(m: usize, nb: usize, trial: f64) -> f64 {
    let (nb, big) = (nb.min(m), 1e3 * m as f64);
    let (diag, width, mut d) = (vec![big; nb], vec![0; nb], vec![0.0; nb]);
    let mut front = vec![1.0; off(m, m)];
    (0..m).for_each(|c| front[off(c, m)] = big);
    let took = repeated(trial, || {
        front[..off(nb, m)].fill(1.0);
        (0..nb).for_each(|c| front[off(c, m)] = big);
        let t0 = std::time::Instant::now();
        let made = partial_factor(&mut front, m, nb, 0, &diag, &width, &|_, _, _| None, &mut d);
        debug_assert!(made.is_ok());
        t0.elapsed().as_secs_f64()
    });
    took / (off(m, m) - off(nb, m)).max(1) as f64
}

/// The middle one of the times that `run` gives, called at least three times and until they fill `seconds`.
fn repeated(seconds: f64, mut run: impl FnMut() -> f64) -> f64 {
    let mut took = Vec::new();
    while took.len() < 3 || took.iter().sum::<f64>() < seconds {
        took.push(run().max(1e-9));
    }
    took.sort_unstable_by(f64::total_cmp);
    took[took.len() / 2]
}

/// Adds the packed lower triangle `child` to that of `front`, of order `m`: its row `t` is the row `local[t]` there.
fn extend_add<T: FrontScalar>(front: &mut [T], m: usize, child: &[T], local: &[usize]) {
    let mc = local.len();
    for tc in 0..mc {
        let oc = off(tc, mc);
        let lt = local[tc];
        let ol = off(lt, m);
        for u in tc..mc {
            front[ol + (local[u] - lt)] += child[oc + (u - tc)];
        }
    }
}

/// The symbolic phase of the supernodal factor (ADR 0503 D2), from the pattern of the permuted matrix only (ADR 0566 D1):
/// the row counts, the column structure of the strict lower triangle, the fundamental supernodes, their children and the
/// rows of each front.
#[derive(Debug, Clone, PartialEq)]
struct Symbolic {
    wrow: Vec<usize>,
    cols_ptr: Vec<usize>,
    cols_idx: Vec<usize>,
    sn_ptr: Vec<usize>,
    col_sn: Vec<usize>,
    children: Vec<Vec<usize>>,
    rows: Vec<Vec<usize>>,
}

impl Symbolic {
    /// The order and the count of eliminated columns of every front before the column `stop`.
    fn fronts(&self, stop: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        let sizes = self
            .sn_ptr
            .windows(2)
            .take_while(move |w| w[0] < stop)
            .map(|w| w[1] - w[0]);
        self.rows.iter().map(Vec::len).zip(sizes)
    }

    /// The entries of the trapezoids of the fronts before the column `stop`.
    fn trapezoids(&self, stop: usize) -> usize {
        self.fronts(stop).map(|(m, ns)| off(ns, m)).sum()
    }

    /// The most entries of pending updates at once, and those of the largest front, before the column `stop`.
    fn waiting_and_front(&self, stop: usize) -> (usize, usize) {
        let sizes: Vec<(usize, usize)> = self.fronts(stop).collect();
        let update = |s: usize| off(sizes[s].0, sizes[s].0) - off(sizes[s].1, sizes[s].0);
        let (mut live, mut most) = (0, 0);
        for s in 0..sizes.len() {
            live -= self.children[s].iter().map(|&c| update(c)).sum::<usize>();
            let parent = self.rows[s].get(sizes[s].1);
            if parent.is_some_and(|&r| r < stop) {
                live += update(s);
                most = most.max(live);
            }
        }
        (most, sizes.iter().map(|&(m, _)| off(m, m)).max().unwrap_or(0))
    }

    /// The most entries of fronts and pending updates at once, when the elimination ends before the column `stop`.
    fn peak_front(&self, stop: usize) -> usize {
        let update = |m: usize, ns: usize| off(m, m) - off(ns, m);
        let sizes: Vec<(usize, usize)> = self.fronts(stop).collect();
        let (mut live, mut peak) = (0, 0);
        for (s, &(m, ns)) in sizes.iter().enumerate() {
            live += off(m, m);
            peak = peak.max(live);
            for &c in &self.children[s] {
                live -= update(sizes[c].0, sizes[c].1);
            }
            live -= off(ns, m);
            // an update of the unknowns from `stop` on does not wait
            if self.rows[s].get(ns).is_some_and(|&r| r >= stop) {
                live -= update(m, ns);
            }
        }
        peak
    }

    /// Half the squares of the fronts' orders at each eliminated column.
    fn multiply_adds(&self) -> f64 {
        let of = |(s, r): (usize, &Vec<usize>)| -> f64 {
            let ns = (self.sn_ptr[s + 1] - self.sn_ptr[s]).min(r.len());
            (0..ns).map(|k| 0.5 * ((r.len() - k) as f64).powi(2)).sum()
        };
        self.rows.iter().enumerate().map(of).sum()
    }
}

/// The supernodal factorisation of the permuted matrix `c` (ADR 0503 D2, D3) with the pivot test `test`; a refusal carries
/// the elimination position of the refused pivot. The symbolic phase ([`analyse`]) then the numeric phase ([`numeric`]).
fn supernodal_factor<T: FrontScalar, P: Fn(T, T, usize) -> Option<(f64, f64)>>(
    c: Permuted<T>,
    test: &P,
) -> Result<Supernodal<T>, Refusal<T>> {
    let cols = columns_of(&c, T::ZERO);
    let sym = analyse(&c, cols.ptr, cols.idx, c.diag.len());
    let mut values = Trapezoids::with_room(sym.trapezoids(c.diag.len()));
    let Numeric {
        d,
        max_front,
        split_fronts,
        peak,
        ..
    } = numeric(&sym, &c.diag, &cols.val, test, None, &mut |t| values.push(t))?;
    let Symbolic {
        sn_ptr, col_sn, rows, ..
    } = sym;
    Ok(Supernodal {
        sn_ptr,
        col_sn,
        rows,
        values,
        d,
        max_front,
        split_fronts,
        peak_front_bytes: peak,
    })
}

/// The symbolic phase of ADR 0503 D2 on the permuted matrix `c` whose strict lower triangle has the column structure
/// `cols_ptr`, `cols_idx` ([`columns_of`]). No supernode goes over the column `stop`, and those from it on get no rows
/// (ADR 1724 D1); with `stop` = `n` that is the whole factor.
fn analyse<T>(c: &Permuted<T>, cols_ptr: Vec<usize>, cols_idx: Vec<usize>, stop: usize) -> Symbolic {
    let n = c.diag.len();
    let (parent, counts, wrow) = symbolic_rows(c);
    // fundamental supernodes (D2)
    let mut nchild = vec![0usize; n];
    for &p in &parent {
        if p != NONE {
            nchild[p] += 1;
        }
    }
    let mut sn_ptr = vec![0usize];
    for j in 0..n.saturating_sub(1) {
        let joins = parent[j] == j + 1 && counts[j] == counts[j + 1] + 1 && nchild[j + 1] == 1;
        if !joins || j + 1 == stop {
            sn_ptr.push(j + 1);
        }
    }
    if n > 0 {
        sn_ptr.push(n);
    }
    let nsn = sn_ptr.len() - 1;
    let mut col_sn = vec![0usize; n];
    for s in 0..nsn {
        col_sn[sn_ptr[s]..sn_ptr[s + 1]].fill(s);
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); nsn];
    for s in 0..nsn {
        let p = parent[sn_ptr[s + 1] - 1];
        if p != NONE {
            children[col_sn[p]].push(s);
        }
    }
    // the rows of each front
    let mut rows: Vec<Vec<usize>> = Vec::with_capacity(nsn);
    let mut mark = vec![NONE; n];
    for s in 0..nsn {
        let (f, l) = (sn_ptr[s], sn_ptr[s + 1]);
        if f >= stop {
            rows.push(Vec::new());
            continue;
        }
        let mut below = Vec::new();
        for j in f..l {
            for &i in &cols_idx[cols_ptr[j]..cols_ptr[j + 1]] {
                if i >= l && mark[i] != s {
                    mark[i] = s;
                    below.push(i);
                }
            }
        }
        for &ch in &children[s] {
            for &i in &rows[ch][sn_ptr[ch + 1] - sn_ptr[ch]..] {
                if i >= l && mark[i] != s {
                    mark[i] = s;
                    below.push(i);
                }
            }
        }
        below.sort_unstable();
        debug_assert_eq!(below.len(), counts[l - 1], "the rows below a supernode");
        let mut r: Vec<usize> = (f..l).collect();
        r.extend(below);
        rows.push(r);
    }
    drop(mark);
    Symbolic {
        wrow,
        cols_ptr,
        cols_idx,
        sn_ptr,
        col_sn,
        children,
        rows,
    }
}

/// A numeric factorisation without its trapezoids.
struct Numeric<T> {
    /// The pivots.
    d: Vec<T>,
    /// The order of the largest front.
    max_front: usize,
    split_fronts: usize,
    /// The most bytes of fronts and pending updates at once.
    peak: usize,
    /// Those of the pending updates alone.
    waiting: usize,
}

/// The numeric phase of ADR 0503 D3 on the symbolic phase `sym`, with the diagonal `diag` of the permuted matrix and the
/// values `colval` of its strict lower triangle in the column structure of `sym`. With `rest` (ADR 1724 D1) it stops before
/// the column `rest.0`, and what is left of the matrix there goes to the packed lower triangle `rest.1`. `keep` gets the
/// trapezoid of each supernode in turn.
fn numeric<T: FrontScalar, P: Fn(T, T, usize) -> Option<(f64, f64)>>(
    sym: &Symbolic,
    diag: &[T],
    colval: &[T],
    test: &P,
    mut rest: Option<(usize, &mut [T])>,
    keep: &mut dyn FnMut(&[T]),
) -> Result<Numeric<T>, Refusal<T>> {
    let n = diag.len();
    let stop = rest.as_ref().map_or(n, |r| r.0);
    let Symbolic {
        wrow,
        cols_ptr,
        cols_idx,
        sn_ptr,
        children,
        rows,
        ..
    } = sym;
    let nsn = sn_ptr.partition_point(|&f| f < stop).min(sn_ptr.len() - 1);
    // numeric (D3)
    let bytes = std::mem::size_of::<T>();
    let mut d = vec![T::ZERO; stop];
    let sizes = || (0..nsn).map(|s| (rows[s].len(), sn_ptr[s + 1] - sn_ptr[s]));
    // one front after the other in the same memory
    let mut front: Vec<T> = Vec::with_capacity(sizes().map(|(m, _)| off(m, m)).max().unwrap_or(0));
    let mut pending: Vec<Option<Vec<T>>> = vec![None; nsn];
    let (mut live, mut peak, mut max_front, mut split_fronts) = (0usize, 0usize, 0usize, 0usize);
    let mut waiting = 0;
    let mut local: Vec<usize> = Vec::new();
    for s in 0..nsn {
        let (f, l) = (sn_ptr[s], sn_ptr[s + 1]);
        point();
        let ns = l - f;
        let r = &rows[s];
        let m = r.len();
        max_front = max_front.max(m);
        front.clear();
        front.resize(off(m, m), T::ZERO);
        live += bytes * front.len();
        peak = peak.max(live);
        // 1. assembly: the entries of C, then the children's update matrices in increasing order
        for q in 0..ns {
            let j = f + q;
            let oq = off(q, m);
            front[oq] += diag[j];
            for p in cols_ptr[j]..cols_ptr[j + 1] {
                let g = cols_idx[p];
                let li = if g < l {
                    g - f
                } else {
                    ns + r[ns..].binary_search(&g).expect("a row of the front")
                };
                front[oq + (li - q)] += colval[p];
            }
        }
        for &ch in &children[s] {
            let upd = pending[ch].take().expect("a child's update");
            let rc = &rows[ch][sn_ptr[ch + 1] - sn_ptr[ch]..];
            local.clear();
            let mut t = ns;
            for &g in rc {
                if g < l {
                    local.push(g - f);
                } else {
                    while r[t] != g {
                        t += 1;
                    }
                    local.push(t);
                }
            }
            extend_add(&mut front, m, &upd, &local);
            live -= bytes * upd.len();
        }
        // 2. partial factorisation
        match partial_factor(&mut front, m, ns, f, diag, wrow, test, &mut d) {
            Ok(split) => split_fronts += usize::from(split),
            Err((k, pivot, threshold, scale)) => return Err((f + k, pivot, threshold, scale)),
        }
        // 3. hand-over: the trapezoid to the factor, the rest to the parent
        live -= bytes * front.len();
        let at = off(ns, m);
        if m > ns {
            let upd = &front[at..];
            match rest.as_mut().filter(|_| r[ns] >= stop) {
                Some((_, left)) => {
                    // the parent is not eliminated: every row of the update is one of the rest
                    let rc = &r[ns..];
                    for (tc, &c) in rc.iter().enumerate() {
                        let (oc, ol) = (off(tc, m - ns), off(c - stop, n - stop));
                        for (u, &g) in rc.iter().enumerate().skip(tc) {
                            left[ol + (g - c)] += upd[oc + (u - tc)];
                        }
                    }
                }
                None => {
                    live += std::mem::size_of_val(upd);
                    pending[s] = Some(upd.to_vec());
                    waiting = waiting.max(live);
                }
            }
        }
        keep(&front[..at]);
    }
    Ok(Numeric {
        d,
        max_front,
        split_fronts,
        peak,
        waiting,
    })
}

impl<T: FrontScalar> Supernodal<T> {
    fn factor_entries(&self) -> usize {
        // the places are there also when a file has the numbers
        self.values.start.last().copied().unwrap_or(0) - self.d.len()
    }

    fn supernodes(&self) -> usize {
        self.sn_ptr.len() - 1
    }

    fn column(&self, j: usize) -> (&[usize], &[T]) {
        let s = self.col_sn[j];
        let q = j - self.sn_ptr[s];
        let m = self.rows[s].len();
        let o = off(q, m);
        (&self.rows[s][q + 1..], &self.values[s][o + 1..o + (m - q)])
    }

    /// Solve `A x = b` into `x` with the elimination order `order` (ADR 0503 D3, solve).
    fn solve_into(&self, order: &[usize], b: &[T], x: &mut [T]) {
        let n = self.d.len();
        assert_eq!(b.len(), n, "right-hand side length");
        assert_eq!(x.len(), n, "solution length");
        let mut z: Vec<T> = order.iter().map(|&o| b[o]).collect();
        self.forward(&mut z);
        self.backward(&mut z);
        for (i, &o) in order.iter().enumerate() {
            x[o] = z[i];
        }
    }

    /// `z <- L^-1 z`, `z` in elimination order.
    fn forward(&self, z: &mut [T]) {
        point();
        for s in 0..self.supernodes() {
            let (rows, vals) = (&self.rows[s], &self.values[s]);
            let m = rows.len();
            for q in 0..self.sn_ptr[s + 1] - self.sn_ptr[s] {
                let zj = z[rows[q]];
                let o = off(q, m);
                for t in 1..m - q {
                    z[rows[q + t]] -= vals[o + t] * zj;
                }
            }
        }
    }

    /// `z <- L^-T D^-1 z`, `z` in elimination order.
    fn backward(&self, z: &mut [T]) {
        for (zj, dj) in z.iter_mut().zip(&self.d) {
            *zj /= *dj;
        }
        for s in (0..self.supernodes()).rev() {
            let (rows, vals) = (&self.rows[s], &self.values[s]);
            let m = rows.len();
            for q in (0..self.sn_ptr[s + 1] - self.sn_ptr[s]).rev() {
                let o = off(q, m);
                let mut acc = z[rows[q]];
                for t in 1..m - q {
                    acc -= vals[o + t] * z[rows[q + t]];
                }
                z[rows[q]] = acc;
            }
        }
    }
}

/// The nested dissection order and the symbolic phase of [`SupernodalLdlt`] for one pattern (ADR 0566 D1): made once by
/// [`SupernodalAnalysis::nested_dissection`] and used by [`SupernodalLdlt::factor_analysed`] for every matrix of that
/// pattern. The order and the symbolic phase read the pattern only, and the values are placed where
/// [`SupernodalLdlt::factor`] places them, so the factor's bits are those of [`SupernodalLdlt::factor`].
#[derive(Debug, Clone, PartialEq)]
pub struct SupernodalAnalysis {
    n: usize,
    ncols: usize,
    row_ptr: Vec<usize>,
    col: Vec<usize>,
    order: Vec<usize>,
    sym: Symbolic,
    /// For each elimination position, the index in `val` of its diagonal entry (`NONE`: not stored, the value 0).
    diag_src: Vec<usize>,
    /// For each entry of the column structure of `sym`, the index in `val` it is copied from.
    col_src: Vec<usize>,
}

impl SupernodalAnalysis {
    /// The analysis of the pattern of `a` with the nested dissection order by level structures ([`nested_dissection_order`],
    /// the order of [`SupernodalLdlt::factor`]). Refuses a matrix that is not square (`NotSquare`); the values are not read.
    pub fn nested_dissection(a: &CsrMatrix) -> Result<SupernodalAnalysis, SkylineError> {
        if a.ncols != a.n {
            return Err(SkylineError::NotSquare {
                rows: a.n,
                cols: a.ncols,
            });
        }
        Ok(SupernodalAnalysis::ordered(a, nested_dissection_order(a)))
    }

    /// The analysis of the pattern of `a` with the elimination order `order`: that of [`SupernodalLdlt::factor_with`] with
    /// this order given. Refuses a matrix that is not square and an order that is no permutation.
    pub fn with_order(a: &CsrMatrix, order: Vec<usize>) -> Result<SupernodalAnalysis, SkylineError> {
        if a.ncols != a.n {
            return Err(SkylineError::NotSquare {
                rows: a.n,
                cols: a.ncols,
            });
        }
        let order = order_of(a, &SparseOrdering::Given(order))?;
        Ok(SupernodalAnalysis::ordered(a, order))
    }

    fn ordered(a: &CsrMatrix, order: Vec<usize>) -> SupernodalAnalysis {
        let index: Vec<usize> = (0..a.col.len()).collect();
        let c = permuted_lower_parts(a.n, &a.row_ptr, &a.col, &index, &order, NONE);
        let cols = columns_of(&c, NONE);
        let sym = analyse(&c, cols.ptr, cols.idx, a.n);
        SupernodalAnalysis {
            n: a.n,
            ncols: a.ncols,
            row_ptr: a.row_ptr.clone(),
            col: a.col.clone(),
            order,
            sym,
            diag_src: c.diag,
            col_src: cols.val,
        }
    }

    /// Dimension.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Elimination order: `order()[i]` = original index at position `i`.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// The order and the count of eliminated columns of every front.
    fn fronts(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.sym.fronts(self.n)
    }

    /// Entries of the strict lower factor, before it is made ([`SupernodalLdlt::factor_entries`]).
    pub fn factor_entries(&self) -> usize {
        self.fronts().map(|(m, ns)| off(ns, m) - ns).sum()
    }

    /// Bytes of the factor's arrays ([`SupernodalLdlt::storage_bytes`]).
    pub fn storage_bytes(&self) -> usize {
        let arrays: usize = self.fronts().map(|(m, ns)| off(ns, m) + m).sum();
        8 * (arrays + self.sym.sn_ptr.len() + 2 * self.n)
    }

    /// The largest front order ([`SupernodalLdlt::max_front`]).
    pub fn max_front(&self) -> usize {
        self.fronts().map(|(m, _)| m).max().unwrap_or(0)
    }

    /// The most bytes of fronts and pending updates at once ([`SupernodalLdlt::peak_front_bytes`]), `bytes` a value.
    pub fn peak_front_bytes(&self, bytes: usize) -> usize {
        bytes * self.sym.peak_front(self.n)
    }

    /// Multiply-adds of the factorisation, `c^2/2` for a column of `c` entries below the diagonal.
    pub fn operations(&self) -> f64 {
        self.fronts().map(|(m, ns)| panel_work(m, ns)).sum()
    }

    /// What the numeric phase has to do, for a guess of its time.
    pub fn front_work(&self) -> FrontWork {
        FrontWork::of(self.fronts().collect())
    }

    /// Whether `a` has the analysed pattern: the same dimensions, row pointers and column indices.
    pub fn matches(&self, a: &CsrMatrix) -> bool {
        a.n == self.n && a.ncols == self.ncols && a.row_ptr == self.row_ptr && a.col == self.col
    }

    /// The multiply-adds of one numeric factorisation, about (ADR 1724 D4).
    pub fn multiply_adds(&self) -> f64 {
        self.sym.multiply_adds()
    }
}

/// Supernodal multifrontal `L D L^T` of a symmetric matrix after a fill-reducing ordering (ADR 0503 D2, D3).
#[derive(Debug, Clone, PartialEq)]
pub struct SupernodalLdlt {
    n: usize,
    order: Vec<usize>,
    f: Supernodal<f64>,
}

impl SupernodalLdlt {
    /// Factorise a symmetric positive definite matrix after nested dissection by level structures (positive pivots,
    /// symmetry tolerance 1e-12).
    pub fn factor(a: &CsrMatrix) -> Result<SupernodalLdlt, SkylineError> {
        Self::factor_with(
            a,
            &SparseOptions {
                ordering: SparseOrdering::NestedDissection,
                ..SparseOptions::default()
            },
        )
    }

    /// Factorise `a` with the given options: validated as [`SparseLdlt::factor_with`]; the lower triangle is used, a missing
    /// lower entry taken from the upper (ADR 0503 D2, D3).
    pub fn factor_with(a: &CsrMatrix, opts: &SparseOptions) -> Result<SupernodalLdlt, SkylineError> {
        validate(a, opts.symmetry_tolerance)?;
        let n = a.n;
        let order = order_of(a, &opts.ordering)?;
        let c = permuted_lower(a, &order);
        let pivots = opts.pivots;
        // the pivot test of ADR 0503 D3
        let test = |akk: f64, dk: f64, w: usize| -> Option<(f64, f64)> {
            let theta = (w as f64 + 1.0) * f64::EPSILON * (akk.abs() + (akk - dk).abs());
            let refused = match pivots {
                PivotRule::Positive => dk <= theta,
                PivotRule::NonZero => dk.abs() <= theta,
            };
            (refused || !dk.is_finite()).then_some((theta, 0.0))
        };
        match supernodal_factor(c, &test) {
            Ok(f) => Ok(SupernodalLdlt { n, order, f }),
            Err((k, pivot, threshold, _)) => Err(SkylineError::Pivot {
                row: order[k],
                position: k,
                pivot,
                threshold,
            }),
        }
    }

    /// [`SupernodalLdlt::factor`] of `a` with the order and the symbolic phase of `analysis` (ADR 0566 D1): `a` is validated
    /// as by [`SupernodalLdlt::factor`] (square, finite, symmetric within 1e-12), its values placed through the analysis'
    /// value map, and the numeric phase run with positive pivots. The result and every refusal are bit for bit those of
    /// [`SupernodalLdlt::factor`].
    ///
    /// # Panics
    /// If `analysis` is not of the pattern of `a` ([`SupernodalAnalysis::matches`]).
    pub fn factor_analysed(a: &CsrMatrix, analysis: &SupernodalAnalysis) -> Result<SupernodalLdlt, SkylineError> {
        validate(a, 1e-12)?;
        assert!(analysis.matches(a), "the analysis of another pattern");
        let diag: Vec<f64> = analysis
            .diag_src
            .iter()
            .map(|&k| if k == NONE { 0.0 } else { a.val[k] })
            .collect();
        let colval: Vec<f64> = analysis.col_src.iter().map(|&k| a.val[k]).collect();
        let test = |akk: f64, dk: f64, w: usize| -> Option<(f64, f64)> {
            let theta = (w as f64 + 1.0) * f64::EPSILON * (akk.abs() + (akk - dk).abs());
            (dk <= theta || !dk.is_finite()).then_some((theta, 0.0))
        };
        let order = &analysis.order;
        let mut values = Trapezoids::with_room(analysis.sym.trapezoids(a.n));
        match numeric(&analysis.sym, &diag, &colval, &test, None, &mut |t| values.push(t)) {
            Ok(Numeric {
                d,
                max_front,
                split_fronts,
                peak,
                ..
            }) => Ok(SupernodalLdlt {
                n: a.n,
                order: order.clone(),
                f: Supernodal {
                    sn_ptr: analysis.sym.sn_ptr.clone(),
                    col_sn: analysis.sym.col_sn.clone(),
                    rows: analysis.sym.rows.clone(),
                    values,
                    d,
                    max_front,
                    split_fronts,
                    peak_front_bytes: peak,
                },
            }),
            Err((k, pivot, threshold, _)) => Err(SkylineError::Pivot {
                row: order[k],
                position: k,
                pivot,
                threshold,
            }),
        }
    }

    /// Dimension.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Elimination order: `order()[i]` = original index at position `i`.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Pivots `d_i` in elimination order.
    pub fn pivots(&self) -> &[f64] {
        &self.f.d
    }

    /// Counts of negative and positive pivots.
    pub fn inertia(&self) -> (usize, usize) {
        let neg = self.f.d.iter().filter(|&&v| v < 0.0).count();
        (neg, self.n - neg)
    }

    /// Entries of the strict lower factor `L` (`nnz(L)`; no amalgamation, so equal to [`factor_count`]).
    pub fn factor_entries(&self) -> usize {
        self.f.factor_entries()
    }

    /// Number of supernodes.
    pub fn supernodes(&self) -> usize {
        self.f.supernodes()
    }

    /// The largest front order.
    pub fn max_front(&self) -> usize {
        self.f.max_front
    }

    /// Fronts of which a later-column update was split over the rayon pool.
    pub fn split_fronts(&self) -> usize {
        self.f.split_fronts
    }

    /// The most bytes of fronts and pending update matrices alive at once during the factorisation.
    pub fn peak_front_bytes(&self) -> usize {
        self.f.peak_front_bytes
    }

    /// Bytes of the factor's arrays, 8 each: values and row indices of the supernodes, supernode pointers, `D` and order.
    pub fn storage_bytes(&self) -> usize {
        let v = self.f.values.all.len();
        let r: usize = self.f.rows.iter().map(Vec::len).sum();
        8 * (v + r + self.f.sn_ptr.len() + 2 * self.n)
    }

    /// Column `j` of `L` (positions in elimination order, increasing): its row positions and values.
    pub fn column(&self, j: usize) -> (&[usize], &[f64]) {
        self.f.column(j)
    }

    /// Solve `A x = b`.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let mut x = vec![0.0; self.n];
        self.solve_into(b, &mut x);
        x
    }

    /// Solve `A x = b` for each right-hand side.
    pub fn solve_many(&self, bs: &[Vec<f64>]) -> Vec<Vec<f64>> {
        bs.iter().map(|b| self.solve(b)).collect()
    }

    /// Solve `A x = b` into `x`.
    pub fn solve_into(&self, b: &[f64], x: &mut [f64]) {
        self.f.solve_into(&self.order, b, x);
    }
}

// ------------------------------------------------------------------------------- condensed (ADR 1724 D1, D3)

/// The order and the symbolic phase of [`CondensedLdlt`]: nested dissection of the eliminated unknowns, then the kept ones.
#[derive(Debug, Clone)]
pub struct CondensedAnalysis {
    order: Vec<usize>,
    /// The number of eliminated unknowns.
    stop: usize,
    sym: Symbolic,
    diag: Vec<f64>,
    colval: Vec<f64>,
}

impl CondensedAnalysis {
    /// The analysis of `a` (symmetric within 1e-12) that keeps the unknowns `kept` (ascending, each once).
    ///
    /// # Panics
    /// If `kept` is not ascending or goes beyond `a`.
    pub fn new(a: &CsrMatrix, kept: &[usize]) -> Result<CondensedAnalysis, SkylineError> {
        validate(a, 1e-12)?;
        assert!(kept.windows(2).all(|w| w[0] < w[1]), "ascending unknowns");
        assert!(kept.iter().all(|&k| k < a.n), "unknowns of the matrix");
        let mut place = vec![0; a.n];
        kept.iter().for_each(|&k| place[k] = NONE);
        let inside: Vec<usize> = (0..a.n).filter(|&i| place[i] != NONE).collect();
        inside.iter().enumerate().for_each(|(q, &i)| place[i] = q);
        let mut entries = Vec::new();
        for (q, &i) in inside.iter().enumerate() {
            let row = &a.col[a.row_ptr[i]..a.row_ptr[i + 1]];
            entries.extend(row.iter().filter(|&&j| place[j] != NONE).map(|&j| (q, place[j], 1.0)));
        }
        let own = nested_dissection_order(&CsrMatrix::from_triplets(inside.len(), entries));
        let mut order: Vec<usize> = own.into_iter().map(|q| inside[q]).collect();
        order.extend_from_slice(kept);
        let c = permuted_lower(a, &order);
        let cols = columns_of(&c, 0.0);
        let stop = inside.len();
        let sym = analyse(&c, cols.ptr, cols.idx, stop);
        Ok(CondensedAnalysis {
            order,
            stop,
            sym,
            diag: c.diag,
            colval: cols.val,
        })
    }

    /// The multiply-adds of the elimination, about.
    pub fn multiply_adds(&self) -> f64 {
        self.sym.multiply_adds()
    }

    /// Entries of the strict lower factor of the eliminated unknowns, the rows of the kept ones included.
    pub fn factor_entries(&self) -> usize {
        self.sym.fronts(self.stop).map(|(m, ns)| off(ns, m) - ns).sum()
    }

    /// Bytes of the factor, as [`CondensedLdlt::storage_bytes`] without the Schur complement.
    pub fn storage_bytes(&self) -> usize {
        let arrays: usize = self.sym.fronts(self.stop).map(|(m, ns)| off(ns, m) + m).sum();
        8 * (arrays + 2 * self.order.len())
    }

    /// The most bytes of fronts and pending updates at once ([`CondensedLdlt::peak_front_bytes`]).
    pub fn peak_front_bytes(&self) -> usize {
        8 * self.sym.peak_front(self.stop)
    }

    /// What the elimination has to do, for a guess of its time.
    pub fn front_work(&self) -> FrontWork {
        FrontWork::of(self.sym.fronts(self.stop).collect())
    }

    /// The bytes of the trapezoids that a file can hold (ADR 1866 D2), all but the small ones (D8).
    pub fn file_bytes(&self) -> usize {
        8 * self.sym.trapezoids(self.stop) - self.small_bytes()
    }

    /// The bytes of the trapezoids that stay in memory beside a file (ADR 1866 D8).
    pub fn small_bytes(&self) -> usize {
        let sizes = self.sym.fronts(self.stop).map(|(m, ns)| off(ns, m));
        8 * sizes.filter(|n| *n < SMALL).sum::<usize>()
    }

    /// What [`CondensedLdlt::peak_bytes`] is going to be, with the factor in a file or in memory.
    pub fn peak_bytes(&self, in_file: bool) -> usize {
        let m = self.order.len() - self.stop;
        let (waiting, front) = self.sym.waiting_and_front(self.stop);
        let held = self.small_bytes() + if in_file { 0 } else { self.file_bytes() };
        held + 8 * (off(m, m) + front + waiting)
    }
}

/// The supernodal `L D L^T` of a symmetric matrix stopped before the kept unknowns `c`: the factor of `K_ii` and the Schur
/// complement `S = K_cc - K_ci K_ii^-1 K_ic` (ADR 1724 D1).
#[derive(Debug, Clone)]
pub struct CondensedLdlt {
    order: Vec<usize>,
    stop: usize,
    f: Supernodal<f64>,
    /// Where the trapezoids are that `f` has as empty ones.
    file: Option<Arc<Filed>>,
    /// The bytes of the pending updates, at most.
    waiting: usize,
    tree: Tree,
    schur: Vec<f64>,
}

/// The trapezoids in a file.
#[derive(Debug)]
struct Filed {
    file: FactorFile,
    /// The number in the file with which each begins.
    at: Vec<usize>,
}

/// Columns of a trapezoid that a pass reads at once, as a number of entries: as many blocks of them as fit, or one.
const AT_ONCE: usize = 1 << 15;

/// The columns of a trapezoid with `ns` of them in a front of order `m`, in the pieces in which they are read.
fn pieces(ns: usize, m: usize) -> impl Iterator<Item = [usize; 2]> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let first = from;
        if first == ns {
            return None;
        }
        from = (from + BLOCK).min(ns);
        while from < ns && off((from + BLOCK).min(ns), m) - off(first, m) <= AT_ONCE {
            from = (from + BLOCK).min(ns);
        }
        Some([first, from])
    })
}

impl Filed {
    /// What `work` makes of the columns `from..to` of supernode `s`, whose front has the order `m`.
    fn read(&self, s: usize, m: usize, [from, to]: [usize; 2], work: impl FnOnce(&[f64])) -> Result<(), SkylineError> {
        let first = off(from, m);
        self.file.with(self.at[s] + first, off(to, m) - first, work)
    }
}

/// The supernodes of a factor by levels: none depends on another of its level (ADR 1751 D7).
#[derive(Debug, Clone)]
struct Tree {
    children: Vec<Vec<usize>>,
    /// From the leaves up, each supernode above its children.
    up: Vec<Vec<usize>>,
    /// From the roots down, each supernode below its parent.
    down: Vec<Vec<usize>>,
}

impl Tree {
    fn of(f: &Supernodal<f64>, stop: usize) -> Tree {
        let n = f.supernodes();
        let parent: Vec<Option<usize>> = (0..n)
            .map(|s| {
                let next = f.rows[s].get(f.sn_ptr[s + 1] - f.sn_ptr[s]);
                next.filter(|&&r| r < stop).map(|&r| f.col_sn[r])
            })
            .collect();
        let mut children = vec![Vec::new(); n];
        let (mut height, mut depth) = (vec![0; n], vec![0; n]);
        for s in 0..n {
            if let Some(p) = parent[s] {
                children[p].push(s);
                height[p] = height[p].max(height[s] + 1);
            }
        }
        for s in (0..n).rev() {
            depth[s] = parent[s].map_or(0, |p| depth[p] + 1);
        }
        let levels = |of: &[usize]| {
            let mut out = vec![Vec::new(); of.iter().max().map_or(0, |m| m + 1)];
            of.iter().enumerate().for_each(|(s, &l)| out[l].push(s));
            out
        };
        Tree {
            up: levels(&height),
            down: levels(&depth),
            children,
        }
    }
}

impl CondensedLdlt {
    /// Eliminates the unknowns that `analysis` does not keep; the pivots must be positive.
    pub fn factor(analysis: CondensedAnalysis) -> Result<CondensedLdlt, SkylineError> {
        CondensedLdlt::factor_in(analysis, &FactorStore::Memory)
    }

    /// As [`CondensedLdlt::factor`], with the factor where `store` says: the same numbers in every bit (ADR 1866).
    pub fn factor_in(analysis: CondensedAnalysis, store: &FactorStore) -> Result<CondensedLdlt, SkylineError> {
        // first, since a disk without room ends it
        let mut file = match store {
            FactorStore::Memory => None,
            FactorStore::File(folder) => Some((FactorFile::create(folder, analysis.file_bytes() as u64)?, folder)),
        };
        let small = analysis.small_bytes();
        let CondensedAnalysis {
            order,
            stop,
            sym,
            diag,
            colval,
        } = analysis;
        let m = order.len() - stop;
        let mut schur = vec![0.0; off(m, m)];
        for c in 0..m {
            let (o, j) = (off(c, m), stop + c);
            schur[o] = diag[j];
            for p in sym.cols_ptr[j]..sym.cols_ptr[j + 1] {
                schur[o + (sym.cols_idx[p] - j)] = colval[p];
            }
        }
        let refused = |(k, pivot, threshold, _): Refusal<f64>| SkylineError::Pivot {
            row: order[k],
            position: k,
            pivot,
            threshold,
        };
        let rest = Some((stop, &mut schur[..]));
        let room = if file.is_none() {
            sym.trapezoids(stop)
        } else {
            small / 8
        };
        let mut values = Trapezoids::with_room(room);
        let (mut failed, mut at, mut end) = (None, Vec::new(), 0);
        let mut keep = |t: &[f64]| match &mut file {
            None => values.push(t),
            Some((file, folder)) => {
                at.push(end);
                if t.len() < SMALL {
                    values.push(t);
                } else {
                    if failed.is_none() {
                        failed = file.push(t, folder).err();
                    }
                    end += t.len();
                    values.push(&[]);
                }
            }
        };
        let Numeric {
            d,
            max_front,
            split_fronts,
            peak,
            waiting,
        } = numeric(&sym, &diag, &colval, &positive_pivot, rest, &mut keep).map_err(refused)?;
        if let Some(e) = failed {
            return Err(e);
        }
        let file = match file {
            None => None,
            Some((mut file, _)) => {
                file.finish()?;
                Some(Arc::new(Filed { file, at }))
            }
        };
        let ns = values.start.len() - 1;
        let Symbolic {
            mut sn_ptr,
            col_sn,
            mut rows,
            ..
        } = sym;
        sn_ptr.truncate(ns + 1);
        rows.truncate(ns);
        let f = Supernodal {
            sn_ptr,
            col_sn,
            rows,
            values,
            d,
            max_front,
            split_fronts,
            peak_front_bytes: peak,
        };
        let tree = Tree::of(&f, stop);
        Ok(CondensedLdlt {
            order,
            stop,
            f,
            file,
            waiting,
            tree,
            schur,
        })
    }

    /// The number of kept unknowns.
    pub fn kept(&self) -> usize {
        self.order.len() - self.stop
    }

    /// The Schur complement: its lower triangle, packed by columns, in the order of the kept unknowns.
    pub fn schur(&self) -> &[f64] {
        &self.schur
    }

    /// The right-hand side `b` taken to the kept unknowns, `b_c - K_ci K_ii^-1 b_i`, and what
    /// [`CondensedLdlt::expand`] needs of it.
    ///
    /// # Panics
    /// If the factor is in a file that cannot be read; [`CondensedLdlt::try_condense`] gives the error.
    pub fn condense(&self, b: &[f64]) -> (Vec<f64>, Vec<f64>) {
        self.try_condense(b).expect("a factor that can be read")
    }

    /// [`CondensedLdlt::condense`], with the error of a file that cannot be read.
    pub fn try_condense(&self, b: &[f64]) -> Result<(Vec<f64>, Vec<f64>), SkylineError> {
        assert_eq!(b.len(), self.order.len(), "right-hand side length");
        let mut z: Vec<f64> = self.order.iter().map(|&o| b[o]).collect();
        self.forward(&mut z)?;
        let of_kept = z.split_off(self.stop);
        Ok((of_kept, z))
    }

    /// `y <- L^-1 y` for the front of supernode `s` with its `ns` columns.
    fn down(&self, s: usize, ns: usize, y: &mut [f64]) -> Result<(), SkylineError> {
        let l = &self.f.values[s];
        match &self.file {
            Some(f) if l.is_empty() => {
                pieces(ns, y.len()).try_for_each(|p| f.read(s, y.len(), p, |l| down_columns(l, p, y)))
            }
            _ => {
                pass_down(l, ns, y);
                Ok(())
            }
        }
    }

    /// `y <- L^-T y`, as [`CondensedLdlt::down`].
    fn up(&self, s: usize, ns: usize, y: &mut [f64]) -> Result<(), SkylineError> {
        let l = &self.f.values[s];
        match &self.file {
            Some(f) if l.is_empty() => {
                let all: Vec<[usize; 2]> = pieces(ns, y.len()).collect();
                all.into_iter()
                    .rev()
                    .try_for_each(|p| f.read(s, y.len(), p, |l| up_columns(l, p, y)))
            }
            _ => {
                pass_up(l, ns, y);
                Ok(())
            }
        }
    }

    /// `z <- L^-1 z`: each supernode takes what its children leave for its rows, and leaves the rest to its parent.
    fn forward(&self, z: &mut [f64]) -> Result<(), SkylineError> {
        use rayon::prelude::*;
        let f = &self.f;
        let mut left: Vec<Vec<f64>> = vec![Vec::new(); f.supernodes()];
        for level in &self.tree.up {
            point();
            let (seen, known) = (&*z, &left);
            let done: Result<Vec<Vec<f64>>, SkylineError> = level
                .par_iter()
                .map(|&s| {
                    let (rows, ns) = (&f.rows[s], f.sn_ptr[s + 1] - f.sn_ptr[s]);
                    let mut y = vec![0.0; rows.len()];
                    y[..ns].copy_from_slice(&seen[f.sn_ptr[s]..][..ns]);
                    for &c in &self.tree.children[s] {
                        let below = &f.rows[c][f.sn_ptr[c + 1] - f.sn_ptr[c]..];
                        let mut t = 0;
                        for (r, v) in below.iter().zip(&known[c]) {
                            while rows[t] != *r {
                                t += 1;
                            }
                            y[t] += v;
                        }
                    }
                    self.down(s, ns, &mut y)?;
                    Ok(y)
                })
                .collect();
            for (&s, mut y) in level.iter().zip(done?) {
                let ns = f.sn_ptr[s + 1] - f.sn_ptr[s];
                let rest = y.split_off(ns);
                z[f.sn_ptr[s]..][..ns].copy_from_slice(&y);
                // a root leaves its rest to the kept unknowns
                if f.rows[s].get(ns).is_some_and(|&r| r >= self.stop) {
                    f.rows[s][ns..].iter().zip(&rest).for_each(|(&r, v)| z[r] += v);
                } else {
                    left[s] = rest;
                }
                self.tree.children[s].iter().for_each(|&c| left[c] = Vec::new());
            }
        }
        Ok(())
    }

    /// `z <- L^-T D^-1 z`, `D` of the eliminated unknowns.
    fn backward(&self, z: &mut [f64]) -> Result<(), SkylineError> {
        use rayon::prelude::*;
        let f = &self.f;
        z.iter_mut().zip(&f.d).for_each(|(v, d)| *v /= d);
        for level in &self.tree.down {
            let seen = &*z;
            let done: Result<Vec<Vec<f64>>, SkylineError> = level
                .par_iter()
                .map(|&s| {
                    let ns = f.sn_ptr[s + 1] - f.sn_ptr[s];
                    let mut y: Vec<f64> = f.rows[s].iter().map(|&r| seen[r]).collect();
                    self.up(s, ns, &mut y)?;
                    y.truncate(ns);
                    Ok(y)
                })
                .collect();
            for (&s, y) in level.iter().zip(done?) {
                z[f.sn_ptr[s]..][..y.len()].copy_from_slice(&y);
            }
        }
        Ok(())
    }

    /// The solution at every unknown from that at the kept ones, `z` as [`CondensedLdlt::condense`] gave it.
    ///
    /// # Panics
    /// As [`CondensedLdlt::condense`].
    pub fn expand(&self, z: Vec<f64>, kept: &[f64]) -> Vec<f64> {
        self.try_expand(z, kept).expect("a factor that can be read")
    }

    /// [`CondensedLdlt::expand`], with the error of a file that cannot be read.
    pub fn try_expand(&self, mut z: Vec<f64>, kept: &[f64]) -> Result<Vec<f64>, SkylineError> {
        assert_eq!(z.len() + kept.len(), self.order.len(), "solution length");
        z.extend_from_slice(kept);
        // D acts on the eliminated ones only
        self.backward(&mut z)?;
        let mut x = vec![0.0; z.len()];
        self.order.iter().zip(&z).for_each(|(&o, v)| x[o] = *v);
        Ok(x)
    }

    /// The most bytes of fronts and pending updates at once while it was made.
    pub fn peak_front_bytes(&self) -> usize {
        self.f.peak_front_bytes
    }

    /// The most bytes at once while it was made, by the lengths of the arrays: the factor if it is in memory, the Schur
    /// complement, the largest front, which stays to the end, and the pending updates (ADR 1866 D7).
    pub fn peak_bytes(&self) -> usize {
        let front = off(self.f.max_front, self.f.max_front);
        8 * (self.f.values.all.len() + self.schur.len() + front) + self.waiting
    }

    /// The bytes of the factor in a file and the seconds of reading it so far, added up over the threads; `None` in memory.
    pub fn in_file(&self) -> Option<(u64, f64)> {
        self.file.as_ref().map(|f| (f.file.bytes(), f.file.seconds()))
    }

    /// The bytes of the trapezoids in memory: beside a file the small ones (ADR 1866 D8).
    pub fn bytes_in_memory(&self) -> usize {
        8 * self.f.values.all.len()
    }

    /// How often a part of the file was read so far.
    pub fn file_reads(&self) -> Option<u64> {
        self.file.as_ref().map(|f| f.file.reads())
    }

    /// Cuts the file of the factor to `bytes`, for a test of what follows.
    #[doc(hidden)]
    pub fn cut_file(&self, bytes: u64) -> std::io::Result<()> {
        self.file.as_ref().map_or(Ok(()), |f| f.file.cut(bytes))
    }

    /// Bytes of the factor in memory and of the Schur complement.
    pub fn storage_bytes(&self) -> usize {
        let v = self.f.values.all.len();
        let r: usize = self.f.rows.iter().map(Vec::len).sum();
        8 * (v + r + self.schur.len() + 2 * self.order.len())
    }
}

/// The pivot test of ADR 0503 D3 for positive pivots.
fn positive_pivot(akk: f64, dk: f64, w: usize) -> Option<(f64, f64)> {
    let theta = (w as f64 + 1.0) * f64::EPSILON * (akk.abs() + (akk - dk).abs());
    (dk <= theta || !dk.is_finite()).then_some((theta, 0.0))
}

/// The place of entry `(r, c)`, `r >= c`, of a symmetric matrix of order `m` whose lower triangle is packed by columns.
pub fn packed_place(r: usize, c: usize, m: usize) -> usize {
    off(c, m) + (r - c)
}

/// The columns of a packed product that one task takes: about equal shares of the triangle.
const PACKED_TASKS: usize = 16;

/// `A x` for the packed symmetric `a` (ADR 1724 D3). The parts and the order of their sum do not depend on the threads.
pub fn packed_times(a: &[f64], x: &[f64]) -> Vec<f64> {
    use rayon::prelude::*;
    let m = x.len();
    assert_eq!(a.len(), off(m, m), "packed length");
    let edge = |t: usize| m - (m as f64 * (1.0 - t as f64 / PACKED_TASKS as f64).sqrt()).round() as usize;
    let parts: Vec<(usize, Vec<f64>)> = (0..PACKED_TASKS)
        .into_par_iter()
        .map(|t| {
            let (from, to) = (edge(t), edge(t + 1));
            let mut y = vec![0.0; m - from];
            for c in from..to {
                let col = &a[off(c, m)..off(c + 1, m)];
                let (xc, below) = (x[c], &x[c + 1..]);
                let at = &mut y[c - from..];
                for (v, l) in at[1..].iter_mut().zip(&col[1..]) {
                    *v += l * xc;
                }
                at[0] += col[0] * xc + dot4(&col[1..], below);
            }
            (from, y)
        })
        .collect();
    let mut y = vec![0.0; m];
    for (from, part) in parts {
        y[from..].iter_mut().zip(&part).for_each(|(a, b)| *a += b);
    }
    y
}

/// The dense `L D L^T` of a packed symmetric positive definite matrix, by the kernel of [`SupernodalLdlt`].
#[derive(Debug, Clone)]
pub struct PackedLdlt {
    m: usize,
    l: Vec<f64>,
    d: Vec<f64>,
}

impl PackedLdlt {
    /// Factors the matrix of order `m` whose lower triangle is packed by columns in `a`.
    pub fn factor(m: usize, mut a: Vec<f64>) -> Result<PackedLdlt, SkylineError> {
        assert_eq!(a.len(), off(m, m), "packed length");
        let diag: Vec<f64> = (0..m).map(|c| a[off(c, m)]).collect();
        let width: Vec<usize> = (0..m).collect();
        let mut d = vec![0.0; m];
        match partial_factor(&mut a, m, m, 0, &diag, &width, &positive_pivot, &mut d) {
            Ok(_) => Ok(PackedLdlt { m, l: a, d }),
            Err((k, pivot, threshold, _)) => Err(SkylineError::Pivot {
                row: k,
                position: k,
                pivot,
                threshold,
            }),
        }
    }

    /// Solve `A x = b`.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let mut x = self.forward(b);
        self.backward(&mut x);
        x
    }

    /// The entries of column `c` below its diagonal.
    fn below(&self, c: usize) -> &[f64] {
        &self.l[off(c, self.m) + 1..off(c + 1, self.m)]
    }

    /// `L^-1 b`.
    fn forward(&self, b: &[f64]) -> Vec<f64> {
        assert_eq!(b.len(), self.m, "right-hand side length");
        let mut x = b.to_vec();
        pass_down(&self.l, self.m, &mut x);
        x
    }

    /// `x <- L^-T D^-1 x`.
    fn backward(&self, x: &mut [f64]) {
        x.iter_mut().zip(&self.d).for_each(|(v, d)| *v /= d);
        pass_up(&self.l, self.m, x);
    }

    /// `L^-1 E` with a column of the unit matrix for each of the increasing `rows`: one of its columns after the other, each
    /// from its first entry that is not zero.
    fn forward_units(&self, rows: &[usize]) -> Vec<Vec<f64>> {
        use rayon::prelude::*;
        let (m, d) = (self.m, rows.len());
        if d == 0 {
            return Vec::new();
        }
        // by rows, so that a row of `L` meets all right-hand sides at once
        let mut w = vec![0.0; m * d];
        rows.iter().enumerate().for_each(|(k, &r)| w[r * d + k] = 1.0);
        let first = rows.first().map_or(0, |r| r / BLOCK * BLOCK);
        for p0 in (first..m).step_by(BLOCK) {
            point();
            let p1 = (p0 + BLOCK).min(m);
            let own = rows.partition_point(|&r| r < p1);
            let (head, tail) = w.split_at_mut(p1 * d);
            let head = &mut head[p0 * d..];
            for c in p0..p1 {
                let (done, rest) = head.split_at_mut((c + 1 - p0) * d);
                let y = &done[(c - p0) * d..][..own];
                for (row, l) in rest.chunks_exact_mut(d).zip(self.below(c)) {
                    row[..own].iter_mut().zip(y).for_each(|(v, y)| *v -= l * y);
                }
            }
            let y: Vec<&[f64]> = head.chunks_exact(d).map(|r| &r[..own]).collect();
            tail.par_chunks_mut(16 * d).enumerate().for_each(|(t, some)| {
                for (i, row) in some.chunks_exact_mut(d).enumerate() {
                    let (row, r) = (&mut row[..own], p1 + 16 * t + i);
                    let l = |c: usize| self.below(p0 + c)[r - p0 - c - 1];
                    let mut c = 0;
                    while c + 4 <= y.len() {
                        let l = [l(c), l(c + 1), l(c + 2), l(c + 3)];
                        let y = [&y[c][..own], &y[c + 1][..own], &y[c + 2][..own], &y[c + 3][..own]];
                        for (k, v) in row.iter_mut().enumerate() {
                            *v -= (l[0] * y[0][k] + l[1] * y[1][k]) + (l[2] * y[2][k] + l[3] * y[3][k]);
                        }
                        c += 4;
                    }
                    for (c, y) in y.iter().enumerate().skip(c) {
                        let l = l(c);
                        row.iter_mut().zip(*y).for_each(|(v, y)| *v -= l * y);
                    }
                }
            });
        }
        let column = |k: usize| (rows[k]..m).map(|r| w[r * d + k]).collect();
        (0..d).into_par_iter().map(column).collect()
    }
}

/// Columns in a block of the dense passes, rows of a block that one task takes, and the fewest columns for a task.
const BLOCK: usize = 64;
const ROWS: usize = 512;
const COLUMNS: usize = 8;

/// The entries below the diagonal of column `c` of a front of order `m` whose columns are packed in `l` from entry `first` on.
fn below(l: &[f64], m: usize, c: usize, first: usize) -> &[f64] {
    &l[off(c, m) + 1 - first..off(c + 1, m) - first]
}

/// `x <- L^-1 x` for the first `ns` columns of a front, packed in `l`, by blocks of columns (ADR 1751 D3): the threads share
/// the rows below a block, and no bit depends on them.
fn pass_down(l: &[f64], ns: usize, x: &mut [f64]) {
    down_columns(l, [0, ns], x);
}

/// [`pass_down`] for the columns `from..to` alone, `from` a multiple of [`BLOCK`]; `l` begins with the first of them.
fn down_columns(l: &[f64], [from, to]: [usize; 2], x: &mut [f64]) {
    use rayon::prelude::*;
    let m = x.len();
    let first = off(from, m);
    for p0 in (from..to).step_by(BLOCK) {
        let p1 = (p0 + BLOCK).min(to);
        let (head, tail) = x.split_at_mut(p1);
        for c in p0..p1 {
            let xc = head[c];
            for (v, l) in head[c + 1..].iter_mut().zip(below(l, m, c, first)) {
                *v -= l * xc;
            }
        }
        let head = &head[p0..];
        let update = |(t, rows): (usize, &mut [f64])| {
            let from = p1 + t * ROWS;
            let n = rows.len();
            let column = |c: usize| &below(l, m, c, first)[from - c - 1..][..n];
            let mut c = p0;
            while c + 4 <= p1 {
                let l = [column(c), column(c + 1), column(c + 2), column(c + 3)];
                let y = &head[c - p0..c - p0 + 4];
                for (i, v) in rows.iter_mut().enumerate() {
                    *v -= (l[0][i] * y[0] + l[1][i] * y[1]) + (l[2][i] * y[2] + l[3][i] * y[3]);
                }
                c += 4;
            }
            for c in c..p1 {
                let y = head[c - p0];
                rows.iter_mut().zip(column(c)).for_each(|(v, l)| *v -= l * y);
            }
        };
        if tail.len() > ROWS && p1 - p0 >= COLUMNS {
            tail.par_chunks_mut(ROWS).enumerate().for_each(update);
        } else {
            tail.chunks_mut(ROWS).enumerate().for_each(update);
        }
    }
}

/// `x <- L^-T x` for the first `ns` columns of a front, packed in `l`; the threads share the columns of a block.
fn pass_up(l: &[f64], ns: usize, x: &mut [f64]) {
    up_columns(l, [0, ns], x);
}

/// [`pass_up`] for the columns `from..to` alone, as [`down_columns`].
fn up_columns(l: &[f64], [from, to]: [usize; 2], x: &mut [f64]) {
    use rayon::prelude::*;
    let m = x.len();
    let first = off(from, m);
    for p0 in (from..to).step_by(BLOCK).rev() {
        let p1 = (p0 + BLOCK).min(to);
        let (head, tail) = x.split_at_mut(p1);
        let tail = &*tail;
        let sum = |c: usize| dot4(&below(l, m, c, first)[p1 - c - 1..], tail);
        let sums: Vec<f64> = if tail.len() > ROWS && p1 - p0 >= COLUMNS {
            (p0..p1).into_par_iter().with_min_len(COLUMNS).map(sum).collect()
        } else {
            (p0..p1).map(sum).collect()
        };
        for c in (p0..p1).rev() {
            head[c] -= sums[c - p0] + dot4(&below(l, m, c, first)[..p1 - c - 1], &head[c + 1..]);
        }
    }
}

/// The columns `W = L^-1 E` of a [`PackedLdlt`] for some rows and their products `G = W^T D0^-1 W`, kept from one change of
/// the matrix to the next (ADR 1751 D6).
#[derive(Debug, Default)]
pub struct UnitColumns {
    /// In the order in which they came.
    rows: Vec<usize>,
    /// Each from its row on.
    w: Vec<Vec<f64>>,
    /// Row `i` of `G` up to its diagonal.
    g: Vec<Vec<f64>>,
}

impl UnitColumns {
    /// The bytes of the columns and products.
    pub fn bytes(&self) -> usize {
        8 * (self.w.iter().chain(&self.g).map(Vec::len).sum::<usize>())
    }

    /// The most that [`UnitColumns::bytes`] becomes with a factor of order `m`: the first half of the columns.
    pub fn most_bytes(m: usize) -> usize {
        let rows = m / 2;
        8 * (rows * m - rows * rows.saturating_sub(1) / 2 + rows * (rows + 1) / 2)
    }

    /// The places of the increasing `rows`, after the columns that were not there are made with `of`.
    fn at(&mut self, of: &PackedLdlt, rows: &[usize]) -> Vec<usize> {
        let mut place = vec![NONE; of.m];
        self.rows.iter().enumerate().for_each(|(k, &r)| place[r] = k);
        let mut new: Vec<usize> = rows.iter().copied().filter(|&r| place[r] == NONE).collect();
        if self.rows.len() + new.len() > of.m / 2 {
            *self = UnitColumns::default();
            new = rows.to_vec();
        }
        let known = self.rows.len();
        new.iter().enumerate().for_each(|(k, &r)| place[r] = known + k);
        self.w.extend(of.forward_units(&new));
        self.rows.extend(new);
        self.multiply(of, known);
        rows.iter().map(|&r| place[r]).collect()
    }

    /// The rows of the columns in the order in which they came. With the factor they are all that [`UnitColumns::again`]
    /// needs.
    pub fn rows(&self) -> &[usize] {
        &self.rows
    }

    /// The columns of `of` at `rows`, which came in this order, with the bits they had (F-1817, ADR 1873 B5). `None` when a
    /// row is not there or comes twice.
    pub fn again(of: &PackedLdlt, rows: &[usize]) -> Option<UnitColumns> {
        let mut order: Vec<usize> = (0..rows.len()).collect();
        order.sort_by_key(|&k| rows[k]);
        let sorted: Vec<usize> = order.iter().map(|&k| rows[k]).collect();
        if sorted.last().is_some_and(|&r| r >= of.m) || sorted.windows(2).any(|p| p[0] == p[1]) {
            return None;
        }
        // a column does not depend on those that are made with it
        let mut w = vec![Vec::new(); rows.len()];
        order
            .into_iter()
            .zip(of.forward_units(&sorted))
            .for_each(|(k, c)| w[k] = c);
        let mut all = UnitColumns {
            rows: rows.to_vec(),
            w,
            g: Vec::new(),
        };
        all.multiply(of, 0);
        Some(all)
    }

    /// The rows of `G` from `known` on.
    fn multiply(&mut self, of: &PackedLdlt, known: usize) {
        use rayon::prelude::*;
        let (rows_of, w) = (&self.rows, &self.w);
        let products = |i: usize| -> Vec<f64> {
            let from = rows_of[i];
            let scaled: Vec<f64> = w[i].iter().zip(&of.d[from..]).map(|(v, d)| v / d).collect();
            let with = |j: usize| {
                let first = from.max(rows_of[j]);
                dot4(&scaled[first - from..], &w[j][first - rows_of[j]..])
            };
            (0..=i).map(with).collect()
        };
        let g: Vec<Vec<f64>> = (known..rows_of.len()).into_par_iter().map(products).collect();
        self.g.extend(g);
    }
}

/// The inverse of `A + E D E^T` by a factor of `A` (ADR 1751 D2), with `E` the columns of the unit matrix of some rows:
/// a dense system with `I + D G`, by the formula of Woodbury.
#[derive(Debug)]
pub struct UpdatedLdlt<'a> {
    of: &'a PackedLdlt,
    units: &'a UnitColumns,
    /// The places of the changed rows in `units`.
    at: Vec<usize>,
    /// `D`, by rows.
    change: Vec<f64>,
    system: DenseLu,
}

impl<'a> UpdatedLdlt<'a> {
    /// `change` holds `D` by rows for the increasing `rows`; `units` are columns of the same `of` alone. `None` when the
    /// changed matrix has no inverse.
    pub fn new(
        of: &'a PackedLdlt,
        units: &'a mut UnitColumns,
        rows: &[usize],
        change: Vec<f64>,
    ) -> Option<UpdatedLdlt<'a>> {
        use rayon::prelude::*;
        let d = rows.len();
        assert_eq!(change.len(), d * d, "size of the change");
        let at = units.at(of, rows);
        let units = &*units;
        let g = |i: usize, j: usize| units.g[i.max(j)][i.min(j)];
        let whole: Vec<f64> = (0..d * d).into_par_iter().map(|k| g(at[k / d], at[k % d])).collect();
        let mut system = vec![0.0; d * d];
        system.par_chunks_mut(d.max(1)).enumerate().for_each(|(i, row)| {
            for (k, &c) in change[i * d..][..d].iter().enumerate().filter(|(_, c)| **c != 0.0) {
                row.iter_mut().zip(&whole[k * d..][..d]).for_each(|(v, g)| *v += c * g);
            }
            row[i] += 1.0;
        });
        let system = DenseLu::factor(d, system)?;
        Some(UpdatedLdlt {
            of,
            units,
            at,
            change,
            system,
        })
    }

    /// Solve `(A + E D E^T) x = b`.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        use rayon::prelude::*;
        let d = self.at.len();
        let column = |k: usize| (self.units.rows[self.at[k]], self.units.w[self.at[k]].as_slice());
        let mut y = self.of.forward(b);
        let scaled: Vec<f64> = y.iter().zip(&self.of.d).map(|(v, d)| v / d).collect();
        let seen = |k: usize| dot4(column(k).1, &scaled[column(k).0..]);
        let seen: Vec<f64> = (0..d).into_par_iter().with_min_len(COLUMNS).map(seen).collect();
        let mut s: Vec<f64> = (0..d).map(|i| dot4(&self.change[i * d..][..d], &seen)).collect();
        self.system.solve(&mut s);
        y.par_chunks_mut(ROWS).enumerate().for_each(|(t, part)| {
            let from = t * ROWS;
            for (k, s) in s.iter().enumerate() {
                let (r, w) = column(k);
                let skip = r.saturating_sub(from);
                if skip < part.len() {
                    let w = &w[from + skip - r..];
                    part[skip..].iter_mut().zip(w).for_each(|(v, w)| *v -= w * s);
                }
            }
        });
        self.of.backward(&mut y);
        y
    }
}

/// `P A = L U` of a dense matrix, by rows.
#[derive(Debug)]
struct DenseLu {
    n: usize,
    a: Vec<f64>,
    swaps: Vec<usize>,
}

impl DenseLu {
    /// `None` without a pivot other than zero.
    fn factor(n: usize, mut a: Vec<f64>) -> Option<DenseLu> {
        use rayon::prelude::*;
        let mut swaps = Vec::with_capacity(n);
        for k in 0..n {
            let size = |r: &usize| a[r * n + k].abs();
            let p = (k..n).max_by(|x, y| size(x).total_cmp(&size(y)).then(y.cmp(x)))?;
            let pivot = a[p * n + k];
            if !(pivot.is_finite() && pivot != 0.0) {
                return None;
            }
            swaps.push(p);
            if p != k {
                let (upper, lower) = a.split_at_mut(p * n);
                upper[k * n..][..n].swap_with_slice(&mut lower[..n]);
            }
            let (upper, lower) = a.split_at_mut((k + 1) * n);
            let from = &upper[k * n + k + 1..];
            let clear = |row: &mut [f64]| {
                let l = row[k] / pivot;
                row[k] = l;
                row[k + 1..].iter_mut().zip(from).for_each(|(v, u)| *v -= l * u);
            };
            if (n - k) * (n - k) >= SPLIT_LU {
                lower
                    .par_chunks_mut(8 * n)
                    .for_each(|some| some.chunks_exact_mut(n).for_each(clear));
            } else {
                lower.chunks_exact_mut(n).for_each(clear);
            }
        }
        Some(DenseLu { n, a, swaps })
    }

    fn solve(&self, b: &mut [f64]) {
        let n = self.n;
        self.swaps.iter().enumerate().for_each(|(k, &p)| b.swap(k, p));
        for i in 0..n {
            b[i] -= dot4(&self.a[i * n..][..i], &b[..i]);
        }
        for i in (0..n).rev() {
            b[i] = (b[i] - dot4(&self.a[i * n + i + 1..(i + 1) * n], &b[i + 1..])) / self.a[i * n + i];
        }
    }
}

/// The entries below which one thread clears a column of [`DenseLu`].
const SPLIT_LU: usize = 1 << 15;

// ------------------------------------------------------------------------- complex supernodal (ADR 0509 D2)

/// Options of [`ComplexSupernodalLdlt::factor_with`] (ADR 0509 D2).
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexSupernodalOptions {
    /// Elimination order, computed on the pattern (default nested dissection by level structures).
    pub ordering: SparseOrdering,
    /// Relative symmetry tolerance `delta`: `|a_rc - a_cr| <= delta sqrt(|a_rr| |a_cc|)` (no conjugation). Default 1e-12.
    pub symmetry_tolerance: f64,
    /// `tau`: a pivot with `|d_k| <= tau s_k` is refused besides the rounding test (default 0; ADR 0509 D2).
    pub min_relative_pivot: f64,
}

impl Default for ComplexSupernodalOptions {
    fn default() -> Self {
        ComplexSupernodalOptions {
            ordering: SparseOrdering::NestedDissection,
            symmetry_tolerance: 1e-12,
            min_relative_pivot: 0.0,
        }
    }
}

/// Supernodal multifrontal `L D L^T` of a complex symmetric matrix (`A = A^T`, not Hermitian), no conjugation, no pivoting
/// (ADR 0509 D2): the kernel of [`SupernodalLdlt`] in complex arithmetic. A pivot `d_k` is refused when `|d_k| <=
/// max((w_k + 1) eps s_k, tau s_k)` or is not finite, `s_k = |a_kk| + |a_kk - d_k|`, `w_k` the row count of `L`. For a real
/// matrix the real parts are those of [`SupernodalLdlt`] in the same order and every imaginary part is zero.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexSupernodalLdlt {
    n: usize,
    order: Vec<usize>,
    f: Supernodal<C64>,
}

impl ComplexSupernodalLdlt {
    /// Factorise with the default options (nested dissection by level structures, symmetry tolerance 1e-12, the rounding
    /// pivot test only).
    pub fn factor(a: &ComplexCsr) -> Result<ComplexSupernodalLdlt, ComplexSkylineError> {
        Self::factor_with(a, &ComplexSupernodalOptions::default())
    }

    /// Factorise `a` with the given options. The matrix is validated first (finite, complex symmetric within the
    /// tolerance, as [`crate::cskyline::ComplexSkylineLdlt`]); the lower triangle is used, a missing lower entry taken from
    /// the upper.
    pub fn factor_with(
        a: &ComplexCsr,
        opts: &ComplexSupernodalOptions,
    ) -> Result<ComplexSupernodalLdlt, ComplexSkylineError> {
        crate::cskyline::validate(a, opts.symmetry_tolerance)?;
        let tau = opts.min_relative_pivot;
        if !(tau.is_finite() && tau >= 0.0) {
            return Err(ComplexSkylineError::Malformed {
                reason: format!("minimum relative pivot {tau:e} (must be finite and >= 0)"),
            });
        }
        let n = a.n;
        // the orderings read the pattern only
        let pattern = CsrMatrix {
            n,
            ncols: n,
            row_ptr: a.row_ptr.clone(),
            col: a.col.clone(),
            val: vec![1.0; a.col.len()],
        };
        let order = order_of(&pattern, &opts.ordering).map_err(|e| match e {
            SkylineError::BadOrdering { reason } => ComplexSkylineError::BadOrdering { reason },
            other => ComplexSkylineError::Malformed {
                reason: other.to_string(),
            },
        })?;
        drop(pattern);
        let c = permuted_lower_parts(n, &a.row_ptr, &a.col, &a.val, &order, C64::ZERO);
        let test = |akk: C64, dk: C64, w: usize| -> Option<(f64, f64)> {
            let scale = akk.abs() + (akk - dk).abs();
            let theta = ((w as f64 + 1.0) * f64::EPSILON * scale).max(tau * scale);
            (dk.abs() <= theta || !dk.is_finite()).then_some((theta, scale))
        };
        match supernodal_factor(c, &test) {
            Ok(f) => Ok(ComplexSupernodalLdlt { n, order, f }),
            Err((k, pivot, threshold, scale)) => Err(ComplexSkylineError::Pivot {
                row: order[k],
                position: k,
                pivot,
                threshold,
                scale,
            }),
        }
    }

    /// Dimension.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Elimination order: `order()[i]` = original index at position `i`.
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Pivots `d_i` in elimination order.
    pub fn pivots(&self) -> &[C64] {
        &self.f.d
    }

    /// Entries of the strict lower factor `L`.
    pub fn factor_entries(&self) -> usize {
        self.f.factor_entries()
    }

    /// Number of supernodes.
    pub fn supernodes(&self) -> usize {
        self.f.supernodes()
    }

    /// The largest front order.
    pub fn max_front(&self) -> usize {
        self.f.max_front
    }

    /// Fronts of which a later-column update was split over the rayon pool.
    pub fn split_fronts(&self) -> usize {
        self.f.split_fronts
    }

    /// The most bytes of fronts and pending update matrices alive at once during the factorisation (16 per value).
    pub fn peak_front_bytes(&self) -> usize {
        self.f.peak_front_bytes
    }

    /// Column `j` of `L` (positions in elimination order, increasing): its row positions and values.
    pub fn column(&self, j: usize) -> (&[usize], &[C64]) {
        self.f.column(j)
    }

    /// Solve `A x = b`.
    pub fn solve(&self, b: &[C64]) -> Vec<C64> {
        let mut x = vec![C64::ZERO; self.n];
        self.solve_into(b, &mut x);
        x
    }

    /// Solve `A x = b` into `x`.
    pub fn solve_into(&self, b: &[C64], x: &mut [C64]) {
        self.f.solve_into(&self.order, b, x);
    }
}
