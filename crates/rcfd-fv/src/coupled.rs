//! Block-coupled pressure-velocity solver for steady incompressible flow (F-032).
//!
//! Instead of the segregated predictor/corrector of SIMPLE, every outer (Picard) iteration solves
//! the momentum and continuity equations for `(u, v[, w], p)` in one linear system
//!
//! ```text
//!   [ M_x   0   G_x ] [u]   [b_x]
//!   [  0   M_y  G_y ] [v] = [b_y]
//!   [ D_x  D_y   C  ] [p]   [b_p]
//! ```
//!
//! * `M_k` is the implicitly under-relaxed momentum matrix of component `k` (convection with the
//!   previous face flux, diffusion, deferred higher-order corrections), exactly as in SIMPLE;
//! * `G_k` is the implicit Green-Gauss pressure gradient `sum_f p_f S_f,k` (linear face pressure,
//!   zero-gradient boundary pressure);
//! * the continuity row of a cell is `sum_f phi_f = 0` with the Rhie-Chow face flux
//!   `phi_f = u_f . S_f + (rAU grad p)_f . S_f - rAU_f |S|^2/(S . d) (p_N - p_P)` where `rAU = V / a_P`,
//!   `u_f` and `(rAU grad p)_f` are linear interpolations and everything is implicit in `u` and `p`,
//!   so `D_k` holds the velocity part and `C` the (wide-stencil) pressure part;
//! * boundary faces with a prescribed velocity carry the flux `u_b . S`; *open* faces (zero-gradient velocity, fixed
//!   pressure `p_b`) carry `phi_b = u_P . S + (rAU grad p)_P . S - rAU_P |S|/dn (p_b - p_P)` (ADR 0029 D1). Without an
//!   open face the pressure level is fixed by replacing the continuity row of the reference cell with `p = p_ref`;
//! * an optional body force enters the momentum rows and, as a balanced-force term, the Rhie-Chow flux (ADR 0029 D2);
//! * an optional solid-cell mask removes solid cells from the system: their faces carry the constant flux zero, the
//!   neighbouring fluid cells see a no-slip wall at the interface, and the solid rows are the identity (ADR 0029 D3).
//!
//! Only the coefficients (`M_k`, `rAU`, the face flux used by convection and the deferred
//! corrections) are lagged between outer iterations. The linear system is solved by right-preconditioned
//! GMRES with the classic block-triangular "SIMPLE" preconditioner: ILU(0) of each `M_k`, and for the
//! pressure Schur complement `S = C - sum_k D_k diag(M_k)^-1 G_k` (a scaled pressure Poisson operator)
//! one aggregation-AMG V-cycle (`rcfd_linalg::Amg`).

use crate::convection::{convection, face_flux, lag_boundary_inflow, ConvScheme};
use crate::diffusion::{laplacian, laplacian_opt, uniform_gamma};
use crate::field::{ScalarField, VectorField};
use crate::geometry::FvGeometry;
use crate::gradient::least_squares;
use crate::pressure::{oblique_open, pressure_bc};
use crate::simple::{normalised_residual_csr, BodyForce, Coupling, IterationInfo, RunSummary};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_linalg::vecops::{axpy, dot, norm2};
use rcfd_linalg::{gmres, Amg, AmgSettings, CsrMatrix, Ilu0, LinearOperator, Preconditioner, SolveControl};
use std::collections::VecDeque;
use std::sync::Arc;

/// What stands for the momentum matrix `M_k` in the Schur matrix of the preconditioner (F-1607, ADR 1692). It changes the way to the
/// solution of the linear system and where the solve stops, not the solution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SchurDiagonal {
    /// The diagonal of `M_k` (SIMPLE).
    #[default]
    Diagonal,
    /// Its row sum, the diagonal minus the sizes of the other entries (SIMPLEC). Needs `alpha_u < 1`, which keeps it positive.
    RowSum,
}

/// Settings of the coupled solver.
#[derive(Debug, Clone)]
pub struct CoupledSettings {
    /// Kinematic viscosity.
    pub nu: f64,
    /// Implicit under-relaxation of the momentum equations (the pressure is not relaxed).
    pub alpha_u: f64,
    /// Convection scheme.
    pub convection: ConvScheme,
    /// Reference cell and value that fix the pressure level.
    pub p_ref: (usize, f64),
    /// GMRES controls of the coupled linear system.
    pub linear: SolveControl,
    /// The Schur matrix of the preconditioner; with [`CoupledSolver::segregated`] only if `compact_schur` is off.
    pub schur: SchurDiagonal,
    /// GMRES restart length.
    pub restart: usize,
    /// Use the AMG V-cycle for the pressure Schur complement (otherwise the Jacobi-scaled identity).
    pub amg: bool,
}

impl CoupledSettings {
    /// Defaults: `alpha_u = 0.9`, relative linear tolerance 1e-3.
    pub fn new(nu: f64) -> Self {
        CoupledSettings {
            nu,
            alpha_u: 0.9,
            convection: ConvScheme::Upwind,
            p_ref: (0, 0.0),
            linear: SolveControl {
                tol_abs: 1e-14,
                tol_rel: 1e-3,
                max_iter: 400,
            },
            schur: SchurDiagonal::default(),
            restart: 40,
            amg: true,
        }
    }
}

/// The segregated solver whose fixed point the coupled solve reproduces (F-1130, ADR 1097 D1): the momentum blocks are
/// assembled by the calls of `SimpleSolver::iterate`, the coefficient of the pressure-weighted interpolation is the
/// segregated `rAU = alpha_u V / max(diag, sum |off-diagonal|)` whatever the coupled solver's own relaxation is, and open
/// faces carry `rAtU`. Derived for a domain without solid cells or body force and with velocity conditions that are the
/// same for every component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegregatedFixedPoint {
    /// Velocity under-relaxation factor of the segregated solver.
    pub alpha_u: f64,
    /// Its coupling (SIMPLEC differs from SIMPLE on open faces only).
    pub coupling: Coupling,
}

/// Solves in a row that make the mass balance worse, after which it counts as unsolved (F-1482, ADR 1608 D1).
pub const BAD_SOLVES: usize = 3;
/// The missing mass flux per area, over the largest speed, above which such a solve counts (ADR 1608 D1).
pub const BAD_SHARE: f64 = 0.1;
/// A continuity residual below this share of the terms of its row is rounding, not an unsolved equation (ADR 1608, amendment 1).
const ROUNDING_SHARE: f64 = 1e-8;

/// With [`CoupledSolver::speed_scale`], the least flux `res_p` is divided by, as a share of the largest speed times half the
/// area of all faces (ADR 1615).
pub const FLUX_SHARE: f64 = 1e-4;

/// Watches for linear solves that leave the mass balance unsolved (F-1482, ADR 1608 D1).
#[derive(Default)]
struct MassWatch {
    /// Solves in a row that made the mass balance worse.
    bad_solves: usize,
    /// The largest speed of the cells and the boundary so far.
    top_speed: f64,
}

impl MassWatch {
    /// One solve: the worst continuity residual `before` it and `left` by it, the largest speed after it, the largest face
    /// area, and the largest terms of a continuity row. True at the last of [`BAD_SOLVES`] bad ones in a row.
    fn sees(&mut self, before: f64, left: f64, speed: f64, area: f64, terms: impl FnOnce() -> f64) -> bool {
        self.top_speed = self.top_speed.max(speed);
        let bad = left > before && left > BAD_SHARE * self.top_speed * area && left > ROUNDING_SHARE * terms();
        self.bad_solves = if bad { self.bad_solves + 1 } else { 0 };
        self.bad_solves == BAD_SOLVES
    }
}

/// The largest continuity residual of a cell; the row of the reference cell is not one.
fn worst_continuity(rhs: &[f64], applied: &[f64], from: usize, reference: Option<usize>) -> f64 {
    let left = |c: usize| (rhs[from + c] - applied[from + c]).abs();
    (0..rhs.len() - from)
        .filter(|&c| Some(c) != reference)
        .fold(0.0, |m, c| crate::simple::nan_max(m, left(c)))
}

/// Role of a face in the coupled system (ADR 0029 D1, D3).
#[derive(Debug, Clone, Copy, PartialEq)]
enum FaceClass {
    /// No flux and no coefficients (empty face, face between solids, boundary face of a solid cell).
    Skip,
    /// Internal face between two fluid cells.
    Fluid,
    /// Internal face between the fluid cell `cell` and a solid cell: a no-slip, zero-flux wall at distance `dn`.
    /// `sgn` is `+1` when `cell` is the owner and `-1` when it is the neighbour.
    SolidWall { cell: usize, sgn: f64, dn: f64 },
    /// Boundary face with a prescribed velocity (constant flux).
    Fixed,
    /// Boundary face with zero-gradient velocity and fixed pressure.
    Open,
}

