//! Preconditioners: identity, Jacobi, diagonal incomplete Cholesky (DIC) on
//! LDU matrices, and ILU(0) on CSR matrices.

use crate::matrix::{CsrMatrix, LduMatrix};
use crate::rows::{CsrSweeps, FaceRows};
use crate::vecops::{each_entry, map_indexed};
use crate::wave::{read, Shared, Triangles, Work};
use rcfd_core::cancel::step;
use std::sync::Arc;

/// Approximate inverse application `z = M^-1 r`.
pub trait Preconditioner: Sync {
    /// Apply the preconditioner.
    fn apply(&self, r: &[f64], z: &mut [f64]);
}

/// No preconditioning.
pub struct Identity;

impl Preconditioner for Identity {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        z.copy_from_slice(r);
    }
}

/// Diagonal scaling.
pub struct Jacobi {
    inv: Vec<f64>,
}

impl Jacobi {
    /// Build from a diagonal (zero entries are treated as 1).
    pub fn new(diag: &[f64]) -> Self {
        Jacobi {
            inv: diag.iter().map(|&d| if d != 0.0 { 1.0 / d } else { 1.0 }).collect(),
        }
    }
}

impl Preconditioner for Jacobi {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        for ((zi, ri), di) in z.iter_mut().zip(r).zip(&self.inv) {
            *zi = ri * di;
        }
    }
}

/// Diagonal-based incomplete Cholesky (DIC) for symmetric LDU matrices whose
/// faces are ordered by owner then neighbour (as produced by `rcfd-mesh`).
pub struct Ic0 {
    r_d: Vec<f64>,
    lower: Vec<usize>,
    upper_idx: Vec<usize>,
    /// `r_d[upper[f]] * a_f`, the factor of the forward sweep (ADR 0943 D2b: the product the sweep formed first, so the
    /// bits are those of before).
    fwd: Vec<f64>,
    /// `r_d[lower[f]] * a_f`, the factor of the backward sweep.
    bwd: Vec<f64>,
    /// The sweeps by cell on several threads (F-1185, ADR 1473 D1), in which case `lower` to `bwd` are empty.
    rows: Option<Ic0Rows>,
}

struct Ic0Rows {
    faces: Arc<FaceRows>,
    /// `fwd` and `bwd` in the order of the sweeps.
    before: Vec<f64>,
    after: Vec<f64>,
    work: Work,
}

impl Ic0 {
    /// Factorise a symmetric positive definite matrix.
    pub fn new(m: &LduMatrix) -> Self {
        if let Some(faces) = FaceRows::for_short_loops(&m.addr) {
            if let Some(t) = faces.sweeps(&m.addr) {
                return Ic0::by_cell(m, &faces, t);
            }
        }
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
        Ic0 {
            r_d,
            lower: m.addr.lower.clone(),
            upper_idx: m.addr.upper.clone(),
            fwd,
            bwd,
            rows: None,
        }
    }

    /// The factor of the face loop, computed by cell in tiles.
    fn by_cell(m: &LduMatrix, faces: &Arc<FaceRows>, t: &Triangles) -> Self {
        let a = |f: usize| m.upper[f];
        let work = Work::new(m.addr.n);
        let mut r_d = vec![0.0; m.addr.n];
        work.with(|x| {
            t.wave.sweep(x, true, |p, i, x| {
                let (owners, r) = t.before.row(p);
                let d = owners.iter().zip(t.before.numbers(r)).fold(m.diag[i], |d, (&l, &f)| {
                    d - a(f as usize) * a(f as usize) / x.get(l as usize)
                });
                x.set(i, d);
            });
            read(x, &mut r_d);
        });
        each_entry(&mut r_d, |_, d| *d = 1.0 / *d);
        let rows = Ic0Rows {
            faces: faces.clone(),
            before: t.before.values(|f| r_d[m.addr.upper[f]] * a(f)),
            after: t.after.values(|f| r_d[m.addr.lower[f]] * a(f)),
            work,
        };
        Ic0 {
            r_d,
            lower: Vec::new(),
            upper_idx: Vec::new(),
            fwd: Vec::new(),
            bwd: Vec::new(),
            rows: Some(rows),
        }
    }

    /// Whether the sweeps run in tiles on several threads (diagnostic, F-1185).
    pub fn in_tiles(&self) -> bool {
        self.rows.is_some()
    }
}

/// The sweeps of [`Ic0`] on one thread. The lists come as slices, not as fields: an `Ic0` holds a lock, so through `&self`
/// the compiler would read the place of each list again after every write to `z` (ADR 1473, addendum 7).
fn ic0_by_face(r_d: &[f64], [lower, upper]: [&[usize]; 2], [fwd, bwd]: [&[f64]; 2], r: &[f64], z: &mut [f64]) {
    for i in 0..z.len() {
        z[i] = r_d[i] * r[i];
    }
    for f in 0..fwd.len() {
        let (l, u) = (lower[f], upper[f]);
        z[u] -= fwd[f] * z[l];
    }
    for f in (0..bwd.len()).rev() {
        let (l, u) = (lower[f], upper[f]);
        z[l] -= bwd[f] * z[u];
    }
}

