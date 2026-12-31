//! What a gas of several species in a closed vessel has kept of its mass and energy (F-1555, ADR 1693, amendment 6).

use rcfd_core::vec3;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::varden::{StepInfo, VarDensitySolver};
use serde_json::{json, Value};

/// Share of the mass or of the energy above which a run is said not to be sound.
const LIMIT: f64 = 1e-4;
/// Change left at the end of a step above which its inner iterations count as not ended.
pub(crate) const OPEN: f64 = 1e-4;

/// The sums at the start and the largest errors since.
#[derive(Debug, Clone)]
pub(crate) struct GasBalance {
    mass_start: Vec<f64>,
    total: f64,
    energy_start: f64,
    thermal: f64,
    /// Heat that has left through the walls (J).
    heat: f64,
    /// The energy can be balanced: implicit Euler and no source.
    with_energy: bool,
    /// Largest error of the mass of a species over the whole mass, and the species.
    mass: (f64, String),
    /// Largest error of the energy over `sum m cv T` of the start.
    energy: f64,
    /// Steps whose inner iterations did not end.
    pub open_steps: usize,
    /// The errors of mass and energy after the last step, and how much they grew in steps that ended by the tolerance and in steps
    /// that ended at the largest number of inner iterations (F-1682, ADR 1766, amendment 4).
    last: f64,
    grown: [f64; 2],
}

impl GasBalance {
    /// The balance of a solver at its start; `None` for a gas without species and for a steady run.
    pub fn new(sol: &VarDensitySolver) -> Option<Self> {
        let mix = sol.settings.mixture.as_ref()?;
        let transient = sol.settings.transient?;
        let mass_start: Vec<f64> = (0..sol.y.len()).map(|k| sol.species_mass(k)).collect();
        let vol = sol.geom.mesh.cell_volumes();
        let thermal = (0..vol.len())
            .map(|c| {
                let gas = mix.gas(sol.t.values[c], |k| sol.y[k].values[c]);
                vol[c] * sol.rho[c] * (gas.cp - gas.r) * sol.t.values[c]
            })
            .sum();
        Some(GasBalance {
            total: mass_start.iter().sum(),
            mass_start,
            energy_start: sol.mixture_energy(),
            thermal,
            heat: 0.0,
            with_energy: transient.scheme == TimeScheme::ImplicitEuler
                && sol.settings.heat_source == 0.0
                && vec3::norm(sol.settings.gravity) == 0.0,
            mass: (0.0, String::new()),
            energy: 0.0,
            open_steps: 0,
            last: 0.0,
            grown: [0.0; 2],
        })
    }

    /// Take a step of the length `dt` into the balance.
    pub fn step(&mut self, sol: &VarDensitySolver, dt: f64, step: &StepInfo) {
        if !step.converged && step.change > OPEN {
            self.open_steps += 1;
        }
        let masses = (0..sol.y.len()).map(|k| sol.species_mass(k));
        if sol.flame.is_some() {
            // a flame turns one of its two gases into the other: only their sum stays (F-1682, ADR 1766)
            self.mass.0 = self.mass.0.max((masses.sum::<f64>() / self.total - 1.0).abs());
        } else {
            for ((y, m), start) in sol.y.iter().zip(masses).zip(&self.mass_start) {
                let e = ((m - start) / self.total).abs();
                if e > self.mass.0 {
                    self.mass = (e, y.name.clone());
                }
            }
        }
        if self.with_energy {
            let out = |p: &rcfd_mesh::Patch| sol.heat_flow_out(&p.name).unwrap_or(0.0);
            self.heat += dt * sol.geom.mesh.patches().iter().map(out).sum::<f64>();
            let e = (sol.mixture_energy() - self.energy_start + self.heat) / self.thermal;
            self.energy = self.energy.max(e.abs());
        }
        self.grow(step.converged);
    }

    /// Put the growth of the errors in a step to the steps that end as this one did.
    fn grow(&mut self, by_tolerance: bool) {
        let now = self.mass.0 + self.energy;
        self.grown[usize::from(!by_tolerance)] += now - self.last;
        self.last = now;
    }

    /// Largest error of the mass of a species over the whole mass.
    pub fn mass_error(&self) -> f64 {
        self.mass.0
    }

    /// Largest error of the energy over the thermal energy of the start; `None` where it is not balanced.
    pub fn energy_error(&self) -> Option<f64> {
        self.with_energy.then_some(self.energy)
    }

    /// Mass and energy are kept well enough to use the result.
    pub fn sound(&self) -> bool {
        self.mass.0 <= LIMIT && self.energy <= LIMIT
    }

    /// What is wrong with the result.
    pub fn message(&self) -> String {
        let mut s = format!("the mass of a species is off by {:.1e} of the gas", self.mass.0);
        if !self.mass.1.is_empty() {
            s += &format!(" ({})", self.mass.1);
        }
        if self.with_energy {
            s += &format!(", the energy by {:.1e} of the thermal energy", self.energy);
        }
        s += &format!(" (limit {LIMIT:.1e} for each); ");
        if self.grown[0] > self.grown[1] {
            return s + "most of it comes from steps that ended by the tolerance: make fluid.inner_tolerance smaller";
        }
        s + &format!(
            "most of it comes from steps that ended at the largest number of inner iterations, {} of them far from their end: use a \
             smaller solver.dt, solver.alpha_u = 0.7 or more fluid.inner_iterations",
            self.open_steps
        )
    }

    /// Entry `gas_balance` of the status.
    pub fn to_json(&self) -> Value {
        json!({
            "sound": self.sound(),
            "mass_error": self.mass.0,
            "species": self.mass.1,
            "energy_error": self.energy_error(),
            "open_steps": self.open_steps,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F-1682, ADR 1766, E3: the text names the setting that belongs to the larger part of the error.
    #[test]
    fn the_advice_follows_the_steps_that_made_the_error() {
        let told = |by_tolerance: f64, at_the_limit: f64| {
            let mut b = GasBalance {
                mass_start: vec![1.0],
                total: 1.0,
                energy_start: 0.0,
                thermal: 1.0,
                heat: 0.0,
                with_energy: true,
                mass: (0.0, String::new()),
                energy: 0.0,
                open_steps: 0,
                last: 0.0,
                grown: [0.0; 2],
            };
            for (e, ended) in [(by_tolerance, true), (at_the_limit, false)] {
                b.energy += e;
                b.grow(ended);
            }
            assert!(!b.sound());
            b.message()
        };
        for (a, b, tolerance) in [
            (3.9e-4, 0.0, true),
            (0.0, 3.9e-4, false),
            (3e-4, 9e-5, true),
            (9e-5, 3e-4, false),
        ] {
            let text = told(a, b);
            assert!(text.contains("3.9e-4") && text.contains("1.0e-4"), "{text}");
            assert_eq!(text.contains("fluid.inner_tolerance"), tolerance, "{text}");
            assert_eq!(text.contains("solver.dt"), !tolerance, "{text}");
        }
    }
}
