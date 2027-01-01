//! The heat of a turbulent run and the wall fields `wall_heat_flux` and `film_coefficient` (F-1796, ADR 1852).

use super::{Engine, ReportDef, ReportKind, Simulation};
use crate::case::Case;
use crate::field_growth::FieldGrowth;
use crate::turb::TurbState;
use crate::wall_heat::{film_reference, turbulent, FILM, FLUX, PRANDTL_KEY};
use rcfd_core::{vec3, Error, Result};
use rcfd_fv::bc::{FixedGradient, Profile};
use rcfd_fv::energy::EnergySolver;
use rcfd_mesh::PatchKind;

/// What the energy equation of a turbulent run needs beside the turbulence model.
pub(super) struct TurbulentHeat {
    prandtl_t: f64,
    /// Patches of given heat flux, with the flux into the domain over `rho cp` (K m/s) at each face.
    given: Vec<(String, Vec<f64>)>,
    growth: FieldGrowth,
    /// The flow already has the velocity correction that steep faces need (ADR 0084).
    face_flux: bool,
}

impl TurbulentHeat {
    /// `None` for every other run. The boundary conditions of `en` are still those made with the molecular conductivity.
    pub(super) fn from_case(case: &Case, en: &EnergySolver) -> Option<TurbulentHeat> {
        if !turbulent(case) {
            return None;
        }
        let g = &en.geom;
        let coeffs = en.t.boundary_coeffs(g);
        let given = g.mesh.patches().iter().filter_map(|p| {
            let kind = super::get_s(case, &format!("boundaries.{}.temperature", p.name));
            (kind == "heat_flux").then(|| {
                let own = g.mesh.owner();
                let flux = |f: usize| en.alpha * coeffs[f - g.n_internal].gradient(en.t.values[own[f]]);
                (p.name.clone(), p.faces().map(flux).collect())
            })
        });
        Some(TurbulentHeat {
            prandtl_t: super::get_f(case, PRANDTL_KEY),
            given: given.collect(),
            growth: FieldGrowth::default(),
            face_flux: super::get_s(case, "solver.velocity_correction") == "face_flux",
        })
    }

    /// Give the energy equation the face diffusivities of the present turbulence state (D1), and the walls of given heat flux the
    /// gradient that makes this flux with them (D4).
    pub(super) fn apply(&self, t: &TurbState, nu: f64, en: &mut EnergySolver) {
        let g = en.geom.clone();
        let a = t.heat_faces(nu, en.alpha, self.prandtl_t);
        for (patch, flux) in &self.given {
            let p = g.mesh.patch(patch).expect("a patch of this mesh");
            let gradient = p.faces().zip(flux).map(|(f, q)| [q / a[f], 0.0, 0.0]).collect();
            let _ =
                en.t.set_bc(&g, patch, Box::new(FixedGradient(Profile::PerFace(gradient))));
        }
        en.alpha_face = Some(a);
    }

    /// The heat in W that `div(phi T)` would have made out of the mass error of the flow: `rho cp` times the sum over the cells of the
    /// temperature above its mean, times the net outflow. The equation leaves it out (D9), so the balance is open by this much.
    pub(super) fn mass_error(en: &EnergySolver, phi: &[f64], rho_cp: f64) -> f64 {
        let (g, t) = (&en.geom, &en.t.values);
        let vol = g.mesh.cell_volumes();
        let mean = t.iter().zip(vol).map(|(t, v)| t * v).sum::<f64>() / vol.iter().sum::<f64>();
        let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
        let mut sum = 0.0;
        for (f, q) in phi.iter().enumerate() {
            sum += q * (t[own[f]] - mean);
            if f < g.n_internal {
                sum -= q * (t[nei[f]] - mean);
            }
        }
        rho_cp * sum
    }

    /// Why the run ends after a sweep that started from the temperatures `before`, if it does (D8).
    pub(super) fn grown(&mut self, before: &[f64], en: &EnergySolver) -> Option<String> {
        self.growth.check(before, &en.t.values).map(|m| {
            let (cell, change) = (m.cell, m.change);
            let x = en.geom.mesh.cell_centres()[cell];
            let flow = if self.face_flux {
                ""
            } else {
                "; if the flow itself swings on steep faces, set solver.velocity_correction = \"face_flux\" first"
            };
            format!(
                "the temperature grows from iteration to iteration: it changed by {change:.3e} K in cell {cell} at ({:.4e}, {:.4e}, \
                 {:.4e}), more than {} times the largest change of the first {} iterations; lower energy.relax (0.5), or make the \
                 cells there less slanted{flow}",
                x[0],
                x[1],
                x[2],
                FieldGrowth::FACTOR,
                FieldGrowth::FIRST
            )
        })
    }
}

impl Simulation {
    /// [`TurbulentHeat::apply`] with the state that the run has now.
    pub(super) fn refresh_turbulent_heat(&mut self) {
        if let (Some(t), Some(en)) = (&self.turb, &mut self.energy) {
            if let Some(h) = &en.turbulent {
                h.apply(t, self.nu, &mut en.solver);
            }
        }
    }