impl Preconditioner for Ic0 {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        if let Some(s) = &self.rows {
            let t = s.faces.kept_sweeps().expect("made by `Ic0::new`");
            s.work.with(|x| {
                t.wave.sweep(x, true, |p, i, x| {
                    x.set(i, t.before.take(p, &s.before, self.r_d[i] * r[i], x));
                });
                t.wave
                    .sweep(x, false, |p, i, x| x.set(i, t.after.take(p, &s.after, x.get(i), x)));
                read(x, z);
            });
            return;
        }
        ic0_by_face(&self.r_d, [&self.lower, &self.upper_idx], [&self.fwd, &self.bwd], r, z);
    }
}

/// Incomplete LU with zero fill on a CSR matrix with sorted columns.
pub struct Ilu0 {
    n: usize,
    row_ptr: Vec<usize>,
    col: Vec<usize>,
    lu: Vec<f64>,
    diag_pos: Vec<usize>,
    /// The sweeps in tiles on several threads (F-1185, ADR 1473 D1), in which case the lists above are empty.
    rows: Option<Ilu0Rows>,
}

struct Ilu0Rows {
    pattern: Arc<CsrSweeps>,
    /// The entries of `lu` before and after the diagonal, in the order of the sweeps.
    before: Vec<f64>,
    after: Vec<f64>,
    diag: Vec<f64>,
    work: Work,
}

impl Ilu0Rows {
    /// The factor of the loop over the rows, computed in tiles with the kept lists of what the loop finds by `pos`.
    fn new(a: &CsrMatrix, diag_pos: &[usize], pattern: &Arc<CsrSweeps>) -> Option<Self> {
        let t = &pattern.sweeps;
        let (ptr, hits) = pattern.hits(a, diag_pos)?;
        let lu = Work::of(&a.val);
        Some(lu.with(|lu| {
            t.wave.sweep(lu, true, |_, i, lu| {
                let mut hits = hits[ptr[i] as usize..ptr[i + 1] as usize].iter().peekable();
                for l in a.row_ptr[i]..diag_pos[i] {
                    let factor = lu.get(l) / lu.get(diag_pos[a.col[l]]);
                    lu.set(l, factor);
                    while let Some(&[p, _, u]) = hits.next_if(|h| h[1] as usize == l) {
                        lu.set(p as usize, lu.get(p as usize) - factor * lu.get(u as usize));
                    }
                }
            });
            let value = |k: usize| Shared(lu).get(k);
            Ilu0Rows {
                before: t.before.values(value),
                after: t.after.values(value),
                diag: map_indexed(a.n, |i| value(diag_pos[i])),
                work: Work::new(a.n),
                pattern: pattern.clone(),
            }
        }))
    }
}

impl Ilu0 {
    /// Factorise `a` (every row must contain its diagonal).
    pub fn new(a: &CsrMatrix) -> Self {
        let n = a.n;
        let diag_pos: Vec<usize> = (0..n)
            .map(|i| {
                (a.row_ptr[i]..a.row_ptr[i + 1])
                    .find(|&j| a.col[j] == i)
                    .expect("ILU(0) requires a stored diagonal in every row")
            })
            .collect();
        if let Some(pattern) = CsrSweeps::of(a, &diag_pos, true) {
            if let Some(rows) = Ilu0Rows::new(a, &diag_pos, &pattern) {
                return Ilu0 {
                    n,
                    row_ptr: Vec::new(),
                    col: Vec::new(),
                    lu: Vec::new(),
                    diag_pos: Vec::new(),
                    rows: Some(rows),
                };
            }
        }
        let mut lu = a.val.clone();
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
        Ilu0 {
            n,
            row_ptr: a.row_ptr.clone(),
            col: a.col.clone(),
            lu,
            diag_pos,
            rows: None,
        }
    }

    /// Whether the sweeps run in tiles on several threads (diagnostic, F-1185).
    pub fn in_tiles(&self) -> bool {
        self.rows.is_some()
    }
}

impl Preconditioner for Ilu0 {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        if let Some(s) = &self.rows {
            let t = &s.pattern.sweeps;
            s.work.with(|x| {
                t.wave
                    .sweep(x, true, |p, i, x| x.set(i, t.before.take(p, &s.before, r[i], x)));
                t.wave.sweep(x, false, |p, i, x| {
                    x.set(i, t.after.take(p, &s.after, x.get(i), x) / s.diag[i]);
                });
                read(x, z);
            });
            return;
        }
        // slices, for the reason given at `ic0_by_face`
        let (n, row_ptr, col, lu, diag_pos) = (
            self.n,
            &self.row_ptr[..],
            &self.col[..],
            &self.lu[..],
            &self.diag_pos[..],
        );
        for i in 0..n {
            let mut s = r[i];
            for j in row_ptr[i]..diag_pos[i] {
                s -= lu[j] * z[col[j]];
            }
            z[i] = s;
        }
        for i in (0..n).rev() {
            let mut s = z[i];
            for j in diag_pos[i] + 1..row_ptr[i + 1] {
                s -= lu[j] * z[col[j]];
            }
            z[i] = s / lu[diag_pos[i]];
        }
    }
}

