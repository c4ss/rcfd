//! k-omega SST with `[mesh.sliding]` (F-1046, ADR 1273): which cases may use it, and the run's turbulence state lent to the
//! solver for a sliding step. The step itself is `rcfd_fv::pimple::closure`, the model on the moving mesh
//! `rcfd_turb::sst::moving`.

use super::sliding::{refused, SlidingRecord, SlidingRun};
use super::{get_s, Simulation};
use crate::case::{Case, Diagnostic};
use crate::turb::{self, TurbState};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{PimpleSolver, StepInfo};
use rcfd_fv::VectorField;
use std::sync::{Arc, Mutex, PoisonError};

/// Whether the case's turbulence model runs on the sliding pair (ADR 1273 D6): k-omega SST on the annulus and sector pairs.
pub(super) fn accepts(case: &Case, sim: &Simulation, planar: bool) -> bool {
    sim.turb.is_some() && turb::is_sst(case) && !planar
}

/// The refusals of an accepted model (ADR 1273 D6): a radial inlet that counts as a wall.
pub(super) fn check(case: &Case, inlet: Option<&str>) -> Vec<Diagnostic> {
    match inlet {
        Some(p) if turb::is_sst(case) && turb::role(case, p) == turb::Role::Wall => vec![refused(
            &format!("boundaries.{p}.turbulence"),
            "a radial inlet that counts as a wall of k_omega_sst (set turbulence = \"inlet\" or \"zero_gradient\" on the patch)",
        )],
        _ => Vec::new(),
    }
}

/// The turbulence state while the solver has it.
struct Lent(Arc<Mutex<Option<TurbState>>>);

impl SlidingClosure for Lent {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let t = slot.as_mut().ok_or("the sliding step has no turbulence state")?;
        t.move_to(step)?;
        Ok(t.nu_face())
    }

    fn sweep(&mut self, u: &VectorField, relative_flux: &[f64]) -> Vec<f64> {
        let mut slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let t = slot.as_mut().expect("lent for the whole step");
        t.change = t.model.update(u, relative_flux);
        t.nu_face()
    }
}

/// One step of the sliding pair with the run's turbulence state, begun by the caller; without one the step alone.
pub(super) fn step(
    run: &mut SlidingRun,
    s: &mut PimpleSolver,
    turb: &mut Option<TurbState>,
    dt: f64,
) -> Result<(StepInfo, SlidingRecord), String> {
    if turb.is_none() {
        return run.step(s, dt);
    }
    let slot = Arc::new(Mutex::new(turb.take()));
    let out = s.with_sliding_closure(Box::new(Lent(slot.clone())), |s| run.step(s, dt));
    *turb = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
    out
}

/// Whether the case may run `piso` with SST (ADR 1273 D5).
pub(crate) fn piso_allowed(case: &Case) -> bool {
    turb::is_sst(case) && get_s(case, "solver.algorithm") == "piso" && super::sliding::present(case)
}
