//! The restart of a run on a sliding mesh (F-1452, ADR 1591): the same file with the sections `sliding.*` and `meta.sliding`. The
//! joined mesh is built again at the angle of the file by the calls of a step, and the mesh in the file is its check.

use super::{io, turbulence_sections, Simulation};
use crate::sim::sliding::SlidingRun;
use crate::sim::{get_f, Engine};
use rcfd_core::{Error, Result};
use rcfd_fv::ddt::History;
use rcfd_fv::motion_mesh::restart::{restart_angle, JoinState};
use rcfd_fv::motion_mesh::SlidingJoin;
use rcfd_fv::pimple::closure::SlidingMove;
use rcfd_fv::pimple::{PimpleSolver, PimpleState};
use rcfd_fv::sliding_periodic::PeriodicSlidingStep;
use rcfd_io::container::Container;
use serde_json::{json, Value};

/// The entry of `meta` in a file of a sliding run.
const SLIDING: &str = "sliding";
/// The largest difference between the angle of the file and speed times time, over the angle.
const ANGLE_TOL: f64 = 1e-9;

/// The kind of a file with the state of a sliding mesh.
pub(super) fn is_of_sliding_run(meta: &Value) -> bool {
    meta[SLIDING] == true
}

fn refused(why: &str) -> Error {
    Error::Other(format!("this run cannot continue from a restart file: {why}"))
}

/// Why a sliding run writes no file and continues from none; `None` for one that does.
fn refusal(run: &SlidingRun, s: &PimpleSolver) -> Option<&'static str> {
    match run {
        SlidingRun::Turning { history: Some(_), .. } => {
            Some("it would lack the state and the history of the motion that turns the rotor (mesh.sliding.motion)")
        }
        SlidingRun::Turning { .. } if s.diverged.is_some() => Some("its last step diverged"),
        SlidingRun::Turning { .. } => None,
        SlidingRun::Planar { .. } => {
            Some("it would lack the state of the planar slider (mesh.sliding on a planar pair)")
        }
        SlidingRun::Deforming(_) => {
            Some("it would lack the state of the deforming rotor walls (dynamic_mesh.wall_displacement)")
        }
    }
}

fn join_of(run: &SlidingRun) -> Result<&SlidingJoin> {
    match run {
        SlidingRun::Turning { join, .. } => Ok(join),
        _ => Err(refused("its sliding mesh is not a turning pair")),
    }
}

/// The lengths of the fields and of every level.
fn check_sizes(st: &PimpleState, cells: usize, faces: usize) -> Result<()> {
    let level =
        |h: &History, n: usize| h.old.len() == n && [&h.older, &h.oldest].into_iter().flatten().all(|v| v.len() == n);
    let fits = st.u.len() == cells
        && st.p.len() == cells
        && st.phi.len() == faces
        && st.hist_u.iter().all(|h| level(h, cells))
        // the older fluxes may lie on the faces of an earlier mesh; the step reads them on its own only
        && st.phi_hist.old.len() == faces;
    fits.then_some(())
        .ok_or_else(|| io("checkpoint: a field does not have the size of the mesh"))
}

