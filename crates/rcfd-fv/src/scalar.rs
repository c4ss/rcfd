//! Scalar transport `div(phi s) - div(D grad s) = S` (steady iterations or transient steps) shared by the temperature equation
//! (F-050), passive scalars and multicomponent species (F-053).
//!
//! [`sweep`] is the one implicit sweep (convection and diffusion operators of momentum, optional
//! volumetric source, under-relaxation, linear solve); [`EnergySolver`](crate::energy::EnergySolver)
//! and [`ScalarTransport`] both call it. [`boundary_flux`] returns the discrete flux through the
//! boundary faces with the same coefficients the matrix uses, so for a conservative scheme the net
//! boundary outflow equals the integrated source up to the linear-solver residual.
//!
//! A [`SpeciesSet`] transports `N - 1` mass fractions and closes the last one by difference
//! (`Y_N = 1 - sum Y_i`), the usual treatment of the balance species: the sum is one to round-off by
//! construction, and every transported species is conserved separately.

use crate::bc::FaceCoeffs;
use crate::convection::{convection, ConvScheme};
use crate::ddt::{add_ddt, History, TimeScheme};
use crate::diffusion::{
    laplacian_opt, secondary_boundary_gradient, secondary_cell_gradient, uniform_gamma, GradientOptions,
};
use crate::field::ScalarField;
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::gradient::{least_squares, limiter, Limiter};
use crate::pressure::CoupledNonOrth;
use crate::simple::normalised_residual;
use rcfd_core::vec3;
use rcfd_linalg::vecops::map_indexed;
use rcfd_linalg::{bicgstab, CsrMatrix, Ilu0, SolveControl};
use std::sync::Arc;

/// Inputs of one scalar sweep.
pub struct SweepInputs<'a> {
    /// Face flux (volumetric, positive out of the owner).
    pub phi: &'a [f64],
    /// Diffusivity at every face.
    pub gamma: &'a [f64],
    /// Convection scheme.
    pub scheme: ConvScheme,
    /// Implicit under-relaxation factor (1 = none).
    pub relax: f64,
    /// Volumetric source per cell (scalar units per second).
    pub source: Option<&'a [f64]>,
    /// Linear solver controls.
    pub solver: &'a SolveControl,
    /// Time derivative with its scheme, step size and history (transient run); `None` is steady.
    pub ddt: Option<(TimeScheme, f64, &'a History)>,
}

/// Optional additions of [`sweep_ext`] (zone sources, ADR 0019 D2): an implicit linear sink and fixed-value cells.
#[derive(Default, Clone, Copy)]
pub struct SweepExtras<'a> {
    /// Linear sink coefficient `k` per cell (1/s): `k * V` is added to the diagonal (`S = -k phi + ...`).
    pub sink: Option<&'a [f64]>,
    /// Cells held at a value; their equation is replaced by `phi_c = value` and their column is moved to the
    /// right-hand sides of the neighbours, so a symmetric system stays symmetric.
    pub fixed: Option<&'a [Option<f64>]>,
    /// Capacity weight per cell multiplying the cell volume in the time derivative (conjugate heat transfer, ADR 0024
    /// D1: `(rho cp)_c / (rho cp)_ref`); `None` is the plain derivative and leaves the existing path untouched.
    pub ddt_weight: Option<&'a [f64]>,
    /// Options of the explicit non-orthogonal flux of the diffusion term (ADR 0016 D2, ADR 0190 K3); `None` assembles the
    /// plain [`crate::diffusion::laplacian`] as before. They act only where the scheme computes a cell gradient.
    pub gradient: Option<GradientOptions>,
    /// F-1433 (ADR 1562): treat every coupled (periodic) face as the internal face to the partner cell's image: with a scheme that
    /// needs a gradient the partner cell is the point of the gradient there, and the face has the scheme's own value and the
    /// non-orthogonal part of the diffusion ([`CoupledNonOrth`]); with every scheme the partner's value is an unknown of the solve
    /// and not that of the last sweep. `false`: the central value, no non-orthogonal part, the last sweep's value.
    pub coupled: bool,
    /// Limiter of the gradient that [`ConvScheme::LinearUpwind`] extrapolates with (F-1796, ADR 1852 D5); `None`: unlimited. The
    /// diffusion keeps the unlimited gradient, as the momentum equation does.
    pub limiter: Option<Limiter>,
    /// Take the mass error of the flow out of the equation (F-1803): `div(phi s) - s div(phi)` in place of `div(phi s)`. The sum of
    /// the fluxes of a cell that is not settled then makes no source, and a uniform field stays uniform. Both are the same where the
    /// fluxes of every cell add up to zero; before that the balance over the domain closes to the mass error only. Implicit: with the
    /// upwind part the diagonal is the sum of the inflows. `false`: `div(phi s)`.
    pub advective: bool,
}

