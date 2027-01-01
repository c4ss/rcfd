//! Smoothed-aggregation algebraic multigrid (Vanek, Mandel, Brezina 1996).
//!
//! Setup: strength-of-connection filtering, greedy aggregation, tentative
//! piecewise-constant prolongator smoothed by one damped-Jacobi step on the
//! filtered matrix, Galerkin coarse operators `R A P`. Cycle: V-cycle with
//! forward / backward Gauss-Seidel smoothing (a symmetric operator when `A`
//! is symmetric, so it is a valid CG preconditioner) and a dense LU solve on
//! the coarsest level. The cycle is deterministic.

use crate::matrix::{CsrMatrix, Rows};
use crate::precond::Preconditioner;
use crate::rows::{each_row, CsrSweeps};
use crate::solvers::{SolveControl, SolveStats};
use crate::vecops::{each_entry, map_indexed, norm2};
use crate::wave::{read, Work};
use rcfd_core::cancel::point;
use std::sync::Arc; // a look at a cancel, for a check that a server can stop (ADR 1384 D1)

/// AMG setup and cycling parameters.
#[derive(Debug, Clone, Copy)]
pub struct AmgSettings {
    /// Strength threshold: `|a_ij| >= theta sqrt(a_ii a_jj)` is a strong connection.
    pub theta: f64,
    /// Stop coarsening at or below this many unknowns (dense solve).
    pub max_coarse: usize,
    /// Maximum number of levels.
    pub max_levels: usize,
    /// Pre-smoothing sweeps (forward Gauss-Seidel).
    pub pre_sweeps: usize,
    /// Post-smoothing sweeps (backward Gauss-Seidel).
    pub post_sweeps: usize,
    /// Coarse-grid visits per level: 1 gives a V-cycle, 2 a W-cycle (default; mesh-independent rate).
    pub cycle_index: usize,
    /// The dense coarsest solve applies every row interchange before the forward substitution, as the factorisation's
    /// whole-row swaps require (`P A = L U`; ADR 0369, F-471/F-474). `true` is the default since ADR 0743 (F-471, the
    /// maintainer's approval of 2026-11-18). `false` asks for the interleaved order of before, which is exact only when the
    /// coarsest factorisation interchanges no row at a step `k >= 1`; it is kept so that the records of ADR 0363 and ADR
    /// 0369 can be reproduced (see `LinearOptions::amg_coarse_lu_interleaved` for the flow solvers).
    pub coarse_lu_interchanges_first: bool,
    /// Leave rows whose diagonal is at least [`DOMINANT`] times the sum of their other magnitudes out of the coarser levels:
    /// the smoother alone reduces the error there (Notay 2010, Algorithm 2.1; F-1386, ADR 1492). Default `false`.
    pub dominant_rows_out: bool,
}

/// See [`AmgSettings::dominant_rows_out`] (ADR 1492 D2: above about this factor a row has no strong connection).
pub const DOMINANT: f64 = 2.0;

impl Default for AmgSettings {
    fn default() -> Self {
        AmgSettings {
            theta: 0.08,
            max_coarse: 150,
            max_levels: 25,
            dominant_rows_out: false,
            pre_sweeps: 1,
            post_sweeps: 1,
            cycle_index: 2,
            coarse_lu_interchanges_first: true,
        }
    }
}

struct Level {
    a: CsrMatrix,
    /// Prolongator (n x n_coarse); `None` on the coarsest level.
    p: Option<CsrMatrix>,
    /// Restriction `P^T`.
    r: Option<CsrMatrix>,
    diag_pos: Vec<usize>,
    /// The smoother in tiles on several threads, where that pays (F-1185, ADR 1473 D1).
    tiles: Option<Tiles>,
}

struct Tiles {
    /// Those of the finest level are kept from one hierarchy to the next.
    pattern: Arc<CsrSweeps>,
    /// The entries before and after the diagonal, in the order of the sweeps.
    before: Vec<f64>,
    after: Vec<f64>,
    diag: Vec<f64>,
    work: Work,
}

impl Level {
    /// A level with its prolongator and restriction: none for the coarsest, which is mostly solved directly.
    fn new(a: CsrMatrix, transfer: Option<(CsrMatrix, CsrMatrix)>, diag_pos: Vec<usize>, finest: bool) -> Self {
        let pattern = transfer.as_ref().and_then(|_| CsrSweeps::of(&a, &diag_pos, finest));
        let tiles = pattern.map(|pattern| Tiles {
            before: pattern.sweeps.before.values(|k| a.val[k]),
            after: pattern.sweeps.after.values(|k| a.val[k]),
            diag: pattern.sweeps.wave.by_place(|i| a.val[diag_pos[i]]),
            work: Work::new(a.n),
            pattern,
        });
        let (p, r) = transfer.unzip();
        Level {
            a,
            p,
            r,
            diag_pos,
            tiles,
        }
    }

    /// One Gauss-Seidel sweep (forward or backward).
    fn smooth(&self, b: &[f64], x: &mut [f64], forward: bool) {
        let Some(t) = &self.tiles else {
            return gauss_seidel(&self.a, &self.diag_pos, b, x, forward);
        };
        let sweeps = &t.pattern.sweeps;
        t.work.with(|new| {
            let old = &*x;
            sweeps.wave.sweep(new, forward, |p, i, new| {
                let s = if forward {
                    let s = sweeps.before.take(p, &t.before, b[i], new);
                    sweeps.after.take(p, &t.after, s, old)
                } else {
                    let s = sweeps.before.take(p, &t.before, b[i], old);
                    sweeps.after.take(p, &t.after, s, new)
                };
                new.set(i, s / t.diag[p]);
            });
            read(new, x);
        });
    }
}

/// Multigrid hierarchy.
pub struct Amg {
    levels: Vec<Level>,
    coarse_lu: DenseLu,
    /// The coarsest level is solved with `coarse_lu`, not by sweeps.
    direct: bool,
    settings: AmgSettings,
}