/// Number of connected components of the fluid cells (faces with a solid cell on either side do not connect), and for
/// each component whether it touches at least one open boundary face of `open_cells`.
fn fluid_components(geom: &FvGeometry, solid: &[bool], open_cells: &[usize]) -> Vec<bool> {
    let mesh = &geom.mesh;
    let n = geom.n_cells();
    let mut comp = vec![usize::MAX; n];
    let mut has_open: Vec<bool> = Vec::new();
    for start in 0..n {
        if solid[start] || comp[start] != usize::MAX {
            continue;
        }
        let id = has_open.len();
        has_open.push(false);
        comp[start] = id;
        let mut stack = vec![start];
        while let Some(c) = stack.pop() {
            for nb in mesh.cell_neighbours(c) {
                if !solid[nb] && comp[nb] == usize::MAX {
                    comp[nb] = id;
                    stack.push(nb);
                }
            }
        }
    }
    for &c in open_cells {
        if !solid[c] {
            has_open[comp[c]] = true;
        }
    }
    has_open
}

/// Coupled system blocks.
struct Blocks {
    n: usize,
    nk: usize,
    m: Vec<CsrMatrix>,
    g: Vec<CsrMatrix>,
    d: Vec<CsrMatrix>,
    c: CsrMatrix,
}

impl Blocks {
    /// The largest sum of the absolute terms of a continuity row at the state `x`.
    fn largest_continuity_terms(&self, x: &[f64]) -> f64 {
        let row = |r: usize| {
            let blocks = self.d.iter().chain([&self.c]).enumerate();
            blocks
                .flat_map(|(k, m)| {
                    (m.row_ptr[r]..m.row_ptr[r + 1]).map(move |j| (m.val[j] * x[k * self.n + m.col[j]]).abs())
                })
                .sum::<f64>()
        };
        (0..self.n).map(row).fold(0.0, f64::max)
    }
}

impl LinearOperator for Blocks {
    fn size(&self) -> usize {
        (self.nk + 1) * self.n
    }

    fn apply(&self, x: &[f64], y: &mut [f64]) {
        let n = self.n;
        let p = &x[self.nk * n..];
        let mut tmp = vec![0.0; n];
        let mut yp = vec![0.0; n];
        self.c.matvec(p, &mut yp);
        for k in 0..self.nk {
            self.m[k].matvec(&x[k * n..(k + 1) * n], &mut y[k * n..(k + 1) * n]);
            self.g[k].matvec(p, &mut tmp);
            for i in 0..n {
                y[k * n + i] += tmp[i];
            }
            self.d[k].matvec(&x[k * n..(k + 1) * n], &mut tmp);
            for i in 0..n {
                yp[i] += tmp[i];
            }
        }
        y[self.nk * n..].copy_from_slice(&yp);
    }
}

/// The CSR pattern of a list of triplets whose (row, column) sequence repeats (F-1192, ADR 1528 D1): `assemble` gives
/// the bits of `CsrMatrix::from_triplets` without sorting, by the same additions in the same order.
struct TripletPattern {
    /// CSR slot of each position of the list.
    slot: Vec<usize>,
    /// Whether the position is the first of its (row, column) group in the stable sorted order.
    first: Vec<bool>,
    row_ptr: Vec<usize>,
    col: Vec<usize>,
}

impl TripletPattern {
    fn new(n: usize, t: &[(usize, usize, f64)]) -> Self {
        let mut idx: Vec<usize> = (0..t.len()).collect();
        idx.sort_by_key(|&i| (t[i].0, t[i].1)); // stable, as `from_triplets`
        let (mut slot, mut first) = (vec![0; t.len()], vec![false; t.len()]);
        let (mut row_ptr, mut col) = (vec![0usize; n + 1], Vec::new());
        let mut last = None;
        for i in idx {
            let (r, c, _) = t[i];
            if last != Some((r, c)) {
                col.push(c);
                row_ptr[r + 1] += 1;
                last = Some((r, c));
                first[i] = true;
            }
            slot[i] = col.len() - 1;
        }
        for i in 0..n {
            row_ptr[i + 1] += row_ptr[i];
        }
        TripletPattern {
            slot,
            first,
            row_ptr,
            col,
        }
    }

    /// The matrix of `t`, or `None` if `t` does not have the (row, column) sequence of the pattern.
    fn assemble(&self, t: &[(usize, usize, f64)]) -> Option<CsrMatrix> {
        if t.len() != self.slot.len() {
            return None;
        }
        let mut val = vec![0.0; self.col.len()];
        for (i, &(r, c, v)) in t.iter().enumerate() {
            let s = self.slot[i];
            if r + 1 >= self.row_ptr.len() || self.col[s] != c || s < self.row_ptr[r] || s >= self.row_ptr[r + 1] {
                return None;
            }
            if self.first[i] {
                val[s] = v;
            } else {
                val[s] += v;
            }
        }
        let n = self.row_ptr.len() - 1;
        Some(CsrMatrix::rect(n, n, self.row_ptr.clone(), self.col.clone(), val))
    }
}

/// The parts of the block-triangular preconditioner that are built from the blocks of one outer iteration.
struct PrecondParts {
    ilu: Vec<Ilu0>,
    schur: Option<Amg>,
    schur_diag_inv: Vec<f64>,
    /// The Schur matrix, for U2 of ADR 1528.
    #[cfg(test)]
    s_mat: CsrMatrix,
}

impl PrecondParts {
    /// ILU(0) of each `M_k`, and the Schur complement approximation `S = C - sum_k D_k diag(M_k)^-1 G_k` with its AMG; with
    /// [`SchurDiagonal::RowSum`] the row sums of `M_k` take the place of `diag(M_k)`.
    fn new(blocks: &Blocks, amg: bool, schur: SchurDiagonal) -> Self {
        let n = blocks.n;
        let mut s_t: Vec<(usize, usize, f64)> = Vec::new();
        for r in 0..n {
            for j in blocks.c.row_ptr[r]..blocks.c.row_ptr[r + 1] {
                s_t.push((r, blocks.c.col[j], blocks.c.val[j]));
            }
        }
        for k in 0..blocks.nk {
            let mut diag = blocks.m[k].diag();
            if schur == SchurDiagonal::RowSum {
                let m = &blocks.m[k];
                for (r, d) in diag.iter_mut().enumerate() {
                    let row = m.row_ptr[r]..m.row_ptr[r + 1];
                    let others = row.filter(|&j| m.col[j] != r).map(|j| m.val[j].abs());
                    *d -= others.sum::<f64>();
                }
            }
            let mut gs = blocks.g[k].clone();
            for r in 0..n {
                for j in gs.row_ptr[r]..gs.row_ptr[r + 1] {
                    gs.val[j] /= diag[r];
                }
            }
            let prod = blocks.d[k].matmul(&gs);
            for r in 0..n {
                for j in prod.row_ptr[r]..prod.row_ptr[r + 1] {
                    s_t.push((r, prod.col[j], -prod.val[j]));
                }
            }
        }
        Self::of(blocks, amg, CsrMatrix::from_triplets(n, s_t))
    }

    /// ILU(0) of each `M_k` and the AMG of the given Schur matrix.
    fn of(blocks: &Blocks, amg: bool, s_mat: CsrMatrix) -> Self {
        #[cfg(not(test))]
        let build = Amg::new;
        #[cfg(test)]
        let build = tests::hierarchy;
        let schur = amg.then(|| build(&s_mat, AmgSettings::default()));
        let schur_diag_inv: Vec<f64> = s_mat
            .diag()
            .iter()
            .map(|&d| if d.abs() > 1e-300 { 1.0 / d } else { 1.0 })
            .collect();
        PrecondParts {
            ilu: blocks.m.iter().map(Ilu0::new).collect(),
            schur,
            schur_diag_inv,
            #[cfg(test)]
            s_mat,
        }
    }
}