/// One implicit sweep of the transport equation for `field`; returns the normalised residual
/// before the solve.
pub fn sweep(geom: &FvGeometry, field: &mut ScalarField, inp: &SweepInputs) -> f64 {
    sweep_ext(geom, field, inp, &SweepExtras::default())
}

/// [`sweep`] with an implicit linear sink and fixed-value cells.
pub fn sweep_ext(geom: &FvGeometry, field: &mut ScalarField, inp: &SweepInputs, ext: &SweepExtras) -> f64 {
    if let Some(fx) = ext.fixed {
        for (v, f) in field.values.iter_mut().zip(fx) {
            if let Some(x) = f {
                *v = *x;
            }
        }
    }
    let cells = field.values.clone();
    let bc = field.boundary_coeffs(geom);
    let bvals = field.boundary_values(geom);
    let cn = ext
        .coupled
        .then(|| CoupledNonOrth::build(geom, |pi| field.bc(pi).is_coupled()));
    let grad = inp.scheme.needs_gradient().then(|| match &cn {
        Some(cn) => cn.scalar_gradient(geom, &cells, &bvals),
        None => least_squares(geom, &cells, &bvals),
    });
    let mut m = match (&cn, &grad) {
        (Some(cn), Some(grad)) => {
            let mut m = cn.scalar_convection(geom, inp.phi, &cells, &bc, inp.scheme, grad);
            cn.add_scalar_rhs(&mut m.b, inp.gamma, grad);
            m
        }
        _ => {
            let mut wide = crate::gradient::point_neighbour_gradient(geom, inp.scheme, &cells, &bvals, &[]);
            if let (Some(kind), ConvScheme::LinearUpwind, Some(g)) =
                (ext.limiter, inp.scheme, wide.as_ref().or(grad.as_ref()))
            {
                let psi = limiter(geom, &cells, &bvals, g, kind);
                wide = Some(g.iter().zip(&psi).map(|(g, k)| vec3::scale(*g, *k)).collect());
            }
            convection(
                geom,
                inp.phi,
                &cells,
                &bc,
                inp.scheme,
                wide.as_deref().or(grad.as_deref()),
            )
        }
    };
    if ext.advective {
        let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
        for (f, phi) in inp.phi.iter().enumerate() {
            m.a.diag[own[f]] -= phi;
            if f < geom.n_internal {
                m.a.diag[nei[f]] += phi;
            }
        }
    }
    m.add(&laplacian_opt(
        geom,
        inp.gamma,
        &bc,
        grad.as_deref(),
        &cells,
        &bvals,
        ext.gradient,
    ));
    if let Some(s) = inp.source {
        let vol = geom.mesh.cell_volumes();
        for c in 0..cells.len() {
            m.b[c] += s[c] * vol[c];
        }
    }
    if let Some(k) = ext.sink {
        let vol = geom.mesh.cell_volumes();
        for c in 0..cells.len() {
            m.a.diag[c] += k[c] * vol[c];
        }
    }
    if let Some((scheme, dt, hist)) = inp.ddt {
        m = match ext.ddt_weight {
            Some(w) => {
                let vol: Vec<f64> = geom.mesh.cell_volumes().iter().zip(w).map(|(v, w)| v * w).collect();
                add_ddt(scheme, m, &vol, dt, hist)
            }
            None => add_ddt(scheme, m, geom.mesh.cell_volumes(), dt, hist),
        };
    }
    if let Some(fx) = ext.fixed {
        impose_fixed(&mut m, fx);
    }
    let res = normalised_residual(&m, &cells);
    m.relax(inp.relax, &cells);
    let mut x = cells;
    let links = cn.map_or_else(Vec::new, |cn| cn.links(geom, inp.phi, inp.gamma));
    if links.is_empty() {
        m.solve(&mut x, inp.solver);
    } else {
        solve_linked(m, &links, ext.fixed, &mut x, inp.solver);
    }
    if let Some(fx) = ext.fixed {
        for (v, f) in x.iter_mut().zip(fx) {
            if let Some(val) = f {
                *v = *val;
            }
        }
    }
    field.values = x;
    res
}

