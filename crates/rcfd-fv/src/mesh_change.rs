//! Change to another mesh during a run (F-1509, ADR 1673): cell densities are carried by the common volumes of the cells
//! ([`rcfd_mesh::overlap`]) with limited gradients, and the face flux is built anew and made to fit the mass balance.
//!
//! The solvers that change: [`crate::varden::VarDensitySolver::change_mesh`] and [`PimpleSolver::change_mesh`].

use crate::bc::FaceCoeffs;
use crate::convection::face_flux;
use crate::diffusion::laplacian;
use crate::geometry::FvGeometry;
use crate::gradient::least_squares;
use crate::pimple::PimpleSolver;
use crate::pressure::{boundary_values_pbc, divergence, pressure_bc_with, PressureBc};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_linalg::SolveControl;
use rcfd_mesh::overlap::{nearest_faces, Overlap};
use rcfd_mesh::PatchKind;
use std::sync::Arc;

/// Part of the whole volume by which the space of the two meshes may differ (ADR 1673).
pub const SPACE_TOLERANCE: f64 = 1e-6;
/// Mass balance that a new flux must meet, over its largest face value (ADR 1673, V7).
const BALANCE: f64 = 1e-10;

/// Two meshes of the same space and what is needed to carry a state from one to the other.
#[derive(Debug, Clone)]
pub struct MeshChange {
    /// The mesh that is left.
    pub old: Arc<FvGeometry>,
    /// The mesh that takes over.
    pub new: Arc<FvGeometry>,
    /// The common volumes of their cells.
    pub overlap: Overlap,
    /// Per patch, of every new face the nearest old face (places in the patch).
    faces: Vec<Vec<usize>>,
}

