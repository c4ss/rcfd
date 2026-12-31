//! Plausibility rules for rotor set-ups (F-1033, ADR 1083), reported by `validate_case`.
//!
//! The rules are data in the F-240 format (`rules/rotor_rules.json`, format `rcfd-setup-rules` version 1), evaluated by
//! [`crate::rules::RuleSet`] unchanged. This module computes the facts they read, passed as the `$mesh` context:
//! `length` (the mesh's import sidecar, ADR 1083 D2), `rotors` (rotating sources and the sliding rotor, keyed by their
//! settings path, D3 to D6) and `sector_vectors` (gravity and uniform inflow of a periodic sector, keyed by their
//! settings path, D5). Codes RP101 to RP105; `check` is `rotor`. F-1345 (ADR 1419) adds RP106 from a rule file of its
//! own, `rules/rotor_outlet_rules.json`, with the facts `outlets`: annular outlets with one pressure behind a rotor. Nothing is written; the only file read beyond the case
//! is the sidecar `<mesh.file>.import.json`, through the caller's `confine`.

use crate::rules::{RuleDiagnostic, RuleSet};
use crate::validate_case::Input;
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The rotor rule set (ADR 1083 D1).
pub const ROTOR_RULES: &str = include_str!("../rules/rotor_rules.json");

/// The rule on a rotor's outlet, RP106 (F-1345, ADR 1419).
pub const OUTLET_RULES: &str = include_str!("../rules/rotor_outlet_rules.json");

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

/// The facts of the length rule (ADR 1083 D2), or `None` where there is no sidecar.
fn length(input: &Input, settings: &Value, raw: &Value, mesh: Option<&Mesh>) -> Option<Value> {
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
    let mut v = json!({"sidecar": true, "unit": unit,
                       "explicit_scale": walk(raw, "mesh.scale").is_some()});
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
            v["extent_m"] = json!(side_max * factor);
        }
    }
    Some(v)
}

/// Whether RP101 would fire for want of a unit (F-1685, ADR 1769 D4): the mesh file's import sidecar states none, and the
/// case does not write `mesh.scale`.
pub fn unit_not_stated(input: &Input, settings: &Value) -> bool {
    let raw = raw_of(input.text, input.is_json);
    length(input, settings, &raw, None)
        .is_some_and(|l| l["explicit_scale"] == false && !UNITS.contains(&text_of(l.get("unit")).as_str()))
}

/// The facts of one rotor (ADR 1083 D3, D4, D6).
fn rotor(omega: f64, raw_omega: Option<&Value>, axis_written: bool, r: Option<f64>, transient: Option<f64>) -> Value {
    let mut v = json!({"axis_written": axis_written, "omega_written": raw_omega.is_some(),
                       "omega_plain": raw_omega.is_some_and(Value::is_number), "omega": omega,
                       "transient": transient.is_some()});
    if let Some(r) = r {
        let rpm = rcfd_core::units::Unit::parse("rpm").map_or(f64::NAN, |u| u.to_si(1.0));
        v["radius"] = json!(r);
        v["tip_rad"] = json!(omega.abs() * r);
        v["tip_rpm"] = json!(omega.abs() * rpm * r);
    }
    if let Some(dt) = transient {
        v["deg_per_step"] = json!((omega * dt).abs().to_degrees());
    }
    v
}

