//! Conditions at an opening that hold only for gas that comes in: a temperature (F-1696, ADR 1781) and a total pressure (F-1697,
//! ADR 1782).

use super::{mismatch, At, DensityMode, VarDensitySolver};
use crate::bc::{Bc, FixedValue, Profile, Switched, ZeroGradient};
use crate::field::ScalarField;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::Result;

/// Share of `rho c |S|` that the flux against the state of a face must pass before the state changes.
const HOLD: f64 = 1e-9;

/// Changes of a face within one time step after which it keeps the zero gradient until the next.
const MOST: u8 = 2;

/// Static pressure over total pressure `q` of an ideal gas at a given static temperature: `q = (1 + a / q^2)^-k` with `k = cp / R` and
/// `a = v^2 / (2 cp T)` for the speed `v` that the mass flux has at the density of the total pressure; the density at the face is lower
/// by `q`. Beyond the largest mass flux that this allows, the share at that flux.
fn static_share(a: f64, k: f64) -> f64 {
    let least = (1.0 + 1.0 / (2.0 * k - 1.0)).powf(-k);
    let mut q = 1.0;
    // the steps go down to the solution from above
    for _ in 0..200 {
        let next = (1.0 + a / (q * q)).powf(-k).max(least);
        if (q - next).abs() <= 1e-15 {
            return next;
        }
        q = next;
    }
    q
}

/// The patches with such a temperature and the state of the boundary faces.
#[derive(Debug, Clone, Default)]
pub(super) struct Inflow {
    /// Patch and its condition for gas that comes in.
    patches: Vec<(String, Box<dyn Bc>)>,
    /// Boundary faces through which gas comes in, and how often each has changed; index `f - n_internal`.
    comes_in: Vec<bool>,
    changes: Vec<usize>,
    /// The changes within the time step in progress.
    in_step: Vec<u8>,
    /// Patches whose pressure is the total pressure of gas that comes in, and the pressure given.
    total: Vec<(String, Box<dyn Bc>)>,
    /// The first patch where gas came in at a given static pressure with the velocity of the cell.
    free: Option<String>,
}

impl Inflow {
    pub(super) fn has(&self, patch: &str) -> bool {
        self.patches.iter().any(|(p, _)| p == patch)
    }

    /// A time step begins.
    pub(super) fn new_step(&mut self) {
        self.in_step.fill(0);
    }
}

impl VarDensitySolver {
    /// Let the present temperature condition of `patch` hold only on the faces through which gas comes in; the gradient is zero on
    /// the others. A condition set later on the patch takes its place for the gas that comes in.
    pub fn set_inflow_temperature(&mut self, patch: &str) -> Result<()> {
        let mesh = &self.geom.mesh;
        let Some(i) = mesh.patches().iter().position(|p| p.name == patch) else {
            return Err(mismatch("boundaries", format!("there is no patch '{patch}'")));
        };
        let n = mesh.n_boundary_faces();
        self.inflow.comes_in.resize(n, false);
        self.inflow.changes.resize(n, 0);
        self.inflow.in_step.resize(n, 0);
        self.inflow.patches.push((patch.into(), self.t.bc(i).clone_box()));
        self.switch_inflow();
        Ok(())
    }

    /// The boundary faces (`f - n_internal`) through which gas comes in, for patches of [`Self::set_inflow_temperature`]; empty
    /// without any. What else is carried in through these faces needs the same switch.
    pub fn comes_in(&self) -> &[bool] {
        &self.inflow.comes_in
    }

    /// How often each boundary face has changed between gas coming in and leaving.
    pub fn inflow_changes(&self) -> &[usize] {
        &self.inflow.changes
    }

    /// Set the state of the faces from the present mass flux, and the temperature condition from the state. Every iteration does it
    /// first; call it after new values were set on such a patch.
    pub fn switch_inflow(&mut self) {
        if self.inflow.patches.is_empty() {
            return;
        }
        let g = self.geom.clone();
        let (own, sf) = (g.mesh.owner(), g.mesh.face_area_vectors());
        let mut q = std::mem::take(&mut self.inflow);
        for (name, given) in &mut q.patches {
            let patches = g.mesh.patches();
            let Some(at) = patches.iter().position(|p| p.name == *name) else {
                continue;
            };
            // the values of another time were set since the last step
            if self.t.bc(at).type_name() != "switched" {
                *given = self.t.bc(at).clone_box();
            }
            for f in patches[at].faces() {
                let (i, c) = (f - g.n_internal, own[f]);
                let sound = self.sound_speed_eos(At::Cell(c), self.p.values[c], self.t.values[c]);
                let hold = HOLD * self.rho[c] * sound * vec3::norm(sf[f]);
                let out = self.phi.get(f).copied().unwrap_or(0.0);
                let against = if q.comes_in[i] { out } else { -out };
                if against > hold && q.in_step[i] < MOST {
                    q.comes_in[i] = !q.comes_in[i];
                    q.changes[i] += 1;
                    if self.settings.transient.is_some() {
                        q.in_step[i] += 1;
                        // each state calls for the other
                        if q.in_step[i] == MOST {
                            q.comes_in[i] = false;
                        }
                    }
                }
            }
            let mask = patches[at].faces().map(|f| q.comes_in[f - g.n_internal]).collect();
            let bc = Switched {
                mask,
                on: given.clone_box(),
                off: Box::new(ZeroGradient),
            };
            let _ = self.t.set_bc(&g, name, Box::new(bc));
        }
        self.inflow = q;
    }