/// The compact pressure operator `A_c` (ADR 1528 D5) with the coefficient `r = V / a_P` interpolated to the faces and `r_open` on
/// open faces; the row of the reference cell is `p = p_ref`. The Schur matrix is `S = alpha A_c + (1 - alpha) A_w` with the wide
/// operator `A_w <= A_c`, so `alpha A_c <= S <= A_c`.
fn compact_schur(
    g: &FvGeometry,
    class: &[FaceClass],
    r: &[f64],
    r_open: &[f64],
    reference: Option<usize>,
) -> CsrMatrix {
    let mesh = &g.mesh;
    let (own, nei, sf) = (mesh.owner(), mesh.neighbour(), mesh.face_area_vectors());
    let mut t: Vec<(usize, usize, f64)> = Vec::new();
    for f in 0..g.n_internal {
        if class[f] == FaceClass::Fluid {
            let (o, nb, w) = (own[f], nei[f], g.weights[f]);
            let a = (w * r[o] + (1.0 - w) * r[nb]) * g.lap_coeff[f];
            for (i, j) in [(o, nb), (nb, o)] {
                if reference != Some(i) {
                    t.extend([(i, i, a), (i, j, -a)]);
                }
            }
        }
    }
    for f in g.n_internal..mesh.n_faces() {
        if class[f] == FaceClass::Open {
            let c = own[f];
            t.push((c, c, r_open[c] * vec3::norm(sf[f]) / g.dn[f - g.n_internal]));
        }
    }
    if let Some(c) = reference {
        t.push((c, c, 1.0));
    }
    CsrMatrix::from_triplets(r.len(), t)
}

/// A preconditioner kept across outer iterations (ADR 1528 D2) with the GMRES iterations of the first solve after its
/// build and of the last solve.
struct KeptPrecond {
    parts: PrecondParts,
    first: usize,
    last: usize,
    /// Whether the last solve converged (amendment 1).
    converged: bool,
}

/// Anderson acceleration of the outer iteration (Pollock, Rebholz, Xiao 2018, arXiv:1810.08494, Algorithm 2.2; F-1192,
/// ADR 1528 D4). With `f = G(x) - x` the next state is `G(x_k) - sum_j c_j (G(x_j+1) - G(x_j))`, the `c_j` minimising
/// `|f_k - sum_j c_j (f_j+1 - f_j)|`: the combination of Algorithm 2.2 written in differences.
#[derive(Default)]
struct Anderson {
    /// The residual and the value of `G` of the last step.
    last: Option<(Vec<f64>, Vec<f64>)>,
    /// Differences of successive residuals and of successive values of `G`, the newest first.
    diffs: VecDeque<(Vec<f64>, Vec<f64>)>,
}

impl Anderson {
    /// The next state from the value `gx` of `G` and its residual `f` (weighted, so that its norm is the one minimised).
    fn next(&mut self, depth: usize, f: Vec<f64>, gx: Vec<f64>) -> Vec<f64> {
        let sub = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x - y).collect::<Vec<f64>>();
        if let Some((f0, g0)) = self.last.take() {
            if norm2(&f) <= 2.0 * norm2(&f0) {
                self.diffs.push_front((sub(&f, &f0), sub(&gx, &g0)));
                self.diffs.truncate(depth);
            } else {
                self.diffs.clear(); // also for a residual that is not finite
            }
        }
        // modified Gram-Schmidt of the residual differences; the same operations on those of G, so no back substitution
        let mut basis: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
        let (mut rest, mut x) = (f.clone(), gx.clone());
        for (df, dg) in &self.diffs {
            let (mut q, mut w) = (df.clone(), dg.clone());
            for (qi, wi) in &basis {
                let c = dot(qi, &q);
                axpy(-c, qi, &mut q);
                axpy(-c, wi, &mut w);
            }
            let left = norm2(&q);
            if left.is_nan() || left <= 1e-6 * norm2(df) {
                continue;
            }
            q.iter_mut().for_each(|v| *v /= left);
            w.iter_mut().for_each(|v| *v /= left);
            let c = dot(&q, &rest);
            axpy(-c, &q, &mut rest);
            axpy(-c, &w, &mut x);
            basis.push((q, w));
        }
        self.last = Some((f, gx));
        x
    }
}

/// Block-triangular preconditioner.
struct BlockPrecond<'a> {
    blocks: &'a Blocks,
    parts: &'a PrecondParts,
}

impl Preconditioner for BlockPrecond<'_> {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        let (n, nk) = (self.blocks.n, self.blocks.nk);
        let p = self.parts;
        let mut y = vec![vec![0.0; n]; nk];
        for k in 0..nk {
            p.ilu[k].apply(&r[k * n..(k + 1) * n], &mut y[k]);
        }
        let mut s = r[nk * n..].to_vec();
        let mut tmp = vec![0.0; n];
        for k in 0..nk {
            self.blocks.d[k].matvec(&y[k], &mut tmp);
            for i in 0..n {
                s[i] -= tmp[i];
            }
        }
        let mut dp = vec![0.0; n];
        match &p.schur {
            Some(amg) => amg.vcycle(&s, &mut dp),
            None => {
                for i in 0..n {
                    dp[i] = s[i] * p.schur_diag_inv[i];
                }
            }
        }
        for k in 0..nk {
            self.blocks.g[k].matvec(&dp, &mut tmp);
            let mut corr = vec![0.0; n];
            p.ilu[k].apply(&tmp, &mut corr);
            for i in 0..n {
                z[k * n + i] = y[k][i] - corr[i];
            }
        }
        z[nk * n..].copy_from_slice(&dp);
    }
}

/// Steady coupled solver state.
pub struct CoupledSolver {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// Settings.
    pub settings: CoupledSettings,
    /// Velocity field with its boundary conditions.
    pub u: VectorField,
    /// Kinematic pressure.
    pub p: ScalarField,
    /// Face flux (positive out of the owner).
    pub phi: Vec<f64>,
    /// Diagnostics of every outer iteration (`p_iters` holds the GMRES iterations).
    pub history: Vec<IterationInfo>,
    /// Effective kinematic viscosity at every face; `None` uses `settings.nu`.
    pub nu_face: Option<Vec<f64>>,
    /// Total GMRES iterations so far.
    pub linear_iterations: usize,
    /// Body force (acceleration) in the momentum equations; `None` = none (ADR 0029 D2).
    pub body_force: Option<BodyForce>,
    /// F-126 (ADR 1109): per-face offset subtracted from the flux that convects momentum (`phi - offset`, the MRF frame flux
    /// `u_f . S`); continuity and the Rhie-Chow flux keep `phi`. `None` (default) leaves the solver unchanged.
    pub conv_flux_offset: Option<Vec<f64>>,
    /// Converge to the fixed point of the segregated solver (F-1130, ADR 1097); `None` (default) leaves the solver unchanged.
    pub segregated: Option<SegregatedFixedPoint>,
    /// Take the offset of a wall cell's centre from the normal of its wall face into account (F-1447, ADR 1583): in the momentum
    /// equation where its diffusion operator has no gradient and so leaves the term out at faces with a fixed velocity
    /// ([`wall_offset`](crate::wall_offset)). Default off.
    pub wall_cell_offset: bool,
    /// `res_p` is divided by at least [`FLUX_SHARE`] of what the largest speed would carry through the faces (F-1487,
    /// ADR 1615): in a closed box of one row of cells no face has a flux, and the flux alone is no scale. Default off.
    pub speed_scale: bool,
    /// With `segregated` set (F-1192, ADR 1528 D2): the preconditioner of the coupled linear solve is kept from an
    /// earlier outer iteration until a GMRES solve needs more than this factor times the iterations of the first solve
    /// after its build, or does not converge; `None` builds it every outer iteration, as ADR 1097 did. Default `Some(2.0)`.
    pub preconditioner_growth: Option<f64>,
    /// With `segregated` set (F-1192, ADR 1528 D4): depth of the Anderson acceleration of the outer iteration; 0 is the plain
    /// Picard iteration. Default 4.
    pub acceleration_depth: usize,
    /// With `segregated` set (F-1192, ADR 1528 D5): precondition the pressure with the compact operator in place of the Schur
    /// matrix with its wide stencil. Default `true`.
    pub compact_schur: bool,
    /// Preconditioner builds so far.
    pub preconditioner_builds: usize,
    /// With `segregated` set: the pattern of the continuity block (ADR 1528 D1) and the kept preconditioner (D2).
    c_pattern: Option<TripletPattern>,
    kept: Option<KeptPrecond>,
    anderson: Anderson,
    iteration: usize,
    mass_watch: MassWatch,
    /// The control C1 of ADR 1608: gives the continuity rows the unit of the momentum rows.
    #[cfg(test)]
    same_units: bool,
    /// The outer iteration at which [`BAD_SOLVES`] linear solves in a row had left more mass missing than before, and more than
    /// [`BAD_SHARE`] of the flow (F-1482, ADR 1608): the tolerance was met by the momentum rows alone, and a smaller one is needed.
    /// It changes nothing in the run; never set with `segregated`.
    pub mass_unsolved_at: Option<usize>,
    /// Solid cell mask (ADR 0029 D3); `None` = no solids.
    solid: Option<Vec<bool>>,
    class: Vec<FaceClass>,
    /// Whether the reference cell fixes the pressure level (no open face).
    use_ref: bool,
    comps: Vec<usize>,
    /// Pressure-gradient operators `G_k` (unscaled by volume), constant per mesh.
    g: Vec<CsrMatrix>,
    /// Velocity part of the continuity rows, constant per mesh (reference row removed).
    d: Vec<CsrMatrix>,
    /// Cell pressure-gradient rows `G_k / V` as (column, coefficient) lists.
    gcell: Vec<Vec<Vec<(usize, f64)>>>,
}