/// Coefficients of the Chebyshev polynomial preconditioner of `D^-1 A` (Saad, "Iterative Methods for Sparse Linear
/// Systems", Algorithm 12.1, started from a zero iterate). Shared by the host preconditioner and the device
/// implementation so that both use the very same scalars.
#[derive(Debug, Clone)]
pub struct ChebyshevCoeffs {
    /// Inverse diagonal (a zero diagonal counts as 1).
    pub dinv: Vec<f64>,
    /// Centre of the eigenvalue interval of `D^-1 A`.
    pub theta: f64,
    /// Number of terms (`degree - 1` matrix products per application).
    pub degree: usize,
    /// For step `i + 1`: `(c1, c2)` with `d_{i+1} = c1 d_i + c2 r_{i+1}`.
    pub steps: Vec<(f64, f64)>,
}

impl ChebyshevCoeffs {
    /// Build for a CSR matrix. The interval is `[lmax/30, lmax]` with `lmax` the Gershgorin bound
    /// `max_i sum_j |a_ij| / |a_ii|`. Returns `None` for an empty matrix or a non-finite bound.
    pub fn new(a: &CsrMatrix, degree: usize) -> Option<Self> {
        let degree = degree.max(1);
        let diag = a.diag();
        let dinv: Vec<f64> = diag.iter().map(|&d| if d != 0.0 { 1.0 / d } else { 1.0 }).collect();
        let mut lmax = 0.0f64;
        for i in 0..a.n {
            let s: f64 = (a.row_ptr[i]..a.row_ptr[i + 1]).map(|k| a.val[k].abs()).sum();
            lmax = lmax.max(s * dinv[i].abs());
        }
        if !(lmax.is_finite() && lmax > 0.0) {
            return None;
        }
        let lmin = lmax / 30.0;
        let theta = 0.5 * (lmax + lmin);
        let delta = 0.5 * (lmax - lmin);
        let sigma1 = theta / delta;
        let mut rho = 1.0 / sigma1;
        let mut steps = Vec::with_capacity(degree.saturating_sub(1));
        for _ in 1..degree {
            let rho_new = 1.0 / (2.0 * sigma1 - rho);
            steps.push((rho_new * rho, 2.0 * rho_new / delta));
            rho = rho_new;
        }
        Some(ChebyshevCoeffs {
            dinv,
            theta,
            degree,
            steps,
        })
    }
}

/// Chebyshev polynomial preconditioner of the Jacobi-scaled operator (fixed polynomial, so it is a legal
/// preconditioner for CG on symmetric positive definite matrices). Host twin of the device preconditioner.
pub struct Chebyshev {
    a: CsrMatrix,
    c: ChebyshevCoeffs,
}

impl Chebyshev {
    /// Build with `degree` terms (`degree - 1` matrix products per application); `None` if the matrix has no
    /// usable spectral bound (see [`ChebyshevCoeffs::new`]).
    pub fn new(a: &CsrMatrix, degree: usize) -> Option<Self> {
        Some(Chebyshev {
            c: ChebyshevCoeffs::new(a, degree)?,
            a: a.clone(),
        })
    }
}

impl Preconditioner for Chebyshev {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        let n = self.a.n;
        let c = &self.c;
        let mut rc: Vec<f64> = (0..n).map(|i| c.dinv[i] * r[i]).collect();
        let mut d: Vec<f64> = rc.iter().map(|v| v / c.theta).collect();
        let mut t = vec![0.0; n];
        z.iter_mut().for_each(|v| *v = 0.0);
        for i in 0..c.degree {
            for k in 0..n {
                z[k] += d[k];
            }
            if i + 1 < c.degree {
                self.a.matvec(&d, &mut t);
                let (c1, c2) = c.steps[i];
                for k in 0..n {
                    rc[k] -= c.dinv[k] * t[k];
                    d[k] = c1 * d[k] + c2 * rc[k];
                }
            }
        }
    }
}

/// Refusal of a preconditioner of ADR 0282 (block Jacobi, incomplete Cholesky).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PrecondError {
    /// The matrix is not square.
    NotSquare {
        /// Rows.
        rows: usize,
        /// Columns.
        cols: usize,
    },
    /// A row has no stored diagonal entry.
    MissingDiagonal {
        /// The row.
        row: usize,
    },
    /// A diagonal entry is not positive.
    NonPositiveDiagonal {
        /// The row.
        row: usize,
        /// Its value.
        value: f64,
    },
    /// A stored value is not finite.
    NonFinite {
        /// Its row.
        row: usize,
        /// Its column.
        col: usize,
    },
    /// The block partition is not `0 = p_0 < p_1 < ... = n`.
    InvalidBlocks {
        /// What is wrong.
        reason: String,
    },
    /// A diagonal block is not positive definite (Cholesky pivot not positive and finite).
    BlockNotPositive {
        /// The block.
        block: usize,
        /// The global row of the failing pivot.
        row: usize,
        /// The pivot.
        pivot: f64,
    },
    /// No shift within the allowed attempts gave positive pivots.
    NoShift {
        /// Attempts made.
        attempts: usize,
        /// The last shift tried.
        last_shift: f64,
        /// Every breakdown, in order.
        breakdowns: Vec<IcBreakdown>,
    },
}

