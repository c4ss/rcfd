//! Plausibility rules for rotor set-ups (F-1033, ADR 1083), reported by `validate_case`.
//!
//! The rules read facts this module computes from the case and its mesh: the length of the mesh's import sidecar
//! (ADR 1083 D2), the rotors (rotating sources and the sliding rotor, keyed by their settings path, D3 to D6) and the
//! uniform vectors of a periodic sector (gravity and uniform inflow, keyed by their settings path, D5). Codes RP101 to
//! RP105; `check` is `rotor`. Nothing is written; the only file read beyond the case is the sidecar
//! `<mesh.file>.import.json`, through the caller's `confine`.

use crate::rules::Severity;
use crate::validate_case::Input;
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The suffix of a mesh's import sidecar (F-1024, ADR 0990: `SIDECAR_SUFFIX` of rcfd-workspace).
pub const SIDECAR_SUFFIX: &str = ".import.json";

/// The length units whose factor is known (ADR 0990 D1, `unknown` aside).
const UNITS: [&str; 4] = ["m", "cm", "mm", "in"];

fn walk<'v>(v: &'v Value, path: &str) -> Option<&'v Value> {
    path.split('.').try_fold(v, |v, k| v.as_object()?.get(k))
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// The part of `v` normal to the unit axis `a` (ADR 1083 D5).
fn off_axis(v: [f64; 3], a: [f64; 3]) -> [f64; 3] {
    let s = dot(v, a);
    [v[0] - s * a[0], v[1] - s * a[1], v[2] - s * a[2]]
}

/// The case file as written (TOML or JSON), for what the file writes.
fn raw_of(text: &str, is_json: bool) -> Value {
    let v: Option<Value> = if is_json {
        serde_json::from_str(text).ok()
    } else {
        toml::from_str(text).ok()
    };
    v.unwrap_or(Value::Null)
}

/// The largest distance from the axis line (origin `o`, unit direction `a`) of a node of the cells (ADR 1083 D4).
fn radius(mesh: &Mesh, cells: &[usize], o: [f64; 3], a: [f64; 3]) -> Option<f64> {
    let pts = mesh.points();
    let mut r: Option<f64> = None;
    for &c in cells {
        for &f in mesh.cell_faces(c) {
            for &p in mesh.face_points(f) {
                let d = [pts[p][0] - o[0], pts[p][1] - o[1], pts[p][2] - o[2]];
                let x = norm(off_axis(d, a));
                r = Some(r.map_or(x, |m: f64| m.max(x)));
            }
        }
    }
    r
}

/// The facts of the length rule (ADR 1083 D2).
#[derive(Debug, Clone, PartialEq)]
pub struct Length {
    /// The sidecar's `length_unit`.
    pub unit: String,
    /// The case file writes `mesh.scale`.
    pub explicit_scale: bool,
    /// The mesh's largest bounding-box side in metres (a known unit and a mesh).
    pub extent_m: Option<f64>,
}

/// The facts of one rotor (ADR 1083 D3, D4, D6).
#[derive(Debug, Clone, PartialEq)]
pub struct Rotor {
    /// Its settings path (`sources.<n>` or `mesh.sliding`).
    pub key: String,
    /// The case file writes its axis.
    pub axis_written: bool,
    /// The case file writes its angular velocity.
    pub omega_written: bool,
    /// The angular velocity is written as a plain number.
    pub omega_plain: bool,
    /// The angular velocity, rad/s.
    pub omega: f64,
    /// The largest distance of its cells' nodes from its axis.
    pub radius: Option<f64>,
    /// The time step of a transient run.
    pub dt: Option<f64>,
}

impl Rotor {
    fn tip_rad(&self) -> Option<f64> {
        Some(self.omega.abs() * self.radius?)
    }
    fn tip_rpm(&self) -> Option<f64> {
        let rpm = rcfd_core::units::Unit::parse("rpm").map_or(f64::NAN, |u| u.to_si(1.0));
        Some(self.omega.abs() * rpm * self.radius?)
    }
    fn deg_per_step(&self) -> Option<f64> {
        Some((self.omega * self.dt?).abs().to_degrees())
    }
}

/// A uniform vector of a periodic sector (ADR 1083 D5).
#[derive(Debug, Clone, PartialEq)]
pub struct SectorVector {
    /// Its settings path.
    pub key: String,
    /// The length of its part normal to the axis over its length.
    pub perp: f64,
    /// The sector's unit axis.
    pub axis: [f64; 3],
    /// The periodic patch.
    pub patch: String,
}

/// The facts of a case (ADR 1083 D2 to D6).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Facts {
    /// The sidecar's length, when the mesh is a file with a sidecar.
    pub length: Option<Length>,
    /// The rotors, by key.
    pub rotors: Vec<Rotor>,
    /// The uniform vectors of a periodic sector, by key.
    pub sector_vectors: Vec<SectorVector>,
}

