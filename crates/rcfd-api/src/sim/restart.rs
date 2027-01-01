//! Restart files and solution transfer for [`Simulation`] (F-115, F-121, F-241; ADR 0031 D3).
//!
//! A restart file is the `rcfd-sim-checkpoint` container (kind and version 1, so older files stay
//! readable) with additive content: the meta key `engine` (`steady`, the default when absent, or
//! `transient`) and a `mesh` section holding the run mesh, so that a restart onto another mesh
//! needs no source case. The older `save_checkpoint` / `load_checkpoint` keep their steady-only
//! contract; the run-control driver uses the methods of this file.
//!
//! A run with a two-equation turbulence model writes the same container under a kind of its own (F-1314, ADR 1383 D2): no reader
//! before it looks at `version`, so an older rcfd would otherwise drop the turbulence state of the file in silence.
//!
//! What the next iteration or step reads from the last one beside the fields (`Lagged`, F-1317, ADR 1395) is in sections of its
//! own, written only when the case reads it. An older rcfd ignores them; a file without them is continued with a warning. The
//! state of a further equation (`Simulation::not_held`) is not in the file: `meta.not_held` names it, and it starts anew.
//!
//! A run on a sliding mesh adds the sections `sliding.*` (the module `sliding`, F-1452, ADR 1591).

mod same_mesh;
mod sliding;

use super::{Engine, Simulation};
use crate::case::Case;
use crate::scalars::{weakest_level, Level};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_fv::ddt::History;
use rcfd_fv::pimple::{PimpleState, StepInfo};
use rcfd_fv::pressure::divergence;
use rcfd_fv::{FixedValue, ScalarField, VectorField};
use rcfd_io::container::{mesh_from_bytes, mesh_to_bytes, Container};
use rcfd_mesh::Mesh;
use rcfd_post::remap::{RemapMethod, Remapper};
use same_mesh::MeshOfFile;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// The kind of a file without a turbulence state.
const KIND: &str = "rcfd-sim-checkpoint";
/// The `solver.component_diagonal` of a file without the entry `component_diagonal`. Files from before the entry were computed
/// with it, so it does not follow the default (ADR 1386 amendment 2).
const OLD_DIAGONAL: &str = "averaged";
/// The entry of a file whose run did not depend on the mesh numbering, and the field of the report (ADR 1409 D6).
const NUMBERING: &str = "independent_of_numbering";
/// The entry with the `bc_kind` of the patches (ADR 1601): in a file of a run in time all that have one, in a steady file those
/// whose outlet pressure it holds. The report of a run in time that takes such pressures names the patches in the other field.
const BOUNDARY_KINDS: &str = "boundary_kinds";
const BOUNDARY_PRESSURE: &str = "boundary_pressure";
/// What a file without the entry can mean: nothing in the file tells one from before the entry (ADR 1386 amendment 3).
const NO_DIAGONAL: &str =
    "the file names no component diagonal: it was computed with \"averaged\", or it is older than \
                           this entry (ADR 1386) and does not record the value";
/// A prescribed motion that has carried its points this far, over the size of the mesh, has left its place (ADR 1606 D2).
const MOTION_AT_REST: f64 = 1e-12;
const OVERSET: &str = "an overset component ([mesh.overset])";
/// The kind of a file with the state of a two-equation model, and its version.
const KIND_TURBULENT: &str = "rcfd-turbulent-checkpoint";
const VERSION_TURBULENT: u64 = 1;

/// A state by its name for the user, and what a continued run takes instead.
type Missing = (&'static str, &'static str);

/// One array the next iteration or step reads from the last one (ADR 1395): empty while it has no value yet.
struct Lagged {
    section: String,
    what: Missing,
    values: Vec<f64>,
    len: usize,
}

/// The arrays found in a file, and what this run reads and the file lacks.
pub(super) struct LaggedOfFile {
    found: Vec<(String, Vec<f64>)>,
    missing: Vec<Missing>,
}

const WALL_TERMS: Missing = (
    "the wall pressure terms of the last iteration",
    "the values of a first iteration",
);
const DRIVER: Missing = ("the acceleration of solver.bulk_velocity", "zero");
const PSEUDO: Missing = ("the scale of solver.pseudo_control", "1");
const JUMP: Missing = ("the relaxed pressure jump of the components", "zero");
const KINK: Missing = ("the relaxed pressure steps at the edges of a porous zone", "zero");
const VISCOSITY: Missing = ("the relaxed viscosity", "the viscosity of the flow in the file");
const CATALOGUE: Missing = (
    "the relaxed values of the bc_kind boundaries",
    "those of the flow in the file",
);
/// ADR 1600: the turbulence model and the rheology read them before the first iteration sets them anew.
const SWEEP_VELOCITY: Missing = (
    "the boundary velocities of the last iteration that the viscosity is computed from",
    "those of the initial field",
);
const SWEEP_PRESSURE: Missing = (
    "the boundary pressures of the last iteration that the wall function reads",
    "those of the initial field",
);
const SWEEP_FORCE: Missing = (
    "the body force of the last iteration that the wall function reads",
    "that of the first iteration of a new run",
);
const FROZEN: Missing = ("the number of the iteration", "zero");
const CORRECTORS: Missing = (
    "the state of solver.corrector_control",
    "solver.n_correctors and a new estimate",
);
const MIXING: Missing = (
    "the exchanged values of the mixing plane",
    "those of the boundary conditions",
);
/// What a scalar starts from whose level may be set by the source of the chemistry or of a user function.
const OPEN_LEVEL: &str = "their initial values; one without a fixed value keeps its level only if the source of the chemistry or user function sets it";
const TEMPERATURE: Missing = ("the temperature", "its initial value");
const SCALARS: Missing = ("the scalars or species", "their initial values");
const COMPONENTS: Missing = ("the relaxed values of the components", "their first evaluation");

/// The way from a steady file into a run in time (F-1620, ADR 1701 D3).
pub(super) const START_IN_TIME: &str =
    "a run in time starts from a steady file with restart.from (--restart-from), at time 0";

/// The words for the user: each state with what it starts from.
fn in_words(states: &[Missing]) -> String {
    let each: Vec<String> = states
        .iter()
        .map(|(what, from)| format!("{what} (starts from {from})"))
        .collect();
    each.join(", ")
}

/// How to have the scalars in the file, for a message that misses them (ADR 1854 D8).
pub(crate) const HOLD_HINT: &str =
    "; restart.hold_scalars = true, set before the run that writes the file and kept in the continued one, puts the scalars of a steady run in it";

fn hint(states: &[Missing]) -> &'static str {
    if states.iter().any(|s| s.0 == SCALARS.0) {
        HOLD_HINT
    } else {
        ""
    }
}

fn names_of(states: &[Missing]) -> Vec<&'static str> {
    states.iter().map(|s| s.0).collect()
}

/// The model of a turbulent file's `meta`, `None` for a file without a turbulence state.
pub(crate) fn turbulence_of(meta: &Value) -> Option<&str> {
    (meta["kind"] == KIND_TURBULENT).then(|| meta["turbulence"].as_str().unwrap_or("unknown"))
}

/// `kind` is that of a file without a turbulence state; the error of any other says what the file is.
pub(crate) fn check_laminar(meta: &Value) -> Result<()> {
    if let Some(model) = turbulence_of(meta) {
        return Err(io(format!(
            "the file holds a run with the turbulence model {model}: only a case with this model can start from it"
        )));
    }
    if meta["kind"] != KIND {
        return Err(io("not an rcfd simulation checkpoint"));
    }
    Ok(())
}

fn io(msg: impl Into<String>) -> Error {
    Error::Io(msg.into())
}

fn vec3s(flat: &[f64]) -> Vec<Vec3> {
    flat.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect()
}

fn put_hist(c: &mut Container, prefix: &str, h: &History) {
    c.put_f64s(&format!("{prefix}.old"), &h.old);
    if let Some(o) = &h.older {
        c.put_f64s(&format!("{prefix}.older"), o);
    }
    if let Some(o) = &h.oldest {
        c.put_f64s(&format!("{prefix}.oldest"), o);
    }
    c.put_f64s(
        &format!("{prefix}.dt"),
        &[h.dt_old.unwrap_or(f64::NAN), h.dt_older.unwrap_or(f64::NAN)],
    );
}