impl std::fmt::Display for PrecondError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PrecondError::NotSquare { rows, cols } => write!(f, "the matrix is not square ({rows} x {cols})"),
            PrecondError::MissingDiagonal { row } => write!(f, "row {row} has no stored diagonal entry"),
            PrecondError::NonPositiveDiagonal { row, value } => {
                write!(f, "row {row}: diagonal {value:e} is not positive")
            }
            PrecondError::NonFinite { row, col } => write!(f, "entry ({row}, {col}) is not finite"),
            PrecondError::InvalidBlocks { reason } => write!(f, "invalid block partition: {reason}"),
            PrecondError::BlockNotPositive { block, row, pivot } => write!(
                f,
                "diagonal block {block} is not positive definite (pivot {pivot:e} at row {row})"
            ),
            PrecondError::NoShift {
                attempts,
                last_shift,
                breakdowns,
            } => {
                write!(
                    f,
                    "incomplete Cholesky broke down in all {attempts} attempts (last shift {last_shift:e}"
                )?;
                if let Some(b) = breakdowns.last() {
                    write!(f, ", pivot {:e} at row {}", b.pivot, b.row)?;
                }
                write!(f, ")")
            }
        }
    }
}

impl std::error::Error for PrecondError {}

/// Block Jacobi: the inverse of the diagonal blocks of a CSR matrix, each factored by Cholesky (ADR 0282 D2).
#[derive(Debug, Clone)]
pub struct BlockJacobi {
    block_ptr: Vec<usize>,
    /// Per block, the lower Cholesky factor, dense row-major, at `offset[b]`.
    factor: Vec<f64>,
    offset: Vec<usize>,
}

impl BlockJacobi {
    /// Blocks of `size` consecutive rows (the last one shorter).
    pub fn uniform(a: &CsrMatrix, size: usize) -> Result<Self, PrecondError> {
        if size == 0 {
            return Err(PrecondError::InvalidBlocks {
                reason: "block size 0".to_string(),
            });
        }
        let mut ptr: Vec<usize> = (0..a.n).step_by(size).collect();
        ptr.push(a.n);
        BlockJacobi::new(a, &ptr)
    }

    /// Blocks given by `block_ptr` (`block_ptr[0] = 0`, strictly increasing, last entry `n`).
    pub fn new(a: &CsrMatrix, block_ptr: &[usize]) -> Result<Self, PrecondError> {
        if a.n != a.ncols {
            return Err(PrecondError::NotSquare {
                rows: a.n,
                cols: a.ncols,
            });
        }
        let n = a.n;
        if block_ptr.first() != Some(&0) || block_ptr.last() != Some(&n) || (n > 0 && block_ptr.len() < 2) {
            return Err(PrecondError::InvalidBlocks {
                reason: format!("must start at 0 and end at {n}"),
            });
        }
        if let Some(w) = block_ptr.windows(2).find(|w| w[1] <= w[0]) {
            return Err(PrecondError::InvalidBlocks {
                reason: format!("not strictly increasing at {} -> {}", w[0], w[1]),
            });
        }
        let mut factor = Vec::new();
        let mut offset = Vec::with_capacity(block_ptr.len());
        for (b, w) in block_ptr.windows(2).enumerate() {
            let (lo, hi) = (w[0], w[1]);
            let m = hi - lo;
            let mut c = vec![0.0; m * m];
            for i in lo..hi {
                for k in a.row_ptr[i]..a.row_ptr[i + 1] {
                    let j = a.col[k];
                    if !a.val[k].is_finite() {
                        return Err(PrecondError::NonFinite { row: i, col: j });
                    }
                    if (lo..hi).contains(&j) {
                        c[(i - lo) * m + (j - lo)] = a.val[k];
                    }
                }
            }
            // Cholesky in place on the lower triangle: C C^T = B.
            for i in 0..m {
                for j in 0..=i {
                    let mut s = c[i * m + j];
                    for k in 0..j {
                        s -= c[i * m + k] * c[j * m + k];
                    }
                    if i == j {
                        if !(s > 0.0 && s.is_finite()) {
                            return Err(PrecondError::BlockNotPositive {
                                block: b,
                                row: lo + i,
                                pivot: s,
                            });
                        }
                        c[i * m + i] = s.sqrt();
                    } else {
                        c[i * m + j] = s / c[j * m + j];
                    }
                }
            }
            offset.push(factor.len());
            factor.extend_from_slice(&c);
        }
        Ok(BlockJacobi {
            block_ptr: block_ptr.to_vec(),
            factor,
            offset,
        })
    }

    /// Number of blocks.
    pub fn n_blocks(&self) -> usize {
        self.block_ptr.len().saturating_sub(1)
    }
}

