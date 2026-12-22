//! The history of the motions a run advances (F-1072, ADR 1260): one row for the start and one per step of the angle, the
//! speed, the acceleration, the torque of the fluid, the torque of every connector, the power of the fluid and the
//! coupling's trials and residual, written as `<output directory>/motions/<name>.csv` with a summary of the outcomes of
//! [`crate::motion_outcomes`]. [`Recorder::step`] is `step_explicit` with the source wrapped to be read; it changes no
//! number of the run. A solved translation (F-1298, ADR 1363) has the same columns in m, m/s, m/s^2 and N.

use crate::motion_outcomes::classify;
use crate::motions::{DOF, TRANSLATION};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::motion_mesh::{step_explicit, FluidLoad, MeshTechnique, MotionSource, Pose, Turn};
use rcfd_fv::pimple::{PimpleSolver, StepInfo};
use rcfd_fv::region_dof::DofSystem;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::Path;

/// The folder of the histories in the output directory.
pub const DIR: &str = "motions";
/// The summary in [`DIR`].
pub const SUMMARY: &str = "summary.json";

/// A connector's torque on the motion, row by row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConnectorTorque {
    /// The connector.
    pub connector: String,
    /// Its torque on this motion [N m].
    pub torque: Vec<f64>,
}

/// A limit connector on the speed, with the relative speed it bounds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpeedLimit {
    /// The connector.
    pub connector: String,
    /// Lower bound [rad/s].
    pub min: Option<f64>,
    /// Upper bound [rad/s].
    pub max: Option<f64>,
    /// The bounded speed, row by row [rad/s].
    pub speed: Vec<f64>,
}

/// The history of one motion. Every column has the length of `time`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotionHistory {
    /// The motion.
    pub name: String,
    /// Solved (true) or prescribed.
    pub solved: bool,
    /// A translation (F-1298, ADR 1363): `angle` is then the position [m], and the speeds are in m/s, the acceleration in
    /// m/s^2 and every torque a force in N.
    pub translation: bool,
    /// The end of the step; the first row is the start [s].
    pub time: Vec<f64>,
    /// Angle [rad].
    pub angle: Vec<f64>,
    /// Speed [rad/s].
    pub speed: Vec<f64>,
    /// Acceleration [rad/s^2].
    pub acceleration: Vec<f64>,
    /// The torque of the fluid on the whole rotor that the step was advanced under [N m].
    pub fluid_torque: Vec<f64>,
    /// The connectors on this motion.
    pub connectors: Vec<ConnectorTorque>,
    /// The trials of the step.
    pub coupling_iterations: Vec<u32>,
    /// The size of the fluid torque at the end of the step less the one the step was advanced under [N m].
    pub coupling_residual: Vec<f64>,
    /// The limit connectors on the speed.
    pub limits: Vec<SpeedLimit>,
    /// The speeds that every table connector against speed between this motion and ground covers; `None` without one.
    pub table_range: Option<(f64, f64)>,
}

impl MotionHistory {
    /// The torque of the fluid and of every connector together [N m].
    pub fn net_torque(&self) -> Vec<f64> {
        let mut net = self.fluid_torque.clone();
        for c in &self.connectors {
            for (n, x) in net.iter_mut().zip(&c.torque) {
                *n += x;
            }
        }
        net
    }

    /// The columns of `motions/<name>.csv`; every number reads back to the same double.
    pub fn to_csv(&self) -> String {
        let (state, load) = if self.translation {
            ("position_m,speed_m_s,acceleration_m_s2,fluid_force_n", "n")
        } else {
            ("angle_rad,speed_rad_s,acceleration_rad_s2,fluid_torque_nm", "nm")
        };
        let mut out = format!("time_s,{state}");
        for c in &self.connectors {
            let _ = write!(out, ",connector.{}_{load}", c.connector);
        }
        let _ = writeln!(out, ",power_w,coupling_iterations,coupling_residual_{load}");
        for i in 0..self.time.len() {
            let _ = write!(
                out,
                "{:e},{:e},{:e},{:e},{:e}",
                self.time[i], self.angle[i], self.speed[i], self.acceleration[i], self.fluid_torque[i]
            );
            for c in &self.connectors {
                let _ = write!(out, ",{:e}", c.torque[i]);
            }
            let _ = writeln!(
                out,
                ",{:e},{},{:e}",
                self.fluid_torque[i] * self.speed[i],
                self.coupling_iterations[i],
                self.coupling_residual[i]
            );
        }
        out
    }

