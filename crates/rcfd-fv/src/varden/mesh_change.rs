//! Change of the variable-density solver to another mesh (F-1509, ADR 1673).
//!
//! Compressible mode: mass, momentum and `rho e + rho u^2/2` are carried; the velocity follows from the momentum, the
//! temperature from the inner energy and the pressure from the equation of state. Low-Mach mode: mass and momentum are
//! carried, the uniform pressure of every space keeps `P V`. A turbulence model carries its own fields (ADR 1774). The flux through the new faces fits the rate of change that the last step had.

use super::{mismatch, DensityMode, VarDensitySolver};
use crate::ddt::TimeScheme;
use crate::mesh_change::{balance_flux, Changed, MeshChange};
use crate::pressure::{boundary_values_pbc, closed_spaces, divergence};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::Result;
use std::sync::{Arc, PoisonError};

impl VarDensitySolver {
    /// Changes to the mesh of `change` between two steps; the carried state is the old time level of the next one. Implicit
    /// Euler and an ideal gas. On an error the solver is unchanged.
    pub fn change_mesh(&mut self, change: &MeshChange) -> Result<Changed> {
        let refuse = |reason: &str| Err(mismatch("dynamic_mesh.meshes", reason));
        if !Arc::ptr_eq(&self.geom, &change.old) {
            return refuse("the change was made for another mesh than that of the solver");
        }
        match &self.settings.transient {
            Some(tr) if tr.scheme == TimeScheme::ImplicitEuler => {}
            _ => {
                return refuse("the variable-density solver changes its mesh with the implicit Euler time scheme only")
            }
        }
        if self.settings.real.is_some() {
            return refuse("the variable-density solver changes its mesh with an ideal gas only");
        }
        if self.settings.mixture.is_some() {
            return refuse("the variable-density solver does not carry a gas of several species to another mesh");
        }
        if self.sources.is_some() {
            return refuse("the variable-density solver does not carry given sources to another mesh");
        }
        let (g, new) = (&self.geom, &change.new);
        let gas = self.settings.gas;
        let compressible = self.settings.mode == DensityMode::Compressible;
        let per_e = 1.0 / (gas.gamma() - 1.0);
        let n = g.n_cells();

        // the state on the boundary, for the gradients
        let pbc = self.effective_pbc();
        let pb = boundary_values_pbc(g, &pbc, &self.p.values);
        let rho_b = self.boundary_density(&pbc, &self.p.values);
        let ub = self.u.boundary_values(g);
        let energy = |p: f64, rho: f64, u: Vec3| per_e * p + 0.5 * rho * vec3::dot(u, u);

        let rho = change.carry(&self.rho, &rho_b);
        let momentum = |r: &[f64], u: &[Vec3]| r.iter().zip(u).map(|(r, u)| vec3::scale(*u, *r)).collect::<Vec<_>>();
        let m = change.carry_vector(&momentum(&self.rho, &self.u.values), &momentum(&rho_b, &ub));
        if let Some(c) = rho.iter().position(|r| !(*r > 0.0 && r.is_finite())) {
            return Err(mismatch(
                "dynamic_mesh.meshes",
                format!("the density of cell {c} of the new mesh is not positive"),
            ));
        }
        let u: Vec<Vec3> = m.iter().zip(&rho).map(|(m, r)| vec3::scale(*m, 1.0 / r)).collect();
        let mut settings = self.settings.clone();
        let mut levels = vec![settings.reference_pressure; new.spaces.as_ref().map_or(1, |s| s.count())];
        let p = if compressible {
            let e: Vec<f64> = (0..n)
                .map(|c| energy(self.p.values[c], self.rho[c], self.u.values[c]))
                .collect();
            let e_b: Vec<f64> = (0..pb.len()).map(|i| energy(pb[i], rho_b[i], ub[i])).collect();
            let e = change.carry(&e, &e_b);
            (0..e.len())
                .map(|c| (e[c] - energy(0.0, rho[c], u[c])) / per_e)
                .collect()
        } else {
            // the uniform pressure keeps `P V` in a closed space and is given in an open one
            let closed = closed_spaces(g, &pbc);
            levels = change.uniform_pressure(&self.p_levels(), &closed)?;
            change.carry_mean(&self.p.values, &pb)
        };
        let t = (0..rho.len())
            .map(|c| {
                let pa = if compressible {
                    p[c]
                } else {
                    levels[new.spaces.as_ref().map_or(0, |s| s.of[c])]
                };
                pa / (gas.r * rho[c])
            })
            .collect();

        // the flux out of every cell through its faces at rest, `-V drho/dt`, as the last step left it
        let mut out = self.phi.clone();
        for (f, r) in self.face_values(&self.rho, &rho_b).iter().enumerate() {
            out[f] += r * self.mesh_flux.get(f).copied().unwrap_or(0.0);
        }
        let rate = change.carry_total(&divergence(g, &out));

        settings.p_ref.0 = change.overlap.heir(settings.p_ref.0).unwrap_or(0);
        let faces = change.faces();
        let (given_t, given_p) = self.given_conditions();
        // `new` refuses a pressure or temperature that is not positive and gives the flux of the carried velocity
        let mut next = VarDensitySolver::with_levels(
            new.clone(),
            self.u.on_mesh(u, faces),
            given_p.on_mesh(p, faces),
            given_t.on_mesh(t, faces),
            settings,
            levels,
            Vec::new(),
        )?;
        next.rho = rho;
        next.take_inflow(self)?;
        next.mass = next.total_mass();
        let pbc = next.effective_pbc();
        let left = balance_flux(new, &pbc, &mut next.phi, rate)?;
        let old_rho_b = rho_b;
        let rho_b = next.boundary_density(&pbc, &next.p.values);
        let rho_f = next.face_values(&next.rho, &rho_b);
        for f in 0..next.phi.len() {
            let fixed = f >= new.n_internal && pbc.fixed_u[f - new.n_internal];
            next.vflux[f] = if new.empty[f] || fixed {
                0.0
            } else {
                next.phi[f] / rho_f[f]
            };
        }
        // F-1585, ADR 1774: the turbulence model goes along; the last thing that can fail
        if let Some(closure) = self.closure.clone() {
            let mut model = closure.lock().unwrap_or_else(PoisonError::into_inner);
            model.change_mesh(change, &self.rho, &old_rho_b, &next.rho)?;
            drop(model);
            next.closure = Some(closure);
        }
        // on a mesh that moves the next step reads the flux as one through faces that stood still
        if !self.mesh_flux.is_empty() {
            next.mesh_flux = vec![0.0; next.phi.len()];
        }
        // F-1655, ADR 1736: the length of the last step stays, the wall fluxes belong to the old faces
        next.uneven = std::mem::take(&mut self.uneven);
        next.uneven.faces_changed();
        next.inflow_seen = self.inflow_seen;
        next.rho_ref = self.rho_ref;
        next.time = self.time;
        next.iteration = self.iteration;
        next.wall_work = self.wall_work;
        next.history = std::mem::take(&mut self.history);
        let mean = |s: &VarDensitySolver| {
            let vol = s.geom.mesh.cell_volumes();
            s.absolute_pressure().iter().zip(vol).map(|(p, v)| p * v).sum::<f64>() / vol.iter().sum::<f64>()
        };
        let pressure_step = mean(&next) / mean(self) - 1.0;
        *self = next;
        Ok(Changed {
            left,
            volume_step: change.volume_step(),
            pressure_step,
        })
    }
}