impl Preconditioner for BlockJacobi {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        for (b, w) in self.block_ptr.windows(2).enumerate() {
            let (lo, m) = (w[0], w[1] - w[0]);
            let c = &self.factor[self.offset[b]..self.offset[b] + m * m];
            for i in 0..m {
                let mut s = r[lo + i];
                for k in 0..i {
                    s -= c[i * m + k] * z[lo + k];
                }
                z[lo + i] = s / c[i * m + i];
            }
            for i in (0..m).rev() {
                let mut s = z[lo + i];
                for k in i + 1..m {
                    s -= c[k * m + i] * z[lo + k];
                }
                z[lo + i] = s / c[i * m + i];
            }
        }
    }
}

/// Options of the shifted incomplete Cholesky factorisation (ADR 0282 D3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcOptions {
    /// Shift of the first attempt (the diagonal is `(1 + shift) a_ii`).
    pub initial_shift: f64,
    /// The first non-zero shift after a breakdown; each later breakdown doubles the shift.
    pub shift_step: f64,
    /// A pivot `d_i` is a breakdown unless `d_i > pivot_tolerance (1 + shift) a_ii`.
    pub pivot_tolerance: f64,
    /// Attempts before the factorisation is refused.
    pub max_attempts: usize,
}

impl Default for IcOptions {
    fn default() -> Self {
        IcOptions {
            initial_shift: 0.0,
            shift_step: 1e-3,
            pivot_tolerance: 1e-10,
            max_attempts: 64,
        }
    }
}

/// One failed attempt of the incomplete Cholesky factorisation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcBreakdown {
    /// The shift of the attempt.
    pub shift: f64,
    /// The row of the failing pivot.
    pub row: usize,
    /// The pivot.
    pub pivot: f64,
    /// The shifted diagonal `(1 + shift) a_ii` of that row.
    pub diagonal: f64,
}

/// Incomplete Cholesky `L D L^T` with zero fill on the lower triangle of a symmetric CSR matrix, with the diagonal shift
/// `A + alpha diag(A)` raised on breakdown (ADR 0282 D3; Meijerink and van der Vorst 1977, Manteuffel 1980).
#[derive(Debug, Clone)]
pub struct IncompleteCholesky {
    n: usize,
    /// Strictly lower part of `L` (unit diagonal not stored), rows with sorted columns.
    row_ptr: Vec<usize>,
    col: Vec<u32>,
    l: Vec<f64>,
    inv_d: Vec<f64>,
    d: Vec<f64>,
    shift: f64,
    attempts: usize,
    breakdowns: Vec<IcBreakdown>,
}

impl IncompleteCholesky {
    /// Factorise; see [`IcOptions`].
    pub fn new(a: &CsrMatrix, options: &IcOptions) -> Result<Self, PrecondError> {
        Self::with_fill(a, 0, options)
    }

    /// The shift `alpha` of the factor (`L D L^T ~ A + alpha diag(A)`).
    pub fn shift(&self) -> f64 {
        self.shift
    }

    /// Attempts made (1 when the first one succeeded).
    pub fn attempts(&self) -> usize {
        self.attempts
    }

    /// The failed attempts, in order.
    pub fn breakdowns(&self) -> &[IcBreakdown] {
        &self.breakdowns
    }

    /// The pivots `d_i`.
    pub fn pivots(&self) -> &[f64] {
        &self.d
    }
}

/// One attempt with the given shift; on breakdown the row and the pivot. `l` holds the values of the matrix at the positions
/// of the factor and takes those of the factor: each is read just before it is replaced (F-1671, ADR 1753 D3).
#[allow(clippy::too_many_arguments)]
fn ic_attempt(
    n: usize,
    row_ptr: &[usize],
    col: &[u32],
    diag: &[f64],
    shift: f64,
    tol: f64,
    marker: &mut [usize],
    l: &mut [f64],
    d: &mut [f64],
) -> Result<(), (usize, f64)> {
    for i in 0..n {
        step(i);
        let (lo, hi) = (row_ptr[i], row_ptr[i + 1]);
        for p in lo..hi {
            marker[col[p] as usize] = p;
        }
        let mut di = (1.0 + shift) * diag[i];
        let dshift = di;
        for p in lo..hi {
            let k = col[p] as usize;
            let mut s = l[p];
            for q in row_ptr[k]..row_ptr[k + 1] {
                let j = col[q] as usize;
                let mp = marker[j];
                if mp != usize::MAX && mp < p {
                    s -= l[mp] * d[j] * l[q];
                }
            }
            let lik = s / d[k];
            l[p] = lik;
            di -= lik * lik * d[k];
        }
        for p in lo..hi {
            marker[col[p] as usize] = usize::MAX;
        }
        if di.is_nan() || di <= tol * dshift {
            return Err((i, di));
        }
        d[i] = di;
    }
    Ok(())
}