/// Solve `m` with the partner cells of the coupled faces as unknowns; `x` enters with the values the sweep started from. A link to or
/// from a fixed cell stays on the right-hand side, where its value is already the right one.
fn solve_linked(
    mut m: FvMatrix,
    links: &[(usize, usize, f64)],
    fixed: Option<&[Option<f64>]>,
    x: &mut [f64],
    ctl: &SolveControl,
) {
    let held = |c: usize| fixed.is_some_and(|fx| fx[c].is_some());
    let csr = m.a.to_csr();
    let mut t: Vec<(usize, usize, f64)> = (0..csr.n)
        .flat_map(|r| (csr.row_ptr[r]..csr.row_ptr[r + 1]).map(move |i| (r, i)))
        .map(|(r, i)| (r, csr.col[i], csr.val[i]))
        .collect();
    for &(r, c, a) in links.iter().filter(|l| !held(l.0) && !held(l.1)) {
        m.b[r] += a * x[c];
        t.push((r, c, a));
    }
    let a = CsrMatrix::from_triplets(csr.n, t);
    bicgstab(&a, &m.b, x, &Ilu0::new(&a), ctl);
}

/// Replace the equations of the fixed cells by `phi_c = value`, moving their columns to the right-hand sides.
fn impose_fixed(m: &mut FvMatrix, fixed: &[Option<f64>]) {
    let addr = m.a.addr.clone();
    for f in 0..addr.lower.len() {
        let (a, b) = (addr.lower[f], addr.upper[f]);
        match (fixed[a], fixed[b]) {
            (None, None) => {}
            (Some(va), None) => {
                // column a of row b moves to the right-hand side
                m.b[b] -= m.a.lower[f] * va;
                m.a.lower[f] = 0.0;
                m.a.upper[f] = 0.0;
            }
            (None, Some(vb)) => {
                m.b[a] -= m.a.upper[f] * vb;
                m.a.upper[f] = 0.0;
                m.a.lower[f] = 0.0;
            }
            (Some(_), Some(_)) => {
                m.a.upper[f] = 0.0;
                m.a.lower[f] = 0.0;
            }
        }
    }
    for (c, fx) in fixed.iter().enumerate() {
        if let Some(v) = fx {
            m.a.diag[c] = 1.0;
            m.b[c] = *v;
        }
    }
}

/// Discrete flux of a scalar out of the domain through one boundary patch.
#[derive(Debug, Clone, PartialEq)]
pub struct PatchFlux {
    /// Patch name.
    pub patch: String,
    /// Convective outflow `sum phi_f s_f`.
    pub convective: f64,
    /// Diffusive outflow `-sum D_f |S_f| ds/dn`.
    pub diffusive: f64,
    /// Volume flow out through the patch `sum phi_f`.
    pub volume_flow: f64,
}

impl PatchFlux {
    /// Total outflow of the scalar.
    pub fn total(&self) -> f64 {
        self.convective + self.diffusive
    }
}

/// Boundary fluxes per patch, evaluated with the boundary coefficients that [`sweep`] assembles. The part of the diffusion along a
/// slanted face is not in it; [`ScalarTransport::boundary_flux`] has it.
/// Empty (2-D) patches are skipped.
pub fn boundary_flux(geom: &FvGeometry, phi: &[f64], gamma: &[f64], field: &ScalarField) -> Vec<PatchFlux> {
    let bc: Vec<FaceCoeffs> = field.boundary_coeffs(geom);
    let own = geom.mesh.owner();
    let sf = geom.mesh.face_area_vectors();
    geom.mesh
        .patches()
        .iter()
        .filter(|p| p.kind != rcfd_mesh::PatchKind::Empty)
        .map(|p| {
            let (mut conv, mut diff, mut vol) = (0.0, 0.0, 0.0);
            for f in p.faces() {
                if geom.empty[f] {
                    continue;
                }
                let co = &bc[f - geom.n_internal];
                let s = field.values[own[f]];
                conv += phi[f] * co.value(s);
                diff -= gamma[f] * vec3::norm(sf[f]) * co.gradient(s);
                vol += phi[f];
            }
            PatchFlux {
                patch: p.name.clone(),
                convective: conv,
                diffusive: diff,
                volume_flow: vol,
            }
        })
        .collect()
}

