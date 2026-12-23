//! A steady run with a rotor that does not settle names an outlet with one pressure over all radii as a possible cause (F-1350,
//! ADR 1426). Behind a rotor the flow swirls and its pressure grows with the radius; an outlet that holds one pressure draws flow
//! back in, and the small fan of ADR 1402 then cycles for ever. Reads only: the residuals, the settings and the face flux.

use crate::case::Case;
use crate::rotor_rules::{sliding_frame, zone_cells};
use crate::sim::{get_b, get_f, get_s, get_v};
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::collections::{HashSet, VecDeque};

/// Iterations of each of the two spans that are compared: 2.5 times the longest cycle seen (ADR 1412).
pub const SPAN: usize = 500;
/// A run whose residuals stay at or below this has settled: between the settled and the cycling runs of ADR 1381 to 1412.
pub const LEVEL: f64 = 5e-4;
/// A run whose residuals fall faster than this from one span to the next is still on its way.
pub const FALL: f64 = 0.1;
/// Smallest inflow through the outlet, over its outflow, that counts.
pub const BACKFLOW: f64 = 1e-3;

/// The larger of the two flow residuals over the last two spans of a steady run.
#[derive(Debug, Clone, Default)]
pub struct Standing {
    last: VecDeque<f64>,
}

impl Standing {
    /// Takes one iteration.
    pub fn push(&mut self, res_u: f64, res_p: f64) {
        if self.last.len() == 2 * SPAN {
            self.last.pop_front();
        }
        // `max` would drop a NaN
        let sum = res_u + res_p;
        self.last
            .push_back(if sum.is_finite() { res_u.max(res_p) } else { f64::NAN });
    }

    /// The largest residual of the last span, if the run has not settled and no longer falls.
    pub fn level(&self) -> Option<f64> {
        if self.last.len() < 2 * SPAN || self.last.iter().any(|x| x.is_nan()) {
            return None;
        }
        let held = |skip: usize| self.last.iter().skip(skip).take(SPAN).copied().fold(0.0, f64::max);
        let now = held(SPAN);
        (now > LEVEL && now >= FALL * held(0)).then_some(now)
    }
}

/// The outlet that may keep a run from settling.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// Largest residual of the last [`SPAN`] iterations.
    pub level: f64,
    /// The outlet.
    pub patch: String,
    /// Settings path of the rotor.
    pub rotor: String,
    /// What enters through the patch over what leaves.
    pub backflow: f64,
    /// The settings that replace the velocity and pressure of the patch.
    pub keys: Vec<(&'static str, Value)>,
    /// The start of the case refuses the other outlet.
    pub start: bool,
}

impl Finding {
    /// The sentence for the user.
    pub fn message(&self) -> String {
        let keys: Vec<String> = self.keys.iter().map(|(k, v)| format!("{k} = {v}")).collect();
        let start = if self.start {
            " and initial.method = \"uniform\""
        } else {
            ""
        };
        format!(
            "the run has not settled: over its last {SPAN} iterations the residuals stand at up to {:.1e}; a possible cause is the \
             outlet '{}': it holds one pressure over all radii behind the rotor {}, where a swirling flow needs a pressure that \
             grows with the radius, and flow enters through it ({:.1} % of what leaves); try {}{start}, in place of velocity and \
             pressure of this patch (ADR 1402: a fan that cycled settled with it; ADR 1412: a cycle can have another cause)",
            self.level,
            self.patch,
            self.rotor,
            100.0 * self.backflow,
            keys.join(", ")
        )
    }

    /// The record of the `finish` event and of the status.
    pub fn to_json(&self) -> Value {
        json!({"patch": self.patch, "rotor": self.rotor, "backflow": self.backflow, "level": self.level,
               "message": self.message()})
    }
}

/// A rotor: settings path, rate, origin, unit axis, and the cells that a `rotating_frame` covers.
type Rotor = (String, f64, Vec3, Vec3, Option<HashSet<usize>>);

fn rotors(case: &Case, mesh: &Mesh) -> Vec<Rotor> {
    let mut out = Vec::new();
    for n in crate::sources::names(case) {
        let path = format!("sources.{n}");
        let at = |k: &str| format!("{path}.{k}");
        let (kind, rate) = (get_s(case, &at("type")), get_f(case, &at("angular_velocity")));
        let motion = get_s(case, &at("motion"));
        if !matches!(kind.as_str(), "rotating_frame" | "mrf") || (rate == 0.0 && motion.is_empty()) {
            continue;
        }
        let (axis, origin) = crate::motions::axis_and_origin(case, &motion).unwrap_or((
            get_v(case, &at("rotation_axis"), [0.0, 0.0, 1.0]),
            get_v(case, &at("rotation_origin"), [0.0; 3]),
        ));
        if vec3::norm(axis) == 0.0 {
            continue;
        }
        let cells = (kind == "rotating_frame" && motion.is_empty())
            .then(|| zone_cells(&case.get(&path).ok()?, mesh))
            .flatten();
        let cells = cells.map(|c| c.into_iter().collect());
        out.push((path, rate, origin, vec3::scale(axis, 1.0 / vec3::norm(axis)), cells));
    }
    if crate::sim::has_mesh_sliding(case) && !crate::sim::has_planar_sliding(case) {
        if let Some((_, origin, axis)) = sliding_frame(&case.tree.to_json()) {
            let rate = get_f(case, "mesh.sliding.angular_velocity");
            out.push(("mesh.sliding".into(), rate, origin, axis, None));
        }
    }
    out
}