/// The cells of a source's zone (ADR 1083 D4); `None` for a register or a missing zone.
pub(crate) fn zone_cells(src: &Value, mesh: &Mesh) -> Option<Vec<usize>> {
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

/// The cell zone, the origin and the unit axis of the sliding rotor: the entry of `mesh.interfaces` that
/// `mesh.sliding.interface` names on a mesh file (ADR 1262 D1), else the generator's zone `rotor` about +z through the
/// origin (ADR 1083 D4). `None` for an entry without a usable axis.
pub(crate) fn sliding_frame(settings: &Value) -> Option<(String, [f64; 3], [f64; 3])> {
    let name = text_of(walk(settings, "mesh.sliding.interface"));
    if text_of(walk(settings, "mesh.source")) != "file" || name.is_empty() {
        return Some(("rotor".into(), [0.0; 3], [0.0, 0.0, 1.0]));
    }
    let e = walk(settings, "mesh.interfaces")?.get(&name)?;
    let ax = vec3(e.get("axis"))?;
    let n = norm(ax);
    (n > 0.0).then(|| {
        (
            text_of(e.get("rotor_zone")),
            vec3(e.get("origin")).unwrap_or([0.0; 3]),
            ax.map(|x| x / n),
        )
    })
}

fn rotors(settings: &Value, raw: &Value, mesh: Option<&Mesh>) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(srcs) = walk(settings, "sources").and_then(Value::as_object) {
        for (n, s) in srcs {
            if !matches!(text_of(s.get("type")).as_str(), "rotating_frame" | "mrf") {
                continue;
            }
            // F-1071 (ADR 1259): the axis and the speed are written in the motion
            if !text_of(s.get("motion")).is_empty() {
                continue;
            }
            let key = format!("sources.{n}");
            let omega = s.get("angular_velocity").and_then(Value::as_f64).unwrap_or(0.0);
            let o = vec3(s.get("rotation_origin")).unwrap_or([0.0; 3]);
            let ax = vec3(s.get("rotation_axis")).unwrap_or([0.0, 0.0, 1.0]);
            let r = match (mesh, norm(ax) > 0.0) {
                (Some(m), true) => {
                    let a = ax.map(|x| x / norm(ax));
                    zone_cells(s, m).and_then(|c| radius(m, &c, o, a))
                }
                _ => None,
            };
            let raw_omega = walk(raw, &format!("{key}.angular_velocity"));
            let axis_written = walk(raw, &format!("{key}.rotation_axis")).is_some();
            out.insert(key, rotor(omega, raw_omega, axis_written, r, None));
        }
    }
    if walk(raw, "mesh.sliding").is_some() && walk(raw, "mesh.sliding.planar").is_none() {
        let omega = walk(settings, "mesh.sliding.angular_velocity")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let r = mesh.zip(sliding_frame(settings)).and_then(|(m, (zone, o, a))| {
            let z = m.cell_zone(&zone)?;
            radius(m, &z.ids, o, a)
        });
        let alg = text_of(walk(settings, "solver.algorithm"));
        let dt = walk(settings, "solver.dt").and_then(Value::as_f64);
        let transient = if matches!(alg.as_str(), "piso" | "pimple") {
            dt
        } else {
            None
        };
        let raw_omega = walk(raw, "mesh.sliding.angular_velocity");
        // the sliding rotor's axis is fixed by its generator (ADR 1083 D3) or a required key of its pair's entry (ADR 1262)
        out.insert("mesh.sliding".into(), rotor(omega, raw_omega, true, r, transient));
    }
    out
}