/// The part `k . g` of the slope through each boundary face (index `f - n_internal`) that runs along the face, as
/// [`crate::diffusion::laplacian_with`] has it on a slanted cell with a given value: `k = S - d |S|^2 / (S . d)` and `g` the gradient
/// the equation takes (F-1805, ADR 1861). Zero on every other face and where the slant is below 1e-12 of the area. Times the
/// diffusivity of the face it is the flux into the domain that the slope from the cell centre leaves out. For an equation whose
/// scheme has a gradient.
pub fn slanted_boundary_slopes(
    geom: &FvGeometry,
    field: &ScalarField,
    gradient: Option<GradientOptions>,
    coupled: bool,
) -> Vec<f64> {
    let (cells, bc, bvals) = (&field.values, field.boundary_coeffs(geom), field.boundary_values(geom));
    let grad = if coupled {
        CoupledNonOrth::build(geom, |pi| field.bc(pi).is_coupled()).scalar_gradient(geom, cells, &bvals)
    } else {
        least_squares(geom, cells, &bvals)
    };
    let opts = gradient.unwrap_or_default();
    let grad = secondary_cell_gradient(geom, cells, &bvals, &grad, &opts).unwrap_or(grad);
    map_indexed(bc.len(), |i| {
        let f = geom.n_internal + i;
        if geom.empty[f] || bc[i].a != 0.0 {
            return 0.0;
        }
        let (s, d) = (geom.mesh.face_area_vectors()[f], geom.delta[f]);
        let k = vec3::sub(s, vec3::scale(d, vec3::dot(s, s) / vec3::dot(s, d)));
        if vec3::norm(k) <= 1e-12 * vec3::norm(s) {
            return 0.0;
        }
        secondary_boundary_gradient(geom, f, &grad, cells, &bvals, opts.boundary).map_or(0.0, |g| vec3::dot(k, g))
    })
}

/// A transported scalar with constant or per-face diffusivity.
pub struct ScalarTransport {
    /// Geometry.
    pub geom: Arc<FvGeometry>,
    /// The scalar with its boundary conditions.
    pub field: ScalarField,
    /// Diffusivity (m^2/s).
    pub diffusivity: f64,
    /// Diffusivity at every face; `None` uses `diffusivity`.
    pub diffusivity_face: Option<Vec<f64>>,
    /// Convection scheme.
    pub convection: ConvScheme,
    /// Implicit under-relaxation factor (1 for the linear frozen-flux problem).
    pub relax: f64,
    /// Volumetric source (scalar units per second) per cell.
    pub source: Option<Vec<f64>>,
    /// Linear solver controls.
    pub solver: SolveControl,
    /// Implicit linear sink coefficient per cell (1/s), see [`SweepExtras`].
    pub sink: Option<Vec<f64>>,
    /// Cells held at a value, see [`SweepExtras`].
    pub fixed: Option<Vec<Option<f64>>>,
    /// Old time levels for transient runs ([`ScalarTransport::advance`]).
    pub history: History,
    /// Gradient options of the diffusion term, see [`SweepExtras::gradient`] (`None` from [`ScalarTransport::new`]).
    pub gradient: Option<GradientOptions>,
    /// Periodic faces as internal ones, see [`SweepExtras::coupled`] (`false` from [`ScalarTransport::new`]).
    pub coupled: bool,
}

impl ScalarTransport {
    /// New transport with the tight default solver tolerance used for conservation checks.
    pub fn new(geom: Arc<FvGeometry>, field: ScalarField, diffusivity: f64) -> Self {
        let history = History::new(field.values.clone());
        ScalarTransport {
            geom,
            field,
            diffusivity,
            diffusivity_face: None,
            convection: ConvScheme::LinearUpwind,
            relax: 1.0,
            source: None,
            solver: SolveControl {
                tol_abs: 1e-300,
                tol_rel: 1e-13,
                max_iter: 2000,
            },
            sink: None,
            fixed: None,
            history,
            gradient: None,
            coupled: false,
        }
    }

    fn gamma(&self) -> Vec<f64> {
        match &self.diffusivity_face {
            Some(g) => g.clone(),
            None => uniform_gamma(&self.geom, self.diffusivity),
        }
    }

    /// One sweep on the flux `phi`; returns the normalised residual before the solve.
    pub fn iterate(&mut self, phi: &[f64]) -> f64 {
        let gamma = self.gamma();
        let geom = self.geom.clone();
        sweep_ext(
            &geom,
            &mut self.field,
            &SweepInputs {
                phi,
                gamma: &gamma,
                scheme: self.convection,
                relax: self.relax,
                source: self.source.as_deref(),
                solver: &self.solver,
                ddt: None,
            },
            &SweepExtras {
                sink: self.sink.as_deref(),
                fixed: self.fixed.as_deref(),
                gradient: self.gradient,
                coupled: self.coupled,
                ..Default::default()
            },
        )
    }