struct DenseLu {
    n: usize,
    lu: Vec<f64>,
    piv: Vec<usize>,
    interchanges_first: bool,
}

impl DenseLu {
    fn new(a: &CsrMatrix, interchanges_first: bool) -> Self {
        let n = a.n;
        let mut lu = vec![0.0; n * n];
        for i in 0..n {
            for j in a.row_ptr[i]..a.row_ptr[i + 1] {
                lu[i * n + a.col[j]] = a.val[j];
            }
        }
        let mut piv = vec![0; n];
        for k in 0..n {
            let (mut p, mut best) = (k, lu[k * n + k].abs());
            for i in k + 1..n {
                if lu[i * n + k].abs() > best {
                    best = lu[i * n + k].abs();
                    p = i;
                }
            }
            piv[k] = p;
            if p != k {
                for j in 0..n {
                    lu.swap(k * n + j, p * n + j);
                }
            }
            let d = if lu[k * n + k].abs() < 1e-300 {
                1e-300
            } else {
                lu[k * n + k]
            };
            lu[k * n + k] = d;
            for i in k + 1..n {
                let f = lu[i * n + k] / d;
                lu[i * n + k] = f;
                for j in k + 1..n {
                    lu[i * n + j] -= f * lu[k * n + j];
                }
            }
        }
        DenseLu {
            n,
            lu,
            piv,
            interchanges_first,
        }
    }

    fn solve(&self, b: &[f64], x: &mut [f64]) {
        let n = self.n;
        x.copy_from_slice(b);
        if self.interchanges_first {
            // ADR 0369, the default since ADR 0743: every interchange first, then the unit lower and the upper substitution
            for k in 0..n {
                x.swap(k, self.piv[k]);
            }
            for k in 0..n {
                for i in k + 1..n {
                    x[i] -= self.lu[i * n + k] * x[k];
                }
            }
            for k in (0..n).rev() {
                for j in k + 1..n {
                    x[k] -= self.lu[k * n + j] * x[j];
                }
                x[k] /= self.lu[k * n + k];
            }
            return;
        }
        // the interleaved order of before ADR 0743 (`coarse_lu_interchanges_first: false`), kept for the earlier records
        for k in 0..n {
            x.swap(k, self.piv[k]);
            for i in k + 1..n {
                x[i] -= self.lu[i * n + k] * x[k];
            }
        }
        for k in (0..n).rev() {
            for j in k + 1..n {
                x[k] -= self.lu[k * n + j] * x[j];
            }
            x[k] /= self.lu[k * n + k];
        }
    }
}

/// The rows that [`AmgSettings::dominant_rows_out`] leaves out of the levels below `a`; empty when it is off.
fn dominant_rows(a: &CsrMatrix, s: &AmgSettings) -> Vec<bool> {
    if !s.dominant_rows_out {
        return Vec::new();
    }
    map_indexed(a.n, |i| {
        let (mut diag, mut others) = (0.0, 0.0);
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            if a.col[k] == i {
                diag = a.val[k];
            } else {
                others += a.val[k].abs();
            }
        }
        diag >= DOMINANT * others
    })
}