    /// Conductive heat flux out of the domain (W/m2) at every boundary face (indexed `f - n_internal`), with the conductivity that
    /// the energy equation has there. Its sum over a patch is the report `heat_flow`.
    pub(super) fn wall_heat_flux_faces(&self) -> Result<Vec<f64>> {
        let (Some(en), false) = (&self.energy, matches!(self.engine, Engine::Vof(_))) else {
            return Err(Error::InvalidValue {
                path: FLUX.into(),
                reason: format!("'{FLUX}' needs the energy equation of a flow of constant density"),
            });
        };
        let (g, s) = (&self.geom, &en.solver);
        let sf = g.mesh.face_area_vectors();
        let boundary = g.n_internal..g.mesh.n_faces();
        let per_area = |flows: Vec<f64>| boundary.clone().map(|f| flows[f] / vec3::norm(sf[f])).collect();
        if let Some(m) = self.cht.as_ref().filter(|m| m.has_solids) {
            return Ok(per_area(m.face_flows(g, s)));
        }
        if en.turbulent.is_some() {
            let k: Vec<f64> = match &s.alpha_face {
                Some(a) => a.iter().map(|a| a * en.rho_cp).collect(),
                None => vec![en.k; g.mesh.n_faces()],
            };
            let gradient = s.convection.needs_gradient();
            return Ok(per_area(rcfd_fv::cht::conductive_face_flows_opt(
                g, &s.t, &k, gradient, s.gradient,
            )));
        }
        let (own, coeffs) = (g.mesh.owner(), s.t.boundary_coeffs(g));
        let law = self.props.as_ref().filter(|p| p.has_conductivity());
        Ok(boundary
            .clone()
            .map(|f| {
                let (c, tc) = (&coeffs[f - g.n_internal], s.t.values[own[f]]);
                let k = law.map_or(en.k, |p| p.conductivity(c.value(tc)));
                -k * c.gradient(tc)
            })
            .collect())
    }

    /// `wall_heat_flux` or `film_coefficient` at every boundary face; `None` for another name.
    pub(super) fn wall_heat_boundary(&self, name: &str) -> Option<Result<Vec<f64>>> {
        match name {
            FLUX => Some(self.wall_heat_flux_faces()),
            FILM => Some(self.film_coefficient_faces()),
            _ => None,
        }
    }

    fn film_coefficient_faces(&self) -> Result<Vec<f64>> {
        let reference = film_reference(&self.case).ok_or_else(|| Error::InvalidValue {
            path: FILM.into(),
            reason: format!("'{FILM}' needs {}", crate::wall_heat::FILM_KEY),
        })?;
        let q = self.wall_heat_flux_faces()?;
        let wall = self.energy.as_ref().map(|en| en.solver.t.boundary_values(&self.geom));
        Ok(q.iter()
            .zip(wall.unwrap_or_default())
            .map(|(q, t)| if t == reference { 0.0 } else { q / (reference - t) })
            .collect())
    }

    /// The field `name` in the cells at a wall (the mean over the wall faces of the cell by area), 0 in every other cell.
    pub(super) fn wall_heat_cells(&self, name: &str) -> Option<Result<Vec<f64>>> {
        Some(self.wall_heat_boundary(name)?.map(|v| {
            let g = &self.geom;
            let faces: Vec<usize> = match &self.turb {
                Some(t) => t.wall_faces.clone(),
                None => {
                    let walls = g.mesh.patches().iter().filter(|p| p.kind == PatchKind::Wall);
                    walls.flat_map(|p| p.faces()).collect()
                }
            };
            let (mut sum, mut area) = (vec![0.0; g.n_cells()], vec![0.0; g.n_cells()]);
            for f in faces {
                let (c, a) = (g.mesh.owner()[f], vec3::norm(g.mesh.face_area_vectors()[f]));
                sum[c] += a * v[f - g.n_internal];
                area[c] += a;
            }
            for (s, a) in sum.iter_mut().zip(&area) {
                if *a > 0.0 {
                    *s /= a;
                }
            }
            sum
        }))
    }

    /// The wall fields that a result file gets: in turbulent runs and with a reference temperature, else those of `asked`.
    pub(super) fn wall_heat_output(&self, asked: &[String]) -> Result<Vec<(&'static str, Vec<f64>)>> {
        let Some(en) = &self.energy else {
            return Ok(Vec::new());
        };
        let film = film_reference(&self.case).is_some();
        let flux = film || en.turbulent.is_some() || asked.iter().any(|n| n == FLUX);
        [(FLUX, flux), (FILM, film)]
            .into_iter()
            .filter(|n| n.1)
            .filter_map(|(n, _)| self.wall_heat_cells(n).map(|v| v.map(|v| (n, v))))
            .collect()
    }

    /// An area report or `heat_flow` over the part of its patch in `[reports.<n>.region]` (D7).
    pub(super) fn eval_on_part_of_patch(&self, r: &ReportDef) -> Result<f64> {
        let heat = r.kind == ReportKind::HeatFlow;
        let v = self.boundary_field(if heat { FLUX } else { &r.field })?;
        let faces = r.part.faces(&self.geom.mesh, &r.patch)?;
        let at = self.geom.n_internal;
        Ok(match r.kind {
            ReportKind::AreaAverage => faces.integral(at, &v) / faces.area(),
            ReportKind::AreaMin => faces.values(at, &v).fold(f64::INFINITY, f64::min),
            ReportKind::AreaMax => faces.values(at, &v).fold(f64::NEG_INFINITY, f64::max),
            _ => faces.integral(at, &v),
        })
    }
}