    /// One transient step of size `dt` on the flux `phi`: no relaxation, one linear solve; the new level is pushed
    /// into [`ScalarTransport::history`]. Returns the normalised residual before the solve.
    pub fn advance(&mut self, phi: &[f64], dt: f64, scheme: TimeScheme) -> f64 {
        let gamma = self.gamma();
        let geom = self.geom.clone();
        let res = sweep_ext(
            &geom,
            &mut self.field,
            &SweepInputs {
                phi,
                gamma: &gamma,
                scheme: self.convection,
                relax: 1.0,
                source: self.source.as_deref(),
                solver: &self.solver,
                ddt: Some((scheme, dt, &self.history)),
            },
            &SweepExtras {
                sink: self.sink.as_deref(),
                fixed: self.fixed.as_deref(),
                gradient: self.gradient,
                coupled: self.coupled,
                ..Default::default()
            },
        );
        self.history.push(self.field.values.clone(), dt);
        res
    }

    /// Boundary fluxes per patch for the current field, as the equation has them: with the part of the diffusion along a slanted face
    /// of a given value where the scheme has a gradient (F-1805, ADR 1861). A face with a slant below 1e-12 counts as square.
    pub fn boundary_flux(&self, phi: &[f64]) -> Vec<PatchFlux> {
        let gamma = self.gamma();
        let mut out = boundary_flux(&self.geom, phi, &gamma, &self.field);
        if self.convection.needs_gradient() {
            let along = slanted_boundary_slopes(&self.geom, &self.field, self.gradient, self.coupled);
            for p in &mut out {
                let faces = self.geom.mesh.patch(&p.patch).expect("a patch of this mesh").faces();
                p.diffusive = faces.fold(p.diffusive, |q, f| q - gamma[f] * along[f - self.geom.n_internal]);
            }
        }
        out
    }

    /// Net outflow through all boundaries minus the integrated source: zero for a converged,
    /// conservative solution.
    pub fn imbalance(&self, phi: &[f64]) -> f64 {
        let out: f64 = self.boundary_flux(phi).iter().map(PatchFlux::total).sum();
        let src: f64 = self.source.as_ref().map_or(0.0, |s| {
            s.iter().zip(self.geom.mesh.cell_volumes()).map(|(a, v)| a * v).sum()
        });
        out - src
    }

    /// Sum of the absolute boundary fluxes, the natural scale of the imbalance.
    pub fn flux_scale(&self, phi: &[f64]) -> f64 {
        self.boundary_flux(phi)
            .iter()
            .map(|p| p.convective.abs() + p.diffusive.abs())
            .sum()
    }
}

/// Multicomponent mass fractions: `N - 1` transported species and one balance species closed by difference.
pub struct SpeciesSet {
    /// Transported species (all but the balance species).
    pub transported: Vec<ScalarTransport>,
    /// Name of every species; the balance species is the last entry.
    pub names: Vec<String>,
}

impl SpeciesSet {
    /// Sweep every transported species; returns the residuals.
    pub fn iterate(&mut self, phi: &[f64]) -> Vec<f64> {
        self.transported.iter_mut().map(|s| s.iterate(phi)).collect()
    }

    /// Mass fraction of the balance species in every cell, `1 - sum Y_i`.
    pub fn balance_fractions(&self) -> Vec<f64> {
        let n = self.transported.first().map_or(0, |s| s.field.values.len());
        let mut y = vec![1.0; n];
        for s in &self.transported {
            for (a, b) in y.iter_mut().zip(&s.field.values) {
                *a -= b;
            }
        }
        y
    }

    /// Net boundary outflow of the balance species: the volume outflow minus the other species'
    /// net outflows (its flux follows from the closure `sum Y = 1` and `sum J_i = 0`).
    pub fn balance_outflow(&self, phi: &[f64]) -> f64 {
        let Some(first) = self.transported.first() else {
            return 0.0;
        };
        let g = &first.geom;
        let vol: f64 = (g.n_internal..g.mesh.n_faces())
            .filter(|&f| !g.empty[f])
            .map(|f| phi[f])
            .sum();
        let others: f64 = self
            .transported
            .iter()
            .map(|s| s.boundary_flux(phi).iter().map(PatchFlux::total).sum::<f64>())
            .sum();
        vol - others
    }
}
