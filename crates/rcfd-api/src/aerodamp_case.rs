//! The aerodynamic-damping driver on a flow case and mapped mode shapes (F-1052, ADR 1567 D9): the flow case with the table
//! `[cosim]` at an operating point ([`flow_at`]), the modes of a solid case mapped to its wall ([`crate::mode_wall`],
//! [`driven_modes`]) and [`rcfd_post::aerodamp_points`] over both ([`run_case_points`]). Opt-in: nothing else calls this.
//!
//! The flow is that of `[cosim]`: incompressible and laminar. A rotation speed needs the rotating frame of the case
//! (F-1440, ADR 1575); displacements, shapes and forces are then in the frame's components.

use crate::case::{Case, Diagnostic};
use crate::cosim_case::{fluid_from_case, frame, Frame};
use crate::mode_wall::WallModes;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::{FlowWall, Fluid};
use rcfd_post::aerodamp_extrapolation::{run_point_extrapolated, ExtrapolatedPoint};
use rcfd_post::aerodamp_points::{
    digest_values, run_points, DrivenMode, DriverSettings, OperatingPoint, PointResult, DIGEST_START,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::f64::consts::PI;

/// The flow case at an operating point: the fixed velocity of every patch of `inflow` gets the point's inflow speed and
/// keeps its direction, and the rotating frame of the case gets the point's rotation speed, positive about the frame's axis.
///
/// The inflow is uniform in the laboratory: at a rotation speed the velocity in the frame is `U e - W x r`, written as the
/// velocity expressions of the patch. It is steady in the frame only along the axis; another direction is refused, and so
/// is a rotation speed for a case without a frame.
pub fn flow_at(case: &Case, inflow: &[&str], point: &OperatingPoint) -> Result<Case, String> {
    let turning = frame(case).map_err(joined)?;
    if point.rotation_speed != 0.0 && turning.is_none() {
        return Err(format!(
            "a rotation speed ({} rad/s) needs a rotating frame, which the case does not have: add a source of type rotating_frame",
            point.rotation_speed
        ));
    }
    if !point.rotation_speed.is_finite() {
        return Err("the rotation speed is not finite".into());
    }
    if !point.inflow_speed.is_finite() {
        return Err("the inflow speed is not finite".into());
    }
    let mut out = case.clone();
    if let Some(f) = &turning {
        if point.rotation_speed != f.speed {
            values_of_one_speed(case, inflow, f)?;
        }
        out.set(&f.speed_key, json!(point.rotation_speed))
            .map_err(|e| e.to_string())?;
    }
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
        if let Some(f) = &turning {
            let texts = if point.rotation_speed == 0.0 {
                [(); 3].map(|()| String::new())
            } else {
                let e = [given[0] / length, given[1] / length, given[2] / length];
                if point.inflow_speed != 0.0 && vec3::norm(vec3::cross(e, f.axis)) > 1e-9 {
                    return Err(format!(
                        "inflow patch '{patch}': the inflow direction {e:?} is not along the axis {:?} of the frame, so the flow is not steady in it",
                        f.axis
                    ));
                }
                swirling([new[0], new[1], new[2]], f, point.rotation_speed)
            };
            for (c, text) in ["x", "y", "z"].iter().zip(texts) {
                out.set(&key(&format!("velocity_expression_{c}")), json!(text))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(out)
}

/// The velocity `v` of the laboratory in the frame at `speed`, `v - W x (x - origin)`, as expressions of the position.
fn swirling(v: Vec3, f: &Frame, speed: f64) -> [String; 3] {
    let w = vec3::scale(f.axis, speed);
    let names = ["x", "y", "z"];
    std::array::from_fn(|c| {
        let (a, b) = ((c + 1) % 3, (c + 2) % 3);
        format!(
            "({:?} [m/s]) - ({:?} [1/s]) * ({} - ({:?} [m])) + ({:?} [1/s]) * ({} - ({:?} [m]))",
            v[c], w[a], names[b], f.origin[b], w[b], names[a], f.origin[a]
        )
    })
}

/// Refuses boundary values that hold at the frame speed of the case alone: they would stay when the point changes it.
fn values_of_one_speed(case: &Case, inflow: &[&str], f: &Frame) -> Result<(), String> {
    for patch in case.tree.names("boundaries").unwrap_or_default() {
        if inflow.contains(&patch.as_str()) {
            continue;
        }
        let b = format!("boundaries.{patch}");
        let rate = case.get(&format!("{b}.wall_rotation_rate")).ok();
        let written = |c: &&str| {
            let v = case.get(&format!("{b}.velocity_expression_{c}")).ok();
            v.is_some_and(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
        };
        if rate.and_then(|v| v.as_f64()).is_some_and(|r| r != 0.0) || ["x", "y", "z"].iter().any(written) {
            return Err(format!(
                "patch '{patch}': its velocity is written for the frame speed {} rad/s of the case and does not follow the operating point; name a wall at rest in the laboratory in sources.{}.laboratory_walls",
                f.speed, f.source
            ));
        }
    }
    Ok(())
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

/// [`run_case_points`] with every mode driven at `N` and at `2 N` steps per cycle and extrapolated to the time step zero
/// ([`run_point_extrapolated`]): the damping without the first-order part of the implicit Euler step, and that part.
pub fn run_case_points_extrapolated(
    case: &Case,
    inflow: &[&str],
    points: &[OperatingPoint],
    settings: &DriverSettings,
    mut modes: impl FnMut(&OperatingPoint) -> Result<WallModes, String>,
    amplitude: f64,
    keep: &[usize],
) -> Vec<Result<ExtrapolatedPoint, String>> {
    points
        .iter()
        .map(|p| {
            let mut one = || {
                let mut fluid = fluid_from_case(&flow_at(case, inflow, p)?).map_err(joined)?;
                let list = driven_modes(&modes(p)?, &fluid, amplitude, keep)?;
                run_point_extrapolated(&mut fluid, p, &list, settings, flow_digest)
            };
            one().map_err(|e: String| format!("operating point '{}': {e}", p.name))
        })
        .collect()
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
