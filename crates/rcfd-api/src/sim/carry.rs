//! The start of a steady turbulent run from the flow of another mesh, `--interpolate-case` (F-1821, ADR 1877).

use super::restart::turbulence_sections;
use super::{Engine, Simulation};
use rcfd_core::{Error, Result};
use rcfd_io::container::Container;
use rcfd_mesh::Mesh;
use rcfd_post::interpolate::{InterpMode, Interpolator};
use rcfd_post::wall_point;
use serde_json::{json, Value};

/// The share of the cells outside the old mesh above which a run warns (ADR 1877 D6).
const OUTSIDE_LIMIT: f64 = 0.01;

/// The fields of a turbulence model on this mesh, and the report of how they came here.
pub(super) struct Carried {
    fields: Vec<(&'static str, Vec<f64>)>,
    /// The driving acceleration of `solver.bulk_velocity`.
    accel: Option<f64>,
    pub report: Value,
}

impl Simulation {
    /// Whether `--interpolate-case` carries the fields of this run's turbulence model. The others hand over no state, or only a part
    /// of what they need.
    pub(super) fn carries_turbulence(&self) -> bool {
        let covered = ["k_epsilon", "k_omega_sst", "k_omega_wilcox"];
        !self.turb.as_ref().is_some_and(|t| !covered.contains(&t.model.key()))
    }

    /// Lets `map` look at the points of the same wall distance and carries the model's fields of the file `c` with it. Nothing of the
    /// run is changed yet. `None` for a laminar run, whose map stays as it is.
    pub(super) fn carry_turbulence(
        &self,
        map: &mut Interpolator,
        src: &Mesh,
        c: &Container,
    ) -> Result<Option<Carried>> {
        let Some(t) = &self.turb else { return Ok(None) };
        let (state, _) = turbulence_sections(c)?;
        let tgt = &*self.geom.mesh;
        let names: Vec<&str> = t.walls.iter().map(String::as_str).collect();
        // an old mesh without these walls leaves the position alone
        let walls = (!names.is_empty() && names.iter().all(|n| src.patch(n).is_some()))
            .then(|| -> Result<_> {
                Ok((
                    rcfd_turb::wall_distance(src, &names)?,
                    rcfd_turb::wall_distance(tgt, &names)?,
                ))
            })
            .transpose()?;
        let shift = match &walls {
            Some((s, t)) => wall_point::by_wall_distance(map, src, tgt, s, t)?,
            None => 0.0,
        };
        let mut fields = Vec::new();
        for (name, _) in t.model.scalars() {
            let old = state.iter().find(|(n, _)| n == name).map(|(_, v)| v);
            let old = old.ok_or_else(|| Error::Io(format!("the file holds no '{name}' of the turbulence model")))?;
            let new = match (&walls, name) {
                (Some((s, t)), "omega") => wall_point::inverse_square(map, old, s, t)?,
                _ => map.scalar(old, InterpMode::NonConservative)?,
            };
            fields.push((name, new));
        }
        let accel = c.get("driver.accel").map(|_| c.get_f64s("driver.accel")).transpose()?;
        let out = wall_point::outside(map, src);
        let names: Vec<&str> = fields.iter().map(|f| f.0).collect();
        Ok(Some(Carried {
            accel: accel.and_then(|v| v.first().copied()),
            report: json!({
                "fields": names, "by_wall_distance": walls.is_some(), "wall_shift": shift,
                "outside": out.cells, "outside_fraction": out.cells as f64 / tgt.n_cells() as f64, "farthest": out.farthest,
            }),
            fields,
        }))
    }

    /// Puts the carried fields into the model; its first sweep forms the eddy viscosity and the wall values from them (D4).
    pub(super) fn take_carried(&mut self, carried: Carried) {
        let Some(t) = &mut self.turb else { return };
        for (name, v) in carried.fields {
            if let Some(f) = t.model.scalar_mut(name) {
                f.values = v;
            }
        }
        if let (Engine::Steady(s), Some(a)) = (&mut self.engine, carried.accel) {
            if let Some(d) = &mut s.driver {
                d.accel = a;
            }
        }
        let r = &carried.report;
        if r["outside_fraction"].as_f64().unwrap_or(0.0) > OUTSIDE_LIMIT {
            self.landing_warnings.push(json!({
                "kind": "carried_outside", "outside": r["outside"], "outside_fraction": r["outside_fraction"],
                "farthest": r["farthest"], "limit": OUTSIDE_LIMIT,
                "message": format!(
                    "{} cells ({:.1} %) lie outside the mesh of the flow they start from, up to {:.3e} m: they start with the values at its edge",
                    r["outside"], 100.0 * r["outside_fraction"].as_f64().unwrap_or(0.0), r["farthest"].as_f64().unwrap_or(0.0)
                ),
            }));
        }
    }
}