fn length(input: &Input, settings: &Value, raw: &Value, mesh: Option<&Mesh>) -> Option<Length> {
    if text_of(walk(settings, "mesh.source")) != "file" {
        return None;
    }
    let file = text_of(walk(settings, "mesh.file"));
    let side = format!("{file}{SIDECAR_SUFFIX}");
    (input.confine)("mesh.file", &side).ok()?;
    let path = if Path::new(&side).is_absolute() {
        PathBuf::from(&side)
    } else {
        input.base_dir.join(&side)
    };
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let unit = doc.get("length_unit")?.as_str()?.to_string();
    let mut extent_m = None;
    if let (Some(m), true) = (mesh, UNITS.contains(&unit.as_str())) {
        let factor = rcfd_core::units::Unit::parse(&unit).ok()?.to_si(1.0);
        let pts = m.points();
        if !pts.is_empty() {
            let side_max = (0..3)
                .map(|i| {
                    let lo = pts.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
                    let hi = pts.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
                    hi - lo
                })
                .fold(0.0, f64::max);
            extent_m = Some(side_max * factor);
        }
    }
    Some(Length {
        unit,
        explicit_scale: walk(raw, "mesh.scale").is_some(),
        extent_m,
    })
}

/// The cells of a source's zone (ADR 1083 D4); `None` for a register or a missing zone.
fn zone_cells(src: &Value, mesh: &Mesh) -> Option<Vec<usize>> {
    match text_of(src.get("zone")).as_str() {
        "all" => Some((0..mesh.n_cells()).collect()),
        "box" => {
            let (lo, hi) = (vec3(src.get("box_min"))?, vec3(src.get("box_max"))?);
            let cc = mesh.cell_centres();
            Some(
                (0..mesh.n_cells())
                    .filter(|&c| (0..3).all(|i| cc[c][i] >= lo[i] && cc[c][i] <= hi[i]))
                    .collect(),
            )
        }
        "cell_zone" => Some(mesh.cell_zone(&text_of(src.get("cell_zone")))?.ids.clone()),
        _ => None,
    }
}

