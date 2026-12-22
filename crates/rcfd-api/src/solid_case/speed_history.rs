//! F-1073 (ADR 1121): the speed history of `[transient]`, `[transient.speed_history]`, in the schema since
//! ADR 1307. `omega(t)` is the piecewise linear table, `alpha(t)`
//! the slope of the segment that holds `t` (the last segment at the last time; D2). The run takes the centrifugal load per
//! unit `omega^2` scaled by `omega(t_n)^2` and the angular-acceleration load per unit `alpha` (the Euler force, `-rho a x (x -
//! p)`, registration 2) scaled by `alpha(t_n)` at the
//! step times (D3), and on opt-in the Coriolis matrix and the spin softening through
//! [`rcfd_fem::transient::Integrator::with_rotation`] (D4). A case without the table takes the path it took before.
//!
//! F-1211 (ADR 1296): `prestress` adds the stiffness of the centrifugal pre-stress, `omega^2 K_sigma`, and the Euler term
//! `rho alpha a x u` ([`rcfd_fem::transient::Integrator::with_prestress`]).

use super::{diag, direction_ok, opt_in, Diagnostic, SolidCase, TransientProblem};
use rcfd_core::settings::Schema;
use rcfd_core::vec3::Vec3;
use rcfd_fem::constraint::{check_rigid_body_motions, prescribed_equations};
use rcfd_fem::loads::{angular_acceleration_load_vector, nodal_load_vector};
use rcfd_fem::rotating::{coriolis_matrix, spin_softening_mass, RotatingOptions, RotatingPart};
use rcfd_fem::transient::{Integrator, LoadHistory, LoadTable, TransientOptions};
use rcfd_fem::{FemError, Load, SolidModel};
use serde_json::Value;

/// The schema of `[transient.speed_history]`; `file`, `flow_case`, `motion` and `run` are the keys of `motion_reference.rs`.
pub(super) fn table() -> Schema {
    let numbers = |unit: &str, doc: &str| opt_in(Schema::list(Schema::float(0.0).unit(unit))).doc(doc);
    let on = |doc: &str| opt_in(Schema::boolean(false)).doc(doc);
    let name = |doc: &str| opt_in(Schema::string("")).doc(doc);
    Schema::object()
        .doc("The speed of the turning part in time: a table, or the motion history of a flow run (ADR 1121, ADR 1300)")
        .field("times", numbers("s", "The times, at least 2, increasing"))
        .field("speeds", numbers("rad/s", "The speed at each time, linear in between"))
        .field(
            "axis",
            opt_in(Schema::list(Schema::float(0.0)))
                .doc("The axis (3 numbers); required with times and speeds, else that of the motion"),
        )
        .field(
            "origin",
            numbers(
                "m",
                "A point on the axis (3 lengths); without it the origin, or that of the motion",
            ),
        )
        .field("coriolis", on("The Coriolis matrix scaled by the speed"))
        .field(
            "spin_softening",
            on("The spin softening scaled by the square of the speed"),
        )
        .field(
            "prestress",
            on("The stiffness of the centrifugal pre-stress and the Euler term (ADR 1296)"),
        )
        .field(
            "run",
            name("A run of the project, whose history of motion is read (ADR 1300)"),
        )
        .field("motion", name("The motion of the flow case; with file optional"))
        .field("file", name("A file of a motion history, relative to the case file"))
        .field(
            "flow_case",
            name("With a file outside the folder of a run: its flow case"),
        )
        .optional()
}

/// The tables `prestress` does not take, and why (ADR 1296 D6).
const NOT_WITH_PRESTRESS: [(&str, &str); 3] = [
    ("load_only", "its masses are in neither term"),
    ("nonlinear", "the nonlinear path finds the stress stiffening itself"),
    ("shell_sections", "the terms are for solid elements"),
];

/// A speed history about an axis through an origin (ADR 1121 D1, D5).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedHistory {
    /// The times, s, at least 2, strictly increasing.
    pub times: Vec<f64>,
    /// The speed at each time, rad/s.
    pub speeds: Vec<f64>,
    /// The axis (not of unit length necessarily).
    pub axis: Vec3,
    /// A point on the axis.
    pub origin: Vec3,
    /// The Coriolis matrix scaled by `omega(t)` (opt-in).
    pub coriolis: bool,
    /// The spin softening scaled by `omega(t)^2` (opt-in).
    pub spin_softening: bool,
    /// The pre-stress of the centrifugal load scaled by `omega(t)^2` and the Euler term `rho alpha(t) a x u` (opt-in, ADR
    /// 1296 D2). The spin softening is not part of it.
    pub prestress: bool,
}

