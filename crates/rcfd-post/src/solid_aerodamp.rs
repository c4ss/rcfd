//! Aerodynamic damping and added mass of a mode by prescribed wall motion (the energy method). Declared by ADR 0440 (F-408,
//! the scaffold of ADR 0311); filled by ADR 0446 (the registration of F-421; design stub ADR 0324).
//!
//! The mode coordinate is prescribed as `q(t) = q0 sin(w t)` from `t = 0`; [`drive_mode`] moves the wall of a
//! `cosim::Fluid` in a mode shape through an `InterfaceMap` and records the generalised force `Q` (the fluid's force on the
//! structure projected on the mode by the transposed map, the power-conjugate of `q`). [`Harmonic::fit`] fits `Q ~ Q_m + Q_p
//! sin(w t) + Q_q cos(w t)` by least squares; [`periodic_response`] fits every cycle and refuses a history whose first
//! harmonic still changes from cycle to cycle. From the in-phase part `Q_p` and the quadrature part `Q_q`: the added mass
//! `Q_p/(w^2 q0)`, the damping `-Q_q/(w q0)`, the work per cycle `pi q0 Q_q` and the damping ratio `-W/(2 pi w^2 q0^2 m)` of
//! a mode of modal mass `m` (ADR 0446 D1).
//!
//! [`drive_wall_mode`] (F-1050, ADR 1265) takes the shape per wall point of the fluid, real or complex ([`WallMode`]), and
//! records the generalised force on that shape and on any further ones. With the fluid of a case (`[cosim]`,
//! `rcfd_api::cosim_case::fluid_from_case`) the interior of the mesh follows by the case's smoothing.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::{Fluid, InterfaceMap};
use std::f64::consts::PI;

/// The work package that fills this module; `None` once it has landed.
pub const PENDING: Option<&'static str> = None;

/// The fit `Q(t) ~ mean + in_phase sin(w t) + quadrature cos(w t)` of a force history against the motion `q0 sin(w t)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Harmonic {
    /// The mean `Q_m`.
    pub mean: f64,
    /// The part in phase with the displacement, `Q_p`.
    pub in_phase: f64,
    /// The part in phase with the velocity, `Q_q`.
    pub quadrature: f64,
}

fn finite_positive(what: &str, x: f64) -> Result<(), String> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err(format!(
            "aerodynamic damping: {what} must be positive and finite, got {x}"
        ))
    }
}

impl Harmonic {
    /// Least-squares fit of `values` at `times` (at least three samples) by a mean, `sin(omega t)` and `cos(omega t)`.
    /// On uniform samples that cover one period the result is the discrete Fourier coefficients.
    pub fn fit(times: &[f64], values: &[f64], omega: f64) -> Result<Harmonic, String> {
        finite_positive("the frequency", omega)?;
        if times.len() != values.len() {
            return Err(format!(
                "aerodynamic damping: {} times for {} values",
                times.len(),
                values.len()
            ));
        }
        if times.len() < 3 {
            return Err(format!(
                "aerodynamic damping: a fit needs at least 3 samples, got {}",
                times.len()
            ));
        }
        if !times.iter().chain(values).all(|x| x.is_finite()) {
            return Err("aerodynamic damping: a non-finite sample".into());
        }
        let mut a = [[0.0f64; 4]; 3];
        for (&t, &y) in times.iter().zip(values) {
            let b = [1.0, (omega * t).sin(), (omega * t).cos()];
            for i in 0..3 {
                for j in 0..3 {
                    a[i][j] += b[i] * b[j];
                }
                a[i][3] += b[i] * y;
            }
        }
        let x = solve3(a).ok_or("aerodynamic damping: the samples do not determine the harmonic (singular fit)")?;
        Ok(Harmonic {
            mean: x[0],
            in_phase: x[1],
            quadrature: x[2],
        })
    }

    /// Euclidean norm of the first harmonic `(in_phase, quadrature)`.
    pub fn amplitude(&self) -> f64 {
        self.in_phase.hypot(self.quadrature)
    }
}