impl Simulation {
    /// Why this run on a sliding mesh writes no restart file; `None` for one that does, and without `[mesh.sliding]`.
    pub(super) fn sliding_refusal(&self) -> Option<&'static str> {
        match (&self.sliding, &self.engine) {
            (Some(run), Engine::Transient(s)) => refusal(run, s),
            _ => None,
        }
    }

    /// Adds the state of the sliding mesh to a file.
    pub(super) fn put_sliding(&self, c: &mut Container, meta: &mut Value) -> Result<()> {
        let (Some(run), Engine::Transient(s)) = (&self.sliding, &self.engine) else {
            return Ok(());
        };
        for (name, v) in join_of(run)?.restart_state(s).map_err(Error::Other)? {
            c.put_f64s(&format!("{SLIDING}.{name}"), &v);
        }
        meta[SLIDING] = json!(true);
        Ok(())
    }

    /// Whether a transient file goes the way of [`load_sliding`](Self::load_sliding): the run or the file is of a sliding mesh.
    pub(super) fn meets_sliding(&self, meta: &Value) -> bool {
        meta["engine"] == "transient" && (self.sliding.is_some() || is_of_sliding_run(meta))
    }

    /// Continue a sliding run from the file `c`; the distance of its mesh from this run's when they differ by rounding. An error
    /// leaves the simulation as it was.
    pub(super) fn load_sliding(&mut self, c: &Container, meta: &Value) -> Result<Option<f64>> {
        if self.sliding.is_none() {
            return Err(refused(
                "the file holds a run on a sliding mesh, and the case has no [mesh.sliding]",
            ));
        }
        if let Some(why) = self.sliding_refusal() {
            return Err(refused(why));
        }
        if !self.transient_flow_restartable() {
            return Err(Error::Other(
                "this simulation cannot be restored from a transient restart file".into(),
            ));
        }
        if !is_of_sliding_run(meta) {
            return Err(refused(
                "the file holds a run without a sliding mesh, and the case has [mesh.sliding]",
            ));
        }
        let state: JoinState = (c.names().iter())
            .filter_map(|n| n.strip_prefix("sliding."))
            .map(|n| Ok((n.to_string(), c.get_f64s(&format!("{SLIDING}.{n}"))?)))
            .collect::<Result<_>>()?;
        let st = Self::transient_state(c, meta)?;
        let angle = restart_angle(&state).map_err(io)?;
        let (has, speed) = (angle.unwrap_or(0.0), get_f(&self.case, "mesh.sliding.angular_velocity"));
        let due = speed * st.time;
        if (has - due).abs() > ANGLE_TOL * has.abs() {
            return Err(refused(&format!(
                "the rotor of the file stands at {has} rad, and with mesh.sliding.angular_velocity = {speed} it would stand at \
                 {due} rad at the time {}",
                st.time
            )));
        }
        let (Some(run), Engine::Transient(s)) = (&self.sliding, &self.engine) else {
            return Err(refused("its solver does not take a sliding mesh"));
        };
        let join = join_of(run)?;
        let sector = join.wrap_pairs().is_some();
        let at = (angle.map(|a| join.mesh_for_restart(s, a)).transpose()).map_err(Error::Other)?;
        // the checks against the mesh of the file
        let before = self.geom.clone();
        if let Some(at) = &at {
            self.geom = at.geom().clone();
        }
        let checked = self
            .check_mesh_of_file(c, meta)
            .and_then(|r| Ok((r, self.read_lagged(c)?)));
        let geom = std::mem::replace(&mut self.geom, before);
        let (rounding, lagged) = checked?;
        check_sizes(&st, geom.n_cells(), geom.mesh.n_faces())?;
        let optional = |name: &str| c.get(name).map(|_| c.get_f64s(name)).transpose();
        let (firsts, stepctl) = (optional("outer_firsts")?, optional("stepctl")?);
        // the model on a copy
        let turb = match &self.turb {
            None => None,
            Some(t) => {
                let mut t = (t.duplicate()).ok_or_else(|| refused("its turbulence model cannot be copied"))?;
                if at.is_some() {
                    let wrap = PeriodicSlidingStep::wrap_patches();
                    let rotor = geom.mesh.cell_zones().iter().find(|z| z.name == "rotor");
                    t.move_to(&SlidingMove {
                        geom: &geom,
                        vol_old: geom.mesh.cell_volumes(),
                        vol_older: None,
                        wrap_patches: if sector { &wrap } else { &[] },
                        rotor_cells: rotor.map_or(&[], |z| &z.ids),
                    })
                    .map_err(Error::Other)?;
                }
                let (state, change) = turbulence_sections(c)?;
                (t.model.restore_state(&state)).map_err(|e| io(format!("checkpoint: {e}")))?;
                t.change = change;
                Some(t)
            }
        };
        let (Some(SlidingRun::Turning { join, .. }), Engine::Transient(s)) = (&mut self.sliding, &mut self.engine)
        else {
            return Err(refused("its sliding mesh is not a turning pair"));
        };
        if let Some(at) = at {
            join.resume(s, at, &state, st.step_no)
                .map_err(|e| io(format!("checkpoint: {e}")))?;
        }
        s.restore(&st)?;
        if let Some(flat) = firsts {
            s.set_outer_scale_history(flat.chunks_exact(2).map(|e| (e[0] as usize, e[1])).collect());
        }
        if let (Some(tc), Some(v)) = (&mut self.timectl, stepctl) {
            tc.ctl.restore_f64s(&v).map_err(Error::Other)?;
        }
        self.geom = s.geom.clone();
        if let Some(t) = turb {
            s.nu_face = Some(t.nu_face());
            self.turb = Some(t);
        }
        self.set_lagged(lagged);
        self.note_rounding(rounding);
        self.reset_run_state();
        Ok(rounding)
    }
}