/// Greedy aggregation on the strength graph. Returns `(aggregate_of_node, n_aggregates)`; the rows `out` (none when empty)
/// get the number `n_aggregates`, which is no aggregate.
fn aggregate(a: &CsrMatrix, strong: &[bool], out: &[bool]) -> (Vec<usize>, usize) {
    let n = a.n;
    const NONE: usize = usize::MAX;
    const OUT: usize = usize::MAX - 1;
    let mut agg = vec![NONE; n];
    for (g, _) in agg.iter_mut().zip(out).filter(|(_, out)| **out) {
        *g = OUT;
    }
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
            if j != i && snapshot[j] < OUT && a.val[k].abs() > best.0 {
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
    for slot in agg.iter_mut() {
        *slot = (*slot).min(count);
    }
    (agg, count)
}

/// Estimate the spectral radius of `D^-1 A` by power iteration; `val` are the values of `A` on the pattern of `a`.
fn spectral_radius_dinv_a(a: &CsrMatrix, val: &[f64], diag: &[f64]) -> f64 {
    let n = a.n;
    let mut x: Vec<f64> = (0..n)
        .map(|i| 1.0 + ((i * 2654435761usize) % 1000) as f64 * 1e-3)
        .collect();
    let mut y = vec![0.0; n];
    let mut rho = 1.0;
    for _ in 0..15 {
        point();
        let nx = norm2(&x);
        each_entry(&mut x, |_, v| *v /= nx);
        a.matvec_with(val, &x, &mut y);
        each_entry(&mut y, |i, y| *y /= diag[i]);
        rho = norm2(&y);
        std::mem::swap(&mut x, &mut y);
    }
    // power iteration underestimates; add a safety margin
    rho * 1.1
}

/// The strength threshold, halved on each coarser level: Galerkin operators of smoothed prolongators have many small
/// couplings that would otherwise all count as weak.
fn theta_of(s: &AmgSettings, level: usize) -> f64 {
    s.theta * 0.5f64.powi(level as i32)
}

/// Whether entries of `a` that are exactly zero change nothing in the levels below (F-1813, ADR 1869). They do where the
/// strength limit itself is zero, as a zero then counts as strong, and where one is the only diagonal entry of its row.
fn zeros_have_no_say(a: &CsrMatrix, s: &AmgSettings, level: usize) -> bool {
    let diagonal = |i: usize| {
        (a.row_ptr[i]..a.row_ptr[i + 1])
            .find(|&k| a.col[k] == i)
            .map(|k| a.val[k].abs())
    };
    let least = (0..a.n)
        .map(|i| diagonal(i).unwrap_or(0.0))
        .fold(f64::INFINITY, f64::min);
    theta_of(s, level) * (least * least).sqrt() > 0.0
}

#[cfg(test)]
fn build_level(a: &CsrMatrix, s: &AmgSettings, level: usize) -> Option<(CsrMatrix, CsrMatrix, CsrMatrix)> {
    build_level_with(a, s, level, false)
}

/// `zeros`: the prolongator also stores the entries that are exactly zero, as it did before F-1813.
fn build_level_with(
    a: &CsrMatrix,
    s: &AmgSettings,
    level: usize,
    zeros: bool,
) -> Option<(CsrMatrix, CsrMatrix, CsrMatrix)> {
    let theta = theta_of(s, level);
    let n = a.n;
    let diag = a.diag();
    let out = dominant_rows(a, s);
    let is_out = |i: usize| !out.is_empty() && out[i];
    // strength of connection
    let mut strong = vec![false; a.nnz()];
    let row = |i: usize| {
        (
            &a.col[a.row_ptr[i]..a.row_ptr[i + 1]],
            &a.val[a.row_ptr[i]..a.row_ptr[i + 1]],
        )
    };
    each_row(&a.row_ptr, &mut strong, |i, strong| {
        let (cols, vals) = row(i);
        for ((s, &j), v) in strong.iter_mut().zip(cols).zip(vals) {
            *s = j == i || (v.abs() >= theta * (diag[i].abs() * diag[j].abs()).sqrt() && !is_out(i) && !is_out(j));
        }
    });
    point();
    let (agg, nc) = aggregate(a, &strong, &out);
    point();
    if nc == 0 || nc as f64 > 0.85 * n as f64 {
        return None;
    }
    // filtered matrix: weak connections lumped to the diagonal, but those to rows left out, which act like fixed values
    let mut fdiag = diag.clone();
    each_entry(&mut fdiag, |i, d| {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            if !strong[k] && !is_out(a.col[k]) {
                *d += a.val[k];
            }
        }
    });
    // A row without any strong coupling and with a zero row sum (Neumann operator) has the filtered diagonal exactly 0
    // (found on a coarse level of a 1000:1 variable-density pressure matrix, ADR 0052): the Jacobi smoothing below would
    // divide by it. Such a row keeps its unfiltered coupling; every other row is untouched.
    let keep_row: Vec<bool> = (0..n).map(|i| fdiag[i] <= 1e-10 * diag[i].abs()).collect();
    for i in 0..n {
        if keep_row[i] {
            fdiag[i] = diag[i];
        }
    }
    // damped Jacobi smoothing of the tentative prolongator, on the filtered values (F-1376, ADR 1467 D2: the pattern is that
    // of `a`, and a row's terms are summed as they are met, without a sort of the terms)
    let mut fval = vec![0.0; a.nnz()];
    each_row(&a.row_ptr, &mut fval, |i, fval| {
        let (cols, vals) = row(i);
        for (k, f) in fval.iter_mut().enumerate() {
            if cols[k] == i {
                *f = fdiag[i];
            } else if strong[a.row_ptr[i] + k] || keep_row[i] {
                *f = vals[k];
            }
        }
    });
    point();
    let rho = spectral_radius_dinv_a(a, &fval, &fdiag);
    point();
    let omega = (4.0 / 3.0) / rho;
    // by column, its place in the row plus 1 (0 between two rows); the row's entries as they are met
    type Work = (Vec<u32>, Vec<(usize, f64)>);
    let p = Rows::build(n, nc, a.nnz(), |i, (place, row): &mut Work, out| {
        // the place `nc` is that of the rows left out: it is never given out
        place.resize(nc + 1, 0);
        row.clear();
        row.push((agg[i], 1.0));
        place[agg[i]] = 1;
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let (c, v) = (agg[a.col[k]], -omega * fval[k] / fdiag[i]);
            if place[c] == 0 {
                row.push((c, v));
                place[c] = row.len() as u32;
            } else {
                row[place[c] as usize - 1].1 += v;
            }
        }
        row.sort_unstable_by_key(|e| e.0);
        for &(c, v) in row.iter() {
            place[c] = 0;
            // a weak neighbour's group has the value zero: stored, it would fill the coarser levels (ADR 1869)
            if c < nc && agg[i] < nc && (zeros || v != 0.0) {
                out.push(c, v);
            }
        }
    });
    point();
    let r = p.transpose();
    point();
    let ap = a.matmul(&p);
    point();
    let ac = r.matmul(&ap);
    point();
    Some((p, r, ac))
}

impl Amg {
    /// Build the hierarchy for `a`.
    pub fn new(a: &CsrMatrix, settings: AmgSettings) -> Self {
        Self::build(a, settings, false).unwrap_or_else(|| Self::with_stored_zeros(a, settings))
    }

    /// The hierarchy that also stores the exact zeros, as before F-1813: for tests that compare the two (ADR 1869 G-8).
    #[doc(hidden)]
    pub fn with_stored_zeros(a: &CsrMatrix, settings: AmgSettings) -> Self {
        Self::build(a, settings, true).expect("a hierarchy with its zeros is always built")
    }

