//! A temperature at an opening that holds only for gas that comes in (F-1696, ADR 1781).

use super::{mismatch, At, VarDensitySolver};
use crate::bc::{Bc, Switched, ZeroGradient};
use rcfd_core::{vec3, Result};

/// Share of `rho c |S|` that the flux against the state of a face must pass before the state changes.
const HOLD: f64 = 1e-9;

/// Changes of a face within one time step after which it keeps the zero gradient until the next.
const MOST: u8 = 2;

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
}