impl CoupledSolver {
    /// Create a solver for a domain without solid cells. See [`CoupledSolver::with_solids`].
    pub fn new(geom: Arc<FvGeometry>, u: VectorField, p: ScalarField, settings: CoupledSettings) -> Result<Self> {
        Self::with_solids(geom, u, p, settings, None)
    }

    /// Create a solver. The velocity must be prescribed (fixed flux) or open (zero-gradient velocity with a fixed
    /// pressure) on every boundary face of a fluid cell; periodic patches are not supported. `solid` marks cells that
    /// are removed from the pressure-velocity system (ADR 0029 D3): `u = 0`, `p = 0` there and no-slip, zero-flux walls
    /// at the faces towards the fluid.
    pub fn with_solids(
        geom: Arc<FvGeometry>,
        u: VectorField,
        p: ScalarField,
        settings: CoupledSettings,
        solid: Option<Vec<bool>>,
    ) -> Result<Self> {
        if settings.schur == SchurDiagonal::RowSum && settings.alpha_u >= 1.0 {
            return Err(Error::InvalidValue {
                path: "solver.coupled_schur".into(),
                reason: "\"row_sum\" needs solver.alpha_u below 1: without relaxation the row sums of the momentum matrix can be 0".into(),
            });
        }
        let mut u = u;
        let mut p = p;
        let n = geom.n_cells();
        let solid = solid.filter(|m| m.iter().any(|&x| x));
        if let Some(m) = &solid {
            if m.len() != n {
                return Err(Error::InvalidValue {
                    path: "solids".into(),
                    reason: format!("the solid mask has {} entries for {n} cells", m.len()),
                });
            }
            for c in 0..n {
                if m[c] {
                    u.values[c] = [0.0; 3];
                    p.values[c] = 0.0;
                }
            }
            if m.iter().all(|&x| x) {
                return Err(Error::InvalidValue {
                    path: "solids".into(),
                    reason: "every cell is solid: there is no fluid to solve".into(),
                });
            }
        }
        let is_solid = |c: usize| solid.as_ref().is_some_and(|m| m[c]);
        if u.oblique_closed {
            // ADR 1406 D3: not tried with the coupled block system, so refused by name
            u.oblique_closed = false;
            if let Some(o) = oblique_open(&geom, &u, &p).first() {
                let patch = &geom.mesh.patches()[o.patch].name;
                return Err(Error::InvalidValue {
                    path: format!("boundaries.{patch}.velocity"),
                    reason: format!(
                        "solver.oblique_symmetry = \"closed\" is not available with the coupled solver, and this symmetry or slip \
                         plane lies oblique to the axes (up to {:.3} degrees): turn the mesh so that it lies along an axis, or use \
                         solver.algorithm = \"simplec\"",
                        o.tilt
                    ),
                });
            }
            u.oblique_closed = true;
        }
        let pbc = pressure_bc(&geom, &u, &p);
        let mesh = &geom.mesh;
        let (own, nei, sf) = (mesh.owner(), mesh.neighbour(), mesh.face_area_vectors());
        let (fc, cc) = (mesh.face_centres(), mesh.cell_centres());
        let bu = u.boundary_values(&geom);
        if pbc.coupled.iter().any(Option::is_some) {
            return Err(Error::InvalidValue {
                path: "solver.algorithm".into(),
                reason: "the coupled solver does not support periodic patches".into(),
            });
        }
        // face classes
        let mut class = vec![FaceClass::Skip; mesh.n_faces()];
        let mut open_cells = Vec::new();
        for f in 0..mesh.n_faces() {
            if geom.empty[f] {
                continue;
            }
            if f < geom.n_internal {
                let (o, nb) = (own[f], nei[f]);
                class[f] = match (is_solid(o), is_solid(nb)) {
                    (false, false) => FaceClass::Fluid,
                    (true, true) => FaceClass::Skip,
                    (so, _) => {
                        let (cell, sgn) = if so { (nb, -1.0) } else { (o, 1.0) };
                        let a = vec3::norm(sf[f]).max(1e-300);
                        let dn = (vec3::dot(vec3::sub(fc[f], cc[cell]), sf[f]) / a).abs();
                        FaceClass::SolidWall { cell, sgn, dn }
                    }
                };
            } else {
                let i = f - geom.n_internal;
                let c = own[f];
                if is_solid(c) {
                    let flux = vec3::dot(bu[i], sf[f]);
                    if pbc.fixed_u[i] && flux != 0.0 {
                        let patch = mesh.patch_of_face(f).map_or("?", |q| q.name.as_str());
                        return Err(Error::InvalidValue {
                            path: format!("boundaries.{patch}.velocity"),
                            reason: format!(
                                "the boundary face {f} belongs to a solid cell but prescribes the flux {flux:.3e}; the velocity must vanish on solid cells"
                            ),
                        });
                    }
                } else if pbc.fixed_u[i] {
                    class[f] = FaceClass::Fixed;
                } else {
                    if pbc.coeffs[i].a != 0.0 {
                        let patch = mesh.patch_of_face(f).map_or("?", |q| q.name.as_str());
                        return Err(Error::InvalidValue {
                            path: format!("boundaries.{patch}.pressure"),
                            reason: "an open boundary (velocity not prescribed) needs a fixed pressure for the coupled solver"
                                .into(),
                        });
                    }
                    class[f] = FaceClass::Open;
                    open_cells.push(c);
                }
            }
        }
        let use_ref = open_cells.is_empty();
        if let Some(m) = &solid {
            let has_open = fluid_components(&geom, m, &open_cells);
            if use_ref && has_open.len() > 1 {
                return Err(Error::InvalidValue {
                    path: "solids".into(),
                    reason: format!(
                        "the fluid is split into {} disconnected regions by the solids and the domain is closed, so one reference pressure cannot fix all levels",
                        has_open.len()
                    ),
                });
            }
            if !use_ref && has_open.iter().any(|&h| !h) {
                return Err(Error::InvalidValue {
                    path: "solids".into(),
                    reason: "a fluid region enclosed by the solids has no open boundary, so its pressure level is undetermined".into(),
                });
            }
        }
        if use_ref && settings.p_ref.0 >= n {
            return Err(Error::InvalidValue {
                path: "solver.p_ref_cell".into(),
                reason: format!("cell {} does not exist (the mesh has {n} cells)", settings.p_ref.0),
            });
        }
        if use_ref && is_solid(settings.p_ref.0) {
            return Err(Error::InvalidValue {
                path: "solver.p_ref_cell".into(),
                reason: format!(
                    "cell {} is a solid cell; the reference pressure needs a fluid cell",
                    settings.p_ref.0
                ),
            });
        }
        let comps: Vec<usize> = (0..3).filter(|&k| geom.active[k]).collect();
        let vol = mesh.cell_volumes();
        let mut g_t: Vec<Vec<(usize, usize, f64)>> = vec![Vec::new(); comps.len()];
        let mut d_t: Vec<Vec<(usize, usize, f64)>> = vec![Vec::new(); comps.len()];
        for f in 0..mesh.n_faces() {
            if geom.empty[f] {
                continue;
            }
            for (ci, &k) in comps.iter().enumerate() {
                let s = sf[f][k];
                match class[f] {
                    FaceClass::Skip => {}
                    FaceClass::Fluid => {
                        let (o, nb, w) = (own[f], nei[f], geom.weights[f]);
                        // pressure gradient: outward face integral for each adjacent cell
                        g_t[ci].extend([
                            (o, o, s * w),
                            (o, nb, s * (1.0 - w)),
                            (nb, o, -s * w),
                            (nb, nb, -s * (1.0 - w)),
                        ]);
                        // continuity: u_f . S_f with linear interpolation
                        d_t[ci].extend([
                            (o, o, s * w),
                            (o, nb, s * (1.0 - w)),
                            (nb, o, -s * w),
                            (nb, nb, -s * (1.0 - w)),
                        ]);
                    }
                    FaceClass::SolidWall { cell, sgn, .. } => g_t[ci].push((cell, cell, sgn * s)),
                    // zero-gradient boundary pressure; the boundary flux is prescribed
                    FaceClass::Fixed => g_t[ci].push((own[f], own[f], s)),
                    // the pressure is the known p_b (explicit); the flux uses u_P
                    FaceClass::Open => d_t[ci].push((own[f], own[f], s)),
                }
            }
        }
        // the reference cell's continuity row is replaced by p = p_ref
        if use_ref {
            let ref_cell = settings.p_ref.0;
            for t in d_t.iter_mut() {
                t.retain(|&(r, _, _)| r != ref_cell);
            }
        }
        let g: Vec<CsrMatrix> = g_t.into_iter().map(|t| CsrMatrix::from_triplets(n, t)).collect();
        let d: Vec<CsrMatrix> = d_t.into_iter().map(|t| CsrMatrix::from_triplets(n, t)).collect();
        let gcell: Vec<Vec<Vec<(usize, f64)>>> = g
            .iter()
            .map(|gk| {
                (0..n)
                    .map(|c| {
                        (gk.row_ptr[c]..gk.row_ptr[c + 1])
                            .map(|j| (gk.col[j], gk.val[j] / vol[c]))
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let mut phi = face_flux(&geom, &u.values, &bu);
        for f in 0..mesh.n_faces() {
            if matches!(class[f], FaceClass::Skip | FaceClass::SolidWall { .. }) {
                phi[f] = 0.0;
            }
        }
        Ok(CoupledSolver {
            geom,
            settings,
            u,
            p,
            phi,
            history: Vec::new(),
            wall_cell_offset: false,
            nu_face: None,
            linear_iterations: 0,
            body_force: None,
            conv_flux_offset: None,
            segregated: None,
            speed_scale: false,
            preconditioner_growth: Some(2.0),
            acceleration_depth: 4,
            compact_schur: true,
            preconditioner_builds: 0,
            c_pattern: None,
            kept: None,
            anderson: Anderson::default(),
            iteration: 0,
            mass_watch: MassWatch::default(),
            #[cfg(test)]
            same_units: false,
            mass_unsolved_at: None,
            solid,
            class,
            use_ref,
            comps,
            g,
            d,
            gcell,
        })
    }

    /// Iterations performed.
    pub fn iterations(&self) -> usize {
        self.iteration
    }

    /// Is cell `c` a solid cell (removed from the pressure-velocity system)?
    pub fn is_solid(&self, c: usize) -> bool {
        self.solid.as_ref().is_some_and(|m| m[c])
    }

    /// Run one outer iteration.
    pub fn iterate(&mut self) -> IterationInfo {
        let g = self.geom.clone();
        let mesh = &g.mesh;
        let n = g.n_cells();
        let nk = self.comps.len();
        let vol = mesh.cell_volumes();
        let (own, nei, sf) = (mesh.owner(), mesh.neighbour(), mesh.face_area_vectors());
        let s = self.settings.clone();
        self.iteration += 1;
        let u_old = self.u.values.clone();
        let p_old = self.p.values.clone();
        let mut gamma = match &self.nu_face {
            Some(v) => v.clone(),
            None => uniform_gamma(&g, s.nu),
        };
        let ub = self.u.boundary_values(&g);
        let class = self.class.clone();
        let solid = self.solid.clone();
        let is_solid = |c: usize| solid.as_ref().is_some_and(|m| m[c]);

        // known face pressures: fixed pressure on open faces, body-force extrapolated pressure on zero-flux faces.
        // `pconst[ci][c]` is the explicit part of the pressure-gradient integral of cell c (ADR 0029 D1, D2)
        let pbc_coeffs = self.p.boundary_coeffs(&g);
        let open_pressure = |f: usize| pbc_coeffs[f - g.n_internal].b;
        let mut wall_nu: Vec<(usize, usize, f64)> = Vec::new(); // (face, cell, nu_f |S| / dn) of the solid-wall faces
        let mut pconst: Option<Vec<Vec<f64>>> = None;
        {
            let has_open = class.contains(&FaceClass::Open);
            if has_open || self.body_force.is_some() {
                let mut pc = vec![vec![0.0; n]; nk];
                for f in 0..mesh.n_faces() {
                    let (cell, sgn, extra) = match class[f] {
                        FaceClass::SolidWall { cell, sgn, dn } => {
                            let a = vec3::norm(sf[f]).max(1e-300);
                            let grad = self.body_force.as_ref().map_or(0.0, |b| sgn * b.face[f] / a);
                            (cell, sgn, dn * grad)
                        }
                        FaceClass::Fixed => {
                            let a = vec3::norm(sf[f]).max(1e-300);
                            let i = f - g.n_internal;
                            let grad = self.body_force.as_ref().map_or(0.0, |b| b.face[f] / a);
                            (own[f], 1.0, g.dn[i] * grad)
                        }
                        FaceClass::Open => (own[f], 1.0, open_pressure(f)),
                        _ => continue,
                    };
                    for (ci, &k) in self.comps.iter().enumerate() {
                        pc[ci][cell] += sgn * sf[f][k] * extra;
                    }
                }
                pconst = Some(pc);
            }
        }
        for f in 0..g.n_internal {
            if let FaceClass::SolidWall { cell, dn, .. } = class[f] {
                let a = vec3::norm(sf[f]);
                wall_nu.push((f, cell, gamma[f] * a / dn));
                gamma[f] = 0.0;
            }
        }

        // ---- momentum blocks -------------------------------------------------
        let mut m_csr = Vec::with_capacity(nk);
        let mut b_vec: Vec<Vec<f64>> = Vec::with_capacity(nk);
        let mut a_p = vec![0.0; n];
        let seg = self.segregated;
        // segregated a_P and h1 (ADR 1097): summed over the components here, divided by their number below
        let (mut a_seg, mut h1) = (vec![0.0; n], vec![0.0; n]);
        let mut res_u: f64 = 0.0;
        // F-126 (ADR 1109): the relative flux of the MRF zones convects momentum
        let phi_rel: Option<Vec<f64>> = self
            .conv_flux_offset
            .as_ref()
            .map(|o| self.phi.iter().zip(o).map(|(a, b)| a - b).collect());
        let phi_conv = phi_rel.as_deref().unwrap_or(&self.phi);
        for (ci, &k) in self.comps.iter().enumerate() {
            let cells: Vec<f64> = u_old.iter().map(|v| v[k]).collect();
            let bc = self.u.boundary_coeffs(&g, k);
            let bvals: Vec<f64> = ub.iter().map(|v| v[k]).collect();
            let grad = s.convection.needs_gradient().then(|| least_squares(&g, &cells, &bvals));
            let wide = crate::gradient::point_neighbour_gradient(&g, s.convection, &cells, &bvals, &[]);
            let mut m = convection(
                &g,
                phi_conv,
                &cells,
                &bc,
                s.convection,
                wide.as_deref().or(grad.as_deref()),
            );
            if seg.is_some() {
                lag_boundary_inflow(&g, phi_conv, &cells, &bc, &mut m);
                m.add(&laplacian_opt(&g, &gamma, &bc, grad.as_deref(), &cells, &bvals, None));
            } else {
                m.add(&laplacian(&g, &gamma, &bc, None));
            }
            if self.wall_cell_offset && (seg.is_none() || grad.is_none()) {
                crate::wall_offset::add_to_rhs(&g, &gamma, &bc, &cells, &bvals, &mut m.b);
            }
            for &(_, cell, coef) in &wall_nu {
                m.a.diag[cell] += coef;
            }
            if let Some(sg) = seg {
                // the diagonal `LduMatrix::relax` gives the segregated solver, from the unrelaxed matrix
                let off = m.a.off_diag_abs_sum();
                for c in 0..n {
                    a_seg[c] += m.a.diag[c].max(off[c]) / sg.alpha_u;
                    h1[c] += off[c];
                }
            }
            m.relax(s.alpha_u, &cells);
            if let Some(pc) = &pconst {
                for c in 0..n {
                    m.b[c] -= pc[ci][c];
                }
            }
            if let Some(bf) = &self.body_force {
                for c in 0..n {
                    m.b[c] += vol[c] * bf.cell[c][k];
                }
            }
            if let Some(mask) = &solid {
                for f in 0..g.n_internal {
                    if mask[own[f]] || mask[nei[f]] {
                        m.a.lower[f] = 0.0;
                        m.a.upper[f] = 0.0;
                    }
                }
                for c in 0..n {
                    if mask[c] {
                        m.a.diag[c] = 1.0;
                        m.b[c] = 0.0;
                    }
                }
            }
            for c in 0..n {
                a_p[c] += m.a.diag[c] / nk as f64;
            }
            let csr = m.a.to_csr();
            // momentum residual of the current state (with the old pressure gradient)
            let mut gp = vec![0.0; n];
            self.g[ci].matvec(&p_old, &mut gp);
            let rhs: Vec<f64> = (0..n).map(|c| m.b[c] - gp[c]).collect();
            res_u = crate::simple::nan_max(res_u, normalised_residual_csr(&csr, &rhs, &cells));
            m_csr.push(csr);
            b_vec.push(m.b);
        }
        if seg.is_some() {
            for c in 0..n {
                a_seg[c] /= nk as f64;
                h1[c] /= nk as f64;
            }
        }
        let r_au: Vec<f64> = match seg {
            Some(_) => (0..n).map(|c| vol[c] / a_seg[c]).collect(),
            None => (0..n).map(|c| vol[c] / a_p[c]).collect(),
        };
        // open faces: the segregated SIMPLEC flux carries rAtU there (ADR 1097, step 5 of the derivation)
        let r_atu: Option<Vec<f64>> = match seg {
            Some(sg) if sg.coupling == Coupling::Simplec => Some(
                (0..n)
                    .map(|c| vol[c] / (a_seg[c] - h1[c]).max(1e-3 * a_seg[c]))
                    .collect(),
            ),
            _ => None,
        };
        let r_open: &[f64] = r_atu.as_deref().unwrap_or(&r_au);
        // cell pressure-gradient constants (per volume)
        let gconst = |ci: usize, c: usize| pconst.as_ref().map_or(0.0, |pc| pc[ci][c] / vol[c]);

        // ---- continuity block (Rhie-Chow, implicit in u and p) ------------------
        let use_ref = self.use_ref;
        let mut c_t: Vec<(usize, usize, f64)> = Vec::new();
        let mut b_p = vec![0.0; n];
        for f in 0..g.n_internal {
            if class[f] != FaceClass::Fluid {
                continue;
            }
            let (o, nb, w) = (own[f], nei[f], g.weights[f]);
            let rf = w * r_au[o] + (1.0 - w) * r_au[nb];
            let lap = rf * g.lap_coeff[f];
            let mut coef: Vec<(usize, f64)> = vec![(o, lap), (nb, -lap)];
            for (ci, &k) in self.comps.iter().enumerate() {
                let sk = sf[f][k];
                for &(col, v) in &self.gcell[ci][o] {
                    coef.push((col, sk * w * r_au[o] * v));
                }
                for &(col, v) in &self.gcell[ci][nb] {
                    coef.push((col, sk * (1.0 - w) * r_au[nb] * v));
                }
            }
            for (col, v) in coef {
                if !use_ref || o != s.p_ref.0 {
                    c_t.push((o, col, v));
                }
                if !use_ref || nb != s.p_ref.0 {
                    c_t.push((nb, col, -v));
                }
            }
            // explicit parts of the face flux: known pressure-gradient constants and the balanced body force
            let mut cf = 0.0;
            if pconst.is_some() || self.body_force.is_some() {
                for (ci, &k) in self.comps.iter().enumerate() {
                    cf += sf[f][k] * (w * r_au[o] * gconst(ci, o) + (1.0 - w) * r_au[nb] * gconst(ci, nb));
                }
                if let Some(bf) = &self.body_force {
                    cf += rf * bf.face[f];
                    for &k in &self.comps {
                        cf -= sf[f][k] * (w * r_au[o] * bf.cell[o][k] + (1.0 - w) * r_au[nb] * bf.cell[nb][k]);
                    }
                }
                b_p[o] -= cf;
                b_p[nb] += cf;
            }
        }
        // open faces: phi = u_P.S + rAU_P (grad p)_P.S - rAU_P |S|/dn (p_b - p_P) + balanced force
        for f in g.n_internal..mesh.n_faces() {
            if class[f] != FaceClass::Open {
                continue;
            }
            let (c, i) = (own[f], f - g.n_internal);
            let a = vec3::norm(sf[f]);
            let wn = r_open[c] * a / g.dn[i];
            let mut cf = -wn * open_pressure(f);
            c_t.push((c, c, wn));
            for (ci, &k) in self.comps.iter().enumerate() {
                let sk = sf[f][k];
                for &(col, v) in &self.gcell[ci][c] {
                    c_t.push((c, col, sk * r_au[c] * v));
                }
                cf += sk * r_au[c] * gconst(ci, c);
            }
            if let Some(bf) = &self.body_force {
                cf += r_au[c] * bf.face[f];
                for &k in &self.comps {
                    cf -= sf[f][k] * r_au[c] * bf.cell[c][k];
                }
            }
            b_p[c] -= cf;
        }
        if let Some(mask) = &solid {
            for c in 0..n {
                if mask[c] {
                    c_t.push((c, c, 1.0));
                }
            }
        }
        if use_ref {
            c_t.push((s.p_ref.0, s.p_ref.0, 1.0));
        }
        let c_mat = if seg.is_some() {
            // ADR 1528 D1: the bits of `from_triplets` by the pattern; a list that does not fit makes the pattern anew
            match self.c_pattern.as_ref().and_then(|pat| pat.assemble(&c_t)) {
                Some(m) => m,
                None => {
                    let pat = TripletPattern::new(n, &c_t);
                    let m = pat.assemble(&c_t).expect("a pattern fits its own list");
                    self.c_pattern = Some(pat);
                    m
                }
            }
        } else {
            CsrMatrix::from_triplets(n, c_t)
        };
        for f in g.n_internal..mesh.n_faces() {
            if class[f] == FaceClass::Fixed {
                b_p[own[f]] -= vec3::dot(ub[f - g.n_internal], sf[f]);
            }
        }
        if use_ref {
            b_p[s.p_ref.0] = s.p_ref.1;
        }

        #[cfg_attr(not(test), allow(unused_mut))]
        let mut blocks = Blocks {
            n,
            nk,
            m: m_csr,
            g: self.g.clone(),
            d: self.d.clone(),
            c: c_mat,
        };

        #[cfg(test)]
        if self.same_units {
            let area = sf.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
            let scale = a_p.iter().sum::<f64>() / n as f64 / area;
            let rows = blocks.d.iter_mut().chain([&mut blocks.c]);
            rows.flat_map(|m| &mut m.val).chain(&mut b_p).for_each(|v| *v *= scale);
        }

        // ---- state, residual, preconditioner, solve -------------------------------
        let mut x = vec![0.0; (nk + 1) * n];
        let mut rhs = vec![0.0; (nk + 1) * n];
        for (ci, &k) in self.comps.iter().enumerate() {
            for c in 0..n {
                x[ci * n + c] = u_old[c][k];
                rhs[ci * n + c] = b_vec[ci][c];
            }
        }
        x[nk * n..].copy_from_slice(&p_old);
        rhs[nk * n..].copy_from_slice(&b_p);
        let mut r0 = vec![0.0; nk * n + n];
        blocks.apply(&x, &mut r0);
        let res_p = {
            let num: f64 = (0..n).map(|c| (rhs[nk * n + c] - r0[nk * n + c]).abs()).sum();
            let mut den: f64 = 0.5 * self.phi.iter().map(|v| v.abs()).sum::<f64>();
            if self.speed_scale && den > 0.0 {
                let speeds = self.u.values.iter().chain(&ub).map(|v| vec3::norm(*v));
                let area: f64 = (0..mesh.n_faces())
                    .filter(|&f| !g.empty[f])
                    .map(|f| vec3::norm(sf[f]))
                    .sum();
                let least = FLUX_SHARE * speeds.fold(0.0, f64::max) * 0.5 * area;
                if den < least && least.is_finite() {
                    den = least;
                }
            }
            num / (den + 1e-300)
        };
        // ADR 1528 D2: with `segregated` set, keep the preconditioner while a solve needs at most `growth` times the
        // iterations of the first solve after its build (it changes the GMRES path only, not the system solved)
        let keep = seg.is_some()
            && match (self.preconditioner_growth, &self.kept) {
                (Some(growth), Some(k)) => k.converged && k.last as f64 <= growth * k.first as f64,
                _ => false,
            };
        let fresh = (!keep).then(|| {
            self.preconditioner_builds += 1;
            if seg.is_some() && self.compact_schur {
                let r: Vec<f64> = (0..n).map(|c| vol[c] / a_p[c]).collect();
                let a_c = compact_schur(&g, &class, &r, r_open, use_ref.then_some(s.p_ref.0));
                PrecondParts::of(&blocks, s.amg, a_c)
            } else {
                PrecondParts::new(&blocks, s.amg, s.schur)
            }
        });
        let parts = match (&fresh, &self.kept) {
            (Some(p), _) | (None, Some(KeptPrecond { parts: p, .. })) => p,
            (None, None) => unreachable!("a preconditioner is kept only when one exists"),
        };
        let pre = BlockPrecond { blocks: &blocks, parts };
        let stats = gmres(&blocks, &rhs, &mut x, &pre, s.restart, &s.linear);
        let missing_before = worst_continuity(&rhs, &r0, nk * n, use_ref.then_some(s.p_ref.0));
        self.linear_iterations += stats.iterations;
        match (seg, fresh) {
            (Some(_), Some(parts)) => {
                self.kept = Some(KeptPrecond {
                    parts,
                    first: stats.iterations,
                    last: stats.iterations,
                    converged: stats.converged,
                })
            }
            (Some(_), None) => {
                if let Some(k) = &mut self.kept {
                    k.last = stats.iterations;
                    k.converged = stats.converged;
                }
            }
            _ => {}
        }

        // ---- update ----------------------------------------------------------------
        let mut max_du: f64 = 0.0;
        for (ci, &k) in self.comps.iter().enumerate() {
            for c in 0..n {
                let un = if is_solid(c) { 0.0 } else { x[ci * n + c] };
                max_du = crate::simple::nan_max(max_du, (un - u_old[c][k]).abs());
                self.u.values[c][k] = un;
            }
        }
        self.p.values.copy_from_slice(&x[nk * n..]);
        if let Some(mask) = &solid {
            for c in 0..n {
                if mask[c] {
                    self.p.values[c] = 0.0;
                }
            }
        }
        // face flux consistent with the continuity rows that were solved
        let pn = &self.p.values;
        let mut gradp: Vec<Vec3> = vec![[0.0; 3]; n];
        for (ci, &k) in self.comps.iter().enumerate() {
            for c in 0..n {
                gradp[c][k] = self.gcell[ci][c].iter().map(|&(col, v)| v * pn[col]).sum();
                if pconst.is_some() {
                    gradp[c][k] += gconst(ci, c);
                }
            }
        }
        let mut phi = vec![0.0; mesh.n_faces()];
        for f in 0..mesh.n_faces() {
            match class[f] {
                FaceClass::Skip | FaceClass::SolidWall { .. } => {}
                FaceClass::Fluid => {
                    let (o, nb, w) = (own[f], nei[f], g.weights[f]);
                    let rf = w * r_au[o] + (1.0 - w) * r_au[nb];
                    let mut v = -rf * g.lap_coeff[f] * (pn[nb] - pn[o]);
                    for &k in &self.comps {
                        let uf = w * self.u.values[o][k] + (1.0 - w) * self.u.values[nb][k];
                        let gf = w * r_au[o] * gradp[o][k] + (1.0 - w) * r_au[nb] * gradp[nb][k];
                        v += sf[f][k] * (uf + gf);
                    }
                    if let Some(bf) = &self.body_force {
                        v += rf * bf.face[f];
                        for &k in &self.comps {
                            v -= sf[f][k] * (w * r_au[o] * bf.cell[o][k] + (1.0 - w) * r_au[nb] * bf.cell[nb][k]);
                        }
                    }
                    phi[f] = v;
                }
                FaceClass::Fixed => phi[f] = vec3::dot(ub[f - g.n_internal], sf[f]),
                FaceClass::Open => {
                    let (c, i) = (own[f], f - g.n_internal);
                    let a = vec3::norm(sf[f]);
                    let mut v = -r_open[c] * a / g.dn[i] * (open_pressure(f) - pn[c]);
                    for &k in &self.comps {
                        v += sf[f][k] * (self.u.values[c][k] + r_au[c] * gradp[c][k]);
                    }
                    if let Some(bf) = &self.body_force {
                        v += r_au[c] * bf.face[f];
                        for &k in &self.comps {
                            v -= sf[f][k] * r_au[c] * bf.cell[c][k];
                        }
                    }
                    phi[f] = v;
                }
            }
        }
        self.phi = phi;
        let mut cont: f64 = 0.0;
        for c in 0..n {
            let mut sum = 0.0;
            for &f in mesh.cell_faces(c) {
                if g.empty[f] {
                    continue;
                }
                sum += if f >= g.n_internal || own[f] == c {
                    self.phi[f]
                } else {
                    -self.phi[f]
                };
            }
            if !(use_ref && c == s.p_ref.0) {
                cont = crate::simple::nan_max(cont, sum.abs());
            }
        }
        let area_scale = sf.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
        if seg.is_none() && self.mass_unsolved_at.is_none() {
            // F-1482, ADR 1608 D1: `cont` is what the solve left in the continuity rows
            let speeds = self.u.values.iter().chain(&ub).map(|v| vec3::norm(*v));
            let speed = speeds.fold(0.0, f64::max);
            let terms = || blocks.largest_continuity_terms(&x);
            if self.mass_watch.sees(missing_before, cont, speed, area_scale, terms) {
                self.mass_unsolved_at = Some(self.iteration);
            }
        }
        let info = IterationInfo {
            iteration: self.iteration,
            max_du,
            continuity: cont / area_scale.max(1e-300),
            p_iters: stats.iterations,
            res_u,
            res_p,
            overflow: stats.initial_residual.is_infinite(),
        };
        self.history.push(info);
        if seg.is_some() && self.acceleration_depth > 0 {
            self.accelerate(&u_old);
        }
        info
    }

    /// ADR 1528 D4: replace the state (velocity, pressure, flux) by the Anderson combination. The residual is that of the
    /// velocity in the volume-weighted L2 norm; the state is stored as the solved components, `p` and `phi` in one vector.
    fn accelerate(&mut self, u_old: &[Vec3]) {
        let n = u_old.len();
        let vol = self.geom.mesh.cell_volumes();
        let mut f = Vec::with_capacity(self.comps.len() * n);
        let mut x = Vec::with_capacity((self.comps.len() + 1) * n + self.phi.len());
        for &k in &self.comps {
            for c in 0..n {
                f.push(vol[c].sqrt() * (self.u.values[c][k] - u_old[c][k]));
                x.push(self.u.values[c][k]);
            }
        }
        x.extend_from_slice(&self.p.values);
        x.extend_from_slice(&self.phi);
        let x = self.anderson.next(self.acceleration_depth, f, x);
        for (ci, &k) in self.comps.iter().enumerate() {
            for c in 0..n {
                self.u.values[c][k] = x[ci * n + c];
            }
        }
        let at = self.comps.len() * n;
        self.p.values.copy_from_slice(&x[at..at + n]);
        self.phi.copy_from_slice(&x[at + n..]);
    }

    /// Iterate until the largest velocity change falls below `tol` or `max_iter` is reached.
    pub fn run(&mut self, max_iter: usize, tol: f64) -> RunSummary {
        let mut last = IterationInfo {
            iteration: 0,
            max_du: f64::INFINITY,
            continuity: f64::INFINITY,
            p_iters: 0,
            res_u: f64::INFINITY,
            res_p: f64::INFINITY,
            overflow: false,
        };
        for _ in 0..max_iter {
            last = self.iterate();
            if last.max_du < tol && last.continuity < 1e-6 {
                return RunSummary {
                    iterations: last.iteration,
                    converged: true,
                    last,
                };
            }
        }
        RunSummary {
            iterations: last.iteration,
            converged: false,
            last,
        }
    }
}

#[cfg(test)]
mod one_cell_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simple::{SimpleSettings, SimpleSolver};
    use crate::FixedValue;
    use std::cell::Cell;

    thread_local! {
        /// Hierarchies are built with the stored zeros of before F-1813; the operator complexity of the last one.
        static WITH_ZEROS: Cell<bool> = const { Cell::new(false) };
        static COMPLEXITY: Cell<f64> = const { Cell::new(0.0) };
    }

    pub(super) fn hierarchy(a: &CsrMatrix, settings: AmgSettings) -> Amg {
        let amg = match WITH_ZEROS.get() {
            true => Amg::with_stored_zeros(a, settings),
            false => Amg::new(a, settings),
        };
        COMPLEXITY.set(amg.operator_complexity());
        amg
    }

    /// G-8 of ADR 1869 (F-1813): on a mesh with thin layers the solver takes the same path, bit for bit, whether the coarse
    /// levels store exact zeros or not.
    #[test]
    fn g8_stored_zeros_do_not_change_an_iteration() {
        let mut ys = vec![0.0];
        for j in 0..20i32 {
            ys.push(ys[j as usize] + 1e-3 * 1.5f64.powi(j.min(19 - j)));
        }
        let height = ys[20];
        ys.iter_mut().for_each(|y| *y /= height);
        let xs: Vec<f64> = (0..=24).map(|i| i as f64 / 24.0).collect();
        let run = |zeros: bool| {
            WITH_ZEROS.set(zeros);
            let mesh = rcfd_mesh::gen::box_2d_coords(&xs, &ys, 1.0).unwrap();
            let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
            let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
            for (patch, speed) in [("xmin", 0.0), ("xmax", 0.0), ("ymin", 0.0), ("ymax", 1.0)] {
                u.set_bc(&geom, patch, Box::new(FixedValue::vector([speed, 0.0, 0.0])))
                    .unwrap();
            }
            let p = ScalarField::uniform("p", &geom, 0.0);
            let mut sol = CoupledSolver::new(geom, u, p, CoupledSettings::new(0.01)).unwrap();
            let mut path = Vec::new();
            for _ in 0..10 {
                let i = sol.iterate();
                let numbers = [i.res_u, i.res_p, i.continuity, i.max_du].map(f64::to_bits);
                path.push((sol.linear_iterations, numbers));
            }
            let u: Vec<u64> = sol.u.values.iter().flatten().map(|v| v.to_bits()).collect();
            let p: Vec<u64> = sol.p.values.iter().map(|v| v.to_bits()).collect();
            WITH_ZEROS.set(false);
            (path, u, p, COMPLEXITY.get())
        };
        let (now, before) = (run(false), run(true));
        println!(
            "G-8 linear iterations {}, operator complexity {:.2}, with the zeros {:.2}",
            now.0[9].0, now.3, before.3
        );
        assert!(now.0[9].0 > 10, "the linear solver did no work");
        assert_eq!(now.0, before.0, "G-8: the path");
        assert!(now.1 == before.1 && now.2 == before.2, "G-8: velocity and pressure");
        assert!(before.3 >= 1.2 * now.3, "the case has no zeros to leave out");
    }

    /// U2 of ADR 1528 (F-1192): `alpha A_c <= S <= A_c` for the compact and the full Schur matrix of the first outer iteration.
    #[test]
    fn the_compact_schur_matrix_bounds_the_full_one() {
        let alpha = 0.7;
        let matrix = |compact: bool| {
            let geom = Arc::new(FvGeometry::new(Arc::new(rcfd_mesh::gen::cavity_2d(8, 1.0).unwrap())).unwrap());
            let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
            u.set_bc(&geom, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
                .unwrap();
            u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
                .unwrap();
            let p = ScalarField::uniform("p", &geom, 0.0);
            let mut settings = CoupledSettings::new(0.01);
            settings.alpha_u = 1.0;
            let mut sol = CoupledSolver::new(geom, u, p, settings).unwrap();
            sol.segregated = Some(SegregatedFixedPoint {
                alpha_u: alpha,
                coupling: Coupling::Simple,
            });
            sol.compact_schur = compact;
            sol.iterate();
            (
                sol.kept.unwrap().parts.s_mat,
                sol.settings.p_ref.0,
                sol.geom.mesh.cell_centres().to_vec(),
            )
        };
        let (a_c, reference, x) = matrix(true);
        let (full, _, _) = matrix(false);
        assert!(a_c.col.len() < full.col.len());
        let form = |m: &CsrMatrix, p: &[f64]| {
            let mut y = vec![0.0; p.len()];
            m.matvec(p, &mut y);
            dot(p, &y)
        };
        for k in 0..5 {
            let mut p: Vec<f64> = (0..x.len())
                .map(|c| match k {
                    0 => (3.0 * x[c][0]).cos() + x[c][1],
                    1 => [1.0, -1.0][((8.0 * x[c][0]) as usize + (8.0 * x[c][1]) as usize) % 2],
                    _ => ((c * c * (k + 3) + 7 * c) % 23) as f64 - 11.0,
                })
                .collect();
            p[reference] = 0.0;
            let ratio = form(&full, &p) / form(&a_c, &p);
            eprintln!("U2 pressure {k}: x.Sx / x.A_c x = {ratio}");
            assert!(
                (alpha - 1e-12..=1.0 + 1e-12).contains(&ratio),
                "pressure {k}: {ratio} outside [{alpha}, 1]"
            );
        }
    }

    /// U1 of ADR 1528 (F-1192): the pattern gives the bits of `CsrMatrix::from_triplets`, and a list of another length or
    /// with a changed column does not fit.
    #[test]
    fn triplet_pattern_gives_the_bits_of_from_triplets() {
        let keys = [
            (2, 1),
            (0, 0),
            (2, 1),
            (0, 3),
            (3, 3),
            (0, 0),
            (2, 0),
            (3, 3),
            (0, 0),
            (3, 2),
            (0, 3),
        ];
        let first: Vec<f64> = (0..keys.len()).map(|i| 0.1 * i as f64 + 0.3).collect();
        // a -0.0 first in a group (0, 3), alone in its group (3, 2), and values whose sums round
        let other = [1e16, -0.0, 1.0, -0.0, 0.7, 1.0 / 3.0, 2.5, 0.2, -1e16, -0.0, 0.1];
        let list =
            |v: &[f64]| -> Vec<(usize, usize, f64)> { keys.iter().zip(v).map(|(&(r, c), &x)| (r, c, x)).collect() };
        let pat = TripletPattern::new(4, &list(&first));
        for v in [&first[..], &other[..]] {
            let a = pat.assemble(&list(v)).expect("the same keys fit");
            let b = CsrMatrix::from_triplets(4, list(v));
            assert_eq!((a.n, a.ncols, &a.row_ptr, &a.col), (b.n, b.ncols, &b.row_ptr, &b.col));
            let bits = |m: &CsrMatrix| m.val.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
            assert_eq!(bits(&a), bits(&b), "values {v:?}");
        }
        assert!(pat.assemble(&list(&first)[1..]).is_none(), "a shorter list fits");
        let mut moved = list(&first);
        moved[4].1 = 2;
        assert!(pat.assemble(&moved).is_none(), "a changed column fits");
    }

    /// Development check of ADR 1097 D1 (the registered checks are in `tests/coupled_segregated_f1130.rs`): on an 8 x 8
    /// cavity the coupled solve with `segregated` set reaches the fixed point of SIMPLE.
    #[test]
    fn segregated_fixed_point_on_a_small_cavity() {
        let setup = || {
            let geom = Arc::new(FvGeometry::new(Arc::new(rcfd_mesh::gen::cavity_2d(8, 1.0).unwrap())).unwrap());
            let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
            u.set_bc(&geom, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
                .unwrap();
            u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
                .unwrap();
            let p = ScalarField::uniform("p", &geom, 0.0);
            (geom, u, p)
        };
        let (geom, u, p) = setup();
        let mut ss = SimpleSettings::new(0.01, Coupling::Simple);
        ss.convection = ConvScheme::LinearUpwind;
        let alpha_u = ss.alpha_u;
        let mut seg = SimpleSolver::new(geom, u, p, ss);
        for _ in 0..20000 {
            let i = seg.iterate();
            if i.res_u < 1e-12 && i.res_p < 1e-12 {
                break;
            }
        }
        let (geom, u, p) = setup();
        let mut cs = CoupledSettings::new(0.01);
        cs.convection = ConvScheme::LinearUpwind;
        cs.alpha_u = 1.0;
        cs.linear.tol_rel = 0.1;
        let mut c = CoupledSolver::new(geom, u, p, cs).unwrap();
        c.segregated = Some(SegregatedFixedPoint {
            alpha_u,
            coupling: Coupling::Simple,
        });
        for _ in 0..300 {
            let i = c.iterate();
            if i.res_u < 1e-12 && i.res_p < 1e-12 {
                break;
            }
        }
        let mut du: f64 = 0.0;
        for (a, b) in c.u.values.iter().zip(&seg.u.values) {
            du = du.max((a[0] - b[0]).abs()).max((a[1] - b[1]).abs());
        }
        eprintln!(
            "segregated {} iterations, coupled {} iterations, max du {du:e}",
            seg.history.len(),
            c.iterations()
        );
        assert!(du <= 1e-8, "max velocity difference {du:e}");
    }
}