    /// The motion's entry of the summary.
    pub fn summary(&self) -> Value {
        let o = classify(self);
        let span = |x: &[f64]| (x.first().copied(), x.last().copied());
        let (t0, t1) = span(&self.time);
        let (w0, w1) = span(&self.speed);
        let mut out = json!({
            "kind": if self.solved { "solved" } else { "prescribed" },
            "file": format!("{DIR}/{}.csv", self.name),
            "rows": self.time.len(),
            "time": {"start": t0, "end": t1},
            "speed": {
                "start": w0, "end": w1,
                "min": self.speed.iter().copied().reduce(f64::min),
                "max": self.speed.iter().copied().reduce(f64::max),
            },
            "fired": o.fired(),
            "outcomes": o.to_json(),
        });
        if self.translation {
            out["dof"] = json!(TRANSLATION);
        }
        out
    }

    /// The name of its DOF in a [`DofSystem`].
    fn dof(&self) -> &'static str {
        if self.translation {
            TRANSLATION
        } else {
            DOF
        }
    }

    fn push(&mut self, time: f64, turn: Turn, torque: f64, trials: u32, residual: f64) {
        self.time.push(time);
        self.angle.push(turn.angle);
        self.speed.push(turn.speed);
        self.acceleration.push(turn.acceleration);
        self.fluid_torque.push(torque);
        self.coupling_iterations.push(trials);
        self.coupling_residual.push(residual);
    }
}

/// A motion source read while it drives a step: the load and the turn of its last trial and the number of trials.
struct Tap<'a> {
    source: &'a mut dyn MotionSource,
    load: FluidLoad,
    turn: Option<Turn>,
    trials: u32,
}

impl MotionSource for Tap<'_> {
    fn moment_point(&self) -> Vec3 {
        self.source.moment_point()
    }

    /// Always: the history holds the fluid torque of a prescribed motion too.
    fn needs_load(&self) -> bool {
        true
    }

    fn trial(&mut self, t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String> {
        let given = if self.source.needs_load() {
            load
        } else {
            FluidLoad::default()
        };
        let pose = self.source.trial(t, dt, given)?;
        (self.load, self.turn) = (load, pose.turn);
        self.trials += 1;
        Ok(pose)
    }

    fn accept(&mut self) {
        self.source.accept();
    }

    fn sectors(&self) -> f64 {
        self.source.sectors()
    }
}

/// Records the motions of a run.
pub struct Recorder {
    /// The motion that drives the technique.
    driver: String,
    axis: Vec3,
    /// The number of equal sectors of the rotor of which the technique carries one.
    sectors: f64,
    /// The angle of a prescribed motion at the start [rad].
    start_angle: f64,
    histories: Vec<MotionHistory>,
}

impl Recorder {
    /// The recorder of a run whose technique is driven by the motion `driver` about the unit axis `axis`. `solved` are
    /// the motions of the source's system; empty for a prescribed `driver`, which starts at `start_angle`.
    pub fn new(driver: &str, axis: Vec3, sectors: f64, start_angle: f64, solved: &[String]) -> Recorder {
        let history = |name: &str, solved: bool| MotionHistory {
            name: name.into(),
            solved,
            ..MotionHistory::default()
        };
        Recorder {
            driver: driver.into(),
            axis,
            sectors,
            start_angle,
            histories: if solved.is_empty() {
                vec![history(driver, false)]
            } else {
                solved.iter().map(|n| history(n, true)).collect()
            },
        }
    }

    /// The same recorder with the motions `names` recorded as translations along their axes (F-1298, ADR 1363).
    pub fn translating(mut self, names: &[String]) -> Recorder {
        for h in &mut self.histories {
            h.translation = names.contains(&h.name);
        }
        self
    }