fn sector_vectors(settings: &Value, mesh: Option<&Mesh>) -> Map<String, Value> {
    let mut out = Map::new();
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
    let a = rot.axis.map(|x| x / norm(rot.axis));
    let mut check = |key: String, v: [f64; 3]| {
        let n = norm(v);
        if n > 0.0 {
            out.insert(
                key,
                json!({"perp": norm(off_axis(v, a)) / n, "axis": a, "patch": patch}),
            );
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
    out
}

/// The rotors whose rate is known and not 0: settings path, rate, origin, unit axis, and the cells of a `rotating_frame`.
type Turning = (String, f64, [f64; 3], [f64; 3], Option<Vec<usize>>);

fn turning(settings: &Value, raw: &Value, mesh: &Mesh) -> Vec<Turning> {
    let mut out = Vec::new();
    for (n, s) in walk(settings, "sources")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        let kind = text_of(s.get("type"));
        let omega = s.get("angular_velocity").and_then(Value::as_f64).unwrap_or(0.0);
        let axis = vec3(s.get("rotation_axis")).unwrap_or([0.0, 0.0, 1.0]);
        if !matches!(kind.as_str(), "rotating_frame" | "mrf")
            || !text_of(s.get("motion")).is_empty()
            || omega == 0.0
            || norm(axis) == 0.0
        {
            continue;
        }
        let Some(cells) = zone_cells(s, mesh).filter(|c| !c.is_empty()) else {
            continue;
        };
        let origin = vec3(s.get("rotation_origin")).unwrap_or([0.0; 3]);
        let frame = (kind == "rotating_frame").then_some(cells);
        out.push((
            format!("sources.{n}"),
            omega,
            origin,
            axis.map(|x| x / norm(axis)),
            frame,
        ));
    }
    if walk(raw, "mesh.sliding").is_some() && walk(raw, "mesh.sliding.planar").is_none() {
        let omega = walk(settings, "mesh.sliding.angular_velocity").and_then(Value::as_f64);
        if let (Some(w), Some((_, o, a))) = (omega.filter(|w| *w != 0.0), sliding_frame(settings)) {
            out.push(("mesh.sliding".into(), w, o, a, None));
        }
    }
    out
}

/// Inner and outer radius and area of a patch that is a ring about the axis, or a periodic sector of one (ADR 1419,
/// condition 3).
fn ring(mesh: &Mesh, patch: &str, o: [f64; 3], a: [f64; 3]) -> Option<([f64; 2], f64)> {
    let (mut lo, mut hi, mut area, mut along) = (f64::INFINITY, 0.0f64, 0.0, 0.0);
    for f in mesh.patch(patch)?.faces() {
        let s = mesh.face_area_vectors()[f];
        area += norm(s);
        along += dot(s, a).abs();
        for &p in mesh.face_points(f) {
            let x = mesh.points()[p];
            let r = norm(off_axis([x[0] - o[0], x[1] - o[1], x[2] - o[2]], a));
            (lo, hi) = (lo.min(r), hi.max(r));
        }
    }
    let angle = mesh
        .patches()
        .iter()
        .find_map(|p| p.rotation.filter(|_| p.kind == PatchKind::Cyclic))
        .map_or(std::f64::consts::TAU, |r| r.angle.abs());
    let share = area / (0.5 * angle * (hi * hi - lo * lo));
    (area > 0.0 && along >= 0.99 * area && lo > 0.01 * hi && (0.75..=1.05).contains(&share)).then_some(([lo, hi], area))
}

/// The volume flow that the patches with a constant velocity send in; `None` without one, or where another patch sets a
/// flow of its own.
fn inflow(settings: &Value, mesh: &Mesh) -> Option<f64> {
    let mut flow = 0.0;
    for (n, b) in walk(settings, "boundaries")?.as_object()? {
        let Some(patch) = mesh.patch(n) else { continue };
        let kind = text_of(b.get("bc_kind"));
        if matches!(kind.as_str(), "mass_flow" | "total_pressure_inlet") || !text_of(b.get("profile")).is_empty() {
            return None;
        }
        if kind != "none" || text_of(b.get("velocity")) != "fixed" {
            continue;
        }
        let v = vec3(b.get("velocity_value")).unwrap_or([0.0; 3]);
        let area = patch.faces().fold([0.0; 3], |t: [f64; 3], f| {
            let s = mesh.face_area_vectors()[f];
            [t[0] + s[0], t[1] + s[1], t[2] + s[2]]
        });
        for (i, c) in ["x", "y", "z"].iter().enumerate() {
            let written = !text_of(b.get(format!("velocity_expression_{c}").as_str()))
                .trim()
                .is_empty();
            if !written {
                flow -= v[i] * area[i];
            } else if area[i].abs() > 1e-6 * norm(area) {
                return None;
            }
        }
        if !text_of(b.get("velocity_udf")).is_empty() {
            return None;
        }
    }
    (flow > 0.0).then_some(flow)
}

/// The patch `name` with its outlet in radial equilibrium (ADR 1419, condition 5).
fn balanced(old: &Value, new: &Value) -> Value {
    let keep = [
        "turbulence",
        "k_value",
        "epsilon_value",
        "omega_value",
        "nutilde_value",
        "temperature",
    ];
    let mut b = new.clone();
    for (k, v) in old.as_object().into_iter().flatten() {
        if keep.iter().any(|p| k.starts_with(p)) {
            b[k.as_str()] = v.clone();
        }
    }
    b
}

/// Annular outlets that hold one pressure behind a rotor, keyed by the settings path that sets it (ADR 1419).
fn outlets(input: &Input, settings: &Value, raw: &Value, mesh: Option<&Mesh>) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(mesh) = mesh else { return out };
    let rotors = turning(settings, raw, mesh);
    let Some(boundaries) = walk(settings, "boundaries")
        .and_then(Value::as_object)
        .filter(|_| !rotors.is_empty())
    else {
        return out;
    };
    let rho = walk(settings, "physics.rho").and_then(Value::as_f64).unwrap_or(1.0);
    // the upstream patch of a mixing plane gets a pressure per band from the plane (amendment 1)
    let plane = (walk(settings, "mixing_plane.enabled") == Some(&json!(true)))
        .then(|| text_of(walk(settings, "mixing_plane.upstream_patch")));
    for (n, b) in boundaries.iter().filter(|(n, _)| plane.as_ref() != Some(*n)) {
        let of = |k: &str| text_of(b.get(k));
        let number = |k: &str| b.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let (key, level) = match of("bc_kind").as_str() {
            "none" if of("velocity") == "zero_gradient" && of("pressure") == "fixed" => {
                ("pressure", rho * number("pressure_value"))
            }
            "pressure_outlet" if of("pressure_average") == "none" => ("bc_kind", number("bc_pressure")),
            "opening" | "target_mass_flow_outlet" => ("bc_kind", number("bc_pressure")),
            _ => continue,
        };
        let found = rotors
            .iter()
            .filter_map(|r| ring(mesh, n, r.2, r.3).map(|x| (r, x)))
            .max_by(|a, b| a.0 .1.abs().total_cmp(&b.0 .1.abs()));
        let Some(((rotor, omega, origin, axis, frame), ([lo, hi], area))) = found else {
            continue;
        };
        // the frame's rate, where the patch lies in the frame
        let owner = mesh.owner();
        let covered = frame.as_ref().is_some_and(|cells| {
            let cells: std::collections::HashSet<&usize> = cells.iter().collect();
            mesh.patch(n)
                .is_some_and(|p| p.faces().all(|f| cells.contains(&owner[f])))
        });
        let mut keys = json!({"bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average",
                              "bc_pressure": level, "swirl_axis": axis, "swirl_origin": origin});
        if covered {
            keys["radial_frame_rate"] = json!(omega);
        }
        // the advice must be possible
        let mut tried = settings.clone();
        tried["boundaries"][n.as_str()] = balanced(b, &keys);
        // a potential start refuses this outlet, another start does not (amendment 2)
        let start = text_of(walk(settings, "initial.method")) == "potential";
        if start {
            tried["initial"]["method"] = json!("uniform");
        }
        let place = format!("boundaries.{n}.");
        let refused = |s: &Value| match crate::case::Case::from_json_in(s, input.base_dir) {
            Ok(_) => 0,
            Err(e) => e.iter().filter(|d| d.path.starts_with(&place)).count(),
        };
        if refused(&tried) > refused(settings) {
            continue;
        }
        let mut v = json!({"patch": n, "rotor": rotor, "keys": keys, "r_in": lo, "r_out": hi, "start": start});
        if let Some(q) = inflow(settings, mesh) {
            v["swirl_share"] = json!(omega * omega * (hi * hi - lo * lo) / (q / area).powi(2));
        }
        out.insert(format!("boundaries.{n}.{key}"), v);
    }
    out
}

