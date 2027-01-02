//! What a steady run carries from one iteration to the next, as named arrays for a restart file (F-1843, ADR 1899).
//! Gradients, limiters and most boundary values are made anew in every iteration; whatever is kept longer needs an array here.

use super::{DensityMode, Eddy, InletValues, VarDensitySolver};
use crate::bc::{FixedValue, Profile};
use crate::ScalarField;
use rcfd_core::vec3::Vec3;

/// Named arrays of the state.
pub type Arrays = Vec<(String, Vec<f64>)>;

fn flat(v: &[Vec3]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

fn vectors(v: &[f64]) -> Vec<Vec3> {
    v.chunks_exact(3).map(|x| [x[0], x[1], x[2]]).collect()
}

impl VarDensitySolver {
    /// Iterations made, those before a restart included.
    pub fn iterations(&self) -> usize {
        self.iteration
    }

    /// The patches whose velocity follows a given mass flow, each with its faces as indices of boundary faces.
    fn mass_flow_inlets(&self) -> Vec<(String, std::ops::Range<usize>)> {
        let n = self.geom.n_internal;
        let given = self.inlet_values.iter().filter_map(|(name, v)| {
            let patch = self.geom.mesh.patch(name)?;
            let faces = patch.faces();
            matches!(v, InletValues::MassFlow(_)).then(|| (name.clone(), faces.start - n..faces.end - n))
        });
        given.collect()
    }

    /// The patches whose pressure and temperature follow from total values, in the same form.
    fn stagnation_inlets(&self) -> Vec<(String, std::ops::Range<usize>)> {
        let n = self.geom.n_internal;
        let given = self.settings.inlets.iter().filter_map(|i| {
            let faces = self.geom.mesh.patch(&i.patch)?.faces();
            Some((i.patch.clone(), faces.start - n..faces.end - n))
        });
        given.collect()
    }

    /// The state of a steady run; `None` for one in time.
    pub fn restart_state(&self) -> Option<Arrays> {
        if self.settings.transient.is_some() {
            return None;
        }
        let mut out: Arrays = Vec::new();
        let mut put = |name: &str, v: Vec<f64>| out.push((name.into(), v));
        put("u", flat(&self.u.values));
        put("p", self.p.values.clone());
        put("T", self.t.values.clone());
        put("rho", self.rho.clone());
        put("phi", self.phi.clone());
        put("vflux", self.vflux.clone());
        put("p_th", self.p_levels());
        put("mass", vec![self.mass, self.rho_ref]);
        put("inflow_seen", vec![f64::from(u8::from(self.inflow_seen))]);
        // empty before the first iteration
        put("body_ratio", self.body_ratio.clone());
        if let Some(e) = &self.eddy {
            put("heat_faces", e.heat_faces.clone());
            put("closure_change", vec![e.change]);
        }
        let ub = self.u.boundary_values(&self.geom);
        for (name, faces) in self.mass_flow_inlets() {
            put(&format!("inlet.{name}.u"), flat(&ub[faces]));
        }
        if self.settings.mode == DensityMode::Compressible {
            put("h", self.h.values.clone());
        }
        let values = |q: &ScalarField| q.boundary_values(&self.geom);
        let (pb, tb) = (values(&self.p), values(&self.t));
        for (name, faces) in self.stagnation_inlets() {
            put(&format!("inlet.{name}.p"), pb[faces.clone()].to_vec());
            put(&format!("inlet.{name}.T"), tb[faces].to_vec());
        }
        Some(out)
    }

    /// Take the state of [`Self::restart_state`] with the number of iterations made. The closure has to have its own state before.
    /// An error changes nothing.
    pub fn restore_state(&mut self, state: &[(String, Vec<f64>)], iteration: usize) -> Result<(), String> {
        if self.settings.transient.is_some() {
            return Err("only a steady run takes the state of one".into());
        }
        let find = |name: &str| state.iter().find(|(n, _)| n == name).map(|(_, v)| v);
        let array = |name: &str, len: usize| match find(name) {
            Some(v) if v.len() == len => Ok(v.clone()),
            Some(v) => Err(format!("'{name}' has {} values, not {len}", v.len())),
            None => Err(format!("it has no '{name}'")),
        };
        let (n, nf) = (self.geom.n_cells(), self.geom.mesh.n_faces());
        let u = vectors(&array("u", 3 * n)?);
        let (p, t, rho) = (array("p", n)?, array("T", n)?, array("rho", n)?);
        let (phi, vflux) = (array("phi", nf)?, array("vflux", nf)?);
        let (levels, mass) = (array("p_th", self.p_levels().len())?, array("mass", 2)?);
        let inflow_seen = array("inflow_seen", 1)?[0] != 0.0;
        // one that has made no iteration has none of the two
        let started = iteration > 0;
        let body_ratio = array("body_ratio", if started { n } else { 0 })?;
        let eddy = match &self.closure {
            Some(closure) if started => Some(Eddy {
                mu: closure.lock().unwrap_or_else(|e| e.into_inner()).mu_t().to_vec(),
                heat_faces: array("heat_faces", nf)?,
                change: array("closure_change", 1)?[0],
            }),
            _ => None,
        };
        let inlets = self.mass_flow_inlets().into_iter().map(|(name, faces)| {
            let v = array(&format!("inlet.{name}.u"), 3 * faces.len())?;
            Ok((name, vectors(&v)))
        });
        let inlets = inlets.collect::<Result<Vec<_>, String>>()?;
        let enthalpy = match self.settings.mode {
            DensityMode::Compressible => Some(array("h", n)?),
            DensityMode::LowMach => None,
        };
        let totals = self.stagnation_inlets().into_iter().map(|(name, faces)| {
            let of = |q: &str| array(&format!("inlet.{name}.{q}"), faces.len());
            Ok((of("p")?, of("T")?, name))
        });
        let totals = totals.collect::<Result<Vec<_>, String>>()?;
        for (ps, ts, name) in totals {
            for (field, v) in [(&mut self.p, ps), (&mut self.t, ts)] {
                let each = v.into_iter().map(|x| [x, 0.0, 0.0]).collect();
                let bc = Box::new(FixedValue(Profile::PerFace(each)));
                field.set_bc(&self.geom, &name, bc).map_err(|e| e.to_string())?;
            }
        }
        if let Some(h) = enthalpy {
            self.h.values = h;
        }
        for (name, v) in inlets {
            let bc = Box::new(FixedValue(Profile::PerFace(v)));
            self.u.set_bc(&self.geom, &name, bc).map_err(|e| e.to_string())?;
        }
        self.u.values = u;
        self.p.values = p;
        self.t.values = t;
        (self.rho, self.phi, self.vflux) = (rho, phi, vflux);
        self.set_levels(&levels);
        (self.mass, self.rho_ref) = (mass[0], mass[1]);
        (self.body_ratio, self.eddy) = (body_ratio, eddy);
        (self.inflow_seen, self.iteration) = (inflow_seen, iteration);
        self.history.clear();
        self.pressure_ends.clear();
        Ok(())
    }
}
