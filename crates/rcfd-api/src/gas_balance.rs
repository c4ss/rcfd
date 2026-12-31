//! What a gas has kept of its mass and energy in a run in time: of several species in a closed vessel (F-1555, ADR 1693, amendment 6),
//! and without species, with the flows through the openings (F-1695, ADR 1780).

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
    /// Steps so far.
    steps: usize,
    /// The sums of a gas without species.
    plain: Option<Plain>,
    told_error: bool,
    told_steps: bool,
}

/// Mass and energy of a gas without species: what the steps have made or lost so far, and the start plus what has come in.
#[derive(Debug, Clone, Default)]
struct Plain {
    made: [f64; 2],
    held: [f64; 2],
    /// An opening of fixed temperature through which gas of another temperature has left.
    leaves: Option<String>,
}

impl Plain {
    /// Look for an opening of fixed temperature through which gas more than 5 percent warmer or colder leaves: the density of the
    /// given temperature is then on a face that the gas inside goes through.
    fn look(&mut self, sol: &VarDensitySolver) {
        if self.leaves.is_some() {
            return;
        }
        let g = &sol.geom;
        let coeffs = sol.t.boundary_coeffs(g);
        let own = g.mesh.owner();
        let wrong = |f: usize| {
            let (c, t) = (&coeffs[f - g.n_internal], sol.t.values[own[f]]);
            sol.phi[f] > 0.0 && !g.empty[f] && c.a == 0.0 && (c.value(t) / t - 1.0).abs() > 0.05
        };
        let patches = g.mesh.patches().iter().enumerate();
        // not where the temperature holds only for gas that comes in (F-1696)
        let mut open = patches
            .filter(|(i, _)| sol.t.bc(*i).type_name() != "switched")
            .map(|(_, p)| p);
        let patch = open.find(|p| p.faces().any(wrong));
        self.leaves = patch.map(|p| p.name.clone());
    }
}

impl GasBalance {
    /// The balance of a solver at its start; `None` for a steady run.
    pub fn new(sol: &VarDensitySolver) -> Option<Self> {
        let transient = sol.settings.transient?;
        let Some(mix) = sol.settings.mixture.as_ref() else {
            return Some(Self::without_species(sol));
        };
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
            steps: 0,
            plain: None,
            told_error: false,
            told_steps: false,
        })
    }

    fn without_species(sol: &VarDensitySolver) -> Self {
        let gas = sol.settings.gas;
        let vol = sol.geom.mesh.cell_volumes();
        let of = |c: usize| vol[c] * sol.rho[c] * (gas.cp - gas.r) * sol.t.values[c];
        GasBalance {
            mass_start: Vec::new(),
            total: sol.total_mass(),
            energy_start: 0.0,
            thermal: (0..vol.len()).map(of).sum(),
            heat: 0.0,
            with_energy: false,
            mass: (0.0, String::new()),
            energy: 0.0,
            open_steps: 0,
            last: 0.0,
            grown: [0.0; 2],
            steps: 0,
            plain: Some(Plain::default()),
            told_error: false,
            told_steps: false,
        }
    }

    /// Take a step of the length `dt` into the balance.
    pub fn step(&mut self, sol: &VarDensitySolver, dt: f64, step: &StepInfo) {
        if !step.converged && step.change > OPEN {
            self.open_steps += 1;
        }
        self.steps += 1;
        if let Some(p) = &mut self.plain {
            p.look(sol);
            let rest = &sol.rest;
            p.made[0] += rest.mass;
            p.held[0] += rest.mass_in;
            self.mass.0 = self.mass.0.max((p.made[0] / (self.total + p.held[0])).abs());
            if let Some([made, came]) = rest.energy {
                self.with_energy = true;
                p.made[1] += made;
                // the enthalpy that came in may count from a zero of its own: only its size is a measure
                p.held[1] += came.abs();
                self.energy = self.energy.max((p.made[1] / (self.thermal + p.held[1])).abs());
            }
            return;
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

    /// The warnings of a gas without species, each once: the limit is passed, and many steps did not end (ADR 1780, D3 and D4).
    pub fn warnings(&mut self, time: f64) -> Vec<Value> {
        let mut out = Vec::new();
        if self.plain.is_none() {
            return out;
        }
        if !self.told_error && !self.sound() {
            self.told_error = true;
            out.push(json!({
                "kind": "gas_not_kept",
                "message": format!("at time {time:.4e} s the result is no longer sound: {} (said once in a run)", self.message()),
                "mass_error": self.mass.0, "energy_error": self.energy_error(), "limit": LIMIT, "time": time,
            }));
        }
        if !self.told_steps && self.steps >= 20 && 4 * self.open_steps >= self.steps {
            self.told_steps = true;
            out.push(json!({
                "kind": "gas_steps_open",
                "message": format!(
                    "{} of the {} steps up to time {time:.4e} s used up their inner iterations with a change of more than {OPEN:.0e} left: \
                     such a step does not solve its equations; {} (said once in a run)",
                    self.open_steps, self.steps, self.advice()
                ),
                "open_steps": self.open_steps, "steps": self.steps, "time": time,
            }));
        }
        out
    }

    /// What to change in a run of a gas without species: a cause that the run has, or no guess (ADR 1780, amendment 2).
    fn advice(&self) -> String {
        match self.plain.as_ref().and_then(|p| p.leaves.as_ref()) {
            Some(patch) => format!(
                "gas leaves through '{patch}', whose temperature is fixed at another value: set temperature = \"zero_gradient\" there, or temperature_inflow_only = true if gas also comes in"
            ),
            None if self.open_steps > 0 => "use more fluid.inner_iterations".into(),
            None => "make fluid.inner_tolerance smaller".into(),
        }
    }

    /// What is wrong with the result.
    pub fn message(&self) -> String {
        if self.plain.is_some() {
            let mut s = format!("the mass of the gas is off by {:.1e}", self.mass.0);
            if self.with_energy {
                s += &format!(", its energy by {:.1e}", self.energy);
            }
            return s + &format!(
                " of what was there and came in (limit {LIMIT:.0e} for each); {} of {} steps used up their inner iterations; {}",
                self.open_steps,
                self.steps,
                self.advice()
            );
        }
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
        if self.plain.is_some() {
            return json!({
                "sound": self.sound(),
                "mass_error": self.mass.0,
                "energy_error": self.energy_error(),
                "open_steps": self.open_steps,
                "steps": self.steps,
            });
        }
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
                steps: 0,
                plain: None,
                told_error: false,
                told_steps: false,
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