fn rotors(settings: &Value, raw: &Value, mesh: Option<&Mesh>) -> Vec<Rotor> {
    let mut out = Vec::new();
    if let Some(srcs) = walk(settings, "sources").and_then(Value::as_object) {
        for (n, s) in srcs {
            if !matches!(text_of(s.get("type")).as_str(), "rotating_frame" | "mrf") {
                continue;
            }
            let key = format!("sources.{n}");
            let o = vec3(s.get("rotation_origin")).unwrap_or([0.0; 3]);
            let ax = vec3(s.get("rotation_axis")).unwrap_or([0.0, 0.0, 1.0]);
            let radius = match (mesh, norm(ax) > 0.0) {
                (Some(m), true) => {
                    let a = ax.map(|x| x / norm(ax));
                    zone_cells(s, m).and_then(|c| radius(m, &c, o, a))
                }
                _ => None,
            };
            let raw_omega = walk(raw, &format!("{key}.angular_velocity"));
            out.push(Rotor {
                axis_written: walk(raw, &format!("{key}.rotation_axis")).is_some(),
                omega_written: raw_omega.is_some(),
                omega_plain: raw_omega.is_some_and(Value::is_number),
                omega: s.get("angular_velocity").and_then(Value::as_f64).unwrap_or(0.0),
                radius,
                dt: None,
                key,
            });
        }
    }
    if walk(raw, "mesh.sliding").is_some() && walk(raw, "mesh.sliding.planar").is_none() {
        let transient = matches!(text_of(walk(settings, "solver.algorithm")).as_str(), "piso" | "pimple");
        let raw_omega = walk(raw, "mesh.sliding.angular_velocity");
        out.push(Rotor {
            key: "mesh.sliding".into(),
            // the sliding rotor's axis is +z through the origin, fixed by its generator (ADR 1083 D3)
            axis_written: true,
            omega_written: raw_omega.is_some(),
            omega_plain: raw_omega.is_some_and(Value::is_number),
            omega: walk(settings, "mesh.sliding.angular_velocity")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
            radius: mesh.and_then(|m| radius(m, &m.cell_zone("rotor")?.ids, [0.0; 3], [0.0, 0.0, 1.0])),
            dt: walk(settings, "solver.dt")
                .and_then(Value::as_f64)
                .filter(|_| transient),
        });
    }
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

fn sector_vectors(settings: &Value, mesh: Option<&Mesh>) -> Vec<SectorVector> {
    let mut out = Vec::new();
    let Some(m) = mesh else { return out };
    let Some((patch, rot)) = m.patches().iter().find_map(|p| match (&p.kind, &p.rotation) {
        (PatchKind::Cyclic, Some(r)) => Some((p.name.clone(), *r)),
        _ => None,
    }) else {
        return out;
    };
    if norm(rot.axis) == 0.0 {
        return out;
    }
    let axis = rot.axis.map(|x| x / norm(rot.axis));
    let mut check = |key: String, v: [f64; 3]| {
        let n = norm(v);
        if n > 0.0 {
            out.push(SectorVector {
                key,
                perp: norm(off_axis(v, axis)) / n,
                axis,
                patch: patch.clone(),
            });
        }
    };
    if let Some(g) = vec3(walk(settings, "physics.gravity")) {
        check("physics.gravity".into(), g);
    }
    if let Some(bs) = walk(settings, "boundaries").and_then(Value::as_object) {
        for (b, bv) in bs {
            let kind = text_of(bv.get("velocity"));
            let expr = ["x", "y", "z"].iter().any(|c| {
                bv.get(format!("velocity_expression_{c}").as_str())
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty())
            });
            if matches!(kind.as_str(), "fixed" | "freestream") && !expr {
                if let Some(v) = vec3(bv.get("velocity_value")) {
                    check(format!("boundaries.{b}.velocity_value"), v);
                }
            }
        }
    }
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

/// The facts of a case (ADR 1083 D2 to D6).
pub fn facts(input: &Input, settings: &Value, mesh: Option<&Mesh>) -> Facts {
    let raw = raw_of(input.text, input.is_json);
    Facts {
        length: length(input, settings, &raw, mesh),
        rotors: rotors(settings, &raw, mesh),
        sector_vectors: sector_vectors(settings, mesh),
    }
}

/// A finite number (a number that is not finite fails every comparison).
fn fin(x: Option<f64>) -> Option<f64> {
    x.filter(|x| x.is_finite())
}

fn num(x: Option<f64>) -> String {
    fin(x).map_or_else(|| "?".into(), |x| format!("{x:.4}"))
}

/// One rotor diagnostic: code, severity, path, message (with its numbers, ADR 1083 D7).
#[derive(Debug, Clone, PartialEq)]
pub struct RotorDiagnostic {
    /// `RP101` to `RP105`.
    pub code: &'static str,
    /// RP101 is an error, the others warnings.
    pub severity: Severity,
    /// Settings path.
    pub path: String,
    /// What is wrong, with the numbers.
    pub message: String,
}

/// The rotor rules on the facts (ADR 1083 D1), sorted by (severity, code, path).
pub fn evaluate(f: &Facts) -> Vec<RotorDiagnostic> {
    let mut out = Vec::new();
    let mut push = |code, severity, path: String, message: String| {
        out.push(RotorDiagnostic {
            code,
            severity,
            path,
            message,
        })
    };
    if let Some(l) = f.length.as_ref().filter(|l| !l.explicit_scale) {
        let unknown = !UNITS.contains(&l.unit.as_str());
        let e = fin(l.extent_m);
        if unknown || e.is_some_and(|e| !(1e-3..=1e3).contains(&e)) {
            let numbers = match l.extent_m {
                Some(e) => format!(" (length_unit {}, extent {} m)", l.unit, num(Some(e))),
                None => format!(" (length_unit {})", l.unit),
            };
            let message = if unknown {
                "the mesh's import sidecar gives no length unit (length_unit unknown) and the case writes no mesh.scale, so the coordinates are read as metres unchecked"
            } else {
                "the mesh's extent in the length unit its import sidecar states lies outside 1e-3 m to 1e3 m and the case writes no mesh.scale"
            };
            push(
                "RP101",
                Severity::Error,
                "mesh.file".into(),
                format!("{message}{numbers}"),
            );
        }
    }
    for r in &f.rotors {
        let k = &r.key;
        if !r.axis_written {
            push(
                "RP102",
                Severity::Warning,
                format!("{k}.rotation_axis"),
                format!("{k}: the rotation axis is not written, so the default +z and the right-hand rule fix the sense of rotation"),
            );
        } else if !r.omega_written {
            push(
                "RP102",
                Severity::Warning,
                format!("{k}.angular_velocity"),
                format!("{k}: the angular velocity is not written, so its sign (the sense of rotation) is not set"),
            );
        }
    }
    for r in &f.rotors {
        let (rpm, rad) = (fin(r.tip_rpm()), fin(r.tip_rad()));
        if r.omega_plain && rpm.is_some_and(|t| (5.0..=102.0).contains(&t)) && rad.is_some_and(|t| t > 102.0) {
            push(
                "RP103",
                Severity::Warning,
                format!("{}.angular_velocity", r.key),
                format!(
                    "{}: the angular velocity is read as rad/s and gives a tip speed above 102 m/s (tip Mach number 0.3 in air); read as rpm it gives a tip speed of 5 to 102 m/s (radius {} m: {} m/s read as rad/s, {} m/s read as rpm)",
                    r.key,
                    num(r.radius),
                    num(r.tip_rad()),
                    num(r.tip_rpm())
                ),
            );
        }
    }
    for s in &f.sector_vectors {
        if fin(Some(s.perp)).is_some_and(|p| p > 1e-6) {
            push(
                "RP104",
                Severity::Warning,
                s.key.clone(),
                format!(
                    "{}: the mesh is a periodic sector, and this uniform vector is not parallel to the sector's axis, so it is not periodic under the sector's rotation (normal part {} of the vector; axis {} of the periodic patch '{}')",
                    s.key,
                    num(Some(s.perp)),
                    json!(s.axis),
                    s.patch
                ),
            );
        }
    }
    let sliding = f.rotors.iter().find(|r| r.key == "mesh.sliding");
    for r in &f.rotors {
        if r.dt.is_some() && fin(r.deg_per_step()).is_some_and(|d| d > 5.0) {
            push(
                "RP105",
                Severity::Warning,
                "solver.dt".into(),
                format!(
                    "{}: the rotor turns more than 5 degrees per time step (Ellis et al. 2023, arXiv:2305.03840, section II-C.1) ({} degrees per step)",
                    r.key,
                    num(sliding.and_then(Rotor::deg_per_step))
                ),
            );
        }
    }
    out.sort_by(|a, b| (a.severity, a.code, &a.path).cmp(&(b.severity, b.code, &b.path)));
    out
}

fn suggestion(code: &str) -> &'static str {
    match code {
        "RP101" => "write mesh.scale (1 for metres), or import the mesh again with its length_unit (m, cm, mm or in)",
        "RP102" => "write rotation_axis and a signed angular_velocity (right-handed about the axis)",
        "RP103" => "write the rate with its unit, e.g. \"3000 rpm\", or check the value in rad/s",
        "RP104" => "put gravity and the inflow along the sector's axis, or model the full annulus",
        _ => "lower solver.dt so that the rotor turns at most 5 degrees per step",
    }
}

