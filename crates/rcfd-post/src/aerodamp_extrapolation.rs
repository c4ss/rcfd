//! Aerodynamic damping extrapolated over the time step (F-1440, ADR 1575 D6). The implicit Euler step of a moving-mesh flow
//! turns a part of the added mass into damping, of first order in the step. Every mode is therefore driven at `N` and at
//! `2 N` steps per cycle from one base state and the generalised force is `Z = 2 Z(2N) - Z(N)` (ADR 1265 D4), which removes
//! the first order. The second order stays.

use crate::aerodamp_points::{
    mode_result, run_point, BaseState, DrivenMode, DriverSettings, ModeResult, OperatingPoint,
};
use crate::solid_aerodamp::{drive_wall_mode, WallMode};
use rcfd_fv::cosim::Fluid;

/// The result of one mode over two time steps.
#[derive(Debug, Clone, PartialEq)]
pub struct Extrapolated {
    /// The run at `N` steps per cycle.
    pub coarse: ModeResult,
    /// The run at `2 N` steps per cycle.
    pub fine: ModeResult,
    /// Added mass `m_a`.
    pub added_mass: f64,
    /// Aerodynamic stiffness.
    pub stiffness: f64,
    /// Damping.
    pub damping: f64,
    /// Work of the fluid on the structure per cycle; negative when the fluid damps the mode.
    pub work_per_cycle: f64,
    /// Damping ratio `-W/(2 pi w^2 q0^2 M)` of these, `M` the modal mass plus `m_a`; positive when stable.
    pub damping_ratio: f64,
    /// The share of the damping ratio of `coarse` that came from its time step, `(zeta(N) - zeta)/zeta(N)`.
    pub step_share: f64,
    /// The same share of `fine`.
    pub step_share_fine: f64,
}

/// The results of one operating point over two time steps.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtrapolatedPoint {
    /// The point.
    pub point: OperatingPoint,
    /// Its base state, the start of all runs.
    pub base: BaseState,
    /// Every mode's name with its result, or why it has none.
    pub modes: Vec<(String, Result<Extrapolated, String>)>,
}

/// Extrapolates two results of the same mode, `fine` at half the time step of `coarse`.
pub fn extrapolate(coarse: &ModeResult, fine: &ModeResult) -> Result<Extrapolated, String> {
    let key = |r: &ModeResult| [r.omega, r.amplitude, r.modal_mass].map(f64::to_bits);
    if key(coarse) != key(fine) {
        return Err("extrapolation: the two results are not of the same motion and modal mass".into());
    }
    let to_zero = |of: fn(&ModeResult) -> f64| 2.0 * of(fine) - of(coarse);
    let added_mass = to_zero(|r| r.added_mass);
    let damping = to_zero(|r| r.damping);
    let moving = coarse.modal_mass + added_mass;
    if moving.is_nan() || moving <= 0.0 {
        return Err(format!(
            "extrapolation: the modal mass {:e} and the added mass {added_mass:e} must give a positive moving mass",
            coarse.modal_mass
        ));
    }
    let damping_ratio = damping / (2.0 * coarse.omega * moving);
    let share = |r: &ModeResult| (r.damping_ratio - damping_ratio) / r.damping_ratio;
    Ok(Extrapolated {
        added_mass,
        stiffness: to_zero(|r| r.stiffness),
        damping,
        work_per_cycle: to_zero(|r| r.work_per_cycle),
        damping_ratio,
        step_share: share(coarse),
        step_share_fine: share(fine),
        coarse: coarse.clone(),
        fine: fine.clone(),
    })
}

/// [`run_point`] at `s.steps_per_cycle` and at twice as many, both from the one base state, extrapolated.
pub fn run_point_extrapolated<F: Fluid>(
    fluid: &mut F,
    point: &OperatingPoint,
    modes: &[DrivenMode],
    s: &DriverSettings,
    digest: impl Fn(&F) -> Result<u64, String>,
) -> Result<ExtrapolatedPoint, String> {
    // its checkpoint is the base state
    let coarse = run_point(fluid, point, modes, s, &digest)?;
    let mut out = Vec::with_capacity(modes.len());
    for (m, (name, first)) in modes.iter().zip(coarse.modes) {
        fluid.restore()?;
        if digest(fluid)? != coarse.base.digest {
            return Err(format!(
                "mode '{name}': the fluid did not come back to the bits of its base state"
            ));
        }
        let mode = WallMode {
            shape: m.shape.clone(),
            shape_imag: m.shape_imag.clone(),
            amplitude: m.amplitude,
            omega: m.omega,
            steps_per_cycle: 2 * s.steps_per_cycle,
            cycles: s.cycles,
        };
        let both = first.and_then(|a| {
            let b = drive_wall_mode(fluid, &mode, &[]).and_then(|h| mode_result(&h, m.modal_mass, s))?;
            extrapolate(&a, &b)
        });
        out.push((name, both));
    }
    Ok(ExtrapolatedPoint {
        point: coarse.point,
        base: coarse.base,
        modes: out,
    })
}