    /// `None` when `zeros` is false and a zero would have a say on one of the levels.
    fn build(a: &CsrMatrix, settings: AmgSettings, zeros: bool) -> Option<Self> {
        let mut levels: Vec<Level> = Vec::new();
        let mut cur = a.clone();
        loop {
            point();
            if !zeros && !zeros_have_no_say(&cur, &settings, levels.len()) {
                return None;
            }
            let diag_pos = diag_positions(&cur);
            if cur.n <= settings.max_coarse || levels.len() + 1 >= settings.max_levels {
                levels.push(Level::new(cur, None, diag_pos, false));
                break;
            }
            match build_level_with(&cur, &settings, levels.len(), zeros) {
                Some((p, r, ac)) => {
                    let finest = levels.is_empty();
                    levels.push(Level::new(cur, Some((p, r)), diag_pos, finest));
                    cur = ac;
                }
                None => {
                    levels.push(Level::new(cur, None, diag_pos, false));
                    break;
                }
            }
        }
        let last = &levels.last().expect("at least one level").a;
        // sweeps are enough for a level of rows that would all be left out (ADR 1492 D4)
        let sweeps = last.n > settings.max_coarse && settings.dominant_rows_out;
        let direct = last.n <= 2000 && !(sweeps && dominant_rows(last, &settings).iter().all(|d| *d));
        let dummy = CsrMatrix::from_triplets(1, vec![(0, 0, 1.0)]);
        let coarse_lu = DenseLu::new(
            if direct { last } else { &dummy },
            settings.coarse_lu_interchanges_first,
        );
        Some(Amg {
            levels,
            coarse_lu,
            direct,
            settings,
        })
    }

    /// Number of levels.
    pub fn n_levels(&self) -> usize {
        self.levels.len()
    }

    /// Sum of nonzeros over all levels divided by the fine-level nonzeros.
    pub fn operator_complexity(&self) -> f64 {
        self.levels.iter().map(|l| l.a.nnz()).sum::<usize>() as f64 / self.levels[0].a.nnz() as f64
    }

    fn cycle(&self, l: usize, b: &[f64], x: &mut [f64]) {
        point();
        let lev = &self.levels[l];
        let n = lev.a.n;
        let (Some(p), Some(r)) = (&lev.p, &lev.r) else {
            if self.direct {
                self.coarse_lu.solve(b, x);
            } else {
                x.iter_mut().for_each(|v| *v = 0.0);
                for _ in 0..20 {
                    lev.smooth(b, x, true);
                    lev.smooth(b, x, false);
                }
            }
            return;
        };
        for _ in 0..self.settings.pre_sweeps {
            lev.smooth(b, x, true);
        }
        let mut res = vec![0.0; n];
        lev.a.residual(b, x, &mut res);
        let nc = p.ncols;
        let mut rc = vec![0.0; nc];
        r.matvec(&res, &mut rc);
        let mut xc = vec![0.0; nc];
        // the coarsest level is solved directly, so one visit suffices there
        let visits = if l + 2 < self.levels.len() {
            self.settings.cycle_index.max(1)
        } else {
            1
        };
        for _ in 0..visits {
            self.cycle(l + 1, &rc, &mut xc);
        }
        let mut corr = vec![0.0; n];
        p.matvec(&xc, &mut corr);
        each_entry(x, |i, x| *x += corr[i]);
        for _ in 0..self.settings.post_sweeps {
            lev.smooth(b, x, false);
        }
    }

    /// One V-cycle on `A x = b` starting from the current `x`.
    pub fn vcycle(&self, b: &[f64], x: &mut [f64]) {
        self.cycle(0, b, x);
    }

    /// Number of unknowns of every level, finest first (diagnostic, F-466 ADR 0363 D3).
    pub fn level_sizes(&self) -> Vec<usize> {
        self.levels.iter().map(|l| l.a.n).collect()
    }

    /// Smallest diagonal entry of every level's operator, finest first (diagnostic, ADR 0363 D3).
    pub fn level_min_diagonals(&self) -> Vec<f64> {
        self.levels
            .iter()
            .map(|l| l.diag_pos.iter().map(|&k| l.a.val[k]).fold(f64::INFINITY, f64::min))
            .collect()
    }

    /// The pivots of the dense LU of the coarsest level (diagnostic, ADR 0363 D3): the smallest and the largest absolute
    /// pivot and the number of pivots that the `1e-300` guard replaced. `None` when the coarsest level is above 2000 unknowns
    /// (it is then smoothed, not factorised).
    pub fn coarse_pivots(&self) -> Option<(f64, f64, usize)> {
        if !self.direct {
            return None;
        }
        let lu = &self.coarse_lu;
        let piv: Vec<f64> = (0..lu.n).map(|k| lu.lu[k * lu.n + k]).collect();
        let lo = piv.iter().map(|p| p.abs()).fold(f64::INFINITY, f64::min);
        let hi = piv.iter().map(|p| p.abs()).fold(0.0, f64::max);
        Some((lo, hi, piv.iter().filter(|&&p| p == 1e-300).count()))
    }

    /// The steps `k` of the coarsest dense LU at which a row was interchanged (`piv[k] != k`); empty when none was, or when
    /// the coarsest level is above 2000 unknowns (diagnostic, ADR 0369 D2).
    pub fn coarse_interchanges(&self) -> Vec<usize> {
        if !self.direct {
            return Vec::new();
        }
        let lu = &self.coarse_lu;
        (0..lu.n).filter(|&k| lu.piv[k] != k).collect()
    }

    /// The operator of level `l` (0 is the finest; diagnostic, ADR 0369 D2).
    pub fn level_operator(&self, l: usize) -> &CsrMatrix {
        &self.levels[l].a
    }

    /// The prolongator from level `l + 1` to level `l`; `None` on the coarsest level (diagnostic, ADR 0369 D2).
    pub fn level_prolongator(&self, l: usize) -> Option<&CsrMatrix> {
        self.levels[l].p.as_ref()
    }

    /// The cycle from level `l` on `A_l x = b`, starting from the given `x` (the operations of the preconditioner's cycle
    /// below level `l`; diagnostic, ADR 0369 D2).
    pub fn cycle_at(&self, l: usize, b: &[f64], x: &mut [f64]) {
        self.cycle(l, b, x);
    }

    /// The dense solve of the coarsest level, as the cycle calls it (diagnostic, ADR 0369 D2).
    pub fn coarse_solve(&self, b: &[f64], x: &mut [f64]) {
        self.coarse_lu.solve(b, x);
    }