fn get_hist(c: &Container, prefix: &str) -> Result<History> {
    let opt = |suffix: &str| -> Result<Option<Vec<f64>>> {
        let name = format!("{prefix}.{suffix}");
        if c.get(&name).is_some() {
            Ok(Some(c.get_f64s(&name)?))
        } else {
            Ok(None)
        }
    };
    let dt = c.get_f64s(&format!("{prefix}.dt"))?;
    if dt.len() != 2 {
        return Err(io("checkpoint: bad history step sizes"));
    }
    let some = |x: f64| if x.is_nan() { None } else { Some(x) };
    Ok(History {
        old: c.get_f64s(&format!("{prefix}.old"))?,
        older: opt("older")?,
        dt_old: some(dt[0]),
        oldest: opt("oldest")?,
        dt_older: some(dt[1]),
    })
}

fn meta_of(c: &Container) -> Result<Value> {
    let meta: Value = serde_json::from_slice(c.get("meta").ok_or_else(|| io("checkpoint: no meta section"))?)
        .map_err(|e| io(format!("checkpoint meta: {e}")))?;
    if turbulence_of(&meta).is_none() {
        check_laminar(&meta)?;
    } else if meta["version"] != VERSION_TURBULENT {
        return Err(io(format!(
            "the {KIND_TURBULENT} file has version {}, this rcfd reads version {VERSION_TURBULENT}",
            meta["version"]
        )));
    }
    Ok(meta)
}

impl Simulation {
    fn mesh_hash_hex(&self) -> String {
        format!("{:016x}", self.geom.mesh.content_hash())
    }

    /// Transient laminar constant-density PISO/PIMPLE without any additional transported state.
    fn transient_restartable(&self) -> bool {
        self.turb.is_none() && self.transient_flow_restartable()
    }

    /// [`transient_restartable`](Self::transient_restartable) whatever the turbulence model.
    fn transient_flow_restartable(&self) -> bool {
        // the fractional-step advance keeps the lagged pressure increment, which a checkpoint does not hold
        matches!(&self.engine, Engine::Transient(s) if s.settings.fractional.is_none())
            && self.energy.is_none()
            && self.scalars.is_none()
            && self.chem.is_none()
            && self.cht.is_none()
            && self.stats.is_none()
            && self.rheology.is_none()
            && self.udfs.is_empty()
            && self.particles.is_none()
            // F-1452, ADR 1591: a turning pair at constant speed has its state in the file
            && self.sliding_refusal().is_none()
            // F-1071, ADR 1259: nor does a restart file hold the state of a motion that turns a frame
            && !self.sources.as_ref().is_some_and(|x| x.has_varying_frame())
            // F-312, ADR 1163 D5: nor is that of an overset run
            && self.overset.is_none()
    }

