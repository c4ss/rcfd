//! The heat of a turbulent run and the wall fields `wall_heat_flux` and `film_coefficient` (F-1796, ADR 1852).

use super::{Engine, ReportDef, ReportKind, Simulation};
use crate::case::Case;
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
    growth: Growth,
}

/// The rule that ends a run whose temperature grows from sweep to sweep (D8).
#[derive(Default)]
struct Growth {
    sweeps: usize,
    /// Largest change of the first [`Growth::FIRST`] sweeps.
    first: f64,
}

impl Growth {
    const FIRST: usize = 10;
    const FACTOR: f64 = 100.0;

    /// Takes the largest change of a sweep and the range of the temperature; whether the temperature grows.
    fn grows(&mut self, change: f64, range: f64) -> bool {
        self.sweeps += 1;
        if self.sweeps <= Self::FIRST {
            self.first = self.first.max(change);
            return false;
        }
        change > Self::FACTOR * self.first.max(1e-3 * range)
    }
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
            growth: Growth::default(),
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

    /// Why the run ends after a sweep that started from the temperatures `before`, if it does (D8).
    pub(super) fn grown(&mut self, before: &[f64], en: &EnergySolver) -> Option<String> {
        let t = &en.t.values;
        let (mut change, mut cell) = (0.0, 0);
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for (c, (new, old)) in t.iter().zip(before).enumerate() {
            if (new - old).abs() > change {
                (change, cell) = ((new - old).abs(), c);
            }
            (lo, hi) = (lo.min(*old), hi.max(*old));
        }
        self.growth.grows(change, hi - lo).then(|| {
            let x = en.geom.mesh.cell_centres()[cell];
            format!(
                "the temperature grows from iteration to iteration: it changed by {change:.3e} K in cell {cell} at ({:.4e}, {:.4e}, \
                 {:.4e}), more than {} times the largest change of the first {} iterations; lower energy.relax (0.5), or make the \
                 cells there less slanted",
                x[0],
                x[1],
                x[2],
                Growth::FACTOR,
                Growth::FIRST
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

#[cfg(test)]
mod tests {
    use super::Growth;

    /// L2 and L3 of ADR 1852 on made-up series: a growth of 1.24 to a sweep from sweep 13 on, a run that settles, and one that
    /// starts settled and is disturbed by rounding.
    #[test]
    fn l2_l3_the_rule_sees_growth_and_nothing_else() {
        let first = |change: &dyn Fn(usize) -> f64| {
            let mut g = Growth::default();
            (1..=400).find(|&n| g.grows(change(n), 1.0))
        };
        let grows = first(&|n| {
            if n < 13 {
                0.5_f64.powi(n as i32)
            } else {
                1e-4 * 1.24_f64.powi(n as i32 - 13)
            }
        });
        println!("L2 a growing series is seen at sweep {grows:?}");
        assert!(grows.is_some_and(|n| n < 100));
        assert_eq!(first(&|n| 0.9_f64.powi(n as i32)), None);
        assert_eq!(first(&|n| if n % 2 == 0 { 1e-15 } else { 3e-13 }), None);
    }
}