impl Preconditioner for IncompleteCholesky {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        for i in 0..self.n {
            let mut s = r[i];
            for p in self.row_ptr[i]..self.row_ptr[i + 1] {
                s -= self.l[p] * z[self.col[p] as usize];
            }
            z[i] = s;
        }
        for i in 0..self.n {
            z[i] *= self.inv_d[i];
        }
        for i in (0..self.n).rev() {
            let xi = z[i];
            for p in self.row_ptr[i]..self.row_ptr[i + 1] {
                z[self.col[p] as usize] -= self.l[p] * xi;
            }
        }
    }
}

/// The strictly lower pattern (row pointers, sorted columns) of the incomplete Cholesky factor of `a` with fill up to
/// `level` (ADR 0357 D1): the stored entries of the lower triangle have level 0; eliminating `k` gives `(i, j)`, `i, j >
/// k`, the level `lev(i, k) + lev(k, j) + 1`, the minimum over `k` is kept, and positions of level `<= level` are kept
/// (ILU(p) of Watts 1981, Saad section 10.3.3, on the symmetric pattern). `level = 0` is the stored lower pattern.
pub fn ic_fill_pattern(a: &CsrMatrix, level: usize) -> (Vec<usize>, Vec<usize>) {
    let (row_ptr, col) = fill_pattern(a, level);
    (row_ptr, col.into_iter().map(|j| j as usize).collect())
}

/// [`ic_fill_pattern`] with columns of 4 bytes (F-1671, ADR 1753 D1, D2).
fn fill_pattern(a: &CsrMatrix, level: usize) -> (Vec<usize>, Vec<u32>) {
    assert!(
        u32::try_from(a.n).is_ok(),
        "incomplete factor: more unknowns than 32 bits number"
    );
    if level > 1 {
        return deep_pattern(a, level);
    }
    let lower = |i: usize| {
        a.col[a.row_ptr[i]..a.row_ptr[i + 1]]
            .iter()
            .copied()
            .filter(move |&j| j < i)
    };
    // the stored rows below the diagonal of each column, ascending
    let mut start = vec![0usize; a.n + 1];
    for j in (0..a.n).filter(|_| level == 1).flat_map(lower) {
        start[j + 1] += 1;
    }
    for j in 0..a.n {
        start[j + 1] += start[j];
    }
    let mut rows = vec![0u32; start[a.n]];
    let mut next = start.clone();
    for i in (0..a.n).filter(|_| level == 1) {
        for j in lower(i) {
            rows[next[j]] = i as u32;
            next[j] += 1;
        }
    }
    drop(next);
    // calls `take` once for each column of row `i`, in no order; `seen` holds the last row that met a column
    let row = |i: usize, seen: &mut [u32], take: &mut dyn FnMut(u32)| {
        let mut meet = |j: usize| {
            if std::mem::replace(&mut seen[j], i as u32) != i as u32 {
                take(j as u32);
            }
        };
        lower(i).for_each(&mut meet);
        for k in lower(i).filter(|_| level == 1) {
            let below = rows[start[k]..start[k + 1]].iter().map(|&j| j as usize);
            below.take_while(|&j| j < i).for_each(&mut meet);
        }
    };
    // twice, so that the columns get their room at once
    let mut seen = vec![u32::MAX; a.n];
    let mut row_ptr = Vec::with_capacity(a.n + 1);
    row_ptr.push(0);
    let mut entries = 0;
    for i in 0..a.n {
        step(i);
        row(i, &mut seen, &mut |_| entries += 1);
        row_ptr.push(entries);
    }
    seen.fill(u32::MAX);
    let mut col = Vec::with_capacity(entries);
    for i in 0..a.n {
        step(i);
        row(i, &mut seen, &mut |j| col.push(j));
        col[row_ptr[i]..].sort_unstable();
    }
    (row_ptr, col)
}

/// [`fill_pattern`] at the levels above 1, where the level of an entry is needed: beside the pattern the rows below the
/// diagonal of each column with their levels.
fn deep_pattern(a: &CsrMatrix, level: usize) -> (Vec<usize>, Vec<u32>) {
    let n = a.n;
    let mut row_ptr = Vec::with_capacity(n + 1);
    row_ptr.push(0);
    let mut col: Vec<u32> = Vec::new();
    // Per column k: the finished rows j > k with (j, k) in the pattern, ascending j, with their level.
    let mut below: Vec<Vec<(u32, u32)>> = vec![Vec::new(); n];
    let mut lev = vec![usize::MAX; n];
    let mut set = std::collections::BTreeSet::new();
    for i in 0..n {
        step(i);
        for p in a.row_ptr[i]..a.row_ptr[i + 1] {
            let k = a.col[p];
            if k < i {
                lev[k] = 0;
                set.insert(k);
            }
        }
        let mut next = set.first().copied();
        while let Some(k) = next {
            let lk = lev[k];
            for &(j, ljk) in &below[k] {
                let (j, cand) = (j as usize, lk + ljk as usize + 1);
                if cand <= level {
                    if lev[j] == usize::MAX {
                        set.insert(j);
                    }
                    lev[j] = lev[j].min(cand);
                }
            }
            next = set.range(k + 1..).next().copied();
        }
        for &k in &set {
            col.push(k as u32);
            // a level is below the number of rows
            below[k].push((i as u32, lev[k] as u32));
            lev[k] = usize::MAX;
        }
        set.clear();
        row_ptr.push(col.len());
    }
    (row_ptr, col)
}

