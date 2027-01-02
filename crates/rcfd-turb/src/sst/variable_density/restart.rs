//! The state of the model that a steady run carries from one iteration to the next (F-1843, ADR 1899), with the names and the
//! reader of [`crate::restart`].

use super::VarDensitySst;
use crate::restart::{put, Reader, RestartState};

impl VarDensitySst {
    /// The state for a restart file; `None` for a run in time, whose old levels are not in it.
    pub fn restart_state(&self) -> Option<RestartState> {
        if self.k.levels.is_some() {
            return None;
        }
        let mut out = RestartState::new();
        put(&mut out, "k", self.k.field.values.clone());
        put(&mut out, "omega", self.omega.field.values.clone());
        put(&mut out, "mu_t", self.mu_t.clone());
        put(&mut out, "started", vec![f64::from(u8::from(self.started))]);
        put(&mut out, "f1", self.f1.clone());
        put(&mut out, "wall_mu_t", self.walls.iter().map(|w| w.mu_t).collect());
        put(&mut out, "wall_mu", self.walls.iter().map(|w| w.mu).collect());
        put(&mut out, "u_plus", self.walls.iter().map(|w| w.u_plus).collect());
        put(&mut out, "y_plus", self.walls.iter().map(|w| w.y_plus).collect());
        Some(out)
    }

    /// Take the state of [`Self::restart_state`]; an error changes nothing.
    pub fn restore_state(&mut self, state: &[(String, Vec<f64>)]) -> Result<(), String> {
        if self.k.levels.is_some() {
            return Err("a run in time does not take the state of a steady one".into());
        }
        let (r, n, nw) = (Reader(state), self.mu_t.len(), self.walls.len());
        let (k, omega, mu_t) = (r.array("k", n)?, r.array("omega", n)?, r.array("mu_t", n)?);
        let (started, f1) = (r.flag("started")?, r.array("f1", n)?);
        let (wall_mu_t, wall_mu) = (r.array("wall_mu_t", nw)?, r.array("wall_mu", nw)?);
        let (u_plus, y_plus) = (r.array("u_plus", nw)?, r.array("y_plus", nw)?);
        (self.k.field.values, self.omega.field.values) = (k, omega);
        (self.mu_t, self.started, self.f1) = (mu_t, started, f1);
        for (i, w) in self.walls.iter_mut().enumerate() {
            (w.mu_t, w.mu) = (wall_mu_t[i], wall_mu[i]);
            (w.u_plus, w.y_plus) = (u_plus[i], y_plus[i]);
        }
        Ok(())
    }
}