/// The facts of a case (ADR 1083 D2 to D6; ADR 1419), the `$mesh` context of the rotor rules.
pub fn facts(input: &Input, settings: &Value, mesh: Option<&Mesh>) -> Value {
    let raw = raw_of(input.text, input.is_json);
    let mut v = json!({"rotors": rotors(settings, &raw, mesh), "sector_vectors": sector_vectors(settings, mesh),
                       "outlets": outlets(input, settings, &raw, mesh)});
    if let Some(l) = length(input, settings, &raw, mesh) {
        v["length"] = l;
    }
    v
}

/// The rule diagnostics for the facts.
pub fn evaluate(facts: &Value, settings: &Value) -> Vec<RuleDiagnostic> {
    [ROTOR_RULES, OUTLET_RULES]
        .iter()
        .flat_map(|t| {
            RuleSet::parse(t)
                .expect("the rotor rules are valid")
                .evaluate(settings, Some(facts))
        })
        .collect()
}

fn num(v: &Value) -> String {
    v.as_f64().map_or_else(|| "?".into(), |x| format!("{x:.4}"))
}

/// The numbers a diagnostic's message gains (ADR 1083 D7).
fn numbers(d: &RuleDiagnostic, facts: &Value) -> String {
    let rotor = |name: &str| facts["rotors"].get(name).cloned().unwrap_or(Value::Null);
    match d.id.as_str() {
        "RP101" => {
            let l = &facts["length"];
            match l.get("extent_m") {
                Some(e) => format!(" (length_unit {}, extent {} m)", text_of(l.get("unit")), num(e)),
                None => format!(" (length_unit {})", text_of(l.get("unit"))),
            }
        }
        "RP103" => {
            let r = rotor(d.path.trim_end_matches(".angular_velocity"));
            format!(
                " (radius {} m: {} m/s read as rad/s, {} m/s read as rpm)",
                num(&r["radius"]),
                num(&r["tip_rad"]),
                num(&r["tip_rpm"])
            )
        }
        "RP104" => {
            let s = &facts["sector_vectors"][d.path.as_str()];
            format!(
                " (normal part {} of the vector; axis {} of the periodic patch '{}')",
                num(&s["perp"]),
                s["axis"],
                text_of(s.get("patch"))
            )
        }
        "RP106" => {
            let o = &facts["outlets"][d.path.as_str()];
            format!(
                " (patch '{}', radii {} to {} m, behind {})",
                text_of(o.get("patch")),
                num(&o["r_in"]),
                num(&o["r_out"]),
                text_of(o.get("rotor"))
            )
        }
        "RP105" => format!(" ({} degrees per step)", num(&rotor("mesh.sliding")["deg_per_step"])),
        _ => String::new(),
    }
}