    /// [`HOLD_HINT`] for a steady run that writes no file for want of `restart.hold_scalars`, else nothing (ADR 1854 D8).
    pub(crate) fn hold_scalars_hint(&self) -> &'static str {
        let steady = matches!(self.engine, Engine::Steady(_));
        if steady && self.scalars.is_some() && self.chem.is_none() && !self.holds_scalars() {
            HOLD_HINT
        } else {
            ""
        }
    }

    /// Why a run on a sliding mesh (ADR 1591), or a laminar run that the engine could restart (ADR 1395 D1), writes no file, and
    /// whether it wrote one before ADR 1395.
    /// `None` for a run that writes one and for every other run.
    pub fn restart_refusal(&self) -> Option<(String, bool)> {
        // F-1452, ADR 1591: laminar or with a turbulence model
        if let Some(why) = self.sliding_refusal() {
            return Some((why.into(), false));
        }
        let steady = matches!(self.engine, Engine::Steady(_));
        if self.turb.is_some() || !(steady || self.transient_flow_restartable()) {
            return None;
        }
        // ADR 0262 D4: a checkpoint of an adapted mesh cannot be loaded on the base lattice
        if steady && self.adapt.is_some() {
            return Some(("it would lack the state of an adapting mesh".into(), false));
        }
        let why = if self.dynmesh.is_some() {
            "the mesh has moved, and a continued run starts on the mesh of the case (dynamic mesh)"
        } else if steady && self.scalars.is_some() && !self.holds_scalars() && weakest_level(&self.case) == Level::Start
        {
            "it would lack a scalar or species without a fixed value or a linear sink anywhere, whose level only its start sets (restart.hold_scalars = true puts it in the file)"
        } else {
            return None;
        };
        Some((why.into(), true))
    }

    /// Whether the file of this run holds its scalars (ADR 1854 D1).
    fn holds_scalars(&self) -> bool {
        matches!(self.engine, Engine::Steady(_)) && crate::restart::holds_scalars(&self.case)
    }

    /// The states of further equations that the file of this laminar run does not hold; a continued run reaches the same solution
    /// without them (ADR 1395, row C).
    fn not_held(&self) -> Vec<Missing> {
        let steady = matches!(self.engine, Engine::Steady(_));
        if self.turb.is_some() || !steady {
            return Vec::new();
        }
        let open = self.scalars.is_some() && weakest_level(&self.case) == Level::Open;
        let species = if open {
            OPEN_LEVEL
        } else if self.chem.is_some() {
            "their initial values; a reaction with several steady states may reach another one"
        } else {
            "their initial values"
        };
        [
            (self.scalars.is_some() && !self.holds_scalars(), (SCALARS.0, species)),
            (
                self.radiation.as_ref().is_some_and(|r| r.incident().is_some()),
                ("the incident radiation of the P1 model", "its initial value"),
            ),
            (self.electric.is_some(), ("the electric potential", "its initial value")),
            (self.two_way.is_some(), ("the sources of the two-way particles", "zero")),
        ]
        .into_iter()
        .filter_map(|(is, what)| is.then_some(what))
        .collect()
    }

    /// The warning that goes with a restart file which lacks a state (ADR 1395 D4); `None` for a file with the whole state.
    pub fn restart_not_held_warning(&self) -> Option<Value> {
        let states = self.not_held();
        (!states.is_empty()).then(|| {
            json!({
                "kind": "restart_state_not_held",
                "not_held": names_of(&states),
                "message": format!(
                    "the restart file does not hold {}: a continued run needs more iterations{}{}",
                    in_words(&states),
                    if states.iter().any(|s| s.1 == OPEN_LEVEL) {
                        ", and it may reach another solution"
                    } else {
                        " to the same solution"
                    },
                    hint(&states)
                ),
            })
        })
    }

    /// The names of the states that this run reads and the restart file `path` lacks (ADR 1395): what a run that continues from it
    /// starts anew. Empty for a file with the whole state.
    pub fn restart_lacks(&self, path: &Path) -> Result<Vec<&'static str>> {
        Ok(names_of(&self.read_lagged(&Container::read_file(path)?)?.missing))
    }

    /// What the next iteration or step reads from the last one and the fields do not hold. Empty for a case that reads nothing of
    /// the kind, so its file has the bytes it had before (ADR 1395 D1).
    fn lagged(&self) -> Vec<Lagged> {
        let mut out: Vec<Lagged> = Vec::new();
        let mut add = |section: String, what: Missing, values: Vec<f64>, len: usize| {
            out.push(Lagged {
                section,
                what,
                values,
                len,
            })
        };
        let (nc, nf) = (self.geom.n_cells(), self.geom.mesh.n_faces());
        let wall_driving = self.turb.as_ref().is_some_and(|t| t.model.needs_wall_driving());
        match &self.engine {
            Engine::Steady(s) => {
                // the turbulent file has these three since ADR 1383
                if self.turb.is_none() {
                    let body = s.driver.is_some()
                        || self.base_body.is_some()
                        || self.udf_momentum.is_some()
                        || self.two_way.is_some()
                        || self.energy.as_ref().is_some_and(|e| e.buoyancy)
                        || self.sources.as_ref().is_some_and(|x| x.has_force());
                    if body && s.settings.coupling == rcfd_fv::simple::Coupling::Simplec {
                        let (wall_grad, body_ratio) = s.lagged_state();
                        // read only with the wall pressure of a rotating frame
                        if self.sources.as_ref().is_some_and(|x| x.wall_pressure_trapezoid) {
                            add(
                                "lagged.wall_grad".into(),
                                WALL_TERMS,
                                wall_grad,
                                nf - self.geom.n_internal,
                            );
                        }
                        add("lagged.body_ratio".into(), WALL_TERMS, body_ratio, nc);
                    }
                    if let Some(d) = &s.driver {
                        add("driver.accel".into(), DRIVER, vec![d.accel], 1);
                    }
                }
                if let Some(c) = &s.pseudo_control {
                    add("pseudo.control".into(), PSEUDO, c.to_f64s(), 2);
                }
                if let (true, Some(sc)) = (self.holds_scalars(), &self.scalars) {
                    for (section, values, len) in sc.restart_state() {
                        add(section, SCALARS, values, len);
                    }
                }
                let porous = self.sources.as_ref().is_some_and(|x| x.has_porous());
                if porous && crate::porous_inlet::on(&self.case) {
                    // no steps before the first iteration
                    let mut steps = s.jump_state().to_vec();
                    steps.resize(nf, 0.0);
                    add("lagged.jump".into(), KINK, steps, nf);
                }
                if self.components.as_ref().is_some_and(|c| c.has_jump()) {
                    add("lagged.jump".into(), JUMP, s.jump_state().to_vec(), nf);
                }
                if let Some(nu) = self.rheology.as_ref().and_then(|r| r.lagged()) {
                    add("lagged.nu".into(), VISCOSITY, nu.to_vec(), nf);
                }
                let readers = [self.turb.is_some() || self.rheology.is_some(), wall_driving];
                for (section, what, v, n) in self.lagged_boundaries(&s.u, &s.p, readers) {
                    add(section, what, v, n);
                }
                let forced = self.udf_momentum.is_some() || self.sources.as_ref().is_some_and(|x| x.has_force());
                if wall_driving && forced {
                    let cells = s.body_force.iter().flat_map(|b| b.cell.iter().flatten().copied());
                    add("lagged.body_cells".into(), SWEEP_FORCE, cells.collect(), 3 * nc);
                }
                if self.cht.as_ref().is_some_and(|c| c.frozen_flux.is_some()) {
                    add("frozen.iteration".into(), FROZEN, vec![self.frozen_iter as f64], 1);
                }
            }
            Engine::Transient(s) => {
                // ADR 1601 D2: all of it, so that the continued run shows the boundary values of the last step before its first
                let backflow = self
                    .catalogue
                    .as_ref()
                    .map(|c| c.backflow_of_total())
                    .unwrap_or_default();
                for (section, what, v, n) in self.lagged_boundaries(&s.u, &s.p, [true; 2]) {
                    // of total backflow the faces, from which the velocity follows
                    match backflow.iter().find(|x| section == format!("bc.{}.u", x.0)) {
                        Some((patch, mask)) => add(format!("bc.{patch}.mask"), what, mask.clone(), mask.len()),
                        None => add(section, what, v, n),
                    }
                }
                if s.settings.corrector_control.is_some() {
                    let (state, mode) = s.correctors.restart_state();
                    add("correctors.state".into(), CORRECTORS, state, 7);
                    add("correctors.mode".into(), CORRECTORS, mode, nc);
                }
            }
            _ => {}
        }
        let completed = match &self.engine {
            Engine::Steady(s) => s.history.len(),
            Engine::Transient(s) => s.history.len(),
            _ => 0,
        };
        if let Some(m) = &self.mixing {
            for (section, v, n) in m.restart_state(completed) {
                add(section.into(), MIXING, v, n);
            }
        }
        if let Some(c) = &self.components {
            for (name, v) in c.restart_state() {
                add(format!("lumped.{name}"), COMPONENTS, v, 1);
            }
        }
        out
    }

    /// The arrays of the `bc_kind` boundaries for [`lagged`](Self::lagged): section, what it is, values and length.
    fn lagged_boundaries(
        &self,
        u: &VectorField,
        p: &ScalarField,
        readers: [bool; 2],
    ) -> Vec<(String, Missing, Vec<f64>, usize)> {
        let Some(cat) = &self.catalogue else { return Vec::new() };
        let laminar = cat.restart_state(&self.geom, u, p, [false; 2]);
        let all = cat.restart_state(&self.geom, u, p, readers).into_iter();
        all.map(|(name, v, n)| {
            let what = match name.rsplit_once('.') {
                Some((_, "pb")) => SWEEP_PRESSURE,
                _ if laminar.iter().any(|l| l.0 == name) => CATALOGUE,
                _ => SWEEP_VELOCITY,
            };
            (format!("bc.{name}"), what, v, n)
        })
        .collect()
    }

    /// The patches whose pressure follows the flow with a memory, each with the length of its section `bc.<patch>.p`.
    fn outlets_with_memory(&self) -> Vec<(String, usize)> {
        let (Some(cat), Some((u, p))) = (&self.catalogue, self.flow_fields()) else {
            return Vec::new();
        };
        let all = cat.restart_state(&self.geom, u, p, [false; 2]).into_iter();
        all.filter_map(|(name, _, n)| Some((name.strip_suffix(".p")?.to_string(), n)))
            .collect()
    }

    fn flow_fields(&self) -> Option<(&VectorField, &ScalarField)> {
        match &self.engine {
            Engine::Steady(s) => Some((&s.u, &s.p)),
            Engine::Transient(s) => Some((&s.u, &s.p)),
            _ => None,
        }
    }

    /// The entry [`BOUNDARY_KINDS`] of this run's file; empty for a run without such patches.
    fn boundary_kinds(&self) -> BTreeMap<String, String> {
        let names = match (&self.catalogue, &self.engine) {
            (Some(cat), Engine::Transient(_)) => cat.patches(),
            _ => self.outlets_with_memory().into_iter().map(|x| x.0).collect(),
        };
        let kind = |n: String| (n.clone(), crate::bc_cat::kind(&self.case, &n));
        names.into_iter().map(kind).collect()
    }

    /// An error for the file of a run in time in which a patch has another `bc_kind` than here (ADR 1601 D5), and for a run with
    /// `bc_kind` patches on a mesh or in a frame that moves: such a run writes no file, so the file is of another run (amendment 3).
    /// `[mesh.sliding]` and `[mesh.overset]` take no such patches at all (ADR 0637 D5, ADR 1163 D5).
    fn check_boundary_kinds(&self, meta: &Value) -> Result<()> {
        if self.catalogue.is_some() {
            let turning = self.sources.as_ref().is_some_and(|x| x.has_varying_frame());
            let moving = [
                (self.dynmesh.is_some(), "a dynamic mesh"),
                (turning, "a motion that turns a frame"),
            ];
            if let Some((_, what)) = moving.iter().find(|m| m.0) {
                return Err(Error::Other(format!(
                    "a run with bc_kind boundaries and {what} cannot continue from a transient restart file: the file lacks the state \
                     of the motion"
                )));
            }
        }
        let (file, run) = (kinds_of(meta), self.boundary_kinds());
        let none = || "none".to_string();
        for patch in file.keys().chain(run.keys()) {
            let [f, r] = [&file, &run].map(|m| m.get(patch).cloned().unwrap_or_else(none));
            if f != r {
                return Err(Error::Other(format!(
                    "the file holds a run with bc_kind = \"{f}\" on the patch '{patch}', and the case has \"{r}\""
                )));
            }
        }
        Ok(())
    }

    /// The motion of this run whose state no restart file holds (ADR 1606); a sliding mesh has its own way (ADR 1591).
    fn motion_without_file(&self) -> Option<&'static str> {
        let turning = self.sources.as_ref().is_some_and(|x| x.has_varying_frame());
        [
            (self.dynmesh.is_some(), "a dynamic mesh"),
            (turning, "a motion that turns a frame"),
            (self.overset.is_some(), OVERSET),
        ]
        .into_iter()
        .find_map(|(has, what)| has.then_some(what))
    }

    /// Refuses the file of a run at rest, `engine` `steady` or `transient`, for a run whose mesh or frame moves (ADR 1606 D1, D3, D4). Runs with `bc_kind`
    /// patches are refused by [`check_boundary_kinds`](Self::check_boundary_kinds) before.
    fn check_continues_motion(&self, engine: &str) -> Result<()> {
        let Some(what) = self.motion_without_file() else {
            return Ok(());
        };
        let instead = if self.dynmesh.is_some() {
            "; restart.from (--restart-from) starts the motion anew from the fields of the file"
        } else {
            ""
        };
        Err(Error::Other(format!(
            "a run with {what} cannot continue from a {engine} restart file: the file lacks the state of the motion{instead}"
        )))
    }

    /// What the report says of a run on a dynamic mesh that starts at the time `time` from the file of a run at rest (ADR 1606 D2);
    /// `None` without a motion. An error for the other motions, and for a prescribed one that would jump in the first step.
    fn start_motion_at(&self, time: f64) -> Result<Option<String>> {
        let Some(m) = &self.dynmesh else {
            return self.check_continues_motion("transient").map(|()| None);
        };
        if let Some((far, share)) = m.carried_at(time) {
            if share.is_nan() || share > MOTION_AT_REST {
                return Err(Error::Other(format!(
                    "the file holds a run at rest at the time {time} s, by which the prescribed motion of the dynamic mesh has moved \
                     {far:.3e} m, all of it in the first step: start from a steady file (time 0), or write a motion that starts at \
                     {time} s"
                )));
            }
        }
        Ok(Some(format!(
            "the file holds a run at rest; the motion of the dynamic mesh starts anew at the time {time} s"
        )))
    }

    /// The outlet pressures of the steady file `c` for a run in time: patch and array, where both have the same kind on it (ADR 1601
    /// D3). Of a target mass flow only the pressure: the pair of its last update has no slope left once the run has converged.
    fn outlets_of_steady_file(&self, c: &Container, meta: &Value) -> Result<Vec<(String, Vec<f64>)>> {
        let (file, run) = (kinds_of(meta), self.boundary_kinds());
        let mut out = Vec::new();
        for (patch, n) in self.outlets_with_memory() {
            let section = format!("bc.{patch}.p");
            if c.get(&section).is_none() || !file.contains_key(&patch) || file.get(&patch) != run.get(&patch) {
                continue;
            }
            let mut v = c.get_f64s(&section)?;
            if v.is_empty() {
                continue;
            }
            if v.len() != n {
                return Err(io(format!("checkpoint: '{section}' has {} values, not {n}", v.len())));
            }
            if run[&patch] == "target_mass_flow_outlet" {
                v[1..].fill(f64::NAN);
            }
            out.push((patch, v));
        }
        Ok(out)
    }

    pub(super) fn put_lagged(&self, c: &mut Container, meta: &mut Value) {
        let kinds = self.boundary_kinds();
        if !kinds.is_empty() {
            meta[BOUNDARY_KINDS] = json!(kinds);
        }
        for l in self.lagged() {
            c.put_f64s(&l.section, &l.values);
        }
        let not_held = self.not_held();
        if !not_held.is_empty() {
            meta["not_held"] = json!(names_of(&not_held));
        }
        if self.component_diagonal() != OLD_DIAGONAL {
            meta["component_diagonal"] = json!(self.component_diagonal());
        }
        // F-1309, ADR 1409 D6: no entry means off, whatever the default of the key
        if self.independent_of_numbering() {
            meta[NUMBERING] = json!(true);
        }
    }

    /// The sections of [`lagged`](Self::lagged) in a file; an error for one of a wrong length.
    pub(super) fn read_lagged(&self, c: &Container) -> Result<LaggedOfFile> {
        let (mut found, mut missing) = (Vec::new(), Vec::new());
        for l in self.lagged() {
            if c.get(&l.section).is_none() {
                if !missing.contains(&l.what) {
                    missing.push(l.what);
                }
                continue;
            }
            let v = c.get_f64s(&l.section)?;
            if v.len() == l.len {
                found.push((l.section, v));
            } else if !v.is_empty() {
                return Err(io(format!(
                    "checkpoint: '{}' has {} values, not {}",
                    l.section,
                    v.len(),
                    l.len
                )));
            }
        }
        missing.extend(self.not_held());
        Ok(LaggedOfFile { found, missing })
    }

    /// Take what [`read_lagged`](Self::read_lagged) found; what is missing starts anew, with one warning.
    pub(super) fn set_lagged(&mut self, file: LaggedOfFile) {
        for (section, v) in file.found {
            if self.scalars.as_mut().is_some_and(|sc| sc.restore_section(&section, &v)) {
                continue;
            }
            if let (Some(name), Some(c)) = (section.strip_prefix("lumped."), &mut self.components) {
                c.restore_state(name, v[0]);
                continue;
            }
            if let (true, Some(m)) = (section.starts_with("mixing."), &mut self.mixing) {
                let (u, p, completed) = match &mut self.engine {
                    Engine::Steady(s) => (&mut s.u, &mut s.p, s.history.len()),
                    Engine::Transient(s) => (&mut s.u, &mut s.p, s.history.len()),
                    _ => continue,
                };
                m.restore_state(&self.geom, u, p, completed, &section, &v);
                continue;
            }
            match &mut self.engine {
                Engine::Steady(s) => match section.as_str() {
                    "lagged.wall_grad" => {
                        let ratio = s.lagged_state().1;
                        s.set_lagged_state(v, ratio);
                    }
                    "lagged.body_ratio" => {
                        let grad = s.lagged_state().0;
                        s.set_lagged_state(grad, v);
                    }
                    "driver.accel" => {
                        if let Some(d) = &mut s.driver {
                            d.accel = v[0];
                        }
                    }
                    "pseudo.control" => {
                        if let Some(c) = &mut s.pseudo_control {
                            c.restore_f64s([v[0], v[1]]);
                        }
                    }
                    "lagged.jump" => s.set_jump_state(v),
                    "lagged.nu" => {
                        if let Some(r) = &mut self.rheology {
                            r.set_lagged(v);
                        }
                    }
                    "frozen.iteration" => self.frozen_iter = v[0] as usize,
                    "lagged.body_cells" => {
                        s.body_force = Some(rcfd_fv::simple::BodyForce::from_cells(&self.geom, vec3s(&v)))
                    }
                    other => {
                        if let (Some(name), Some(cat)) = (other.strip_prefix("bc."), &mut self.catalogue) {
                            cat.restore_state(&self.geom, &mut s.u, name, &v);
                        }
                    }
                },
                Engine::Transient(s) => {
                    if let Some(name) = section.strip_prefix("bc.") {
                        if let Some(cat) = &mut self.catalogue {
                            cat.restore_state(&self.geom, &mut s.u, name, &v);
                        }
                        continue;
                    }
                    let (state, mode) = s.correctors.restart_state();
                    let (state, mode) = match section.as_str() {
                        "correctors.state" => (v, mode),
                        _ => (state, v),
                    };
                    s.correctors.restore_state(std::array::from_fn(|i| state[i]), mode);
                }
                _ => {}
            }
        }
        self.show_boundary_pressure();
        if !file.missing.is_empty() {
            self.landing_warnings.push(json!({
                "kind": "restart_state_missing",
                "missing": names_of(&file.missing),
                "message": format!(
                    "the restart file does not hold {}: the run differs from one that was not stopped{}",
                    in_words(&file.missing),
                    hint(&file.missing)
                ),
            }));
        }
    }

    /// The boundary pressures of the restored state, which the next iteration would set only once it runs (ADR 1553 D1).
    fn show_boundary_pressure(&mut self) {
        let reads_p = self.turb.as_ref().is_some_and(|t| t.model.needs_wall_driving());
        let p = match &mut self.engine {
            Engine::Steady(s) => {
                if let Some(cat) = &self.catalogue {
                    cat.show_restored(&self.geom, &mut s.u, &mut s.p, &s.phi, reads_p);
                }
                &mut s.p
            }
            Engine::Transient(s) => {
                if let Some(cat) = &self.catalogue {
                    cat.show_restored(&self.geom, &mut s.u, &mut s.p, &s.phi, true);
                }
                &mut s.p
            }
            _ => return,
        };
        for (patch, pk) in self.components.iter().flat_map(|c| c.held_pressures()) {
            let _ = p.set_bc(&self.geom, &patch, Box::new(FixedValue::scalar(pk)));
        }
    }

    /// The state of the turbulence model for a restart file (ADR 1383 D4), or why this run writes none. For runs with a model.
    fn turbulence_state(&self, t: &crate::turb::TurbState) -> Result<rcfd_turb::RestartState> {
        let refused = |why: String| Err(Error::Other(format!("no restart file for this run: {why}")));
        let Some(state) = t.model.restart_state() else {
            return refused(format!(
                "the state of the turbulence model {} is not part of one (k_epsilon, k_omega_sst and k_omega_wilcox are)",
                t.model.key()
            ));
        };
        let scalars = if matches!(self.engine, Engine::Steady(_)) {
            "scalars or species (restart.hold_scalars = true puts it in the file)"
        } else {
            "scalars or species"
        };
        let more: &[(bool, &str)] = &[
            (
                self.energy.as_ref().is_some_and(|e| e.turbulent.is_none()),
                "the energy equation",
            ),
            (self.chem.is_some(), "chemistry"),
            (self.scalars.is_some() && !self.holds_scalars(), scalars),
            (self.cht.is_some(), "conjugate heat transfer"),
            (self.radiation.is_some(), "radiation"),
            (self.electric.is_some(), "an electric potential"),
            (self.phase.is_some(), "phase change"),
            (self.two_way.is_some(), "two-way particle coupling"),
            (self.mixing.is_some(), "a mixing plane"),
            (self.adapt.is_some(), "an adapting mesh"),
            (self.dynmesh.is_some(), "a dynamic mesh"),
        ];
        if let Some((_, what)) = more.iter().find(|m| m.0) {
            return refused(format!("it would lack the state of {what}"));
        }
        if let Some(why) = self.sliding_refusal() {
            return refused(why.into());
        }
        match &self.engine {
            Engine::Steady(_) => Ok(state),
            Engine::Transient(_) if self.transient_flow_restartable() => Ok(state),
            Engine::Transient(_) => refused(
                "a transient one holds no energy, scalars, statistics, rheology, user functions, particles, \
                 fractional step or overset mesh, nor a motion that turns a frame"
                    .into(),
            ),
            _ => refused("it is written by simple, simplec, piso and pimple only".into()),
        }
    }

    /// Whether [`save_restart`](Self::save_restart) works for this run: steady SIMPLE/SIMPLEC without
    /// a turbulence model (as [`supports_checkpoint`](Self::supports_checkpoint)), or a transient
    /// laminar constant-density PISO/PIMPLE run without energy, scalars, statistics, rheology,
    /// user functions or conjugate heat transfer, also on a sliding mesh that turns at a constant
    /// speed (ADR 1591); and the same runs with a
    /// two-equation turbulence model (ADR 1383 D4).
    pub fn supports_restart(&self) -> bool {
        match &self.turb {
            Some(t) => self.turbulence_state(t).is_ok(),
            None => self.supports_checkpoint() || (self.transient_restartable() && self.restart_refusal().is_none()),
        }
    }

    /// Write a restart file (see the module documentation). Errors when the run is not supported.
    pub fn save_restart(&self, path: &Path) -> Result<()> {
        let mut c = Container::new();
        let hash = self.mesh_hash_hex();
        let turbulence = self.turb.as_ref().map(|t| self.turbulence_state(t)).transpose()?;
        if let Some((why, _)) = self.restart_refusal() {
            return Err(Error::Other(format!("no restart file for this run: {why}")));
        }
        let mut meta;
        match &self.engine {
            Engine::Steady(s) => {
                let st = s.snapshot();
                meta = json!({
                    "kind": KIND, "version": 1, "engine": "steady",
                    "iteration": st.iteration, "mesh_hash": hash,
                    "n_cells": st.p.len(), "n_faces": st.phi.len(),
                    "energy": self.energy.is_some(),
                });
                if turbulence.is_some() {
                    // the wall pressure of the next iteration takes these from the last one (ADR 1383, probe)
                    let (wall_grad, body_ratio) = s.lagged_state();
                    c.put_f64s("lagged.wall_grad", &wall_grad);
                    c.put_f64s("lagged.body_ratio", &body_ratio);
                    if let Some(d) = &s.driver {
                        c.put_f64s("driver.accel", &[d.accel]);
                    }
                }
                c.put_f64s("u", &st.u.iter().flatten().copied().collect::<Vec<_>>());
                c.put_f64s("p", &st.p);
                c.put_f64s("phi", &st.phi);
                if let Some(en) = &self.energy {
                    c.put_f64s("T", &en.solver.t.values);
                }
            }
            Engine::Transient(s) if self.transient_flow_restartable() => {
                let st = s.snapshot();
                meta = json!({
                    "kind": KIND, "version": 1, "engine": "transient",
                    "iteration": st.step_no, "step_no": st.step_no, "mesh_hash": hash,
                    "n_cells": st.p.len(), "n_faces": st.phi.len(), "energy": false,
                    "has_last": st.last.is_some(),
                    "last_step": st.last.map(|l| l.step), "last_p_iters": st.last.map(|l| l.p_iters),
                });
                c.put_f64s("u", &st.u.iter().flatten().copied().collect::<Vec<_>>());
                c.put_f64s("p", &st.p);
                c.put_f64s("phi", &st.phi);
                c.put_f64s("time", &[st.time]);
                for k in 0..3 {
                    put_hist(&mut c, &format!("hu{k}"), &st.hist_u[k]);
                }
                put_hist(&mut c, "hphi", &st.phi_hist);
                if let Some(l) = st.last {
                    c.put_f64s("last", &[l.time, l.dt, l.courant, l.continuity, l.res_u, l.res_p]);
                }
                if let Some(t) = &self.timectl {
                    c.put_f64s("stepctl", &t.ctl.to_f64s());
                }
                // ADR 1388 D4: only with solver.outer_tolerance and a window; pairs of step number and change
                let firsts = s.outer_scale_history();
                if !firsts.is_empty() {
                    let flat: Vec<f64> = firsts.iter().flat_map(|&(n, d)| [n as f64, d]).collect();
                    c.put_f64s("outer_firsts", &flat);
                }
            }
            _ => {
                if let Some(what) = self.motion_without_file() {
                    return Err(Error::Other(format!(
                        "no restart file for this run: it would lack the state of {what}"
                    )));
                }
                return Err(Error::Other(
                    "restart files are available for steady SIMPLE/SIMPLEC runs without a turbulence model and for \
                     transient laminar constant-density PISO/PIMPLE runs without energy, scalars, statistics, \
                     rheology or user functions"
                        .into(),
                ));
            }
        }
        if let (Some(state), Some(t)) = (turbulence, &self.turb) {
            meta["kind"] = json!(KIND_TURBULENT);
            meta["version"] = json!(VERSION_TURBULENT);
            meta["turbulence"] = json!(t.model.key());
            for (name, v) in &state {
                c.put_f64s(&format!("turb.{name}"), v);
            }
            c.put_f64s("turb.change", &[t.change]);
        }
        self.put_sliding(&mut c, &mut meta)?;
        self.put_lagged(&mut c, &mut meta);
        c.put("meta", meta.to_string().into_bytes());
        c.put("mesh", mesh_to_bytes(&self.geom.mesh));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        c.write_file(path)
    }

    /// Restore a restart file written by [`save_restart`](Self::save_restart) (or a v1 checkpoint)
    /// of the same engine into this freshly built simulation on the same mesh; the run continues
    /// exactly where the file left off. A mesh whose points differ by rounding only, as between two systems, is the same mesh,
    /// with a warning (F-1353, ADR 1431 D1).
    pub fn load_restart(&mut self, path: &Path) -> Result<()> {
        let c = Container::read_file(path)?;
        let meta = meta_of(&c)?;
        let turbulent = self.check_turbulence(&meta)?;
        if self.meets_sliding(&meta) {
            return self.load_sliding(&c, &meta).map(|_| ());
        }
        if self.motion_without_file().is_some() {
            if meta["engine"] == "transient" {
                self.check_boundary_kinds(&meta)?;
            }
            self.check_continues_motion(meta["engine"].as_str().unwrap_or("steady"))?;
        }
        self.load_same_mesh(path, &c, &meta, turbulent)
    }

    /// [`load_restart`](Self::load_restart) for a file that is not of a sliding run, whatever moves in this one.
    fn load_same_mesh(&mut self, path: &Path, c: &Container, meta: &Value, turbulent: bool) -> Result<()> {
        if turbulent {
            return self.load_turbulent(c, meta);
        }
        match meta["engine"].as_str().unwrap_or("steady") {
            "steady" => self.load_checkpoint(path),
            "transient" => {
                let rounding = self.check_mesh_of_file(c, meta)?;
                if !self.transient_restartable() {
                    return Err(Error::Other(
                        "this simulation cannot be restored from a transient restart file".into(),
                    ));
                }
                self.check_boundary_kinds(meta)?;
                let st = Self::transient_state(c, meta)?;
                let lagged = self.read_lagged(c)?;
                let Engine::Transient(s) = &mut self.engine else {
                    unreachable!("checked by transient_restartable")
                };
                s.restore(&st)?;
                if c.get("outer_firsts").is_some() {
                    let flat = c.get_f64s("outer_firsts")?;
                    s.set_outer_scale_history(flat.chunks_exact(2).map(|e| (e[0] as usize, e[1])).collect());
                }
                if let Some(t) = &mut self.timectl {
                    if c.get("stepctl").is_some() {
                        t.ctl.restore_f64s(&c.get_f64s("stepctl")?).map_err(Error::Other)?;
                    }
                }
                self.set_lagged(lagged);
                self.note_rounding(rounding);
                self.reset_run_state();
                Ok(())
            }
            other => Err(io(format!("unknown checkpoint engine '{other}'"))),
        }
    }

    /// Whether the file has a turbulence state; an error unless the file and the case agree about the model.
    fn check_turbulence(&self, meta: &Value) -> Result<bool> {
        let of_case = self.turb.as_ref().map(|t| t.model.key());
        match (turbulence_of(meta), of_case) {
            (None, None) => Ok(false),
            (Some(_), None) => check_laminar(meta).map(|()| false),
            (None, Some(m)) => Err(Error::Other(format!(
                "the file holds no turbulence state and the case uses the turbulence model {m}: a run with a model starts from a \
                 file of the same model only"
            ))),
            (Some(f), Some(m)) if f != m => Err(Error::Other(format!(
                "the file holds the state of the turbulence model {f} and the case uses {m}"
            ))),
            _ => Ok(true),
        }
    }

    /// The exact restart of a run with a turbulence model (ADR 1383 D3); an error leaves the simulation as it was.
    fn load_turbulent(&mut self, c: &Container, meta: &Value) -> Result<()> {
        let rounding = self.check_mesh_of_file(c, meta)?;
        if meta["engine"] == "transient" && matches!(self.engine, Engine::Transient(_)) {
            self.check_boundary_kinds(meta)?;
        }
        self.check_means_window(meta)?;
        let lagged = self.read_lagged(c)?;
        // F-1796, ADR 1852: the temperature does not act on the flow, so a file of the flow alone starts a run that has it
        let temperature = match (meta["energy"].as_bool().unwrap_or(false), &self.energy) {
            (true, None) => return Err(io("checkpoint and case disagree about the energy equation")),
            (true, Some(en)) => {
                let t = c.get_f64s("T")?;
                if t.len() != en.solver.t.values.len() {
                    return Err(io("checkpoint temperature size does not match the mesh"));
                }
                Some(t)
            }
            (false, _) => None,
        };
        let Some(t) = &mut self.turb else {
            return Err(io("the case has no turbulence model"));
        };
        let (state, change) = turbulence_sections(c)?;
        let file_engine = meta["engine"].as_str().unwrap_or("steady");
        let (nc, nb) = (self.geom.n_cells(), self.geom.mesh.n_faces() - self.geom.n_internal);
        let sized = |name: &str, len: usize, empty: bool| -> Result<Vec<f64>> {
            let v = c.get_f64s(name)?;
            if v.len() == len || (empty && v.is_empty()) {
                Ok(v)
            } else {
                Err(io(format!("checkpoint: '{name}' has {} values, not {len}", v.len())))
            }
        };
        match (&mut self.engine, file_engine) {
            (Engine::Steady(s), "steady") => {
                let st = rcfd_fv::simple::SimpleState {
                    iteration: meta["iteration"].as_u64().unwrap_or(0) as usize,
                    u: vec3s(&sized("u", 3 * nc, false)?),
                    p: c.get_f64s("p")?,
                    phi: c.get_f64s("phi")?,
                };
                let lagged = (
                    sized("lagged.wall_grad", nb, true)?,
                    sized("lagged.body_ratio", nc, true)?,
                );
                let accel = match (&s.driver, c.get("driver.accel")) {
                    (Some(_), Some(_)) => sized("driver.accel", 1, false)?.first().copied(),
                    _ => None,
                };
                let before = s.snapshot();
                s.restore(&st)?;
                if let Err(e) = t.model.restore_state(&state) {
                    s.restore(&before)?;
                    return Err(io(format!("checkpoint: {e}")));
                }
                s.set_lagged_state(lagged.0, lagged.1);
                if let (Some(d), Some(a)) = (&mut s.driver, accel) {
                    d.accel = a;
                }
                s.nu_face = Some(t.nu_face());
            }
            (Engine::Transient(s), "transient") => {
                sized("u", 3 * nc, false)?;
                let st = Self::transient_state(c, meta)?;
                let stepctl = c.get("stepctl").map(|_| c.get_f64s("stepctl")).transpose()?;
                let before = s.snapshot();
                s.restore(&st)?;
                if let Err(e) = t.model.restore_state(&state) {
                    s.restore(&before)?;
                    return Err(io(format!("checkpoint: {e}")));
                }
                if let (Some(tc), Some(v)) = (&mut self.timectl, stepctl) {
                    tc.ctl.restore_f64s(&v).map_err(Error::Other)?;
                }
                s.nu_face = Some(t.nu_face());
            }
            (Engine::Transient(_), "steady") => {
                return Err(Error::Other(format!(
                    "the file is of a steady run and the case is not; {START_IN_TIME}"
                )))
            }
            _ => {
                return Err(Error::Other(format!(
                    "the file is of a {file_engine} run and the case is not"
                )))
            }
        }
        t.change = change;
        if let (Some(en), Some(t)) = (&mut self.energy, temperature) {
            en.solver.t.values = t;
        }
        self.refresh_turbulent_heat();
        self.set_lagged(lagged);
        self.note_rounding(rounding);
        self.reset_run_state();
        Ok(())
    }

    /// F-1622, ADR 1703 D5: the sums of `[iteration_means]` are not in a file, so a window that began before it is refused.
    pub(super) fn check_means_window(&self, meta: &Value) -> Result<()> {
        let at = meta["iteration"].as_u64().unwrap_or(0) as usize;
        match self.means.as_ref().and_then(|m| m.restart_refusal(at)) {
            Some(why) => Err(Error::Other(why)),
            None => Ok(()),
        }
    }

    fn reset_run_state(&mut self) {
        self.done = false;
        self.converged = false;
        self.last = None;
        self.stop_reason = None;
        self.time_snap = None;
    }

    fn transient_state(c: &Container, meta: &Value) -> Result<PimpleState> {
        let last = if meta["has_last"].as_bool().unwrap_or(false) {
            let l = c.get_f64s("last")?;
            if l.len() != 6 {
                return Err(io("checkpoint: bad last-step record"));
            }
            Some(StepInfo {
                step: meta["last_step"].as_u64().unwrap_or(0) as usize,
                time: l[0],
                dt: l[1],
                courant: l[2],
                continuity: l[3],
                res_u: l[4],
                res_p: l[5],
                p_iters: meta["last_p_iters"].as_u64().unwrap_or(0) as usize,
            })
        } else {
            None
        };
        let time = c.get_f64s("time")?;
        Ok(PimpleState {
            u: vec3s(&c.get_f64s("u")?),
            p: c.get_f64s("p")?,
            phi: c.get_f64s("phi")?,
            time: *time.first().ok_or_else(|| io("checkpoint: no time"))?,
            step_no: meta["step_no"].as_u64().unwrap_or(0) as usize,
            hist_u: [get_hist(c, "hu0")?, get_hist(c, "hu1")?, get_hist(c, "hu2")?],
            phi_hist: get_hist(c, "hphi")?,
            last,
        })
    }

    /// Start this freshly built simulation from the solution in a restart file (ADR 0031 D3).
    ///
    /// * Same mesh, also when its points differ by rounding (another system; ADR 1431 D1, reported as `mesh_rounding` and in a
    ///   warning): the state is restored exactly (same engine), or, for a steady file into a
    ///   transient run, the velocity, pressure and flux initialise the run at time 0 with a fresh
    ///   history.
    /// * Different mesh: velocity, pressure (and temperature when both runs solve the energy
    ///   equation) are transferred with `method`; the face flux is rebuilt from the velocity; a
    ///   transient file keeps its time, history is fresh. The source mesh is the one embedded in
    ///   the file, else the mesh of `source_case`. `conservative_overlap` on a mesh pair that is not
    ///   made of box cells falls back to `conservative` (reported).
    ///
    /// A run in time that starts from a steady file on the same mesh takes the outlet pressure of the file where both have the same
    /// `bc_kind` with such a memory on a patch (`vent`, `total_pressure_inlet`, `radial_equilibrium_outlet`,
    /// `target_mass_flow_outlet`; ADR 1601 D3); the report names these patches in `boundary_pressure`.
    ///
    /// The transient file of a run at rest starts a run on a dynamic mesh with its fields, old levels and time; the motion starts anew,
    /// which the report says in `motion` (`initialised`, never `exact`), and a prescribed motion that has left its place at time 0
    /// by then is an error. A frame of changing speed takes no transient file and an overset run no file at all (ADR 1606).
    ///
    /// Returns a report (`restart`: `exact`, `initialised` or `transferred`, and details). It has the field
    /// `component_diagonal` when the file's state was computed with another `solver.component_diagonal` than this run's
    /// (`file` and `run`, with a `note` when the file has no entry; ADR 1386 D4), and in the same way
    /// `independent_of_numbering`, without a note, when one of the two has
    /// [`set_independent_of_numbering`](Self::set_independent_of_numbering) on and the other has not (ADR 1409 D6).
    pub fn restart_from(&mut self, path: &Path, method: RemapMethod, source_case: Option<&Case>) -> Result<Value> {
        let c = Container::read_file(path)?;
        let meta = meta_of(&c)?;
        let file_engine = meta["engine"].as_str().unwrap_or("steady").to_string();
        let turbulent = self.check_turbulence(&meta)?;
        // F-1452, ADR 1591 D6: an exact continuation or nothing
        if matches!(self.engine, Engine::Transient(_)) && self.meets_sliding(&meta) {
            let rounding = self.load_sliding(&c, &meta)?;
            let mut report = json!({"restart": "exact", "engine": "transient", "cells": self.geom.n_cells()});
            if let Some(d) = rounding {
                report["mesh_rounding"] = json!(d);
            }
            self.note_settings(&meta, &mut report);
            return Ok(report);
        }
        if self.overset.is_some() {
            return Err(Error::Other(format!(
                "a run with {OVERSET} does not start from a restart file: the file lacks the state of the motion"
            )));
        }
        let (same_mesh, rounding) = match self.mesh_of_file(&c, &meta) {
            MeshOfFile::Same => (true, None),
            MeshOfFile::Rounding(d) => (true, Some(d)),
            MeshOfFile::Other => (false, None),
        };
        if turbulent && !same_mesh {
            return Err(Error::Other(
                "the file was written on another mesh, and the state of a turbulence model is not transferred between meshes"
                    .into(),
            ));
        }
        let target_transient = matches!(self.engine, Engine::Transient(_));
        let target_steady = matches!(self.engine, Engine::Steady(_));
        if !target_transient && !target_steady {
            return Err(Error::Other(
                "restart is available for SIMPLE/SIMPLEC and PISO/PIMPLE runs only".into(),
            ));
        }
        if file_engine == "transient" && target_steady {
            return Err(Error::Other(
                "a transient restart file cannot start a steady run (use a steady file)".into(),
            ));
        }
        let mut motion = None;
        if file_engine == "transient" {
            if same_mesh {
                self.check_boundary_kinds(&meta)?;
            }
            motion = self.start_motion_at(c.get_f64s("time")?.first().copied().unwrap_or(0.0))?;
        }
        if same_mesh && file_engine == target_kind(target_transient) {
            let mut missing = names_of(&self.read_lagged(&c)?.missing);
            self.load_same_mesh(path, &c, &meta, turbulent)?;
            if self.energy.is_some() && !meta["energy"].as_bool().unwrap_or(false) {
                // only a turbulent run comes here without an error (F-1796, ADR 1852)
                missing.push(TEMPERATURE.0);
                self.landing_warnings.push(json!({
                    "kind": "restart_state_missing",
                    "missing": [TEMPERATURE.0],
                    "message": format!("the restart file does not hold {}", in_words(&[TEMPERATURE])),
                }));
            }
            let mut report = json!({"restart": "exact", "engine": file_engine, "cells": self.geom.n_cells()});
            if let (Some(says), Engine::Transient(s)) = (motion, &self.engine) {
                report = json!({
                    "restart": "initialised", "from": file_engine, "cells": self.geom.n_cells(), "time": s.time, "motion": says,
                });
            }
            if !missing.is_empty() {
                report["missing"] = json!(missing);
            }
            if let Some(d) = rounding {
                report["mesh_rounding"] = json!(d);
            }
            self.note_settings(&meta, &mut report);
            return Ok(report);
        }
        // fields of the file
        let u_src = vec3s(&c.get_f64s("u")?);
        let p_src = c.get_f64s("p")?;
        let t_src = (meta["energy"].as_bool().unwrap_or(false) && self.energy.is_some())
            .then(|| c.get_f64s("T"))
            .transpose()?;
        let mut scalars = self.scalars_of_file(&c)?;
        let time_in = if file_engine == "transient" {
            c.get_f64s("time")?.first().copied().unwrap_or(0.0)
        } else {
            0.0
        };
        let (u, p, t, phi, report) = if same_mesh {
            (
                u_src,
                p_src,
                t_src,
                Some(c.get_f64s("phi")?),
                json!({"restart": "initialised", "from": file_engine, "cells": self.geom.n_cells()}),
            )
        } else {
            let src_mesh: Mesh = match c.get("mesh") {
                Some(b) => mesh_from_bytes(b)?,
                None => {
                    let sc = source_case.ok_or_else(|| {
                        io("the restart file was written for a different mesh and contains no mesh; give the source case (restart.source_case / --source-case)")
                    })?;
                    crate::sim::build_mesh(sc).map_err(|d| {
                        Error::Mesh(format!(
                            "source case mesh: {}",
                            d.iter().map(|x| x.message.clone()).collect::<Vec<_>>().join("; ")
                        ))
                    })?
                }
            };
            if meta["mesh_hash"].as_str() != Some(format!("{:016x}", src_mesh.content_hash()).as_str()) {
                return Err(io(
                    "the restart file was not written for the mesh of the source case (or its embedded mesh is damaged)",
                ));
            }
            if u_src.len() != src_mesh.n_cells() || p_src.len() != src_mesh.n_cells() {
                return Err(io("restart file fields do not match its mesh"));
            }
            let mut used = method;
            let mut note = Value::Null;
            let remap = match Remapper::new(&src_mesh, &self.geom.mesh, used) {
                Ok(r) => r,
                Err(e) if used == RemapMethod::ConservativeOverlap => {
                    note = json!(format!("conservative_overlap unavailable ({e}); used conservative"));
                    used = RemapMethod::Conservative;
                    Remapper::new(&src_mesh, &self.geom.mesh, used)?
                }
                Err(e) => return Err(e),
            };
            let u = remap.vector(&u_src)?;
            let p = remap.scalar(&p_src)?;
            let t = t_src.as_ref().map(|t| remap.scalar(t)).transpose()?;
            for (section, v) in &mut scalars {
                check_length(section, v, src_mesh.n_cells())?;
                *v = remap.scalar(v)?;
            }
            (
                u,
                p,
                t,
                None,
                json!({
                    "restart": "transferred", "from": file_engine, "method": used.name(),
                    "fallback": note, "source_cells": src_mesh.n_cells(),
                    "target_cells": self.geom.n_cells(), "min_coverage": remap.min_coverage(),
                }),
            )
        };
        let mut report = report;
        if let Some(says) = motion {
            report["motion"] = json!(says);
        }
        if same_mesh {
            for (section, v) in &scalars {
                check_length(section, v, self.geom.n_cells())?;
            }
        }
        let outlets = if same_mesh && target_transient {
            self.outlets_of_steady_file(&c, &meta)?
        } else {
            Vec::new()
        };
        if let (true, Some(t)) = (turbulent, &mut self.turb) {
            // a steady file starts a transient run: the fields and the wall state, without old levels
            let (state, change) = turbulence_sections(&c)?;
            t.model.restore_state(&state).map_err(Error::Other)?;
            t.change = change;
        }
        match &mut self.engine {
            Engine::Steady(s) => {
                match phi {
                    Some(phi) => {
                        let st = rcfd_fv::simple::SimpleState {
                            iteration: 0,
                            u,
                            p,
                            phi,
                        };
                        s.restore(&st)?;
                    }
                    None => s.set_fields(u, p)?,
                }
                report["max_flux_imbalance"] = json!(flux_imbalance(&self.geom, &s.phi));
            }
            Engine::Transient(s) => {
                s.reinitialise(u, p, phi, time_in)?;
                if let (false, Some(cat)) = (outlets.is_empty(), &mut self.catalogue) {
                    for (patch, v) in &outlets {
                        cat.restore_state(&self.geom, &mut s.u, &format!("{patch}.p"), v);
                    }
                    cat.show_restored(&self.geom, &mut s.u, &mut s.p, &s.phi, true);
                    let patches: Vec<&String> = outlets.iter().map(|x| &x.0).collect();
                    report[BOUNDARY_PRESSURE] = json!(patches);
                }
                report["max_flux_imbalance"] = json!(flux_imbalance(&self.geom, &s.phi));
                report["time"] = json!(time_in);
            }
            _ => unreachable!("checked above"),
        }
        // F-1620, ADR 1701 D2: what the run solves for and the file lacks
        let anew: Vec<Missing> = [
            (self.energy.is_some() && t.is_none(), TEMPERATURE),
            (self.lacks_scalars(&scalars), SCALARS),
        ]
        .into_iter()
        .filter_map(|(is, what)| is.then_some(what))
        .collect();
        if !anew.is_empty() {
            report["missing"] = json!(names_of(&anew));
            self.landing_warnings.push(json!({
                "kind": "restart_state_missing",
                "missing": names_of(&anew),
                "message": format!("the restart file does not hold {}{}", in_words(&anew), hint(&anew)),
            }));
        }
        if let (Some(en), Some(t)) = (&mut self.energy, t) {
            // ADR 1701 D1: the first step in time reads the old level from here
            en.solver.history = History::new(t.clone());
            en.solver.t.values = t;
        }
        if let Some(d) = rounding {
            report["mesh_rounding"] = json!(d);
        }
        if let Some(sc) = &mut self.scalars {
            for (section, v) in &scalars {
                sc.restore_section(section, v);
            }
        }
        self.note_rounding(rounding);
        self.reset_run_state();
        self.note_settings(&meta, &mut report);
        Ok(report)
    }

    /// The cell values of this run's scalars and species in a file, by section, with `restart.hold_scalars` (ADR 1854 D6).
    fn scalars_of_file(&self, c: &Container) -> Result<Vec<(String, Vec<f64>)>> {
        let (true, Some(sc)) = (crate::restart::holds_scalars(&self.case), &self.scalars) else {
            return Ok(Vec::new());
        };
        let own = sc.restart_state().into_iter().map(|x| x.0);
        own.filter(|n| n.starts_with(crate::scalars::SECTION) && c.get(n).is_some())
            .map(|n| c.get_f64s(&n).map(|v| (n, v)))
            .collect()
    }

    /// Whether one of this run's scalars is not among `found`.
    fn lacks_scalars(&self, found: &[(String, Vec<f64>)]) -> bool {
        let own = self.scalars.iter().flat_map(|sc| sc.restart_state());
        own.filter(|x| x.0.starts_with(crate::scalars::SECTION))
            .any(|x| found.iter().all(|f| f.0 != x.0))
    }

    /// `solver.component_diagonal` of this run.
    pub(super) fn component_diagonal(&self) -> String {
        super::get_s(&self.case, "solver.component_diagonal")
    }

    /// The fields of [`restart_from`](Self::restart_from)'s report for the settings in which the file and this run differ.
    fn note_settings(&self, meta: &Value, report: &mut Value) {
        let (file, run) = (meta["component_diagonal"].as_str(), self.component_diagonal());
        if file.unwrap_or(OLD_DIAGONAL) != run {
            report["component_diagonal"] = json!({"file": file, "run": run});
            if file.is_none() {
                report["component_diagonal"]["note"] = json!(NO_DIAGONAL);
            }
        }
        let (file, run) = (
            meta[NUMBERING].as_bool().unwrap_or(false),
            self.independent_of_numbering(),
        );
        if file != run {
            report[NUMBERING] = json!({"file": file, "run": run});
        }
    }
}