/// The size of the pattern of [`ic_fill_pattern`], without the pattern (F-1632, ADR 1713 amendment 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IcFillCount {
    /// Entries below the diagonal.
    pub entries: usize,
    /// The entries that the lists of its columns have room for while it is made: each grows by doubling from 4.
    pub room: usize,
}

/// Counts the pattern of [`ic_fill_pattern`] of `a`, whose rows come in blocks (`block_ptr` as for [`BlockJacobi::new`])
/// with one pattern for all rows of a block and dense diagonal blocks, as those of the nodes of a mesh are. With `rcm` the
/// rows are taken in the order of [`crate::reorder::block_rcm_order`]. A path through a second row of a block is never the
/// shorter one, so the fill of the blocks is that of their graph; up to level 1 it is counted with one mark a block.
pub fn ic_fill_count(a: &CsrMatrix, block_ptr: &[usize], level: usize, rcm: bool) -> IcFillCount {
    let nb = block_ptr.len().saturating_sub(1);
    let mut block_of = vec![0usize; a.n];
    for (b, w) in block_ptr.windows(2).enumerate() {
        block_of[w[0]..w[1]].fill(b);
    }
    let neighbours = |b: usize| {
        let row = block_ptr[b];
        let mut last = b;
        a.col[a.row_ptr[row]..a.row_ptr[row + 1]]
            .iter()
            .map(|&c| block_of[c])
            .filter(move |&c| c != b && std::mem::replace(&mut last, c) != c)
    };
    let order: Vec<usize> = if rcm {
        let (mut lower, mut upper) = (Vec::new(), Vec::new());
        for b in 0..nb {
            for c in neighbours(b).filter(|&c| b < c) {
                lower.push(b);
                upper.push(c);
            }
        }
        crate::reorder::rcm_order(nb, &lower, &upper)
    } else {
        (0..nb).collect()
    };
    let place = crate::reorder::inverse_permutation(&order);
    // the graph in the new order, sorted rows
    let mut graph = CsrMatrix::rect(nb, nb, vec![0], Vec::new(), Vec::new());
    for &b in &order {
        let start = graph.col.len();
        graph.col.extend(neighbours(b).map(|c| place[c]));
        graph.col[start..].sort_unstable();
        graph.row_ptr.push(graph.col.len());
    }
    let size = |i: usize| block_ptr[order[i] + 1] - block_ptr[order[i]];
    // the rows below each block in its columns
    let mut below = vec![0usize; nb];
    let mut entries = 0;
    let mut add = |i: usize, j: usize| {
        entries += size(i) * size(j);
        below[j] += size(i);
    };
    if level <= 1 {
        let row = |i: usize| &graph.col[graph.row_ptr[i]..graph.row_ptr[i + 1]];
        let mut mark = vec![usize::MAX; nb];
        for i in 0..nb {
            step(i);
            let before = row(i).partition_point(|&k| k < i);
            let near = &row(i)[..before];
            for &k in near {
                mark[k] = i;
                add(i, k);
            }
            for &k in near.iter().filter(|_| level == 1) {
                let next = row(k);
                for &j in &next[next.partition_point(|&j| j <= k)..] {
                    if j >= i {
                        break;
                    }
                    if mark[j] != i {
                        mark[j] = i;
                        add(i, j);
                    }
                }
            }
        }
    } else {
        let (row_ptr, col) = ic_fill_pattern(&graph, level);
        for i in 0..nb {
            for &j in &col[row_ptr[i]..row_ptr[i + 1]] {
                add(i, j);
            }
        }
    }
    let mut room = 0;
    for (j, &rows) in below.iter().enumerate() {
        for inside in 0..size(j) {
            entries += inside;
            let column = rows + inside;
            room += if column == 0 {
                0
            } else {
                column.next_power_of_two().max(4)
            };
        }
    }
    IcFillCount { entries, room }
}

