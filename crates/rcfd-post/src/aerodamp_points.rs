//! Aerodynamic damping, stiffness and added mass per mode and operating point (F-1052, ADR 1567): for every operating
//! point the flow is brought to its base state with the wall at rest and kept; from that state the wall is moved in every
//! mode ([`crate::solid_aerodamp::drive_wall_mode`]) and the periodic force gives the quantities of ADR 0933.
//!
//! **Sign.** The work per cycle `W` is that of the fluid on the structure: `W < 0` takes energy from the mode (stable), and
//! the damping ratio is then positive. [`ModeResult::work_by_faces`] is the same work summed from the face forces, without
//! the fit (ADR 1567 D7).

use crate::solid_aerodamp::{drive_wall_mode, Harmonic, PeriodicResponse, WallMode, WallModeHistory};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::Fluid;
use std::f64::consts::PI;

/// An operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct OperatingPoint {
    /// Its name in the results and messages.
    pub name: String,
    /// Inflow speed, m/s.
    pub inflow_speed: f64,
    /// Rotation speed, rad/s.
    pub rotation_speed: f64,
}

/// A mode to drive at an operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct DrivenMode {
    /// Its name in the results and messages.
    pub name: String,
    /// The (real part of the) shape, one vector per wall point in the order of `Fluid::point_coordinates`.
    pub shape: Vec<Vec3>,
    /// The imaginary part of a complex shape.
    pub shape_imag: Option<Vec<Vec3>>,
    /// Angular frequency `w`, rad/s.
    pub omega: f64,
    /// Modal mass `m` of the structure for this shape (1 for a mass-normalised mode).
    pub modal_mass: f64,
    /// Amplitude `q0` of the mode coordinate.
    pub amplitude: f64,
}

/// How the base state of a point is reached (ADR 1567 D2).
#[derive(Debug, Clone, PartialEq)]
pub struct BaseSettings {
    /// The time step, s.
    pub dt: f64,
    /// The most steps.
    pub max_steps: usize,
    /// The steps in a row that must change the wall forces by at most `tolerance`.
    pub settled_steps: usize,
    /// The largest change of the wall forces over a step, relative to them.
    pub tolerance: f64,
}

/// The settings of [`run_points`].
#[derive(Debug, Clone, PartialEq)]
pub struct DriverSettings {
    /// Steps per cycle of the mode.
    pub steps_per_cycle: usize,
    /// Cycles; the last gives the result, the change from the one before it is the test of periodicity.
    pub cycles: usize,
    /// The largest relative change of the first harmonic between the last two cycles.
    pub periodic_tolerance: f64,
    /// The largest `|w_eff - w|/w` of a point that is not flagged.
    pub frequency_tolerance: f64,
    /// The base state.
    pub base: BaseSettings,
}

impl DriverSettings {
    /// 40 steps per cycle, 5 cycles, periodic within 1e-3, flagged above 1e-2 (ADR 1567 D6).
    pub fn new(base: BaseSettings) -> Self {
        DriverSettings {
            steps_per_cycle: 40,
            cycles: 5,
            periodic_tolerance: 1e-3,
            frequency_tolerance: 1e-2,
            base,
        }
    }
}