/// Gaussian elimination with partial pivoting of a 3 x 3 system given as an augmented matrix.
fn solve3(mut a: [[f64; 4]; 3]) -> Option<[f64; 3]> {
    let scale = a.iter().flat_map(|r| r[..3].iter()).fold(0.0f64, |m, x| m.max(x.abs()));
    for k in 0..3 {
        let p = (k..3).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?;
        if a[p][k].abs() <= 1e-14 * scale {
            return None;
        }
        a.swap(k, p);
        for i in k + 1..3 {
            let f = a[i][k] / a[k][k];
            for j in k..4 {
                a[i][j] -= f * a[k][j];
            }
        }
    }
    let mut x = [0.0; 3];
    for k in (0..3).rev() {
        let s: f64 = (k + 1..3).map(|j| a[k][j] * x[j]).sum();
        x[k] = (a[k][3] - s) / a[k][k];
    }
    Some(x)
}

/// The work of the force `values` along the motion `q0 sin(omega t)` by the periodic trapezoid rule, `sum_j Q_j q0 omega
/// cos(omega t_j) dt` (uniform samples covering whole periods; exact for trigonometric polynomials of degree below the
/// number of samples per period less one).
pub fn trapezoid_work(times: &[f64], values: &[f64], q0: f64, omega: f64, dt: f64) -> f64 {
    times
        .iter()
        .zip(values)
        .map(|(&t, &y)| y * q0 * omega * (omega * t).cos() * dt)
        .sum()
}

/// The periodic response of a mode: the fit of the last cycle and the derived quantities (ADR 0446 D1).
#[derive(Debug, Clone, PartialEq)]
pub struct PeriodicResponse {
    /// Amplitude `q0` of the mode coordinate.
    pub amplitude: f64,
    /// Angular frequency `w` [rad/s].
    pub omega: f64,
    /// The fit of the last cycle.
    pub harmonic: Harmonic,
    /// The fit of every cycle.
    pub cycles: Vec<Harmonic>,
    /// `|H_C - H_{C-1}|/|H_C|` of the first harmonics of the last two cycles.
    pub cycle_change: f64,
}

impl PeriodicResponse {
    /// The in-phase part read as a mass, `Q_p/(w^2 q0)`.
    pub fn added_mass(&self) -> f64 {
        self.harmonic.in_phase / (self.omega * self.omega * self.amplitude)
    }

    /// The in-phase part read as a stiffness, `-Q_p/q0`.
    pub fn added_stiffness(&self) -> f64 {
        -self.harmonic.in_phase / self.amplitude
    }

    /// The damping `c = -Q_q/(w q0)` (positive when the fluid takes energy from the mode).
    pub fn damping(&self) -> f64 {
        -self.harmonic.quadrature / (self.omega * self.amplitude)
    }

    /// The impedance (force resisting the motion per velocity, `e^{i w t}` convention) `(c, w m_a)`: real and imaginary part.
    pub fn impedance(&self) -> (f64, f64) {
        (self.damping(), self.omega * self.added_mass())
    }

    /// The work of the fluid on the mode per cycle, `pi q0 Q_q` (negative when the fluid damps the mode).
    pub fn work_per_cycle(&self) -> f64 {
        PI * self.amplitude * self.harmonic.quadrature
    }

    /// The damping ratio of a mode of modal mass `modal_mass` (all the mass that moves with the mode), `-W/(2 pi w^2 q0^2
    /// m)`.
    pub fn damping_ratio(&self, modal_mass: f64) -> f64 {
        -self.work_per_cycle() / (2.0 * PI * self.omega * self.omega * self.amplitude * self.amplitude * modal_mass)
    }
}