fn check_length(section: &str, v: &[f64], n: usize) -> Result<()> {
    if v.len() == n {
        return Ok(());
    }
    Err(io(format!("checkpoint: '{section}' has {} values, not {n}", v.len())))
}

/// The arrays of the turbulence model in a file (without the prefix `turb.`), and the last change of its eddy viscosity.
fn turbulence_sections(c: &Container) -> Result<(rcfd_turb::RestartState, f64)> {
    let names = c.names();
    let state = (names.iter().filter_map(|n| n.strip_prefix("turb.")))
        .filter(|n| *n != "change")
        .map(|n| Ok((n.to_string(), c.get_f64s(&format!("turb.{n}"))?)))
        .collect::<Result<_>>()?;
    let change = c.get_f64s("turb.change")?;
    let change = change.first().ok_or_else(|| io("checkpoint: 'turb.change' is empty"))?;
    Ok((state, *change))
}

/// The entry [`BOUNDARY_KINDS`] of a file; empty for one without it.
fn kinds_of(meta: &Value) -> BTreeMap<String, String> {
    let entry = meta[BOUNDARY_KINDS].as_object().into_iter().flatten();
    entry
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
        .collect()
}

fn target_kind(transient: bool) -> &'static str {
    if transient {
        "transient"
    } else {
        "steady"
    }
}

/// Largest cell flux imbalance divided by the largest face area.
fn flux_imbalance(geom: &rcfd_fv::FvGeometry, phi: &[f64]) -> f64 {
    let div = divergence(geom, phi);
    let amax = geom
        .mesh
        .face_area_vectors()
        .iter()
        .map(|s| rcfd_core::vec3::norm(*s))
        .fold(0.0, f64::max)
        .max(1e-300);
    div.iter().fold(0.0f64, |a, &b| a.max(b.abs())) / amax
}