/// The result of one mode at one point (the formulas are ADR 1567 D4).
#[derive(Debug, Clone, PartialEq)]
pub struct ModeResult {
    /// Angular frequency `w` of the motion, rad/s.
    pub omega: f64,
    /// Amplitude `q0`.
    pub amplitude: f64,
    /// Modal mass `m` of the structure.
    pub modal_mass: f64,
    /// The generalised force of the last cycle: mean, part in phase with the displacement, part in phase with the velocity.
    pub harmonic: Harmonic,
    /// Added mass `Q_p/(w^2 q0)`.
    pub added_mass: f64,
    /// Aerodynamic stiffness `-Q_p/q0`.
    pub stiffness: f64,
    /// Damping `-Q_q/(w q0)`.
    pub damping: f64,
    /// Work of the fluid on the structure per cycle, `pi q0 Q_q`; negative when the fluid damps the mode.
    pub work_per_cycle: f64,
    /// The same work summed from the face forces and displacements of the last cycle (ADR 1567 D7).
    pub work_by_faces: f64,
    /// Damping ratio `-W/(2 pi w^2 q0^2 M)`, `M` the modal mass plus the added mass; positive when stable.
    pub damping_ratio: f64,
    /// The part of the damping ratio that the implicit Euler step adds, estimated as `tan(w dt)/2` times the fluid's share
    /// `m_a/M` (ADR 0446). It is contained in `damping_ratio` of such a flow and is not subtracted.
    pub step_damping_estimate: f64,
    /// `step_damping_estimate/damping_ratio`: about this share of the damping ratio comes from the time step and not from the
    /// flow. It counts the added mass alone and can be too low; for the true share use [`crate::aerodamp_extrapolation`] (F-1440, ADR 1575 D6).
    pub step_share_estimate: f64,
    /// Frequency with the flow, `sqrt(w^2 - Q_p/(M q0))`, rad/s.
    pub omega_effective: f64,
    /// `|w_eff - w|/w`.
    pub frequency_change: f64,
    /// `frequency_change` is above the tolerance: the flow changes the mode, and the method does not hold for this row.
    pub flagged: bool,
    /// The relative change of the first harmonic between the last two cycles.
    pub cycle_change: f64,
}

/// The base state that was reached.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseState {
    /// Steps made.
    pub steps: usize,
    /// The change of the wall forces in the last step.
    pub change: f64,
    /// The digest of the state every mode starts from.
    pub digest: u64,
}

/// The results of one operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct PointResult {
    /// The point.
    pub point: OperatingPoint,
    /// Its base state.
    pub base: BaseState,
    /// Every mode's name with its result, or why it has none.
    pub modes: Vec<(String, Result<ModeResult, String>)>,
}