    /// [`Preconditioner::apply`] by the same operations, returning the first level and stage after which a value of the level's
    /// vectors is not finite (`None` if none is). Diagnostic, ADR 0363 D3; the result `z` is the same bits as `apply`'s.
    pub fn apply_traced(&self, r: &[f64], z: &mut [f64]) -> Option<(usize, &'static str)> {
        z.iter_mut().for_each(|v| *v = 0.0);
        let mut first = None;
        self.cycle_traced(0, r, z, &mut first);
        first
    }

    fn cycle_traced(&self, l: usize, b: &[f64], x: &mut [f64], first: &mut Option<(usize, &'static str)>) {
        let note = |v: &[f64], stage: &'static str, first: &mut Option<(usize, &'static str)>| {
            if first.is_none() && v.iter().any(|x| !x.is_finite()) {
                *first = Some((l, stage));
            }
        };
        let lev = &self.levels[l];
        let n = lev.a.n;
        let (Some(p), Some(r)) = (&lev.p, &lev.r) else {
            if self.direct {
                self.coarse_lu.solve(b, x);
                note(x, "coarse solve", first);
            } else {
                x.iter_mut().for_each(|v| *v = 0.0);
                for _ in 0..20 {
                    lev.smooth(b, x, true);
                    lev.smooth(b, x, false);
                }
                note(x, "coarse smoothing", first);
            }
            return;
        };
        for _ in 0..self.settings.pre_sweeps {
            lev.smooth(b, x, true);
        }
        note(x, "pre-smoothing", first);
        let mut res = vec![0.0; n];
        lev.a.residual(b, x, &mut res);
        let nc = p.ncols;
        let mut rc = vec![0.0; nc];
        r.matvec(&res, &mut rc);
        note(&rc, "restriction", first);
        let mut xc = vec![0.0; nc];
        let visits = if l + 2 < self.levels.len() {
            self.settings.cycle_index.max(1)
        } else {
            1
        };
        for _ in 0..visits {
            self.cycle_traced(l + 1, &rc, &mut xc, first);
        }
        let mut corr = vec![0.0; n];
        p.matvec(&xc, &mut corr);
        each_entry(x, |i, x| *x += corr[i]);
        note(x, "prolongation", first);
        for _ in 0..self.settings.post_sweeps {
            lev.smooth(b, x, false);
        }
        note(x, "post-smoothing", first);
    }

    /// Use AMG as a stand-alone solver (repeated V-cycles).
    pub fn solve(&self, b: &[f64], x: &mut [f64], ctl: &SolveControl) -> SolveStats {
        let a = &self.levels[0].a;
        let mut r = vec![0.0; a.n];
        a.residual(b, x, &mut r);
        let res0 = norm2(&r);
        let mut res = res0;
        let mut it = 0;
        while it < ctl.max_iter && res0.is_finite() && !ctl.met(res, res0) && !res.is_nan() {
            self.vcycle(b, x);
            a.residual(b, x, &mut r);
            res = norm2(&r);
            it += 1;
        }
        SolveStats {
            iterations: it,
            initial_residual: res0,
            final_residual: res,
            converged: ctl.met(res, res0),
        }
    }
}

impl Preconditioner for Amg {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        z.iter_mut().for_each(|v| *v = 0.0);
        self.vcycle(r, z);
    }
}

/// The hierarchy of the last matrix, kept while the next matrix and settings are equal to it bit for bit (F-1131, ADR
/// 1098). [`Amg::new`] reads nothing but its arguments, so a kept hierarchy is the bits of a new build.
#[derive(Default)]
pub struct AmgCache {
    amg: Option<Amg>,
    builds: usize,
}

impl AmgCache {
    /// The hierarchy of `a` with `settings`: the kept one when its first-level matrix and its settings equal these bit for
    /// bit, else a new build, which is then kept.
    pub fn get(&mut self, a: &CsrMatrix, settings: AmgSettings) -> &Amg {
        let keep = self
            .amg
            .as_ref()
            .is_some_and(|m| same_settings(&m.settings, &settings) && same_bits(&m.levels[0].a, a));
        if !keep {
            self.amg = Some(Amg::new(a, settings));
            self.builds += 1;
        }
        self.amg.as_ref().expect("built above")
    }

    /// Number of hierarchies built so far (diagnostic).
    pub fn builds(&self) -> usize {
        self.builds
    }
}

fn same_bits(x: &CsrMatrix, y: &CsrMatrix) -> bool {
    x.n == y.n
        && x.ncols == y.ncols
        && x.row_ptr == y.row_ptr
        && x.col == y.col
        && x.val.len() == y.val.len()
        && x.val.iter().zip(&y.val).all(|(a, b)| a.to_bits() == b.to_bits())
}

fn same_settings(x: &AmgSettings, y: &AmgSettings) -> bool {
    // destructured so that a new field cannot be left out of the key
    let AmgSettings {
        theta,
        max_coarse,
        max_levels,
        pre_sweeps,
        post_sweeps,
        cycle_index,
        coarse_lu_interchanges_first,
        dominant_rows_out,
    } = *x;
    theta.to_bits() == y.theta.to_bits()
        && max_coarse == y.max_coarse
        && max_levels == y.max_levels
        && pre_sweeps == y.pre_sweeps
        && post_sweeps == y.post_sweeps
        && cycle_index == y.cycle_index
        && coarse_lu_interchanges_first == y.coarse_lu_interchanges_first
        && dominant_rows_out == y.dominant_rows_out
}

fn diag_positions(a: &CsrMatrix) -> Vec<usize> {
    (0..a.n)
        .map(|i| {
            (a.row_ptr[i]..a.row_ptr[i + 1])
                .find(|&k| a.col[k] == i)
                .expect("AMG requires a stored diagonal")
        })
        .collect()
}