    /// The DOF of the motion that drives the technique.
    fn driver_dof(&self) -> &'static str {
        let driver = self.histories.iter().find(|h| h.name == self.driver);
        driver.map_or(DOF, |h| h.dof())
    }

    /// The histories so far.
    pub fn histories(&self) -> &[MotionHistory] {
        &self.histories
    }

    /// `step_explicit` of `source` on `technique`, recorded.
    pub fn step(
        &mut self,
        source: &mut dyn MotionSource,
        technique: &mut dyn MeshTechnique,
        s: &mut PimpleSolver,
        dt: f64,
    ) -> Result<StepInfo, String> {
        self.step_by(source, technique, s, dt, |source, technique, s, dt| {
            step_explicit(source, technique, s, dt)
        })
    }

    /// The given step of `source` on `technique`, recorded: the trials and the last load are read as the step makes them
    /// (F-1067, ADR 1274: the sub-iterated step). The parameter has the name of the function it stands in for, so that
    /// the committed mutation of F-1072 still finds its line.
    pub fn step_by<T: MeshTechnique + ?Sized>(
        &mut self,
        source: &mut dyn MotionSource,
        technique: &mut T,
        s: &mut PimpleSolver,
        dt: f64,
        step_explicit: impl FnOnce(&mut dyn MotionSource, &mut T, &mut PimpleSolver, f64) -> Result<StepInfo, String>,
    ) -> Result<StepInfo, String> {
        let t0 = s.time;
        let before = source.system().cloned();
        let mut tap = Tap {
            source,
            load: FluidLoad::default(),
            turn: None,
            trials: 0,
        };
        let info = step_explicit(&mut tap, technique, s, dt)?;
        let (load, turn, trials) = (tap.load, tap.turn, tap.trials);
        // the torque on the whole rotor, as `SolvedRotation` forms it
        let torque = |l: FluidLoad| self.sectors * vec3::dot(self.axis, l.moment);
        let held = torque(load);
        let residual = (torque(technique.load(s, source.moment_point())?) - held).abs();
        match (source.system(), before) {
            (Some(after), Some(before)) => {
                let dof = self.driver_dof();
                // the force along the axis, as `SolvedTranslation` forms it (F-1298, ADR 1363)
                let (held, residual) = if dof == TRANSLATION {
                    let force = |l: FluidLoad| vec3::dot(self.axis, l.force);
                    let end = technique.load(s, source.moment_point())?;
                    (force(load), (force(end) - force(load)).abs())
                } else {
                    (held, residual)
                };
                if self.histories.iter().all(|h| h.time.is_empty()) {
                    let mut loads = vec![0.0; before.n_dofs()];
                    if let Some(i) = before.dof_index(&self.driver, dof) {
                        loads[i] = held;
                    }
                    let start = before.at_loads(&loads)?;
                    self.rows(&start, t0, held, 0, 0.0);
                }
                self.rows(after, s.time, held, trials, residual);
            }
            _ => {
                let turn = turn.ok_or("a motion's history needs a turn about its axis")?;
                let h = &mut self.histories[0];
                if h.time.is_empty() {
                    let start = Turn {
                        angle: self.start_angle,
                        acceleration: 0.0,
                        ..turn
                    };
                    h.push(t0, start, held, 0, 0.0);
                }
                h.push(s.time, turn, held, trials, residual);
            }
        }
        Ok(info)
    }

    /// One row of every solved motion from the state of `sys`.
    fn rows(&mut self, sys: &DofSystem, time: f64, held: f64, trials: u32, residual: f64) {
        for h in &mut self.histories {
            let Some(i) = sys.dof_index(&h.name, h.dof()) else {
                continue;
            };
            let first = h.time.is_empty();
            let turn = Turn {
                angle: sys.position(i),
                speed: sys.rate(i),
                acceleration: sys.acceleration(i),
            };
            // a lumped motion has no fluid torque, and its step no residual of one
            let (torque, residual) = if h.name == self.driver {
                (held, residual)
            } else {
                (0.0, 0.0)
            };
            h.push(time, turn, torque, trials, residual);
            for (k, (connector, load)) in sys.loads_on(i).into_iter().enumerate() {
                if first {
                    h.connectors.push(ConnectorTorque {
                        connector,
                        torque: Vec::new(),
                    });
                }
                h.connectors[k].torque.push(load);
            }
            for (k, b) in sys.speed_bounds(i).into_iter().enumerate() {
                if first {
                    h.limits.push(SpeedLimit {
                        connector: b.connector,
                        min: b.min,
                        max: b.max,
                        speed: Vec::new(),
                    });
                }
                h.limits[k].speed.push(b.rate);
            }
            if first {
                h.table_range = sys.speed_table_range(i);
            }
        }
    }

    /// The summary of every motion by name.
    pub fn summary(&self) -> Value {
        Value::Object(self.histories.iter().map(|h| (h.name.clone(), h.summary())).collect())
    }

    /// Write [`DIR`] into the output directory `dir`: a file per motion and [`SUMMARY`].
    pub fn write(&self, dir: &Path) -> std::io::Result<()> {
        for (i, a) in self.histories.iter().enumerate() {
            if let Some(b) = self.histories[..i]
                .iter()
                .find(|b| b.name.eq_ignore_ascii_case(&a.name))
            {
                return Err(std::io::Error::other(format!(
                    "motions '{}' and '{}' differ in case only and would share the file of one history; rename one",
                    b.name, a.name
                )));
            }
        }
        let dir = dir.join(DIR);
        std::fs::create_dir_all(&dir)?;
        for h in &self.histories {
            std::fs::write(dir.join(format!("{}.csv", h.name)), h.to_csv())?;
        }
        std::fs::write(dir.join(SUMMARY), self.summary().to_string())
    }
}