impl IncompleteCholesky {
    /// Incomplete Cholesky with fill up to `level` ([`ic_fill_pattern`]) and the shift strategy of [`IncompleteCholesky::new`]
    /// (ADR 0357 D2). The refusals are those of `new`; `level = 0` gives the factor of `new` bit for bit.
    pub fn with_fill(a: &CsrMatrix, level: usize, options: &IcOptions) -> Result<Self, PrecondError> {
        if a.n != a.ncols {
            return Err(PrecondError::NotSquare {
                rows: a.n,
                cols: a.ncols,
            });
        }
        let n = a.n;
        let mut diag = vec![0.0; n];
        for i in 0..n {
            let mut has_diag = false;
            for k in a.row_ptr[i]..a.row_ptr[i + 1] {
                let j = a.col[k];
                if !a.val[k].is_finite() {
                    return Err(PrecondError::NonFinite { row: i, col: j });
                }
                if j == i {
                    has_diag = true;
                    diag[i] = a.val[k];
                }
            }
            if !has_diag {
                return Err(PrecondError::MissingDiagonal { row: i });
            }
            if diag[i] <= 0.0 {
                return Err(PrecondError::NonPositiveDiagonal { row: i, value: diag[i] });
            }
        }
        let (row_ptr, col) = fill_pattern(a, level);
        // The stored values at the positions of `a`, zero at the fill positions.
        let fill = |l: &mut [f64]| {
            for i in 0..n {
                step(i);
                let mut p = row_ptr[i];
                for k in a.row_ptr[i]..a.row_ptr[i + 1] {
                    let j = a.col[k];
                    if j >= i {
                        break;
                    }
                    while (col[p] as usize) < j {
                        p += 1;
                    }
                    l[p] = a.val[k];
                }
            }
        };
        let mut breakdowns = Vec::new();
        let mut shift = options.initial_shift;
        let mut marker = vec![usize::MAX; n];
        let mut l = vec![0.0; col.len()];
        fill(&mut l);
        let mut d = vec![0.0; n];
        for attempt in 0..options.max_attempts {
            match ic_attempt(
                n,
                &row_ptr,
                &col,
                &diag,
                shift,
                options.pivot_tolerance,
                &mut marker,
                &mut l,
                &mut d,
            ) {
                Ok(()) => {
                    return Ok(IncompleteCholesky {
                        n,
                        row_ptr,
                        col,
                        l,
                        inv_d: d.iter().map(|v| 1.0 / v).collect(),
                        d,
                        shift,
                        attempts: attempt + 1,
                        breakdowns,
                    })
                }
                Err((row, pivot)) => {
                    breakdowns.push(IcBreakdown {
                        shift,
                        row,
                        pivot,
                        diagonal: (1.0 + shift) * diag[row],
                    });
                    if attempt + 1 < options.max_attempts {
                        shift = (2.0 * shift).max(options.shift_step);
                        l.fill(0.0);
                        fill(&mut l);
                    }
                }
            }
        }
        Err(PrecondError::NoShift {
            attempts: options.max_attempts,
            last_shift: shift,
            breakdowns,
        })
    }

    /// Stored entries of the strictly lower factor.
    pub fn fill_entries(&self) -> usize {
        self.col.len()
    }
}

/// A preconditioner of a symmetrically permuted matrix used for the original one (ADR 0357 D3): with `B = P A P^T`,
/// `B[i][j] = A[order[i]][order[j]]` (as [`CsrMatrix::permute_symmetric`]) and `inner ~ B`, applies `P^T inner^-1 P`.
#[derive(Debug, Clone)]
pub struct Permuted<P> {
    order: Vec<usize>,
    inner: P,
}

impl<P: Preconditioner> Permuted<P> {
    /// Wrap `inner`, a preconditioner of the matrix permuted by `order`.
    pub fn new(order: Vec<usize>, inner: P) -> Self {
        Permuted { order, inner }
    }

    /// The ordering (`order[i]` is the original row at position `i`).
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// The preconditioner of the permuted matrix.
    pub fn inner(&self) -> &P {
        &self.inner
    }
}

impl<P: Preconditioner> Preconditioner for Permuted<P> {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        let rp: Vec<f64> = self.order.iter().map(|&o| r[o]).collect();
        let mut zp = vec![0.0; rp.len()];
        self.inner.apply(&rp, &mut zp);
        for (i, &o) in self.order.iter().enumerate() {
            z[o] = zp[i];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::poisson_2d;

    #[test]
    fn ilu0_is_exact_for_tridiagonal() {
        // no fill-in in a tridiagonal matrix: ILU(0) == LU
        let m = crate::matrix::LduMatrix {
            addr: std::sync::Arc::new(crate::matrix::LduAddressing {
                n: 5,
                lower: vec![0, 1, 2, 3],
                upper: vec![1, 2, 3, 4],
            }),
            diag: vec![2.0; 5],
            lower: vec![-1.0; 4],
            upper: vec![-1.0; 4],
        };
        let a = m.to_csr();
        let p = Ilu0::new(&a);
        let x = vec![1.0, -2.0, 3.0, 0.5, 4.0];
        let mut b = vec![0.0; 5];
        a.matvec(&x, &mut b);
        let mut z = vec![0.0; 5];
        p.apply(&b, &mut z);
        for (u, v) in x.iter().zip(&z) {
            assert!((u - v).abs() < 1e-12);
        }
        let d = Ic0::new(&m);
        d.apply(&b, &mut z);
        for (u, v) in x.iter().zip(&z) {
            assert!((u - v).abs() < 1e-12);
        }
    }

    #[test]
    fn jacobi_and_identity() {
        let m = poisson_2d(3, 3);
        let j = Jacobi::new(&m.diag);
        let r = vec![1.0; 9];
        let mut z = vec![0.0; 9];
        j.apply(&r, &mut z);
        assert!((z[4] - 1.0 / m.diag[4]).abs() < 1e-15);
        Identity.apply(&r, &mut z);
        assert_eq!(z, r);
    }
}
