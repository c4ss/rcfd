//! The restart file of a steady run with an ideal gas (F-1843, ADR 1899), and why a run writes no file at all. The file is the
//! container of the other runs under a kind of its own: an rcfd that does not know the gas would drop its state in silence.

use super::{io, Simulation};
use crate::case::Case;
use crate::sim::{get_s, has_mesh_adapt, Engine};
use rcfd_core::{Error, Result};
use rcfd_io::container::Container;
use serde_json::{json, Value};

const KIND: &str = "rcfd-gas-checkpoint";
const VERSION: u64 = 1;
/// The entry of `meta` with the settings of `[fluid]`.
const FLUID: &str = "fluid";
/// The density, the thermodynamic pressure and the kept mass of the file follow from these.
const DATA_OF_STATE: [&str; 3] = ["gas_constant", "gamma", "reference_pressure"];
/// Acts on the start of a run only.
const START_ONLY: &str = "hydrostatic_init";
const MODEL: &str = "turb.";

/// Is the file with this `meta` of a run with a gas?
pub(super) fn is_of_gas(meta: &Value) -> bool {
    meta["kind"] == KIND
}

/// The error for a case without such a gas.
pub(super) fn not_of_gas() -> Error {
    io("the file holds a run with fluid.density = \"ideal_gas\": only a case with this gas can start from it")
}

pub(super) fn check_version(meta: &Value) -> Result<()> {
    if meta["version"] == VERSION {
        return Ok(());
    }
    Err(io(format!(
        "the {KIND} file has version {}, this rcfd reads version {VERSION}",
        meta["version"]
    )))
}

fn is(key: &str, case: &Case) -> String {
    format!("{key} = \"{}\"", get_s(case, key))
}

impl Simulation {
    /// Why a run with a gas writes no file and continues from none; `None` for one that does, and for a run without a gas.
    fn gas_refusal(&self) -> Option<String> {
        let Engine::VarDensity(v) = &self.engine else {
            return None;
        };
        let (case, s) = (&self.case, &v.solver.settings);
        let gas = is("fluid.density", case);
        if s.real.is_some() {
            return Some(format!("{gas}: a restart file holds the state of an ideal gas only"));
        }
        if s.transient.is_some() {
            let alg = is("solver.algorithm", case);
            return Some(format!(
                "{alg} with {gas}: a restart file holds no run in time with a gas"
            ));
        }
        self.other_state()
            .map(|what| format!("{what} with {gas}: a restart file does not hold its state"))
    }

    /// The first setting of this run whose state no turbulent, transient or gas file holds.
    fn other_state(&self) -> Option<String> {
        let case = &self.case;
        let on = |key: &str| format!("{key} = true");
        let all: [(bool, String); 11] = [
            (self.energy.is_some(), on("energy.enabled")),
            (
                self.scalars.is_some(),
                "a scalar or species ([scalars], [species])".into(),
            ),
            (self.chem.is_some(), is("chemistry.model", case)),
            (
                self.cht.is_some(),
                "heat in solids or a prescribed flow ([solids])".into(),
            ),
            (self.radiation.is_some(), is("radiation.model", case)),
            (self.electric.is_some(), on("electric.enabled")),
            (self.phase.is_some(), on("phase_change.enabled")),
            (self.two_way.is_some(), on("particles.two_way")),
            (self.mixing.is_some(), on("mixing_plane.enabled")),
            (self.adapt.is_some() || has_mesh_adapt(case), "[mesh.adapt]".into()),
            (self.dynmesh.is_some(), on("dynamic_mesh.enabled")),
        ];
        all.into_iter().find_map(|(has, what)| has.then_some(what))
    }

    /// Whether this run writes a file of a gas.
    pub(super) fn gas_restartable(&self) -> bool {
        matches!(self.engine, Engine::VarDensity(_)) && self.gas_refusal().is_none()
    }

