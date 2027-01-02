//! What the gas does to the boundary of the mesh, with the face values that its momentum equation has (F-1836, ADR 1892).

use super::{DensityMode, VarDensitySolver};
use crate::pressure::boundary_values_pbc;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use std::sync::PoisonError;

impl VarDensitySolver {
    /// Pressure of every boundary face less `reference`, as the momentum equation takes it; in low-Mach mode with the
    /// thermodynamic pressure of the space that the face belongs to.
    pub fn boundary_pressure(&self, reference: f64) -> Vec<f64> {
        let g = &self.geom;
        // the gradients beside a weight or a moving wall are those of the last momentum equation
        let last = self
            .last_pbc
            .clone()
            .filter(|b| b.coeffs.len() == g.mesh.n_boundary_faces());
        let pbc = last.unwrap_or_else(|| self.effective_pbc());
        let own = &g.mesh.owner()[g.n_internal..];
        let level = |c: usize| match self.settings.mode {
            DensityMode::Compressible => 0.0,
            DensityMode::LowMach => self.level_at(c),
        };
        let p = boundary_values_pbc(g, &pbc, &self.p.values);
        p.iter().zip(own).map(|(p, &c)| p + (level(c) - reference)).collect()
    }

    /// Dynamic viscosity of every boundary face, indexed by face (0 on the internal ones): that of the gas at the temperature of
    /// the face, and with `turbulent` the part that the [`Self::closure`] adds there, on a wall the one that gives the wall shear.
    pub fn boundary_viscosity(&self, turbulent: bool) -> Vec<f64> {
        let g = &self.geom;
        let mut mu = vec![0.0; g.mesh.n_faces()];
        for (mu, t) in mu[g.n_internal..].iter_mut().zip(self.t.boundary_values(g)) {
            *mu = self.settings.mu.at(t);
        }
        if let Some(closure) = self.closure.as_ref().filter(|_| turbulent) {
            let added = closure.lock().unwrap_or_else(PoisonError::into_inner).mu_t_faces();
            for (mu, t) in mu.iter_mut().zip(added).skip(g.n_internal) {
                *mu += t;
            }
        }
        mu
    }

    /// Whether the momentum equation takes the change of the velocity along a wall out of the shear of a cell whose centre is not
    /// on the normal of its wall face: it does when the convection scheme has a gradient.
    pub fn corrects_slanted_walls(&self) -> bool {
        self.settings.convection.needs_gradient()
    }

    /// Momentum that the mass flux carries out through a patch (N per unit mesh depth), with the velocity of its faces in the
    /// momentum equation.
    pub fn momentum_out(&self, patch: &str) -> Result<Vec3> {
        let g = &self.geom;
        let p = (g.mesh.patch(patch)).ok_or_else(|| Error::PathNotFound(format!("patch {patch}")))?;
        let ub = self.u.boundary_values(g);
        // the velocity of a stagnation inlet follows its mass flux
        let from_flux = self.settings.inlets.iter().any(|i| i.patch == patch);
        let rho_b = self.boundary_density(&self.effective_pbc(), &self.p.values);
        Ok(p.faces().fold(vec3::ZERO, |sum, f| {
            let i = f - g.n_internal;
            let area = vec3::norm(g.mesh.face_area_vectors()[f]);
            let u = if from_flux {
                vec3::scale(g.normal(f), self.phi[f] / (rho_b[i] * area).max(1e-300))
            } else {
                ub[i]
            };
            vec3::add(sum, vec3::scale(u, self.phi[f]))
        }))
    }
}