impl SpeedHistory {
    /// The table of `omega(t)`.
    pub fn omega_table(&self) -> rcfd_fem::Result<LoadTable> {
        LoadTable::new(self.times.iter().copied().zip(self.speeds.iter().copied()).collect())
    }

    /// `alpha(t)`: the slope of the segment that holds `t`, the last segment at the last time and beyond (D2).
    pub fn alpha(&self, t: f64) -> f64 {
        let n = self.times.len();
        let i = self.times.partition_point(|&x| x <= t).clamp(1, n - 1) - 1;
        (self.speeds[i + 1] - self.speeds[i]) / (self.times[i + 1] - self.times[i])
    }
}

/// The two load histories of a speed history over a run of `steps` steps of `dt` from `t = 0` (ADR 1121 D3): the
/// centrifugal load per unit `omega^2` (the model's centrifugal load at 1 rad/s, its other loads left out) scaled by
/// `omega(t_n)^2`, and the angular-acceleration load per unit `alpha` scaled by `alpha(t_n)`, tables at `t_n = n dt`.
pub fn speed_history_loads(
    model: &SolidModel,
    history: &SpeedHistory,
    dt: f64,
    steps: u64,
) -> rcfd_fem::Result<Vec<LoadHistory>> {
    let omega = history.omega_table()?;
    let mut unit = model.without_loads();
    unit.add_load(Load::centrifugal(history.axis, history.origin, 1.0))?;
    let centrifugal = nodal_load_vector(&unit, &[])?;
    let tangential = angular_acceleration_load_vector(model, history.axis, history.origin)?;
    let mut squared = Vec::with_capacity(steps as usize + 1);
    let mut alpha = Vec::with_capacity(steps as usize + 1);
    for n in 0..=steps {
        let t = n as f64 * dt;
        let w = omega.value(t).ok_or_else(|| FemError::InvalidValue {
            key: "speed history",
            reason: format!("time {t:e} is outside the table"),
        })?;
        squared.push((t, w * w));
        alpha.push((t, history.alpha(t)));
    }
    Ok(vec![
        LoadHistory::new(centrifugal, LoadTable::new(squared)?),
        LoadHistory::new(tangential, LoadTable::new(alpha)?),
    ])
}

/// The integrator of a `[transient]` run with a speed history (ADR 1121 D3, D4): `loads` (the case's own) and the two
/// histories, and on opt-in the rotating terms.
pub(super) fn integrator(
    model: &SolidModel,
    mut loads: Vec<LoadHistory>,
    history: &SpeedHistory,
    dt: f64,
    steps: u64,
    options: &TransientOptions,
) -> Result<Integrator, TransientProblem> {
    let end = steps as f64 * dt;
    if !(history.times[0] <= 0.0 && end <= history.times[history.times.len() - 1]) {
        return Err(Err(|t: &str| {
            diag(
                t,
                "transient.speed_history.times",
                "the history does not cover the run, [0, steps time_step]",
            )
        }));
    }
    loads.extend(speed_history_loads(model, history, dt, steps).map_err(Ok)?);
    let it = Integrator::new(model, &loads, options).map_err(Ok)?;
    if !(history.coriolis || history.spin_softening || history.prestress) {
        return Ok(it);
    }
    // ADR 1296 D1: the matrix of the Euler term is the Coriolis matrix per unit speed.
    let c = match history.coriolis || history.prestress {
        true => Some(coriolis_matrix(model, history.axis, None).map_err(Ok)?),
        false => None,
    };
    let p = match history.spin_softening {
        true => Some(spin_softening_mass(model, history.axis, None).map_err(Ok)?),
        false => None,
    };
    let coriolis = history.coriolis;
    let it = it
        .with_rotation(
            c.as_ref().filter(|_| coriolis),
            p.as_ref(),
            history.omega_table().map_err(Ok)?,
        )
        .map_err(|e| match e {
            FemError::InvalidValue { key: "rotation", .. } if coriolis => Err((|t: &str| {
                diag(
                    t,
                    "transient.speed_history.coriolis",
                    "not with linear constraints, rigid sets or supports (the transformation path, ADR 0393)",
                )
            }) as fn(&str) -> Diagnostic),
            FemError::InvalidValue { key: "rotation", .. } => Err((|t: &str| {
                diag(
                    t,
                    "transient.speed_history.spin_softening",
                    "not with linear constraints, rigid sets or supports (the transformation path, ADR 0393)",
                )
            }) as fn(&str) -> Diagnostic),
            e => Ok(e),
        })?;
    let Some(euler) = c.filter(|_| history.prestress) else {
        return Ok(it);
    };
    let options = RotatingOptions::new(1);
    let part = RotatingPart::new(model, history.axis, history.origin, &options).map_err(Ok)?;
    it.with_prestress(part.unit_geometric_stiffness(), &euler).map_err(Ok)
}