/// The response of a history `values` sampled at `t_n = n dt`, `n = 1 ..= cycles steps_per_cycle`, `dt = 2 pi/(omega
/// steps_per_cycle)`, against the motion `amplitude sin(omega t)`: every cycle fitted; refused unless the first harmonic of
/// the last two cycles changes by at most `tolerance` relative, the error naming the change.
pub fn periodic_response(
    values: &[f64],
    steps_per_cycle: usize,
    amplitude: f64,
    omega: f64,
    tolerance: f64,
) -> Result<PeriodicResponse, String> {
    finite_positive("the amplitude", amplitude)?;
    finite_positive("the frequency", omega)?;
    finite_positive("the periodicity tolerance", tolerance)?;
    if steps_per_cycle < 8 {
        return Err(format!(
            "aerodynamic damping: at least 8 steps per cycle are needed, got {steps_per_cycle}"
        ));
    }
    let n_cycles = values.len() / steps_per_cycle;
    if n_cycles < 2 || values.len() != n_cycles * steps_per_cycle {
        return Err(format!(
            "aerodynamic damping: the history of {} samples is not at least 2 whole cycles of {steps_per_cycle} steps",
            values.len()
        ));
    }
    let dt = 2.0 * PI / (omega * steps_per_cycle as f64);
    let mut cycles = Vec::with_capacity(n_cycles);
    for c in 0..n_cycles {
        let range = c * steps_per_cycle..(c + 1) * steps_per_cycle;
        let times: Vec<f64> = range.clone().map(|n| (n + 1) as f64 * dt).collect();
        cycles.push(Harmonic::fit(&times, &values[range], omega)?);
    }
    let (last, prev) = (cycles[n_cycles - 1], cycles[n_cycles - 2]);
    let change = (last.in_phase - prev.in_phase).hypot(last.quadrature - prev.quadrature) / last.amplitude();
    if change.is_nan() || change > tolerance {
        return Err(format!(
            "aerodynamic damping: the force history is not periodic: the cycle-to-cycle change of the first harmonic between cycles {} and {} is {change:e} (tolerance {tolerance:e})",
            n_cycles - 1,
            n_cycles
        ));
    }
    Ok(PeriodicResponse {
        amplitude,
        omega,
        harmonic: last,
        cycles,
        cycle_change: change,
    })
}

/// A prescribed motion of the wall in a mode: `shape` (one vector per interface node of the map) times `amplitude
/// sin(omega t)`, over `cycles` cycles of `steps_per_cycle` steps.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeMotion {
    /// The mode shape on the interface nodes.
    pub shape: Vec<Vec3>,
    /// Amplitude `q0` of the mode coordinate.
    pub amplitude: f64,
    /// Angular frequency `w` [rad/s].
    pub omega: f64,
    /// Steps per cycle `N`.
    pub steps_per_cycle: usize,
    /// Number of cycles `C`.
    pub cycles: usize,
}

impl ModeMotion {
    /// The time step `2 pi/(w N)`.
    pub fn dt(&self) -> f64 {
        2.0 * PI / (self.omega * self.steps_per_cycle as f64)
    }

    /// The mode coordinate at `t`.
    pub fn q(&self, t: f64) -> f64 {
        self.amplitude * (self.omega * t).sin()
    }
}

/// The history of a prescribed mode motion.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeHistory {
    /// The motion.
    pub motion: ModeMotion,
    /// The generalised force `Q_n` at `t_n = n dt`, `n = 1 ..= C N`.
    pub generalised: Vec<f64>,
    /// The face forces at the end of the last step.
    pub last_face_forces: Vec<Vec3>,
    /// Cumulative work of the face forces along the face displacements (trapezoidal in each step) at `t_0 ..= t_{C N}`.
    pub face_work: Vec<f64>,
}

impl ModeHistory {
    /// The periodic response of the history (refused if not periodic within `tolerance`).
    pub fn response(&self, tolerance: f64) -> Result<PeriodicResponse, String> {
        periodic_response(
            &self.generalised,
            self.motion.steps_per_cycle,
            self.motion.amplitude,
            self.motion.omega,
            tolerance,
        )
    }
}

