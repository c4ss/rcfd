//! A turbulence closure inside the sliding step (F-1046, ADR 1273 D1) and the moving-mesh step (F-1048, ADR 1295 D1).
//!
//! `step_sliding` and `step_sliding_periodic` build and solve a step in one call, on a mesh the caller has not seen, so a
//! model that is swept in the outer iterations has to travel with the solver. [`SlidingClosure`] is what the step asks of it:
//! move to the new mesh, then one sweep at the start of every outer iteration (the hook of ADR 0045) with the flux relative
//! to the mesh. A solver without a closure takes the step it took before, bit for bit.

use super::{OuterUpdate, PimpleSolver, StepInfo};
use crate::{FvGeometry, VectorField};
use std::sync::{Arc, Mutex, PoisonError};

/// The new mesh of a sliding or moving-mesh step, as a closure sees it.
pub struct SlidingMove<'a> {
    /// Geometry of the new joined mesh; the cells keep their numbers.
    pub geom: &'a Arc<FvGeometry>,
    /// Cell volumes of the mesh at the start of the step.
    pub vol_old: &'a [f64],
    /// The cell volumes one step earlier and the ratio `dt/dt_old` of a BDF2 step (ADR 1286); `None` on an Euler step.
    pub vol_older: Option<(&'a [f64], f64)>,
    /// Names of the patches that hold the wrap pairs of the step (empty for the full annulus).
    pub wrap_patches: &'a [&'a str],
    /// The cells of the rotor (the cell zone `rotor` that every sliding join carries).
    pub rotor_cells: &'a [usize],
}

/// A turbulence model lent to the solver for its sliding and moving-mesh steps.
pub trait SlidingClosure: Send {
    /// Move to the new mesh; the face viscosity on it from the state of the start of the step.
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String>;
    /// One sweep on the velocity and the flux relative to the mesh; the face viscosity of this outer iteration.
    fn sweep(&mut self, u: &VectorField, relative_flux: &[f64]) -> Vec<f64>;
    /// Keep the state of now for [`SlidingClosure::rewind`]: a sub-iterated step (`crate::motion_coupling`, ADR 1283) takes
    /// the same step more than once. An error refuses the sub-iteration.
    fn save(&mut self) -> Result<(), String>;
    /// Put the state of the last [`SlidingClosure::save`] back; it stays kept.
    fn rewind(&mut self) -> Result<(), String>;
}

/// The closure's place in the solver. The mutex only makes the solver shareable between threads as before; it is never
/// contended.
#[derive(Default)]
pub(crate) struct ClosureSlot(Option<Mutex<Box<dyn SlidingClosure>>>);

impl ClosureSlot {
    pub(crate) fn is_some(&self) -> bool {
        self.0.is_some()
    }

    /// `f` on the closure, when there is one.
    pub(crate) fn with(&mut self, f: impl FnOnce(&mut dyn SlidingClosure) -> Result<(), String>) -> Result<(), String> {
        match &mut self.0 {
            Some(m) => f(m.get_mut().unwrap_or_else(PoisonError::into_inner).as_mut()),
            None => Ok(()),
        }
    }

    fn take(&mut self) -> Option<Box<dyn SlidingClosure>> {
        self.0
            .take()
            .map(|m| m.into_inner().unwrap_or_else(PoisonError::into_inner))
    }
}

impl PimpleSolver {
    /// Advance by `step` (a call of a sliding or moving-mesh step) with `closure` in its outer iterations; the face viscosity set on the
    /// solver may then be that of the mesh before the step. The closure is dropped at the end, on an error too.
    pub fn with_sliding_closure<T>(
        &mut self,
        closure: Box<dyn SlidingClosure>,
        step: impl FnOnce(&mut Self) -> T,
    ) -> T {
        self.closure = ClosureSlot(Some(Mutex::new(closure)));
        let out = step(self);
        self.closure = ClosureSlot(None);
        out
    }

    /// The flow step on the installed moving mesh, with the closure when there is one.
    pub(super) fn step_moving(&mut self, dt: f64, wrap_patches: &[&str]) -> Result<StepInfo, String> {
        let Some(mut c) = self.closure.take() else {
            return Ok(self.step(dt));
        };
        let ale = self.ale.as_ref().ok_or("a sliding closure needs a moving mesh")?;
        let mesh_flux = ale.mesh_flux.clone();
        let step = SlidingMove {
            geom: &self.geom,
            vol_old: &ale.vol_old,
            vol_older: (ale.vol_older.as_deref())
                .zip(self.hist_u[0].dt_old)
                .map(|(v, dt_old)| (v, dt / dt_old)),
            wrap_patches,
            rotor_cells: (self.geom.mesh.cell_zones().iter())
                .find(|z| z.name == "rotor")
                .map_or(&[], |z| &z.ids),
        };
        match c.install(&step) {
            Ok(nu) => self.nu_face = Some(nu),
            Err(e) => {
                self.closure = ClosureSlot(Some(Mutex::new(c)));
                return Err(e);
            }
        }
        let mut hook = |u: &VectorField, phi: &[f64]| {
            let relative: Vec<f64> = phi.iter().zip(&mesh_flux).map(|(p, m)| p - m).collect();
            OuterUpdate {
                nu_face: Some(c.sweep(u, &relative)),
                ..OuterUpdate::default()
            }
        };
        let info = self.step_with(dt, Some(&mut hook));
        self.closure = ClosureSlot(Some(Mutex::new(c)));
        Ok(info)
    }
}
