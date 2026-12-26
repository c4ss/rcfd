//! The aerodynamic-damping driver on a flow case and mapped mode shapes (F-1052, ADR 1567 D9): the flow case with the table
//! `[cosim]` at an operating point ([`flow_at`]), the modes of a solid case mapped to its wall ([`crate::mode_wall`],
//! [`driven_modes`]) and [`rcfd_post::aerodamp_points`] over both ([`run_case_points`]). Opt-in: nothing else calls this.
//!
//! The flow is that of `[cosim]`: incompressible and laminar, without a rotating frame. An operating point with a rotation
//! speed is therefore refused here; the driver itself takes one with any other fluid.

use crate::case::{Case, Diagnostic};
use crate::cosim_case::fluid_from_case;
use crate::mode_wall::WallModes;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::{FlowWall, Fluid};
use rcfd_post::aerodamp_points::{
    digest_values, run_points, DrivenMode, DriverSettings, OperatingPoint, PointResult, DIGEST_START,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::f64::consts::PI;

/// The flow case at an operating point: the fixed velocity of every patch of `inflow` gets the point's inflow speed and
/// keeps its direction.
pub fn flow_at(case: &Case, inflow: &[&str], point: &OperatingPoint) -> Result<Case, String> {
    if point.rotation_speed != 0.0 {
        return Err(format!(
            "a rotation speed ({} rad/s) needs a rotating frame, which the fluid of [cosim] does not have",
            point.rotation_speed
        ));
    }
    if !point.inflow_speed.is_finite() {
        return Err("the inflow speed is not finite".into());
    }
    let mut out = case.clone();
    for patch in inflow {
        let key = |k: &str| format!("boundaries.{patch}.{k}");
        if case
            .get(&key("velocity"))
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .as_deref()
            != Some("fixed")
        {
            return Err(format!("inflow patch '{patch}': the case has no fixed velocity there"));
        }
        let given: Vec<f64> = case
            .get(&key("velocity_value"))
            .ok()
            .and_then(|v| v.as_array().map(|a| a.iter().filter_map(Value::as_f64).collect()))
            .unwrap_or_default();
        let length = given.iter().map(|x| x * x).sum::<f64>().sqrt();
        if given.len() != 3 || !(length.is_finite() && length > 0.0) {
            return Err(format!(
                "inflow patch '{patch}': velocity_value {given:?} gives no direction"
            ));
        }
        let new: Vec<f64> = given.iter().map(|x| x / length * point.inflow_speed).collect();
        out.set(&key("velocity_value"), json!(new)).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// The mapped modes `keep` (positions in `modes`) as modes of `fluid`: the shapes in the order of the fluid's wall points,
/// matched by their coordinates, `w = 2 pi f`, and the modal mass 1 of a mass-normalised mode.
pub fn driven_modes(
    modes: &WallModes,
    fluid: &dyn Fluid,
    amplitude: f64,
    keep: &[usize],
) -> Result<Vec<DrivenMode>, String> {
    let bits = |p: &Vec3| p.map(f64::to_bits);
    let at: HashMap<[u64; 3], usize> = modes.points.iter().enumerate().map(|(i, p)| (bits(p), i)).collect();
    let wall = fluid.point_coordinates();
    if wall.len() != modes.points.len() || at.len() != wall.len() {
        return Err(format!(
            "mode shapes: {} points of patch '{}' ({} distinct) for {} wall points of the fluid",
            modes.points.len(),
            modes.patch,
            at.len(),
            wall.len()
        ));
    }
    let order: Vec<usize> = wall
        .iter()
        .map(|p| {
            at.get(&bits(p)).copied().ok_or_else(|| {
                format!(
                    "mode shapes: the fluid's wall point {p:?} is not a point of patch '{}'",
                    modes.patch
                )
            })
        })
        .collect::<Result<_, _>>()?;
    let sorted = |s: &[Vec3]| order.iter().map(|&i| s[i]).collect::<Vec<Vec3>>();
    keep.iter()
        .map(|&k| {
            let shape = modes
                .re
                .get(k)
                .ok_or_else(|| format!("mode shapes: no mode at position {k} of {}", modes.re.len()))?;
            Ok(DrivenMode {
                name: format!("mode {}", modes.index[k] + 1),
                shape: sorted(shape),
                shape_imag: modes.im.as_ref().map(|im| sorted(&im[k])),
                omega: 2.0 * PI * modes.frequencies[k],
                modal_mass: 1.0,
                amplitude,
            })
        })
        .collect()
}

/// A digest of the flow's state: time, velocity, pressure, face fluxes and mesh points.
pub fn flow_digest(fluid: &FlowWall) -> Result<u64, String> {
    let f = &fluid.flow;
    let mut h = digest_values(DIGEST_START, [f.time]);
    h = digest_values(h, f.u.values.iter().flatten().copied());
    h = digest_values(h, f.p.values.iter().copied());
    h = digest_values(h, f.phi.iter().copied());
    Ok(digest_values(h, f.geom.mesh.points().iter().flatten().copied()))
}

fn joined(errs: Vec<Diagnostic>) -> String {
    let each: Vec<String> = errs.iter().map(|d| format!("{}: {}", d.path, d.message)).collect();
    each.join("; ")
}

/// The driver on a flow case: every point through [`flow_at`] and `cosim_case::fluid_from_case`, its modes from `modes` (the
/// mapped modes at the point, which may depend on its speeds), all of `keep` at `amplitude`.
pub fn run_case_points(
    case: &Case,
    inflow: &[&str],
    points: &[OperatingPoint],
    settings: &DriverSettings,
    mut modes: impl FnMut(&OperatingPoint) -> Result<WallModes, String>,
    amplitude: f64,
    keep: &[usize],
) -> Vec<Result<PointResult, String>> {
    run_points(
        points,
        settings,
        |p| fluid_from_case(&flow_at(case, inflow, p)?).map_err(joined),
        |p, fluid: &FlowWall| driven_modes(&modes(p)?, fluid, amplitude, keep),
        flow_digest,
    )
}

/// The largest wall displacement of a driven mode, m.
pub fn largest_displacement(mode: &DrivenMode) -> f64 {
    let none = Vec::new();
    let imag = mode.shape_imag.as_ref().unwrap_or(&none);
    let square = |k: usize| {
        let i = imag.get(k).copied().unwrap_or(vec3::ZERO);
        vec3::dot(mode.shape[k], mode.shape[k]) + vec3::dot(i, i)
    };
    mode.amplitude * (0..mode.shape.len()).map(square).fold(0.0, f64::max).sqrt()
}
