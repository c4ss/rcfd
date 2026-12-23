//! F-1223 (ADR 1385): how much `solver.component_diagonal = "averaged"` slows the flow along the planes that fix only one
//! velocity component (`symmetry`, `shear`, `partial_slip`, `marangoni`). An estimate from the state at hand; it only reads.

use super::{get_s, Engine, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::PatchKind;

/// The estimate of [`Simulation::symmetry_sink`].
#[derive(Debug, Clone, PartialEq)]
pub struct SymmetrySink {
    /// Largest `s / (1/T + K)`: the estimated relative change of the velocity beside the planes (infinite: nothing limits it).
    pub da: f64,
    /// The false sink `s` (1/s) of that cell.
    pub rate: f64,
    /// The time `T` (s) the sink acts: volume over inflow, in a transient run at most its length.
    pub time: f64,
    /// That cell.
    pub cell: usize,
    /// Each such patch with its velocity condition and its own largest value, in mesh order.
    pub patches: Vec<(String, String, f64)>,
    /// The setting that refuses `solver.component_diagonal = "corrected"` in this case.
    pub refused_by: Option<&'static str>,
}

impl Simulation {
    /// The false momentum sink of the averaged component diagonal beside symmetry-type planes (ADR 1385). `None` where the key
    /// does not act (MRF zones, VOF, coupled, density-based, fractional step, a prescribed flow), where its value is not
    /// `averaged`, and without such planes.
    pub fn symmetry_sink(&self) -> Option<SymmetrySink> {
        if get_s(&self.case, "solver.component_diagonal") != "averaged"
            || self.sources.as_ref().is_some_and(|s| s.frame_flux.is_some())
            || self.cht.as_ref().is_some_and(|c| c.frozen_flux.is_some())
        {
            return None;
        }
        // the geometry, the velocity and the factor of the relaxed diagonal of the kernel
        let (g, u, relax): (&FvGeometry, &VectorField, f64) = match &self.engine {
            Engine::Steady(s) => (&s.geom, &s.u, s.settings.alpha_u),
            Engine::Transient(s) if get_s(&self.case, "solver.time_advance") != "fractional_step" => {
                (&s.geom, &s.u, 1.0)
            }
            Engine::VarDensity(v) => (&v.solver.geom, &v.solver.u, v.solver.settings.alpha_u),
            _ => return None,
        };
        let m = &g.mesh;
        let planes: Vec<usize> = (0..m.patches().len())
            .filter(|&i| {
                !matches!(m.patches()[i].kind, PatchKind::Empty | PatchKind::Cyclic)
                    && matches!(u.bc(i).type_name(), "symmetry" | "shear" | "partialSlip")
            })
            .collect();
        if planes.is_empty() {
            return None;
        }
        let nu = self.start_viscosity(g, u);
        let (own, vol, nb) = (m.owner(), m.cell_volumes(), g.n_internal);
        let coeffs = [0, 1, 2].map(|k| u.boundary_coeffs(g, k));
        // the part of each component's diagonal that the planes make
        let mut diag: Vec<Vec3> = vec![[0.0; 3]; g.n_cells()];
        for &i in &planes {
            for f in m.patches()[i].faces().filter(|&f| !g.empty[f]) {
                for k in 0..3 {
                    diag[own[f]][k] -= nu[f - nb] * m.face_area(f) * coeffs[k][f - nb].c;
                }
            }
        }
        // the inflow, and the no-slip walls with their (molecular) viscosity
        let ub = u.boundary_values(g);
        let (mut inflow, mut wall, mut nu_wall) = (0.0, 0.0, f64::INFINITY);
        for (i, p) in m.patches().iter().enumerate() {
            if matches!(p.kind, PatchKind::Empty | PatchKind::Cyclic) {
                continue;
            }
            for f in p.faces().filter(|&f| !g.empty[f]) {
                let (s, v) = (m.face_area(f), ub[f - nb]);
                let flux = vec3::dot(v, m.face_area_vectors()[f]);
                if flux.abs() > 1e-12 * vec3::norm(v) * s {
                    inflow += (-flux).max(0.0);
                } else if u.bc(i).type_name() == "fixedValue" {
                    wall += s;
                    nu_wall = nu_wall.min(nu[f - nb]);
                }
            }
        }
        let total: f64 = vol.iter().sum();
        let mut time = if inflow > 0.0 { total / inflow } else { f64::INFINITY };
        let steady = self.is_steady();
        // a drag that is there anyway bounds the change only where something drives the flow on
        let mut drag = vec![0.0; g.n_cells()];
        if steady || inflow > 0.0 {
            if let Some(s) = &self.sources {
                s.porous_drag(&u.values, &mut drag);
            }
            if wall > 0.0 {
                let k = nu_wall * (wall / total).powi(2);
                drag.iter_mut().for_each(|d| *d += k);
            }
        }
        if !steady {
            time = time.min(self.end_time);
        }
        let active: Vec<usize> = (0..3).filter(|&k| g.active[k]).collect();
        let rate = |c: usize| {
            let mean = active.iter().map(|&k| diag[c][k]).sum::<f64>() / active.len() as f64;
            let low = active.iter().map(|&k| diag[c][k]).fold(f64::INFINITY, f64::min);
            // below rounding the components are equal (a plane at 45 degrees)
            if mean - low > 1e-12 * mean.abs() {
                (mean - low) / (vol[c] * relax)
            } else {
                0.0
            }
        };
        let da = |c: usize| match rate(c) {
            s if s > 0.0 => s / (1.0 / time + drag[c]),
            _ => 0.0,
        };
        let mut out = SymmetrySink {
            da: 0.0,
            rate: 0.0,
            time,
            cell: 0,
            patches: Vec::new(),
            refused_by: self.corrected_refused_by(),
        };
        for &i in &planes {
            let p = &m.patches()[i];
            let mut top = 0.0;
            for f in p.faces().filter(|&f| !g.empty[f]) {
                let c = own[f];
                let v = da(c);
                top = v.max(top);
                if v > out.da {
                    (out.da, out.rate, out.cell) = (v, rate(c), c);
                }
            }
            let kind = get_s(&self.case, &format!("boundaries.{}.velocity", p.name));
            out.patches.push((p.name.clone(), kind, top));
        }
        Some(out)
    }

    /// The kinematic viscosity of the boundary faces that the next step would use.
    fn start_viscosity(&self, g: &FvGeometry, u: &VectorField) -> Vec<f64> {
        let nb = g.n_internal;
        if let Engine::VarDensity(v) = &self.engine {
            let s = &v.solver;
            let own = g.mesh.owner();
            let t = s.t.boundary_values(g);
            return t
                .iter()
                .enumerate()
                .map(|(i, &t)| s.settings.mu.at(t) / s.rho[own[nb + i]])
                .collect();
        }
        let faces = if let Some(r) = &self.rheology {
            r.clone().nu_faces(g, u, None, self.t_init).ok()
        } else if let Some(t) = &self.turb {
            Some(t.nu_face())
        } else {
            match (&self.props, &self.energy) {
                (Some(p), Some(e)) => p.nu_faces(g, &e.solver.t),
                _ => None,
            }
        };
        faces.map_or_else(|| vec![self.nu; g.mesh.n_boundary_faces()], |f| f[nb..].to_vec())
    }

    /// The setting of this case that refuses `solver.component_diagonal = "corrected"`.
    fn corrected_refused_by(&self) -> Option<&'static str> {
        use rcfd_fv::pimple::{ConsistentContext, ConsistentRefusal as R};
        let correctors = crate::consistent_opts::flags(&self.case).is_some_and(|flags| {
            let ctx = ConsistentContext {
                component_diagonal: true,
                periodic_faces: self.geom.mesh.patches().iter().any(|p| p.kind == PatchKind::Cyclic),
                moving_mesh: self.dynmesh.is_some() || super::has_mesh_sliding(&self.case),
                ..Default::default()
            };
            flags.conflicts(&ctx).iter().any(|r| {
                matches!(
                    r,
                    R::ComponentDiagonal | R::ComponentDiagonalPeriodic | R::ComponentDiagonalMovingMesh
                )
            })
        });
        if correctors {
            Some("solver.consistent_correctors.enabled")
        } else if super::has_mesh_adapt(&self.case) {
            Some("[mesh.adapt]")
        } else {
            None
        }
    }
}