    /// The setting for which this run writes no restart file, in words; for a run that writes one, nothing of use.
    pub fn no_restart_because(&self) -> String {
        if let Some((why, _)) = self.restart_refusal() {
            return why;
        }
        if let Some(why) = self.gas_refusal() {
            return why;
        }
        let case = &self.case;
        let alg = is("solver.algorithm", case);
        let transient = match &self.engine {
            Engine::Vof(_) => return "multiphase.enabled = true: a restart file does not hold two fluids".into(),
            Engine::Steady(_) => false,
            Engine::Transient(_) => true,
            _ => return format!("{alg}: a restart file does not hold the state of this solver"),
        };
        if let Some(t) = self.turb.as_ref().filter(|t| t.model.restart_state().is_none()) {
            return format!(
                "turbulence.model = \"{}\": a restart file does not hold the state of this model",
                t.model.key()
            );
        }
        let beside = if transient {
            format!("in a run in time ({alg})")
        } else {
            format!("with {}", is("turbulence.model", case))
        };
        let time_only = || {
            let all = [
                (
                    get_s(case, "solver.time_advance") == "fractional_step",
                    is("solver.time_advance", case),
                ),
                (self.stats.is_some(), "statistics.enabled = true".into()),
                (self.rheology.is_some(), is("rheology.model", case)),
                (!self.udfs.is_empty(), "a user function ([udf])".into()),
                (self.particles.is_some(), "particles.enabled = true".into()),
            ];
            all.into_iter().find_map(|(has, what)| has.then_some(what))
        };
        let what = self
            .other_state()
            .or_else(|| transient.then(time_only).flatten())
            .or_else(|| self.motion_without_file().map(String::from));
        match what {
            Some(what) => format!("{what} {beside}: a restart file does not hold its state"),
            None => format!("a restart file does not hold the state of this run {beside}"),
        }
    }

    /// The sections and `meta` of the file of this run.
    pub(super) fn put_gas(&self, c: &mut Container) -> Result<Value> {
        let refused = |why: String| Error::Other(format!("no restart file for this run: {why}"));
        if let Some(why) = self.gas_refusal() {
            return Err(refused(why));
        }
        let Engine::VarDensity(v) = &self.engine else {
            return Err(refused("it has no gas".into()));
        };
        let lacking = || refused("its solver gives no state".into());
        for (name, x) in v.solver.restart_state().ok_or_else(lacking)? {
            c.put_f64s(&name, &x);
        }
        // `energy` and `turbulence` say to those who read only `meta` that there is more than velocity and pressure
        let mut meta = json!({
            "kind": KIND, "version": VERSION, "engine": "steady",
            "iteration": v.solver.iterations(), "mesh_hash": self.mesh_hash_hex(),
            "n_cells": self.geom.n_cells(), "n_faces": self.geom.mesh.n_faces(), "energy": true,
            FLUID: self.case.tree.get(FLUID)?,
        });
        if let Some(model) = v.sst() {
            meta["turbulence"] = json!("k_omega_sst");
            for (name, x) in model.restart_state().ok_or_else(lacking)? {
                c.put_f64s(&format!("{MODEL}{name}"), &x);
            }
        }
        Ok(meta)
    }

    /// Whether the run or the file has a gas, so that [`load_gas`](Self::load_gas) has to judge them.
    pub(super) fn meets_gas(&self, meta: &Value) -> bool {
        is_of_gas(meta) || matches!(self.engine, Engine::VarDensity(_))
    }