/// The rotor rules' diagnostics in `validate_case`'s form (ADR 1007 D9; ADR 1083 D1, D7).
pub fn diagnostics(input: &Input, settings: &Value, mesh: Option<&Mesh>) -> Vec<Value> {
    evaluate(&facts(input, settings, mesh))
        .into_iter()
        .map(|d| {
            let mut v = json!({"code": d.code, "severity": d.severity.name(), "check": "rotor", "path": d.path,
                               "region": Value::Null, "message": d.message, "suggestion": suggestion(d.code)});
            if !input.is_json {
                if let Some(l) = crate::case::locate_line(input.text, &d.path) {
                    v["line"] = json!(l);
                }
            }
            v
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1083 U1: RP101 is an error and the others warnings, and the window of D2 holds on hand-made facts.
    #[test]
    fn u1_severities_and_the_window_hold() {
        let fires = |extent: f64| {
            let f = Facts {
                length: Some(Length {
                    unit: "m".into(),
                    explicit_scale: false,
                    extent_m: Some(extent),
                }),
                ..Facts::default()
            };
            evaluate(&f)
                .iter()
                .filter(|d| d.code == "RP101" && d.severity == Severity::Error)
                .count()
        };
        let all = Facts {
            length: Some(Length {
                unit: "unknown".into(),
                explicit_scale: false,
                extent_m: None,
            }),
            rotors: vec![Rotor {
                key: "r".into(),
                axis_written: false,
                omega_written: false,
                omega_plain: true,
                omega: 200.0,
                radius: Some(1.0),
                dt: Some(1.0),
            }],
            sector_vectors: vec![SectorVector {
                key: "physics.gravity".into(),
                perp: 1.0,
                axis: [0.0, 0.0, 1.0],
                patch: "p".into(),
            }],
        };
        let sev: Vec<(&str, &str)> = evaluate(&all).iter().map(|d| (d.code, d.severity.name())).collect();
        println!(
            "U1: extents 2e3 {} 5e-4 {} 0.5 {}; severities {sev:?}",
            fires(2e3),
            fires(5e-4),
            fires(0.5)
        );
        assert_eq!((fires(2e3), fires(5e-4), fires(0.5)), (1, 1, 0));
        let want = vec![
            ("RP101", "error"),
            ("RP102", "warning"),
            ("RP103", "warning"),
            ("RP104", "warning"),
            ("RP105", "warning"),
        ];
        assert_eq!(sev, want);
    }
}