/// Moves the wall of `fluid` in the mode of `motion` through `map` (ADR 0446 D2). The fluid must start with its wall at
/// the reference position (`q(0) = 0`). Refuses a shape of the wrong length or non-finite, fewer than 8 steps per cycle or
/// 2 cycles, a non-positive or non-finite amplitude or frequency; an error of the fluid or the map stops the run naming the
/// step.
pub fn drive_mode(fluid: &mut dyn Fluid, map: &InterfaceMap, motion: &ModeMotion) -> Result<ModeHistory, String> {
    finite_positive("the amplitude", motion.amplitude)?;
    finite_positive("the frequency", motion.omega)?;
    if motion.shape.len() != map.n_nodes() {
        return Err(format!(
            "aerodynamic damping: the mode shape has {} vectors for {} interface nodes",
            motion.shape.len(),
            map.n_nodes()
        ));
    }
    if !motion.shape.iter().flatten().all(|x| x.is_finite()) {
        return Err("aerodynamic damping: a non-finite mode shape".into());
    }
    if motion.steps_per_cycle < 8 {
        return Err(format!(
            "aerodynamic damping: at least 8 steps per cycle are needed, got {}",
            motion.steps_per_cycle
        ));
    }
    if motion.cycles < 2 {
        return Err(format!(
            "aerodynamic damping: at least 2 cycles are needed, got {}",
            motion.cycles
        ));
    }
    let dt = motion.dt();
    let steps = motion.steps_per_cycle * motion.cycles;
    let at = |n: usize| -> Vec<Vec3> {
        let q = motion.q(n as f64 * dt);
        motion.shape.iter().map(|s| vec3::scale(*s, q)).collect()
    };
    let faces_of =
        |nodes: &[Vec3]| -> Result<Vec<Vec3>, String> { map.face_displacements(&map.displacement_to_points(nodes)?) };
    let mut generalised = Vec::with_capacity(steps);
    let mut face_work = Vec::with_capacity(steps + 1);
    face_work.push(0.0);
    let mut f_prev = fluid.forces()?;
    let mut d_prev = faces_of(&at(0))?;
    for n in 1..=steps {
        let nodes = at(n);
        let points = map
            .displacement_to_points(&nodes)
            .map_err(|e| format!("aerodynamic damping: step {n}: {e}"))?;
        let forces = fluid
            .advance(dt, &points)
            .map_err(|e| format!("aerodynamic damping: step {n}: {e}"))?;
        let nodal = map
            .forces_to_nodes(&forces)
            .map_err(|e| format!("aerodynamic damping: step {n}: {e}"))?;
        generalised.push(motion.shape.iter().zip(&nodal).map(|(s, f)| vec3::dot(*s, *f)).sum());
        let d = map
            .face_displacements(&points)
            .map_err(|e| format!("aerodynamic damping: step {n}: {e}"))?;
        let w: f64 = (0..d.len())
            .map(|i| {
                vec3::dot(
                    vec3::sub(d[i], d_prev[i]),
                    vec3::scale(vec3::add(f_prev[i], forces[i]), 0.5),
                )
            })
            .sum();
        face_work.push(face_work[n - 1] + w);
        d_prev = d;
        f_prev = forces;
    }
    Ok(ModeHistory {
        motion: motion.clone(),
        generalised,
        last_face_forces: f_prev,
        face_work,
    })
}

/// A prescribed motion of the wall in a mode given per wall point of the fluid (F-1050, ADR 1265 D1), real or complex:
/// `d_p(t) = amplitude [shape_p sin(omega t) + r(t) shape_imag_p cos(omega t)]`, the imaginary part of `(shape + i
/// shape_imag) amplitude e^{i omega t}`. `r` rises smoothly from 0 to 1 over the first cycle, so that the wall starts at the
/// reference.
#[derive(Debug, Clone, PartialEq)]
pub struct WallMode {
    /// The (real part of the) shape, one vector per wall point in the order of `Fluid::point_coordinates`.
    pub shape: Vec<Vec3>,
    /// The imaginary part of a complex shape.
    pub shape_imag: Option<Vec<Vec3>>,
    /// Amplitude `q0` of the mode coordinate.
    pub amplitude: f64,
    /// Angular frequency `w` [rad/s].
    pub omega: f64,
    /// Steps per cycle `N`.
    pub steps_per_cycle: usize,
    /// Number of cycles `C`.
    pub cycles: usize,
}