/// Whether the patch is a ring about the axis, or a periodic sector of one.
fn is_ring(mesh: &Mesh, patch: &str, origin: Vec3, axis: Vec3) -> bool {
    let (mut lo, mut hi, mut area, mut along) = (f64::INFINITY, 0.0f64, 0.0, 0.0);
    for f in mesh.patch(patch).into_iter().flat_map(|p| p.faces()) {
        let s = mesh.face_area_vectors()[f];
        area += vec3::norm(s);
        along += vec3::dot(s, axis).abs();
        for &p in mesh.face_points(f) {
            let r = vec3::norm(vec3::cross(vec3::sub(mesh.points()[p], origin), axis));
            (lo, hi) = (lo.min(r), hi.max(r));
        }
    }
    let angle = mesh
        .patches()
        .iter()
        .find_map(|p| p.rotation.filter(|_| p.kind == PatchKind::Cyclic))
        .map_or(std::f64::consts::TAU, |r| r.angle.abs());
    let share = area / (0.5 * angle * (hi * hi - lo * lo));
    area > 0.0 && along >= 0.99 * area && lo > 0.01 * hi && (0.75..=1.05).contains(&share)
}

/// The one static pressure [Pa] that the patch holds, if it holds one.
fn one_pressure(case: &Case, patch: &str) -> Option<f64> {
    let p = |k: &str| format!("boundaries.{patch}.{k}");
    if get_b(case, "mixing_plane.enabled") && get_s(case, "mixing_plane.upstream_patch") == patch {
        return None;
    }
    match crate::bc_cat::kind(case, patch).as_str() {
        "none" if get_s(case, &p("velocity")) == "zero_gradient" && get_s(case, &p("pressure")) == "fixed" => {
            Some(get_f(case, "physics.rho") * get_f(case, &p("pressure_value")))
        }
        "pressure_outlet" if get_s(case, &p("pressure_average")) == "none" => Some(get_f(case, &p("bc_pressure"))),
        "opening" | "target_mass_flow_outlet" => Some(get_f(case, &p("bc_pressure"))),
        _ => None,
    }
}

/// Inflow over outflow of a patch that more leaves than enters.
fn backflow(mesh: &Mesh, patch: &str, flux: &[f64]) -> Option<f64> {
    let faces = mesh.patch(patch)?.faces();
    let (enters, leaves) = faces.fold((0.0, 0.0), |(i, o), f| (i + (-flux[f]).max(0.0), o + flux[f].max(0.0)));
    (leaves > enters).then(|| enters / leaves)
}

/// Whether the patch takes the settings `keys` in place of its velocity and pressure; `Some(true)`: with another start only.
fn takes(case: &Case, patch: &str, keys: &[(&'static str, Value)]) -> Option<bool> {
    let place = format!("boundaries.{patch}");
    let mut tried = case.clone();
    let old = case.get(&place).ok()?;
    for k in old.as_object()?.keys() {
        // the settings that the old condition alone reads
        if ["velocity", "pressure", "backflow", "prevent", "target"]
            .iter()
            .any(|p| k.starts_with(p))
        {
            let path = format!("{place}.{k}");
            let default = case.tree.schema_at(&path).ok()?.default_value();
            tried.tree.set(&path, default).ok()?;
        }
    }
    for (k, v) in keys {
        tried.tree.set(&format!("{place}.{k}"), v.clone()).ok()?;
    }
    let refused = |c: &Case| {
        let all = crate::bc_cat::check(c);
        all.iter().any(|d| d.path.starts_with(&format!("{place}.")))
    };
    if !refused(&tried) {
        return Some(false);
    }
    if get_s(case, "initial.method") != "potential" {
        return None;
    }
    tried.tree.set("initial.method", json!("uniform")).ok()?;
    (!refused(&tried)).then_some(true)
}

/// The outlet of a run that stands at `level` that may be the cause (ADR 1426 D2); `flux` is the flux of every face, outward on
/// the boundary.
pub fn find(case: &Case, mesh: &Mesh, flux: &[f64], level: f64) -> Option<Finding> {
    let rotors = rotors(case, mesh);
    let mut worst: Option<Finding> = None;
    for patch in case.tree.names("boundaries").unwrap_or_default() {
        let Some(pressure) = one_pressure(case, &patch) else {
            continue;
        };
        let Some(share) = backflow(mesh, &patch, flux).filter(|s| *s >= BACKFLOW) else {
            continue;
        };
        if worst.as_ref().is_some_and(|w| w.backflow >= share) {
            continue;
        }
        let Some((rotor, rate, origin, axis, cells)) = rotors.iter().find(|r| is_ring(mesh, &patch, r.2, r.3)) else {
            continue;
        };
        let mut keys = vec![
            ("bc_kind", json!("radial_equilibrium_outlet")),
            ("radial_reference", json!("area_average")),
            ("bc_pressure", json!(pressure)),
            ("swirl_axis", json!(axis)),
            ("swirl_origin", json!(origin)),
        ];
        let owner = mesh.owner();
        let inside = |c: &HashSet<usize>| {
            let p = mesh.patch(&patch);
            p.is_some_and(|p| p.faces().all(|f| c.contains(&owner[f])))
        };
        if cells.as_ref().is_some_and(inside) {
            keys.push(("radial_frame_rate", json!(rate)));
        }
        let Some(start) = takes(case, &patch, &keys) else {
            continue;
        };
        worst = Some(Finding {
            level,
            patch: patch.clone(),
            rotor: rotor.clone(),
            backflow: share,
            keys,
            start,
        });
    }
    worst
}