    /// Continue this run from the file `c`, both with a gas; the report. An error leaves the simulation as it was.
    pub(super) fn load_gas(&mut self, c: &Container, meta: &Value) -> Result<Value> {
        let refused = |why: String| Error::Other(format!("this run cannot continue from a restart file: {why}"));
        if !matches!(self.engine, Engine::VarDensity(_)) {
            return Err(not_of_gas());
        }
        if let Some(why) = self.gas_refusal() {
            return Err(refused(why));
        }
        if !is_of_gas(meta) {
            return Err(refused(format!(
                "the file is of a run without a gas, and the case has {}",
                is("fluid.density", &self.case)
            )));
        }
        let mode = &meta[FLUID]["mode"];
        if *mode != get_s(&self.case, "fluid.mode") {
            return Err(refused(format!(
                "the file holds fluid.mode = {mode} and the case has {}",
                is("fluid.mode", &self.case)
            )));
        }
        let rounding = self.check_mesh_of_file(c, meta)?;
        self.check_means_window(meta)?;
        let other = self.other_gas(meta)?;
        let Engine::VarDensity(v) = &mut self.engine else {
            return Err(not_of_gas());
        };
        let model = match (meta["turbulence"].as_str(), v.sst().map(|m| m.clone())) {
            (None, None) => None,
            (Some("k_omega_sst"), Some(old)) => Some(old),
            (file, _) => {
                return Err(refused(format!(
                    "the file holds turbulence.model = \"{}\" and the case has {}",
                    file.unwrap_or("laminar"),
                    is("turbulence.model", &self.case)
                )))
            }
        };
        let bad = |e: String| io(format!("checkpoint: {e}"));
        let mut arrays = Vec::new();
        for name in c.names() {
            if name != "meta" && name != "mesh" {
                arrays.push((name.to_string(), c.get_f64s(name)?));
            }
        }
        if model.is_some() {
            let of_model: Vec<_> = (arrays.iter())
                .filter_map(|(n, x)| Some((n.strip_prefix(MODEL)?.to_string(), x.clone())))
                .collect();
            if let Some(mut m) = v.sst() {
                m.restore_state(&of_model).map_err(bad)?;
            }
        }
        let iteration = meta["iteration"].as_u64().unwrap_or(0) as usize;
        if let Err(e) = v.solver.restore_state(&arrays, iteration) {
            if let (Some(mut m), Some(old)) = (v.sst(), model) {
                *m = old;
            }
            return Err(bad(e));
        }
        (v.last, v.max_du) = (None, f64::NAN);
        self.note_rounding(rounding);
        self.reset_run_state();
        let mut report = json!({"restart": "exact", "engine": "steady", "cells": self.geom.n_cells()});
        if let Some(d) = rounding {
            report["mesh_rounding"] = json!(d);
        }
        self.note_settings(meta, &mut report);
        if !other.is_empty() {
            let each: Vec<String> = (other.iter())
                .map(|(key, file, run)| format!("fluid.{key} is {run}, in the file {file}"))
                .collect();
            let mut entry = json!({});
            for (key, file, run) in &other {
                entry[key.as_str()] = json!({"file": file, "run": run});
            }
            report[FLUID] = entry.clone();
            self.landing_warnings.push(json!({
                "kind": "restart_gas_data",
                FLUID: entry,
                "message": format!("the restart file was written with other settings of the gas: {}", each.join("; ")),
            }));
        }
        Ok(report)
    }

    /// The keys of `[fluid]` in which the file and this run differ, with both values; an error for one that the state of the file
    /// follows from.
    fn other_gas(&self, meta: &Value) -> Result<Vec<(String, Value, Value)>> {
        let run = self.case.tree.get(FLUID)?;
        let file = &meta[FLUID];
        let mut out = Vec::new();
        for (key, value) in run.as_object().into_iter().flatten() {
            if file[key] == *value || key == START_ONLY {
                continue;
            }
            if DATA_OF_STATE.contains(&key.as_str()) {
                return Err(Error::Other(format!(
                    "this run cannot continue from a restart file: fluid.{key} is {value} in the case and {} in the file, and the \
                     density in the file follows from it",
                    file[key]
                )));
            }
            out.push((key.clone(), file[key].clone(), value.clone()));
        }
        Ok(out)
    }
}