impl WallMode {
    /// The time step `2 pi/(w N)`.
    pub fn dt(&self) -> f64 {
        2.0 * PI / (self.omega * self.steps_per_cycle as f64)
    }

    /// The displacement of every wall point at `t_n = n dt`.
    pub fn displacements(&self, n: usize) -> Vec<Vec3> {
        let phase = self.omega * (n as f64 * self.dt());
        let q = self.amplitude * phase.sin();
        let Some(imag) = &self.shape_imag else {
            return self.shape.iter().map(|s| vec3::scale(*s, q)).collect();
        };
        let ramp = if n < self.steps_per_cycle {
            0.5 * (1.0 - (PI * n as f64 / self.steps_per_cycle as f64).cos())
        } else {
            1.0
        };
        let q_imag = self.amplitude * ramp * phase.cos();
        self.shape
            .iter()
            .zip(imag)
            .map(|(a, b)| vec3::add(vec3::scale(*a, q), vec3::scale(*b, q_imag)))
            .collect()
    }
}

/// The history of a wall driven by [`drive_wall_mode`].
#[derive(Debug, Clone, PartialEq)]
pub struct WallModeHistory {
    /// The motion.
    pub mode: WallMode,
    /// The generalised forces at `t_n = n dt`, `n = 1 ..= C N`, one history per shape: the mode's shape, its imaginary part
    /// if it has one, then the further projections.
    pub generalised: Vec<Vec<f64>>,
    /// The face forces at the end of the last step.
    pub last_face_forces: Vec<Vec3>,
    /// Cumulative work of the face forces along the face displacements (trapezoidal in each step) at `t_0 ..= t_{C N}`.
    pub face_work: Vec<f64>,
}

impl WallModeHistory {
    /// The periodic response of the generalised force `k` (refused if not periodic within `tolerance`). For a real mode
    /// `response(0, ..)` is the mode's added mass and damping.
    pub fn response(&self, k: usize, tolerance: f64) -> Result<PeriodicResponse, String> {
        let values = self.generalised.get(k).ok_or_else(|| {
            format!(
                "aerodynamic damping: no generalised force {k}, the history has {}",
                self.generalised.len()
            )
        })?;
        periodic_response(
            values,
            self.mode.steps_per_cycle,
            self.mode.amplitude,
            self.mode.omega,
            tolerance,
        )
    }

    /// The work of the fluid on the mode per cycle (negative when the fluid damps it): `pi q0 C_R` for a real shape, `pi q0
    /// (C_R - P_I)` for a complex one, `C_R` the quadrature part on the real shape and `P_I` the in-phase part on the
    /// imaginary one (ADR 1265 D1).
    pub fn work_per_cycle(&self, tolerance: f64) -> Result<f64, String> {
        let real = self.response(0, tolerance)?.work_per_cycle();
        if self.mode.shape_imag.is_none() {
            return Ok(real);
        }
        let imag = self.response(1, tolerance)?.harmonic.in_phase;
        Ok(real - PI * self.mode.amplitude * imag)
    }
}