impl MeshChange {
    /// Compares the two meshes. Refused: patches that differ in name, kind or order, periodic patches, and meshes that do not
    /// fill the same space to [`SPACE_TOLERANCE`].
    pub fn new(old: Arc<FvGeometry>, new: Arc<FvGeometry>) -> Result<MeshChange> {
        let (a, b) = (old.mesh.patches(), new.mesh.patches());
        if a.len() != b.len() || a.iter().zip(b).any(|(x, y)| x.name != y.name || x.kind != y.kind) {
            let names = |p: &[rcfd_mesh::mesh::Patch]| {
                p.iter()
                    .map(|p| format!("{} ({:?})", p.name, p.kind))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            return Err(Error::Mesh(format!(
                "the new mesh must have the patches of the old one, in the same order: {} against {}",
                names(b),
                names(a)
            )));
        }
        if let Some(p) = a
            .iter()
            .find(|p| p.kind == PatchKind::Cyclic || p.periodic_with.is_some())
        {
            return Err(Error::Mesh(format!(
                "patch {} is periodic: a run with periodic patches cannot change its mesh",
                p.name
            )));
        }
        let overlap = Overlap::between(&old.mesh, &new.mesh)?;
        overlap.check(SPACE_TOLERANCE)?;
        let faces = a
            .iter()
            .map(|p| nearest_faces(&old.mesh, &new.mesh, &p.name))
            .collect::<Result<Vec<_>>>()?;
        Ok(MeshChange {
            old,
            new,
            overlap,
            faces,
        })
    }

    /// Per patch, of every new face the nearest old face (places in the patch), for `on_mesh` of a field.
    pub fn faces(&self) -> &[Vec<usize>] {
        &self.faces
    }

    /// Least-squares gradients of `q`, each scaled down so that no part of its cell gets a value outside the range of the cell,
    /// the cells that share a point with it and its boundary faces (`bvals`, index `f - n_internal`).
    pub fn limited_gradient(&self, q: &[f64], bvals: &[f64]) -> Vec<Vec3> {
        let g = &self.old;
        let mesh = &g.mesh;
        let mut point = vec![(f64::INFINITY, f64::NEG_INFINITY); mesh.n_points()];
        let widen = |r: &mut (f64, f64), v: f64| *r = (r.0.min(v), r.1.max(v));
        for f in 0..mesh.n_faces() {
            for &p in mesh.face_points(f) {
                widen(&mut point[p], q[mesh.owner()[f]]);
                if f < g.n_internal {
                    widen(&mut point[p], q[mesh.neighbour()[f]]);
                }
            }
        }
        let mut range: Vec<(f64, f64)> = q.iter().map(|&v| (v, v)).collect();
        for (c, r) in range.iter_mut().enumerate() {
            for &f in mesh.cell_faces(c) {
                for &p in mesh.face_points(f) {
                    widen(r, point[p].0);
                    widen(r, point[p].1);
                }
                if f >= g.n_internal && !g.empty[f] {
                    widen(r, bvals[f - g.n_internal]);
                }
            }
        }
        let mut grad = least_squares(g, q, bvals);
        let mut factor = vec![1.0f64; q.len()];
        for p in self.overlap.parts.iter().flatten() {
            let o = p.old;
            let d = vec3::dot(grad[o], vec3::sub(p.centre, self.overlap.centre[o]));
            let room = if d > 0.0 { range[o].1 - q[o] } else { range[o].0 - q[o] };
            if d != 0.0 {
                factor[o] = factor[o].min((room / d).max(0.0));
            }
        }
        for (g, l) in grad.iter_mut().zip(&factor) {
            *g = vec3::scale(*g, *l);
        }
        grad
    }

    /// A cell density (per volume) on the new mesh, with limited gradients; its total is kept to rounding.
    pub fn carry(&self, q: &[f64], bvals: &[f64]) -> Vec<f64> {
        let grad = self.limited_gradient(q, bvals);
        self.overlap.carry(&self.old.mesh, &self.new.mesh, q, &grad)
    }

    /// As [`Self::carry`], for a vector.
    pub fn carry_vector(&self, q: &[Vec3], bvals: &[Vec3]) -> Vec<Vec3> {
        let part = |k: usize| {
            let of = |v: &[Vec3]| v.iter().map(|x| x[k]).collect::<Vec<_>>();
            self.carry(&of(q), &of(bvals))
        };
        let [x, y, z] = [0, 1, 2].map(part);
        (0..x.len()).map(|c| [x[c], y[c], z[c]]).collect()
    }

    /// A cell total (not a density) on the new mesh, spread evenly in every old cell.
    pub fn carry_total(&self, total: &[f64]) -> Vec<f64> {
        let q: Vec<f64> = total
            .iter()
            .zip(self.old.mesh.cell_volumes())
            .map(|(t, v)| t / v)
            .collect();
        let flat = vec![[0.0; 3]; q.len()];
        let density = self.overlap.carry(&self.old.mesh, &self.new.mesh, &q, &flat);
        density
            .iter()
            .zip(self.new.mesh.cell_volumes())
            .map(|(d, v)| d * v)
            .collect()
    }
}

/// Corrects the face flux `phi` so that the flux out of every cell is `rate`: `phi -= |S|/d (psi_n - psi_c)`, where `psi` is
/// zero on faces with given pressure and has no gradient on the others. Without a given pressure anywhere `rate` is shifted
/// evenly to what goes through the boundary. Returns the largest departure left over the largest flux; one above `1e-10` is an
/// error.
pub fn balance_flux(geom: &FvGeometry, pbc: &PressureBc, phi: &mut [f64], mut rate: Vec<f64>) -> Result<f64> {
    let (mesh, ni) = (&geom.mesh, geom.n_internal);
    if pbc.coupled.iter().any(|c| c.is_some()) {
        return Err(Error::Numerical(
            "balance_flux: periodic faces are not supported".into(),
        ));
    }
    let coeffs: Vec<FaceCoeffs> = pbc
        .coeffs
        .iter()
        .zip(&geom.dn)
        .map(|(c, dn)| {
            if c.c != 0.0 {
                FaceCoeffs::from_value(0.0, 0.0, *dn)
            } else {
                FaceCoeffs {
                    a: 1.0,
                    b: 0.0,
                    c: 0.0,
                    d: 0.0,
                }
            }
        })
        .collect();
    let closed = !pbc.has_dirichlet();
    if closed {
        let out: f64 = (ni..mesh.n_faces()).filter(|&f| !geom.empty[f]).map(|f| phi[f]).sum();
        let shift = (out - rate.iter().sum::<f64>()) / mesh.total_volume();
        for (r, v) in rate.iter_mut().zip(mesh.cell_volumes()) {
            *r += shift * v;
        }
    }
    let mut m = laplacian(geom, &vec![1.0; mesh.n_faces()], &coeffs, None);
    if closed {
        m.a.diag[0] *= 2.0;
    }
    let ctl = SolveControl {
        tol_abs: 0.0,
        tol_rel: 1e-6,
        max_iter: 20_000,
    };
    let mut left = f64::INFINITY;
    // each sweep solves for what the last one left, which rounding cannot stall
    for _ in 0..8 {
        m.b = rate.iter().zip(divergence(geom, phi)).map(|(r, d)| r - d).collect();
        let scale = phi.iter().chain(&rate).fold(0.0f64, |a, x| a.max(x.abs()));
        let now = m.b.iter().fold(0.0f64, |a, x| a.max(x.abs())) / scale.max(1e-300);
        if !now.is_finite() {
            return Err(Error::Numerical(
                "the face flux after the change of mesh is not a number".into(),
            ));
        }
        // at rounding, or no longer getting better
        if now <= 1e-14 || (now <= BALANCE && now > 0.1 * left) {
            left = now;
            break;
        }
        left = now;
        let mut psi = vec![0.0; geom.n_cells()];
        if m.a.is_symmetric() && geom.n_cells() > 2000 {
            m.solve_amg(&mut psi, &ctl);
        } else {
            m.solve(&mut psi, &ctl);
        }
        for f in 0..mesh.n_faces() {
            let o = mesh.owner()[f];
            if f < ni {
                phi[f] -= geom.lap_coeff[f] * (psi[mesh.neighbour()[f]] - psi[o]);
            } else if !geom.empty[f] {
                phi[f] -= mesh.face_area(f) * coeffs[f - ni].gradient(psi[o]);
            }
        }
    }
    let end: Vec<f64> = rate.iter().zip(divergence(geom, phi)).map(|(r, d)| r - d).collect();
    let scale = phi.iter().chain(&rate).fold(0.0f64, |a, x| a.max(x.abs()));
    left = left.min(end.iter().fold(0.0f64, |a, x| a.max(x.abs())) / scale.max(1e-300));
    if left > BALANCE {
        return Err(Error::Numerical(format!(
            "the face flux after the change of mesh does not fit the mass balance: {left:.2e} of the largest flux is left"
        )));
    }
    Ok(left)
}

impl PimpleSolver {
    /// Changes to the mesh of `change` between two steps (F-1509, ADR 1673): the momentum is carried by the common volumes, the
    /// pressure as a volume mean, and the flux is made divergence-free. What [`Self::replace_mesh`] refuses is refused here; the
    /// solver is then unchanged. Returns what is left of the mass balance over the largest flux.
    pub fn change_mesh(&mut self, change: &MeshChange) -> Result<f64> {
        let (old, new) = (&self.geom, change.new.clone());
        if !Arc::ptr_eq(old, &change.old) {
            return Err(Error::Numerical(
                "change_mesh: the change was made for another mesh than that of the solver".into(),
            ));
        }
        let pbc = pressure_bc_with(old, &self.u, &self.p, true);
        let pb = boundary_values_pbc(old, &pbc, &self.p.values);
        let u = change.carry_vector(&self.u.values, &self.u.boundary_values(old));
        let p = change.carry(&self.p.values, &pb);
        let u_field = self.u.on_mesh(u.clone(), change.faces());
        let p_field = self.p.on_mesh(p.clone(), change.faces());
        let mut phi = face_flux(&new, &u, &u_field.boundary_values(&new));
        let pbc = pressure_bc_with(&new, &u_field, &p_field, true);
        let left = balance_flux(&new, &pbc, &mut phi, vec![0.0; new.n_cells()])?;
        let cell = change.overlap.heir(self.settings.p_ref.0).unwrap_or(0);
        self.replace_mesh(new, u, p, phi).map_err(Error::Numerical)?;
        self.u = u_field;
        self.p = p_field;
        self.settings.p_ref.0 = cell;
        Ok(left)
    }
}