/// The keys that replace the velocity and pressure of an outlet (ADR 1419).
fn outlet_keys(o: &Value) -> String {
    let keys = o["keys"].as_object().into_iter().flatten();
    let keys: Vec<String> = keys.map(|(k, v)| format!("{k} = {v}")).collect();
    format!(
        "{}in place of velocity and pressure of the patch '{}', write {}",
        if o["start"] == true {
            "set initial.method = \"uniform\" and, "
        } else {
            ""
        },
        text_of(o.get("patch")),
        keys.join(", ")
    )
}

fn suggestion(d: &RuleDiagnostic, facts: &Value) -> String {
    let text = match d.id.as_str() {
        "RP106" => return outlet_keys(&facts["outlets"][d.path.as_str()]),
        "RP101" => "write mesh.scale (1 for metres), or import the mesh again with its length_unit (m, cm, mm or in)",
        "RP102" => "write rotation_axis and a signed angular_velocity (right-handed about the axis)",
        "RP103" => "write the rate with its unit, e.g. \"3000 rpm\", or check the value in rad/s",
        "RP104" => "put gravity and the inflow along the sector's axis, or model the full annulus",
        _ => "lower solver.dt so that the rotor turns at most 5 degrees per step",
    };
    text.into()
}

/// The rotor rules' diagnostics in `validate_case`'s form (ADR 1007 D9; ADR 1083 D1, D7).
pub fn diagnostics(input: &Input, settings: &Value, mesh: Option<&Mesh>) -> Vec<Value> {
    let f = facts(input, settings, mesh);
    evaluate(&f, settings)
        .iter()
        .map(|d| {
            let mut v = json!({"code": d.id, "severity": d.severity.name(), "check": "rotor", "path": d.path,
                               "region": Value::Null, "message": format!("{}{}", d.message, numbers(d, &f)),
                               "suggestion": suggestion(d, &f)});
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

    /// ADR 1083 U1: the rule file is in the F-240 format, with RP101 an error and the others warnings, and the window of
    /// D2 holds on hand-made facts.
    #[test]
    fn u1_rule_file_is_f240_and_the_window_holds() {
        let set = RuleSet::parse(ROTOR_RULES).unwrap();
        assert_eq!(set.ids(), vec!["RP101", "RP102", "RP103", "RP104", "RP105"]);
        let empty = json!({});
        let fires = |extent: f64| {
            let f = json!({"rotors": {}, "sector_vectors": {},
                           "length": {"sidecar": true, "unit": "m", "explicit_scale": false, "extent_m": extent}});
            set.evaluate(&empty, Some(&f))
                .iter()
                .filter(|d| d.id == "RP101" && d.severity.name() == "error")
                .count()
        };
        let all = json!({"rotors": {"r": {"axis_written": false, "omega_written": false, "omega_plain": true,
                         "tip_rpm": 10.0, "tip_rad": 200.0, "transient": true, "deg_per_step": 6.0}},
                         "sector_vectors": {"physics.gravity": {"perp": 1.0}},
                         "length": {"sidecar": true, "unit": "unknown", "explicit_scale": false}});
        let sev: Vec<(String, &str)> = set
            .evaluate(&empty, Some(&all))
            .iter()
            .map(|d| (d.id.clone(), d.severity.name()))
            .collect();
        println!(
            "U1: extents 2e3 {} 5e-4 {} 0.5 {}; severities {sev:?}",
            fires(2e3),
            fires(5e-4),
            fires(0.5)
        );
        assert_eq!((fires(2e3), fires(5e-4), fires(0.5)), (1, 1, 0));
        let want: Vec<(String, &str)> = vec![
            ("RP101".into(), "error"),
            ("RP102".into(), "warning"),
            ("RP103".into(), "warning"),
            ("RP104".into(), "warning"),
            ("RP105".into(), "warning"),
        ];
        assert_eq!(sev, want);
    }
}