/// What of the built model `prestress` does not take (ADR 1296 D6), each a diagnostic at the key; empty without the key.
pub(super) fn prestress_errors(text: &str, model: &SolidModel, history: Option<&SpeedHistory>) -> Vec<Diagnostic> {
    if !history.is_some_and(|h| h.prestress) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut refuse = |why: &str| out.push(diag(text, "transient.speed_history.prestress", why));
    if rcfd_fem::mpc::uses_transformation(model) {
        refuse("not with linear constraints, rigid sets or supports (the transformation path, ADR 0393)");
    } else if let Ok(Err(e)) = prescribed_equations(model, &[]).map(|fixed| check_rigid_body_motions(model, &fixed)) {
        refuse(&format!(
            "the static solve of the pre-stress needs a body held against rigid motion: {e}"
        ));
    }
    if model.loads().iter().any(|l| matches!(l, Load::Centrifugal { .. })) {
        refuse(
            "not with a centrifugal load of the case's own: its stress would not stiffen the part; the speed history has \
             the centrifugal load of its speed",
        );
    }
    out
}

impl SolidCase {
    /// `[transient.speed_history]`, `None` without it; every problem with its key and line. For
    /// a reference (F-1074) the times and speeds are empty until [`SolidCase::read_reference`] reads them.
    pub(super) fn speed_history(&self) -> Result<Option<SpeedHistory>, Vec<Diagnostic>> {
        if !self.given("transient.speed_history") {
            return Ok(None);
        }
        let t = &self.text;
        let key = |k: &str| format!("transient.speed_history.{k}");
        let obj = &self.raw["transient"]["speed_history"];
        let mut out = self.reference_key_errors();
        let table = !self.speed_history_is_reference();
        let mut numbers = |k: &str, what: &str, required: bool| -> Option<Vec<f64>> {
            let Some(v) = obj.get(k) else {
                if required {
                    out.push(diag(t, &key(k), format!("required: {what}")));
                }
                return None;
            };
            let list: Option<Vec<f64>> = v.as_array().and_then(|a| a.iter().map(Value::as_f64).collect());
            match list {
                Some(x) if x.iter().all(|v| v.is_finite()) => Some(x),
                _ => {
                    out.push(diag(t, &key(k), format!("{v}: {what}, a list of finite numbers")));
                    None
                }
            }
        };
        let times = numbers("times", "the times, s", table);
        let speeds = numbers("speeds", "the speed at each time, rad/s", table);
        let axis = numbers("axis", "the axis, 3 numbers", table);
        let origin = numbers("origin", "a point on the axis, 3 lengths", false);
        if let Some(ts) = &times {
            if ts.len() < 2 {
                out.push(diag(t, &key("times"), format!("{} times (at least 2)", ts.len())));
            }
            for i in 1..ts.len() {
                // The times are finite here (`numbers`).
                if ts[i] <= ts[i - 1] {
                    out.push(diag(
                        t,
                        &key("times"),
                        format!(
                            "time {} of point {i} does not follow {}: the times increase",
                            ts[i],
                            ts[i - 1]
                        ),
                    ));
                    break;
                }
            }
        }
        if let (Some(ts), Some(ws)) = (&times, &speeds) {
            if ts.len() != ws.len() {
                out.push(diag(
                    t,
                    &key("speeds"),
                    format!("{} speeds for {} times (one per time)", ws.len(), ts.len()),
                ));
            }
        }
        if axis.as_ref().is_some_and(|a| !direction_ok(a)) {
            out.push(diag(t, &key("axis"), "3 finite numbers, not all zero"));
        }
        if origin.as_ref().is_some_and(|o| o.len() != 3) {
            out.push(diag(t, &key("origin"), "3 lengths"));
        }
        let flag = |k: &str| obj[k] == true;
        let coriolis = flag("coriolis");
        let spin_softening = flag("spin_softening");
        let prestress = flag("prestress");
        for (table, why) in NOT_WITH_PRESTRESS {
            if prestress && self.given(table) {
                out.push(diag(t, &key("prestress"), format!("not with [{table}]: {why}")));
            }
        }
        if !out.is_empty() {
            return Err(out);
        }
        let (times, speeds) = (times.unwrap_or_default(), speeds.unwrap_or_default());
        let axis = axis.unwrap_or_else(|| vec![0.0; 3]);
        let origin = origin.map_or([0.0; 3], |o| [o[0], o[1], o[2]]);
        Ok(Some(SpeedHistory {
            times,
            speeds,
            axis: [axis[0], axis[1], axis[2]],
            origin,
            coriolis,
            spin_softening,
            prestress,
        }))
    }
}