/// Moves the wall of `fluid` in `mode`, given per wall point (ADR 1265 D1), and records the generalised force on the
/// mode's shape, on its imaginary part and on every shape of `projections`. A real shape gives the numbers of
/// [`drive_mode`] with the identity map. The fluid must start at rest with its wall at the reference position. Refuses a
/// shape of the wrong length or non-finite, fewer than 8 steps per cycle or 2 cycles, a non-positive or non-finite
/// amplitude or frequency; an error of the fluid stops the run naming the step.
pub fn drive_wall_mode(
    fluid: &mut dyn Fluid,
    mode: &WallMode,
    projections: &[Vec<Vec3>],
) -> Result<WallModeHistory, String> {
    finite_positive("the amplitude", mode.amplitude)?;
    finite_positive("the frequency", mode.omega)?;
    let n_points = fluid.point_coordinates().len();
    let check = |what: String, shape: &[Vec3]| {
        if shape.len() != n_points {
            return Err(format!(
                "aerodynamic damping: {what} has {} vectors for {n_points} wall points",
                shape.len()
            ));
        }
        if !shape.iter().flatten().all(|x| x.is_finite()) {
            return Err(format!("aerodynamic damping: {what} is not finite"));
        }
        Ok(())
    };
    check("the mode shape".into(), &mode.shape)?;
    if let Some(imag) = &mode.shape_imag {
        check("the imaginary part of the mode shape".into(), imag)?;
    }
    for (k, shape) in projections.iter().enumerate() {
        check(format!("projection {k}"), shape)?;
    }
    if mode.steps_per_cycle < 8 {
        return Err(format!(
            "aerodynamic damping: at least 8 steps per cycle are needed, got {}",
            mode.steps_per_cycle
        ));
    }
    if mode.cycles < 2 {
        return Err(format!(
            "aerodynamic damping: at least 2 cycles are needed, got {}",
            mode.cycles
        ));
    }
    let rows = (0..n_points).map(|p| vec![(p, 1.0)]).collect();
    let map = InterfaceMap::new(rows, n_points, fluid.face_points())?;
    let shapes: Vec<&Vec<Vec3>> = std::iter::once(&mode.shape)
        .chain(&mode.shape_imag)
        .chain(projections)
        .collect();
    let (dt, steps) = (mode.dt(), mode.steps_per_cycle * mode.cycles);
    let mut generalised = vec![Vec::with_capacity(steps); shapes.len()];
    let mut face_work = Vec::with_capacity(steps + 1);
    face_work.push(0.0);
    let mut f_prev = fluid.forces()?;
    let mut d_prev = map.face_displacements(&mode.displacements(0))?;
    for n in 1..=steps {
        let at_step = |e: String| format!("aerodynamic damping: step {n}: {e}");
        let points = mode.displacements(n);
        let forces = fluid.advance(dt, &points).map_err(at_step)?;
        let nodal = map.forces_to_nodes(&forces).map_err(at_step)?;
        for (history, shape) in generalised.iter_mut().zip(&shapes) {
            history.push(shape.iter().zip(&nodal).map(|(s, f)| vec3::dot(*s, *f)).sum());
        }
        let d = map.face_displacements(&points).map_err(at_step)?;
        let work: f64 = (0..d.len())
            .map(|i| {
                vec3::dot(
                    vec3::sub(d[i], d_prev[i]),
                    vec3::scale(vec3::add(f_prev[i], forces[i]), 0.5),
                )
            })
            .sum();
        face_work.push(face_work[n - 1] + work);
        d_prev = d;
        f_prev = forces;
    }
    Ok(WallModeHistory {
        mode: mode.clone(),
        generalised,
        last_face_forces: f_prev,
        face_work,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_complex_wall_mode_starts_at_the_reference_and_is_exact_after_the_first_cycle() {
        let mode = WallMode {
            shape: vec![[1.0, 0.0, 0.0]],
            shape_imag: Some(vec![[0.0, 2.0, 0.0]]),
            amplitude: 0.5,
            omega: 3.0,
            steps_per_cycle: 16,
            cycles: 3,
        };
        assert_eq!(mode.displacements(0), vec![[0.0; 3]]);
        // the first step of the imaginary part is of second order in the step, not a jump
        assert!(mode.displacements(1)[0][1] < 0.02);
        for n in 16..=48 {
            let phase = 2.0 * PI * n as f64 / 16.0;
            let d = mode.displacements(n)[0];
            assert!((d[0] - 0.5 * phase.sin()).abs() < 1e-14 && (d[1] - phase.cos()).abs() < 1e-14);
        }
    }
}