/// FNV-1a (64 bit) of the bits of `values`, continuing from `h`.
pub fn digest_values(mut h: u64, values: impl IntoIterator<Item = f64>) -> u64 {
    for byte in values.into_iter().flat_map(|v| v.to_bits().to_le_bytes()) {
        h = (h ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The start value of [`digest_values`].
pub const DIGEST_START: u64 = 0xcbf2_9ce4_8422_2325;

/// A digest of what every fluid shows of its state: the wall forces.
pub fn force_digest<F: Fluid>(fluid: &F) -> Result<u64, String> {
    Ok(digest_values(DIGEST_START, fluid.forces()?.into_iter().flatten()))
}

/// The shape of a bladed wall at harmonic index `k` of `n` blades: `shape + i shape_imag`, which moves all blades in the same
/// phase, times `e^(i 2 pi k j/n)` at the points of blade `j = blade[p]`. Index `n - k` is the wave the other way.
pub fn with_harmonic_index(
    shape: &[Vec3],
    shape_imag: Option<&[Vec3]>,
    blade: &[usize],
    n: usize,
    k: usize,
) -> Result<(Vec<Vec3>, Vec<Vec3>), String> {
    if k >= n {
        return Err(format!(
            "harmonic index {k}: {n} blades have the indices 0 to {}",
            n.max(1) - 1
        ));
    }
    if blade.len() != shape.len() || shape_imag.is_some_and(|s| s.len() != shape.len()) {
        return Err(format!(
            "harmonic index: {} shape vectors, {} imaginary ones, {} blade numbers",
            shape.len(),
            shape_imag.map_or(shape.len(), <[Vec3]>::len),
            blade.len()
        ));
    }
    if let Some(p) = blade.iter().position(|&j| j >= n) {
        return Err(format!("harmonic index: point {p} is on blade {} of {n}", blade[p]));
    }
    Ok((0..shape.len())
        .map(|p| {
            let (sin, cos) = (2.0 * PI * ((k * blade[p]) % n) as f64 / n as f64).sin_cos();
            let (a, b) = (shape[p], shape_imag.map_or(vec3::ZERO, |s| s[p]));
            (
                vec3::sub(vec3::scale(a, cos), vec3::scale(b, sin)),
                vec3::add(vec3::scale(a, sin), vec3::scale(b, cos)),
            )
        })
        .unzip())
}

/// Brings `fluid` to its base state with the wall at the reference (ADR 1567 D2). Returns the steps made and the last change.
pub fn converge_base<F: Fluid>(fluid: &mut F, s: &BaseSettings) -> Result<(usize, f64), String> {
    if !(s.dt.is_finite() && s.dt > 0.0 && s.tolerance.is_finite() && s.tolerance >= 0.0 && s.settled_steps > 0) {
        return Err(format!(
            "base state: a positive time step and settled_steps are needed: {s:?}"
        ));
    }
    let rest = vec![vec3::ZERO; fluid.point_coordinates().len()];
    let mut before = fluid.forces()?;
    let (mut settled, mut change) = (0, f64::INFINITY);
    for n in 1..=s.max_steps {
        rcfd_core::cancel::point();
        let now = fluid
            .advance(s.dt, &rest)
            .map_err(|e| format!("base state: step {n}: {e}"))?;
        let norm = |v: &mut dyn Iterator<Item = f64>| v.map(|x| x * x).sum::<f64>().sqrt();
        let moved = norm(&mut now.iter().zip(&before).flat_map(|(a, b)| vec3::sub(*a, *b)));
        change = if moved == 0.0 {
            0.0
        } else {
            moved / norm(&mut now.iter().flatten().copied())
        };
        settled = if change <= s.tolerance { settled + 1 } else { 0 };
        if settled >= s.settled_steps {
            return Ok((n, change));
        }
        before = now;
    }
    Err(format!(
        "base state: not reached in {} steps: the wall forces still change by {change:e} per step (tolerance {:e})",
        s.max_steps, s.tolerance
    ))
}

/// The periodic response of a real or complex mode as one generalised force `Q_p + i Q_q = (R - i I).F` (ADR 1567 D4), refused
/// when the parts on the two shapes together change by more than `tolerance` between the last two cycles (D5).
pub fn mode_response(history: &WallModeHistory, tolerance: f64) -> Result<PeriodicResponse, String> {
    let mode = &history.mode;
    let Some(_) = &mode.shape_imag else {
        return history.response(0, tolerance);
    };
    let (n, dt) = (mode.steps_per_cycle, mode.dt());
    let fits = |k: usize| -> Result<Vec<Harmonic>, String> {
        let fit = |c: usize, values: &[f64]| {
            let times: Vec<f64> = (1..=n).map(|i| (c * n + i) as f64 * dt).collect();
            Harmonic::fit(&times, values, mode.omega)
        };
        history.generalised[k]
            .chunks(n)
            .enumerate()
            .map(|(c, v)| fit(c, v))
            .collect()
    };
    let (real, imag) = (fits(0)?, fits(1)?);
    let parts = |c: usize| {
        [
            real[c].in_phase,
            real[c].quadrature,
            imag[c].in_phase,
            imag[c].quadrature,
        ]
    };
    let (last, prev) = (parts(real.len() - 1), parts(real.len() - 2));
    let norm = |v: [f64; 4]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let change = norm(std::array::from_fn(|i| last[i] - prev[i])) / norm(last);
    if change.is_nan() || change > tolerance {
        return Err(format!(
            "aerodynamic damping: the force history is not periodic: the cycle-to-cycle change of the first harmonic between cycles {} and {} is {change:e} (tolerance {tolerance:e})",
            real.len() - 1,
            real.len()
        ));
    }
    let cycles: Vec<Harmonic> = real
        .iter()
        .zip(&imag)
        .map(|(r, i)| Harmonic {
            mean: r.mean,
            in_phase: r.in_phase + i.quadrature,
            quadrature: r.quadrature - i.in_phase,
        })
        .collect();
    Ok(PeriodicResponse {
        amplitude: mode.amplitude,
        omega: mode.omega,
        harmonic: cycles[cycles.len() - 1],
        cycles,
        cycle_change: change,
    })
}

/// The quantities of ADR 1567 D4 from the history of a driven mode.
pub fn mode_result(history: &WallModeHistory, modal_mass: f64, s: &DriverSettings) -> Result<ModeResult, String> {
    let r = mode_response(history, s.periodic_tolerance)?;
    let (w, q0) = (r.omega, r.amplitude);
    let moving = modal_mass + r.added_mass();
    if !(modal_mass.is_finite() && modal_mass > 0.0 && moving > 0.0) {
        return Err(format!(
            "aerodynamic damping: the modal mass {modal_mass:e} and the added mass {:e} must give a positive moving mass",
            r.added_mass()
        ));
    }
    // positive, as it is w^2 m/M
    let omega_effective = (w * w - r.harmonic.in_phase / (moving * q0)).sqrt();
    let frequency_change = (omega_effective - w).abs() / w;
    let theta = 2.0 * PI / history.mode.steps_per_cycle as f64;
    let end = history.face_work.len() - 1;
    let by_faces = history.face_work[end] - history.face_work[end - history.mode.steps_per_cycle];
    let step_damping_estimate = 0.5 * theta.tan() * r.added_mass() / moving;
    Ok(ModeResult {
        omega: w,
        amplitude: q0,
        modal_mass,
        harmonic: r.harmonic,
        added_mass: r.added_mass(),
        stiffness: r.added_stiffness(),
        damping: r.damping(),
        work_per_cycle: r.work_per_cycle(),
        work_by_faces: by_faces * theta / theta.sin(),
        damping_ratio: r.damping_ratio(moving),
        step_damping_estimate,
        step_share_estimate: step_damping_estimate / r.damping_ratio(moving),
        omega_effective,
        frequency_change,
        flagged: frequency_change > s.frequency_tolerance,
        cycle_change: r.cycle_change,
    })
}

/// Runs `modes` from the base state of one point. `digest` is a number of the fluid's state ([`force_digest`] for any
/// fluid); every mode must start from the state it was taken of (ADR 1567 D3).
pub fn run_point<F: Fluid>(
    fluid: &mut F,
    point: &OperatingPoint,
    modes: &[DrivenMode],
    s: &DriverSettings,
    digest: impl Fn(&F) -> Result<u64, String>,
) -> Result<PointResult, String> {
    let (steps, change) = converge_base(fluid, &s.base)?;
    fluid.checkpoint()?;
    let (start, time) = (digest(fluid)?, fluid.time());
    let mut out = Vec::with_capacity(modes.len());
    for m in modes {
        fluid.restore()?;
        if digest(fluid)? != start || fluid.time().to_bits() != time.to_bits() {
            return Err(format!(
                "mode '{}': the fluid did not come back to the bits of its base state",
                m.name
            ));
        }
        let mode = WallMode {
            shape: m.shape.clone(),
            shape_imag: m.shape_imag.clone(),
            amplitude: m.amplitude,
            omega: m.omega,
            steps_per_cycle: s.steps_per_cycle,
            cycles: s.cycles,
        };
        let result = drive_wall_mode(fluid, &mode, &[]).and_then(|h| mode_result(&h, m.modal_mass, s));
        out.push((m.name.clone(), result));
    }
    Ok(PointResult {
        point: point.clone(),
        base: BaseState {
            steps,
            change,
            digest: start,
        },
        modes: out,
    })
}

/// Every mode at every operating point: `build` gives the fluid of a point, `modes` its modes. One entry per point, in
/// order; a point that cannot be built or whose base state is not reached holds the reason, and the others go on.
pub fn run_points<F: Fluid>(
    points: &[OperatingPoint],
    s: &DriverSettings,
    mut build: impl FnMut(&OperatingPoint) -> Result<F, String>,
    mut modes: impl FnMut(&OperatingPoint, &F) -> Result<Vec<DrivenMode>, String>,
    digest: impl Fn(&F) -> Result<u64, String>,
) -> Vec<Result<PointResult, String>> {
    points
        .iter()
        .map(|p| {
            let mut one = || {
                let mut fluid = build(p)?;
                let list = modes(p, &fluid)?;
                run_point(&mut fluid, p, &list, s, &digest)
            };
            one().map_err(|e| format!("operating point '{}': {e}", p.name))
        })
        .collect()
}