    /// The temperature and the pressure with the conditions as they were given, for another mesh.
    pub(super) fn given_conditions(&self) -> (ScalarField, ScalarField) {
        let (mut t, mut p) = (self.t.clone(), self.p.clone());
        for (field, held) in [(&mut t, &self.inflow.patches), (&mut p, &self.inflow.total)] {
            for (name, given) in held {
                let at = self.geom.mesh.patches().iter().position(|p| p.name == *name);
                if at.is_some_and(|i| field.bc(i).type_name() == "switched") {
                    let _ = field.set_bc(&self.geom, name, given.clone_box());
                }
            }
        }
        (t, p)
    }

    /// Take the openings of `old`, the solver on the mesh before; the state of the faces follows from the present flux.
    pub(super) fn take_inflow(&mut self, old: &Self) -> Result<()> {
        for (name, _) in &old.inflow.patches {
            self.set_inflow_temperature(name)?;
        }
        for (name, _) in &old.inflow.total {
            self.set_inflow_total_pressure(name)?;
        }
        self.inflow.free = old.inflow.free.clone();
        // the first flux was made with the temperature for gas that comes in on every face
        let rho_b = self.boundary_density(&self.effective_pbc(), &self.p.values);
        for (name, _) in &old.inflow.patches {
            for f in self.geom.mesh.patch(name).into_iter().flat_map(|p| p.faces()) {
                self.phi[f] = rho_b[f - self.geom.n_internal] * self.vflux[f];
            }
        }
        Ok(())
    }

    /// Let the pressure given on `patch` be the total pressure of the gas that comes in there, which then comes in along the normal.
    /// Where gas leaves it stays the static pressure. For an ideal gas in the compressible mode and a velocity of zero gradient.
    pub fn set_inflow_total_pressure(&mut self, patch: &str) -> Result<()> {
        let Some(i) = self.geom.mesh.patches().iter().position(|p| p.name == patch) else {
            return Err(mismatch("boundaries", format!("there is no patch '{patch}'")));
        };
        if self.settings.mode != DensityMode::Compressible || self.settings.real.is_some() {
            return Err(mismatch(
                "boundaries",
                "a total pressure for gas that comes in needs an ideal gas",
            ));
        }
        self.inflow.total.push((patch.into(), self.p.bc(i).clone_box()));
        Ok(())
    }

    /// Set the static pressure of the faces of [`Self::set_inflow_total_pressure`] from the present mass flux.
    pub(super) fn lower_inflow_pressure(&mut self) {
        let g = self.geom.clone();
        let mut total = std::mem::take(&mut self.inflow.total);
        for (name, given) in &mut total {
            let Some(at) = g.mesh.patches().iter().position(|p| p.name == *name) else {
                continue;
            };
            // the values of another time were set since the last step
            if self.p.bc(at).type_name() != "switched" {
                *given = self.p.bc(at).clone_box();
            }
            let _ = self.p.set_bc(&g, name, given.clone_box());
            let (p0, t) = (self.p.boundary_values(&g), self.t.boundary_values(&g));
            let faces = g.mesh.patches()[at].faces();
            let lowered = |f: usize| {
                let i = f - g.n_internal;
                let gas = self.gas_at(At::Edge(i), t[i]);
                // the speed of this gas if it had the density of the total pressure
                let v = vec3::norm(self.inflow_velocity(f, self.rho_eos(At::Edge(i), p0[i], t[i])));
                let share = static_share(0.5 * v * v / (gas.cp * t[i]), gas.cp / gas.r);
                [p0[i] * share, 0.0, 0.0]
            };
            let on = Box::new(FixedValue(Profile::PerFace(faces.clone().map(lowered).collect())));
            let bc = Switched {
                mask: vec![true; faces.len()],
                on,
                off: Box::new(ZeroGradient),
            };
            let _ = self.p.set_bc(&g, name, Box::new(bc));
        }
        self.inflow.total = total;
    }

    /// Velocity along the normal of the gas of density `rho` that comes in through the boundary face `f`; zero where gas leaves.
    fn inflow_velocity(&self, f: usize, rho: f64) -> Vec3 {
        let s = self.geom.mesh.face_area_vectors()[f];
        let flux = self.phi.get(f).copied().unwrap_or(0.0).min(0.0);
        vec3::scale(s, flux / (rho * vec3::dot(s, s)).max(1e-300))
    }

    /// The first opening through which gas has come in at a given static pressure with the velocity of the cell. Nothing bounds the
    /// speed of such gas.
    pub fn free_inflow(&self) -> Option<&str> {
        self.inflow.free.as_deref()
    }

    /// Look for such an opening at the end of a step.
    pub(super) fn note_free_inflow(&mut self) {
        if self.inflow.free.is_some() || self.settings.mode != DensityMode::Compressible {
            return;
        }
        let g = &self.geom;
        let held = |name: &str| {
            self.inflow.total.iter().any(|(p, _)| p == name) || self.settings.inlets.iter().any(|i| i.patch == name)
        };
        let open = |i: usize| self.u.bc(i).type_name() == ZeroGradient.type_name();
        let mut patches = g.mesh.patches().iter().enumerate();
        let found = patches.find(|(i, p)| open(*i) && !held(&p.name) && p.faces().any(|f| self.phi[f] < 0.0));
        self.inflow.free = found.map(|(_, p)| p.name.clone());
    }

    /// The faces (`f - n_internal`) through which gas comes in under a total pressure, with its velocity.
    pub(super) fn inflow_along_normal(&self, rho_b: &[f64]) -> Vec<(usize, Vec3)> {
        let g = &self.geom;
        let patches = self.inflow.total.iter().filter_map(|(name, _)| g.mesh.patch(name));
        let faces = patches.flat_map(|p| p.faces()).filter(|&f| self.phi[f] < 0.0);
        faces
            .map(|f| (f - g.n_internal, self.inflow_velocity(f, rho_b[f - g.n_internal])))
            .collect()
    }
}