/// One Gauss-Seidel sweep (forward or backward).
fn gauss_seidel(a: &CsrMatrix, dpos: &[usize], b: &[f64], x: &mut [f64], forward: bool) {
    let row = |i: usize, x: &mut [f64]| {
        let mut s = b[i];
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let j = a.col[k];
            if j != i {
                s -= a.val[k] * x[j];
            }
        }
        x[i] = s / a.val[dpos[i]];
    };
    if forward {
        for i in 0..a.n {
            row(i, x);
        }
    } else {
        for i in (0..a.n).rev() {
            row(i, x);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::precond::Identity;
    use crate::solvers::cg;
    use crate::vecops::norm2;

    /// 7-point (or 5-point in 2D) Dirichlet Laplacian on an n^d grid.
    pub(crate) fn laplace_grid(n: usize, dim: usize) -> CsrMatrix {
        let total = n.pow(dim as u32);
        let mut rp = vec![0usize; total + 1];
        let mut col = Vec::with_capacity(total * (2 * dim + 1));
        let mut val = Vec::with_capacity(total * (2 * dim + 1));
        for id in 0..total {
            let mut idx = [0usize; 3];
            let mut r = id;
            for d in 0..dim {
                idx[d] = r % n;
                r /= n;
            }
            let stride = |d: usize| n.pow(d as u32);
            for d in (0..dim).rev() {
                if idx[d] > 0 {
                    col.push(id - stride(d));
                    val.push(-1.0);
                }
            }
            col.push(id);
            val.push(2.0 * dim as f64);
            for d in 0..dim {
                if idx[d] + 1 < n {
                    col.push(id + stride(d));
                    val.push(-1.0);
                }
            }
            rp[id + 1] = col.len();
        }
        CsrMatrix {
            n: total,
            ncols: total,
            row_ptr: rp,
            col,
            val,
        }
    }

    fn rhs(n: usize) -> Vec<f64> {
        (0..n).map(|i| 1.0 + ((i * 31) % 17) as f64 / 17.0).collect()
    }

    #[test]
    fn hierarchy_shape_and_dense_lu() {
        let a = laplace_grid(40, 2);
        let amg = Amg::new(&a, AmgSettings::default());
        assert!(amg.n_levels() >= 3);
        assert!(amg.levels.windows(2).all(|w| w[1].a.n < w[0].a.n));
        assert!(amg.operator_complexity() < 1.8, "{}", amg.operator_complexity());
        // dense LU is exact on the coarsest level
        let last = &amg.levels.last().unwrap().a;
        let x: Vec<f64> = (0..last.n).map(|i| (i as f64).sin()).collect();
        let mut b = vec![0.0; last.n];
        last.matvec(&x, &mut b);
        let mut y = vec![0.0; last.n];
        amg.coarse_lu.solve(&b, &mut y);
        assert!(x.iter().zip(&y).all(|(p, q)| (p - q).abs() < 1e-9));
    }

    #[test]
    fn galerkin_operator_matches_definition() {
        let a = laplace_grid(16, 2);
        let (p, r, ac) = build_level(&a, &AmgSettings::default(), 0).unwrap();
        // (R A P) v == R (A (P v))
        let v: Vec<f64> = (0..p.ncols).map(|i| ((i * 7) % 5) as f64 - 2.0).collect();
        let (mut pv, mut apv, mut rapv, mut acv) =
            (vec![0.0; a.n], vec![0.0; a.n], vec![0.0; p.ncols], vec![0.0; p.ncols]);
        p.matvec(&v, &mut pv);
        a.matvec(&pv, &mut apv);
        r.matvec(&apv, &mut rapv);
        ac.matvec(&v, &mut acv);
        assert!(rapv.iter().zip(&acv).all(|(x, y)| (x - y).abs() < 1e-10));
        // the interior row sums of P are 1 (constants are in the range of P away from Dirichlet rows)
        let ones = vec![1.0; p.ncols];
        p.matvec(&ones, &mut pv);
        let interior =
            (0..a.n).filter(|&i| (a.row_ptr[i]..a.row_ptr[i + 1]).map(|k| a.val[k]).sum::<f64>().abs() < 1e-12);
        assert!(interior.clone().count() > 100);
        assert!(interior.into_iter().all(|i| (pv[i] - 1.0).abs() < 1e-12));
    }

    #[test]
    fn mesh_independent_convergence_2d_and_3d() {
        let mut counts = Vec::new();
        for (n, dim) in [(32usize, 2usize), (128, 2), (16, 3), (32, 3), (48, 3)] {
            let a = laplace_grid(n, dim);
            let b = rhs(a.n);
            let amg = Amg::new(
                &a,
                AmgSettings {
                    cycle_index: 2,
                    ..AmgSettings::default()
                },
            );
            let mut x = vec![0.0; a.n];
            let ctl = SolveControl {
                tol_abs: 0.0,
                tol_rel: 1e-8,
                max_iter: 100,
            };
            let st = amg.solve(&b, &mut x, &ctl);
            let mut x2 = vec![0.0; a.n];
            let sc = cg(
                &a,
                &b,
                &mut x2,
                &amg,
                &SolveControl {
                    tol_abs: 0.0,
                    tol_rel: 1e-8,
                    max_iter: 100,
                },
            );
            let mut r = vec![0.0; a.n];
            a.residual(&b, &x, &mut r);
            println!(
                "  level sizes {:?}",
                amg.levels.iter().map(|l| (l.a.n, l.a.nnz())).collect::<Vec<_>>()
            );
            println!(
                "{dim}D n={n} ({} unknowns): {} levels, op. complexity {:.2}, V-cycles {} (rate {:.3}), AMG-CG its {}",
                a.n,
                amg.n_levels(),
                amg.operator_complexity(),
                st.iterations,
                (st.final_residual / st.initial_residual).powf(1.0 / st.iterations as f64),
                sc.iterations
            );
            assert!(st.converged && sc.converged);
            assert!(norm2(&r) <= 1.1e-8 * st.initial_residual);
            counts.push((dim, st.iterations, sc.iterations));
        }
        // plain CG is far slower on the largest grid
        let a = laplace_grid(48, 3);
        let b = rhs(a.n);
        let mut x = vec![0.0; a.n];
        let plain = cg(
            &a,
            &b,
            &mut x,
            &Identity,
            &SolveControl {
                tol_abs: 0.0,
                tol_rel: 1e-8,
                max_iter: 2000,
            },
        );
        assert!(
            plain.iterations > 3 * counts.last().unwrap().2,
            "{} vs {:?}",
            plain.iterations,
            counts
        );
        // AMG-preconditioned CG iteration counts are essentially mesh independent;
        // the stand-alone V-cycle rate degrades only mildly with the number of levels
        for dim in [2, 3] {
            let c: Vec<(usize, usize)> = counts.iter().filter(|c| c.0 == dim).map(|c| (c.1, c.2)).collect();
            assert!(
                c.last().unwrap().1 <= c.first().unwrap().1 + 2,
                "dim {dim} AMG-CG: {c:?}"
            );
            assert!(c.iter().all(|&(v, _)| v <= 20), "dim {dim} V-cycles: {c:?}");
        }
    }

    #[test]
    fn works_as_preconditioner_for_nonsymmetric() {
        use crate::precond::Ilu0;
        use crate::solvers::bicgstab;
        let mut a = laplace_grid(40, 2);
        // add upwind-like convection x-direction: -1.5 on west neighbour, +0.5 on east
        for i in 0..a.n {
            for k in a.row_ptr[i]..a.row_ptr[i + 1] {
                if a.col[k] + 1 == i {
                    a.val[k] -= 0.5;
                }
                if a.col[k] == i + 1 {
                    a.val[k] += 0.5;
                }
            }
        }
        let b = rhs(a.n);
        let amg = Amg::new(&a, AmgSettings::default());
        let ctl = SolveControl {
            tol_abs: 0.0,
            tol_rel: 1e-8,
            max_iter: 200,
        };
        let mut x = vec![0.0; a.n];
        let st = bicgstab(&a, &b, &mut x, &amg, &ctl);
        let mut y = vec![0.0; a.n];
        let st_ilu = bicgstab(&a, &b, &mut y, &Ilu0::new(&a), &ctl);
        println!(
            "nonsymmetric 40x40: AMG-BiCGStab {} its, ILU0-BiCGStab {} its",
            st.iterations, st_ilu.iterations
        );
        assert!(st.converged && st.iterations < 30);
    }

    #[test]
    #[ignore = "1M unknowns: run with cargo test --release -p rcfd-linalg -- --ignored --nocapture"]
    fn poisson_one_million_cells() {
        let a = laplace_grid(100, 3);
        assert_eq!(a.n, 1_000_000);
        let b = rhs(a.n);
        let t0 = std::time::Instant::now();
        let amg = Amg::new(
            &a,
            AmgSettings {
                cycle_index: 2,
                ..AmgSettings::default()
            },
        );
        let t_setup = t0.elapsed().as_secs_f64();
        let mut x = vec![0.0; a.n];
        let t1 = std::time::Instant::now();
        let ctl = SolveControl {
            tol_abs: 0.0,
            tol_rel: 1e-8,
            max_iter: 100,
        };
        let st = amg.solve(&b, &mut x, &SolveControl { tol_rel: 1e-6, ..ctl });
        let t_vcycle = t1.elapsed().as_secs_f64();
        let mut y = vec![0.0; a.n];
        let t2 = std::time::Instant::now();
        let pc = cg(&a, &b, &mut y, &amg, &ctl);
        println!(
            "1M-cell Poisson: {} levels, op. complexity {:.2}, setup {:.1}s; stand-alone {} W(1,1)-cycles to 1e-6 in {:.1}s (rate {:.3}); AMG-CG {} iterations in {:.1}s",
            amg.n_levels(),
            amg.operator_complexity(),
            t_setup,
            st.iterations,
            t_vcycle,
            (st.final_residual / st.initial_residual).powf(1.0 / st.iterations as f64),
            pc.iterations,
            t2.elapsed().as_secs_f64()
        );
        assert!(pc.converged && pc.iterations < 15, "{pc:?}");
        assert!(st.converged && st.iterations < 15, "{st:?}");
    }

    /// A box of `n[0] x n[1] x n[2]` cells of unit length and width, `h` high at both ends of the second direction and `growth`
    /// times higher from cell to cell; a fixed value on one side (F-1813).
    fn layered_box(n: [usize; 3], h: f64, growth: f64) -> CsrMatrix {
        let height: Vec<f64> = (0..n[1]).map(|j| h * growth.powi(j.min(n[1] - 1 - j) as i32)).collect();
        let id = |i: usize, j: usize, k: usize| i + n[0] * (j + n[1] * k);
        let mut t = Vec::new();
        let mut join = |a: usize, b: usize, c: f64| t.extend([(a, a, c), (b, b, c), (a, b, -c), (b, a, -c)]);
        for k in 0..n[2] {
            for (j, &h) in height.iter().enumerate() {
                for i in 0..n[0] {
                    if i + 1 < n[0] {
                        join(id(i, j, k), id(i + 1, j, k), h);
                    }
                    if k + 1 < n[2] {
                        join(id(i, j, k), id(i, j, k + 1), h);
                    }
                    if j + 1 < n[1] {
                        join(id(i, j, k), id(i, j + 1, k), 2.0 / (h + height[j + 1]));
                    }
                }
            }
        }
        for k in 0..n[2] {
            for (j, &h) in height.iter().enumerate() {
                t.push((id(0, j, k), id(0, j, k), 2.0 * h));
            }
        }
        CsrMatrix::from_triplets(n[0] * n[1] * n[2], t)
    }

    /// One cycle from zero on a fixed right-hand side, as bits.
    fn cycle_bits(amg: &Amg) -> Vec<u64> {
        let n = amg.levels[0].a.n;
        let mut x = vec![0.0; n];
        amg.vcycle(&rhs(n), &mut x);
        x.iter().map(|v| v.to_bits()).collect()
    }

    fn zeros_of(amg: &Amg) -> usize {
        let of = |l: &Level| l.a.val.iter().filter(|v| **v == 0.0).count();
        amg.levels.iter().map(of).sum()
    }

    /// The very same hierarchy, zeros and NaN included.
    fn assert_same_hierarchy(x: &Amg, y: &Amg) {
        assert_eq!(x.levels.len(), y.levels.len());
        assert!(x.levels.iter().zip(&y.levels).all(|(x, y)| same_bits(&x.a, &y.a)));
        assert_eq!(cycle_bits(x), cycle_bits(y));
    }

    /// ADR 1869 G-1, G-2 (F-1813): thin layers do not fill the coarse levels, and the zeros that are gone changed nothing.
    #[test]
    fn g1_g2_thin_layers_leave_the_coarse_levels_sparse() {
        let a = layered_box([16, 12, 16], 1e-3, 1.5);
        let set = AmgSettings {
            max_coarse: 40,
            ..Default::default()
        };
        let (amg, before) = (Amg::new(&a, set), Amg::build(&a, set, true).unwrap());
        let (now, then) = (amg.operator_complexity(), before.operator_complexity());
        println!("G-1 operator complexity {now:.2}, with the zeros {then:.2}");
        assert!(now <= 3.0, "G-1: {now}");
        assert!(then > 2.0 * now, "the case has no zeros to leave out: {then}");
        assert_eq!(amg.levels.len(), before.levels.len());
        for (x, y) in amg.levels.iter().zip(&before.levels) {
            for i in 0..x.a.n {
                let row = |m: &CsrMatrix| -> Vec<(usize, u64)> {
                    let r = m.row_ptr[i]..m.row_ptr[i + 1];
                    let kept = r.filter(|&k| m.val[k] != 0.0);
                    kept.map(|k| (m.col[k], m.val[k].to_bits())).collect()
                };
                assert_eq!(row(&x.a), row(&y.a), "G-2: row {i}");
            }
        }
        assert!(cycle_bits(&amg) == cycle_bits(&before), "G-2: the cycle");
    }

    /// ADR 1869 G-3 (F-1813): where the strength limit is zero a stored zero counts as strong, so the zeros stay. First with
    /// diagonals whose product underflows, which gives a finite hierarchy, then with a row whose own diagonal is zero.
    #[test]
    fn g3_zeros_stay_where_the_strength_limit_is_zero() {
        let set = AmgSettings {
            max_coarse: 40,
            ..Default::default()
        };
        let mut a = layered_box([8, 12, 8], 1e-3, 1.5);
        a.val.iter_mut().for_each(|v| *v *= 1e-170);
        let (amg, before) = (Amg::new(&a, set), Amg::build(&a, set, true).unwrap());
        assert!(Amg::build(&a, set, false).is_none());
        assert_same_hierarchy(&amg, &before);

        let mut a = layered_box([8, 12, 8], 1e-3, 1.5);
        let k = diag_positions(&a)[100];
        a.val[k] = 0.0;
        assert!(Amg::build(&a, set, false).is_none());
        assert_same_hierarchy(&Amg::new(&a, set), &Amg::build(&a, set, true).unwrap());
    }

    /// ADR 1869 G-4 (F-1813): a pair of cells beside the mesh whose weights cancel to exactly zero. Without its zeros the
    /// pair's coarse row has no diagonal at all; the hierarchy is then that of before.
    #[test]
    fn g4_a_coarse_diagonal_that_only_a_zero_stores() {
        let (n, set) = (
            100,
            AmgSettings {
                max_coarse: 40,
                ..Default::default()
            },
        );
        // `more`: added to one diagonal of the grid, so that the search has several tries at a rounding that gives zero
        let with_pair = |f: f64, more: f64| {
            let grid = laplace_grid(10, 2);
            let of = |i: usize| (grid.row_ptr[i]..grid.row_ptr[i + 1]).map(move |k| (i, k));
            let mut t: Vec<_> = (0..n)
                .flat_map(of)
                .map(|(i, k)| (i, grid.col[k], grid.val[k]))
                .collect();
            t.extend([
                (0, 0, more),
                (n, n, 1.0),
                (n + 1, n + 1, 1.0),
                (n, n + 1, f),
                (n + 1, n, f),
            ]);
            CsrMatrix::from_triplets(n + 2, t)
        };
        // all connections are strong, so the filtered matrix is the matrix: omega (1 + f) = 1 makes the weights cancel
        let next = |a: &CsrMatrix| spectral_radius_dinv_a(a, &a.val, &a.diag()) / (4.0 / 3.0) - 1.0;
        let cancels = |a: &CsrMatrix| {
            let (p, _, _) = build_level(a, &set, 0).unwrap();
            p.row_ptr[n] == p.row_ptr[n + 2]
        };
        let mut tries = (0..60).flat_map(|m| {
            let more = m as f64 * 1e-3;
            let f = (0..40).fold(0.4, |f, _| next(&with_pair(f, more)));
            (0..9).map(move |k| with_pair(f64::from_bits(f.to_bits() + k - 4), more))
        });
        let a = tries.find(cancels).expect("a pair whose weights cancel");
        let (_, _, coarse) = build_level(&a, &set, 0).unwrap();
        assert!(
            (0..coarse.n).any(|i| coarse.row_ptr[i] == coarse.row_ptr[i + 1]),
            "a coarse row without a diagonal"
        );
        let before = Amg::build(&a, set, true).unwrap();
        assert!(zeros_of(&before) > 0);
        assert!(Amg::build(&a, set, false).is_none());
        assert_same_hierarchy(&Amg::new(&a, set), &before);
    }
}
