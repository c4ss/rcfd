//! F-1081 (ADR 1480): the time-step diagnostics TS of ADR 0941's catalogue. TS101 a turning mesh that turns too far in a
//! step, TS102 a spring with too few steps per period, TS103 the same for the coupled frequency and for the linked solid
//! case, TS104 an explicit coupling above its stability bound, TS105 a turning mesh too fast for two pressure correctors
//! (ADR 1455). All are warnings, with the step that meets the limit in `dt_limit`.

use super::motion_checks::{dof_of, entries, list, number, text, vector};
use super::{find, unite, walk, Input};
use crate::case::{locate_line, Case};
use rcfd_core::cancel;
use rcfd_core::vec3::{cross, dot, norm, sub, unit, Vec3};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fv::geometry::FvGeometry;
use rcfd_fv::potential::{potential_flow, PotentialBc};
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::sync::Arc;

/// The largest turn of a mesh in a step, degrees: that of RP105 (F-1033).
const MAX_TURN: f64 = 5.0;
/// The fewest steps in a period (ADR 1480, TS102).
const STEPS_PER_PERIOD: f64 = 20.0;
/// The mean friction of a laminar plate, `0.664 rho U^2 / sqrt(Re)` (ADR 1480, TS101).
const PLATE_FRICTION: f64 = 0.664;
/// The largest Courant number of the turning that stayed bounded with two correctors, relative to the mesh (ADR 1455 for
/// one and three outer iterations, ADR 1480 amendment 5 for the others).
fn two_correctors(outer: f64) -> f64 {
    match outer as u32 {
        0 | 1 => 6.2,
        3..=5 => 8.2,
        _ => 5.0,
    }
}
/// The largest mesh on which the potential of a moving wall is solved.
const MAX_CELLS: usize = 200_000;
/// The largest solid mesh whose lowest mode is computed.
const MAX_NODES: usize = 20_000;

/// The technique that moves the mesh by a motion.
#[derive(Clone, Copy, PartialEq)]
enum By {
    Sliding,
    DynamicMesh,
    Frame,
}

/// What the fluid at the walls of a DOF adds to it (ADR 1480, "The walls").
#[derive(Default)]
struct Fluid {
    /// Of each wall face the area times the squared tangential velocity of a unit rate, and the wall distance of its cell.
    faces: Vec<(f64, f64)>,
    rho: f64,
    mu: f64,
    /// The inertia of the potential flow; `None` where it was not computed.
    pressure: Option<f64>,
}

impl Fluid {
    fn of(settings: &Value, mesh: &Mesh, m: &Value, walls: &[String], by: By) -> Fluid {
        let (rho, nu) = (number(settings, "physics.rho"), number(settings, "physics.nu"));
        let (e, o) = (unit(vector(m, "axis")), vector(m, "origin"));
        let turns = dof_of(m) == "rotation";
        let (sf, xf) = (mesh.face_area_vectors(), mesh.face_centres());
        let rate = |f: usize| if turns { cross(e, sub(xf[f], o)) } else { e };
        // of a patch that closes rotor and stator only the rotor's faces turn (ADR 1480, amendment 4)
        let zone = (by == By::Sliding)
            .then(|| crate::rotor_rules::sliding_frame(settings))
            .flatten();
        let zone = zone.and_then(|(name, ..)| mesh.cell_zone(&name));
        let rotor: Option<BTreeSet<usize>> = zone.map(|z| z.ids.iter().copied().collect());
        let still = |f: usize| rotor.as_ref().is_some_and(|r| !r.contains(&mesh.owner()[f]));
        let (mut faces, mut through, mut all) = (Vec::new(), 0.0, 0.0);
        let mut patches: Vec<(String, PotentialBc)> = Vec::new();
        for p in mesh.patches().iter().filter(|p| p.kind != PatchKind::Empty) {
            let b = walk(settings, "boundaries").and_then(|b| b.get(&p.name));
            let is = |key: &str, any: &[&str]| b.is_some_and(|b| any.contains(&text(b, key)));
            if walls.contains(&p.name) {
                let mut flux = Vec::new();
                for f in p.faces() {
                    if still(f) {
                        flux.push(0.0);
                        continue;
                    }
                    let (w, area) = (rate(f), norm(sf[f]));
                    let wn = dot(w, unit(sf[f]));
                    let height = dot(sub(xf[f], mesh.cell_centres()[mesh.owner()[f]]), unit(sf[f]));
                    faces.push(((dot(w, w) - wn * wn).max(0.0) * area, height.abs()));
                    through += wn.abs() * area;
                    all += norm(w) * area;
                    flux.push(wn);
                }
                patches.push((p.name.clone(), PotentialBc::Flux(flux)));
            } else if p.kind != PatchKind::Cyclic
                && (is("pressure", &["fixed"]) || is("velocity", &["zero_gradient", "freestream"]))
            {
                patches.push((p.name.clone(), PotentialBc::Dirichlet));
            }
        }
        let pressure = if through <= 1e-9 * all {
            Some(0.0)
        } else if mesh.n_cells() > MAX_CELLS {
            None
        } else {
            cancel::point();
            let flow = FvGeometry::new(Arc::new(mesh.clone())).ok();
            let flow = flow.and_then(|g| potential_flow(&g, &patches).ok());
            let energy =
                |u: Vec<Vec3>| -> f64 { u.iter().zip(mesh.cell_volumes()).map(|(u, v)| dot(*u, *u) * v).sum() };
            flow.map(|f| rho * energy(f.u)).filter(|x| x.is_finite())
        };
        // the load of a sector pair is that of the whole rotor (ADR 1241)
        let sectors = mesh.patches().iter().find_map(|p| p.rotation.as_ref());
        let n = sectors.filter(|r| by == By::Sliding && r.angle != 0.0);
        let n = n.map_or(1.0, |r| (TAU / r.angle.abs()).round().max(1.0));
        faces.iter_mut().for_each(|f| f.0 *= n);
        Fluid {
            faces,
            rho,
            mu: rho * nu,
            pressure: pressure.map(|x| n * x),
        }
    }

    fn potential(&self) -> f64 {
        self.pressure.unwrap_or_default()
    }

    /// `S`, the area integral of the squared tangential velocity of a unit rate.
    fn area(&self) -> f64 {
        self.faces.iter().map(|f| f.0).sum()
    }

    /// The inertia that the friction of an explicit step `dt` needs: that of the layer `sqrt(nu dt/2)`, no more than the
    /// mesh gives over the wall distance (ADR 1480, amendment 1).
    fn step(&self, dt: f64) -> f64 {
        let layer = (2.0 * self.rho * self.mu / dt).sqrt();
        let of = |&(s, height): &(f64, f64)| s * layer.min(self.mu / height);
        0.5 * dt * self.faces.iter().map(of).sum::<f64>()
    }

    /// The friction's part of the inertia at the frequency `omega`, of the faces that resolve the layer.
    fn layer(&self, omega: f64) -> f64 {
        let thick = (2.0 * self.mu / (self.rho * omega)).sqrt();
        let seen: f64 = self.faces.iter().filter(|f| f.1 <= thick).map(|f| f.0).sum();
        seen * (self.rho * self.mu / (2.0 * omega)).sqrt()
    }
}

/// `x` rounded down to three digits, as a suggestion names it.
fn down(x: f64) -> String {
    let e = 10f64.powi(2 - x.abs().log10().floor() as i32);
    format!("{:e}", (x * e).floor() / e)
}

/// A solved DOF.
struct Dof<'v> {
    name: &'v str,
    m: &'v Value,
    by: Option<By>,
    /// `None` where the solid case that gives it is not read.
    inertia: Option<f64>,
    fluid: Fluid,
}

struct Checks<'v> {
    input: &'v Input<'v>,
    dt: f64,
    out: &'v mut Vec<Value>,
}

impl Checks<'_> {
    fn give(&mut self, code: &str, path: &str, limit: Option<f64>, message: String, suggestion: String, more: Value) {
        let mut v = super::diag(code, "warning", "time_step", path, None, message, suggestion);
        if let Some(l) = (!self.input.is_json)
            .then(|| locate_line(self.input.text, path))
            .flatten()
        {
            v["line"] = json!(l);
        }
        v["dt_limit"] = json!(limit);
        for (key, x) in more.as_object().into_iter().flatten() {
            v[key] = x.clone();
        }
        self.out.push(v);
    }

    /// TS101: the motion `n` turns the mesh by more than 5 degrees in a step at `speed`, which `why` names.
    fn turn(&mut self, n: &str, speed: f64, why: &str) {
        let turn = (speed * self.dt).abs().to_degrees();
        if turn.is_nan() || turn <= MAX_TURN {
            return;
        }
        let limit = MAX_TURN.to_radians() / speed.abs();
        self.give(
            "TS101",
            "solver.dt",
            Some(limit),
            format!("the motion '{n}' turns the mesh by {turn:.4} degrees per time step at {speed:.4e} rad/s, {why}; the limit is {MAX_TURN} degrees (Ellis et al. 2023, arXiv:2305.03840, section II-C.1)"),
            format!("set solver.dt to at most {} s", down(limit)),
            json!({"motion": n, "speed": speed, "degrees_per_step": turn}),
        );
    }

    /// Whether the frequency `omega` of `what` has too few steps per period; then `code` is given.
    fn period(&mut self, code: &str, omega: f64, what: &str, more: Value) -> bool {
        let steps = TAU / (omega * self.dt);
        if steps.is_nan() || steps >= STEPS_PER_PERIOD {
            return false;
        }
        let limit = TAU / (STEPS_PER_PERIOD * omega);
        self.give(
            code,
            "solver.dt",
            Some(limit),
            format!("{what} has the natural frequency {:.4e} Hz, {steps:.4} time steps per period; below {STEPS_PER_PERIOD} the oscillation is damped and slowed by the time step", omega / TAU),
            format!("set solver.dt to at most {} s", down(limit)),
            more,
        );
        let d = self.out.last_mut().expect("given above");
        d["frequency_hz"] = json!(omega / TAU);
        d["steps_per_period"] = json!(steps);
        true
    }

    /// TS104: the explicit coupling of `d`.
    fn explicit(&mut self, settings: &Value, d: &Dof) {
        let n = d.name;
        let (path, implicit, factor) = match d.by {
            Some(By::Sliding) => (format!("motions.{n}.coupling.scheme"), "implicit", 1.0),
            Some(By::DynamicMesh) => ("dynamic_mesh.region_coupling.scheme".to_string(), "strong", 2.0),
            _ => return,
        };
        let Some(inertia) = d.inertia.filter(|_| walk(settings, &path) != Some(&json!(implicit))) else {
            return;
        };
        let f = &d.fluid;
        let (pressure, friction) = (f.potential(), f.step(self.dt));
        let least = (pressure + friction) / factor;
        if least.is_nan() || inertia >= least {
            return;
        }
        let free = factor * inertia - pressure;
        let limit = (free > 0.0).then(|| {
            // the friction part grows with the step
            let (mut below, mut above) = (0.0, self.dt);
            for _ in 0..100 {
                let mid = 0.5 * (below + above);
                if f.step(mid) <= free {
                    below = mid;
                } else {
                    above = mid;
                }
            }
            below
        });
        let what = if dof_of(d.m) == "rotation" { "inertia" } else { "mass" };
        let step = limit.map_or("no smaller time step helps".to_string(), |l| {
            format!("or solver.dt to at most {} s", down(l))
        });
        self.give(
            "TS104",
            &path,
            limit,
            format!("the explicit coupling of the motion '{n}' is likely unstable: its {what} {inertia:.4e} is below {least:.4e}, the estimate of what the fluid at its walls needs at this solver.dt (pressure {:.4e}, friction {:.4e}); the motion then grows from step to step with a changing sign", pressure / factor, friction / factor),
            format!("set {path} = \"{implicit}\"; {step}"),
            json!({"motion": n, "inertia": inertia, "least_inertia": least, "added_inertia": pressure,
                   "friction_inertia": friction, "pressure_part": f.pressure.is_some()}),
        );
    }
}

/// The points of a table.
type Points = Vec<(f64, f64)>;

/// The finite numbers of a table's points.
fn points(c: &Value) -> Points {
    let rows = c.get("points").and_then(Value::as_array);
    let row = |p: &Value| Some((p.get(0)?.as_f64()?, p.get(1)?.as_f64()?));
    rows.into_iter().flatten().filter_map(row).collect()
}

/// The table's value at `x`, its end value outside.
fn at(p: &[(f64, f64)], x: f64) -> f64 {
    match p.iter().position(|q| q.0 >= x) {
        Some(0) => p[0].1,
        Some(i) => p[i - 1].1 + (p[i].1 - p[i - 1].1) * (x - p[i - 1].0) / (p[i].0 - p[i - 1].0),
        None => p.last().map_or(0.0, |q| q.1),
    }
}

/// Whether a table or a limit is against the speed, which is the default (the settings leave it out).
fn against_speed(c: &Value) -> bool {
    matches!(text(c, "against"), "speed" | "")
}

/// The largest speed that the set-up of the solved rotation `d` states, and what states it (ADR 1480, TS101).
fn largest_speed(d: &Dof, grounded: &[(&str, &Value)]) -> (f64, String) {
    let start = number(d.m, "initial.angular_velocity");
    let mut best = (start, "its initial speed".to_string());
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for (n, c) in grounded
        .iter()
        .filter(|(_, c)| text(c, "type") == "limit" && against_speed(c))
    {
        for (key, bound) in [("min", &mut lo), ("max", &mut hi)] {
            // absent: no bound
            let x = c.get(key).and_then(Value::as_f64).unwrap_or(f64::INFINITY);
            if x.abs() < 1e300 {
                *bound = x;
                if x.abs() > best.0.abs() {
                    best = (x, format!("the bound '{key}' of the limit '{n}'"));
                }
            }
        }
    }
    let of = |kind: &'static str| grounded.iter().filter(move |(_, c)| text(c, "type") == kind);
    let tables: Vec<(&str, Points, bool)> = of("table")
        .filter(|(_, c)| against_speed(c))
        .map(|(n, c)| (*n, points(c), text(c, "extrapolation") == "hold"))
        .collect();
    if tables.is_empty() || tables.iter().any(|t| t.1.is_empty()) {
        return best;
    }
    let constant: f64 = of("constant").map(|(_, c)| number(c, "value")).sum();
    let damping: f64 = of("damper").map(|(_, c)| number(c, "damping")).sum();
    let friction = PLATE_FRICTION * d.fluid.area() * (d.fluid.rho * d.fluid.mu).sqrt();
    let net = |w: f64| {
        let given: f64 = tables.iter().map(|t| at(&t.1, w)).sum();
        given + constant - damping * w - friction * w.abs().sqrt() * w
    };
    // from the initial speed the way the torque drives, as far as the tables and the limits go
    let sign = net(start).signum();
    for (_, p, _) in tables.iter().filter(|t| !t.2) {
        lo = lo.max(p[0].0);
        hi = hi.min(p[p.len() - 1].0);
    }
    let end = if sign > 0.0 { hi } else { lo };
    let mut a = start;
    let mut width = start
        .abs()
        .max(tables.iter().flat_map(|t| &t.1).fold(1e-9, |m, p| m.max(p.0.abs())))
        / 64.0;
    let mut speed = end;
    for _ in 0..4000 {
        let b = if sign > 0.0 {
            (a + width).min(end)
        } else {
            (a - width).max(end)
        };
        if net(b) * sign <= 0.0 {
            // the first root lies between a and b
            let (mut near, mut far) = (a, b);
            for _ in 0..100 {
                let mid = 0.5 * (near + far);
                if net(mid) * sign > 0.0 {
                    near = mid;
                } else {
                    far = mid;
                }
            }
            speed = far;
            break;
        }
        if b == end || !b.is_finite() {
            break;
        }
        a = b;
        width *= 1.02;
    }
    if speed.is_finite() && speed.abs() > best.0.abs() {
        let names: Vec<&str> = tables.iter().map(|t| t.0).collect();
        best = (
            speed,
            format!(
                "where the table '{}' balances an estimate of the fluid's friction",
                names.join("', '")
            ),
        );
    }
    best
}

/// The largest eigenvalue of `K x = lambda M x` for the springs `(k, a, b)` and the inertias `mass`.
fn largest_eigenvalue(springs: &[(f64, usize, Option<usize>)], mass: &[f64]) -> f64 {
    // a start without symmetry, so that no mode is orthogonal to it
    let mut x: Vec<f64> = (0..mass.len()).map(|i| 1.0 / (1.3 + i as f64)).collect();
    let mut lambda = 0.0;
    for _ in 0..500 {
        let size = x.iter().map(|v| v * v).sum::<f64>().sqrt();
        x.iter_mut().for_each(|v| *v /= size);
        let mut y = vec![0.0; x.len()];
        for &(k, a, b) in springs {
            let q = |i: usize| x[i] / mass[i].sqrt();
            let f = k * (q(a) - b.map_or(0.0, q));
            y[a] += f / mass[a].sqrt();
            if let Some(b) = b {
                y[b] -= f / mass[b].sqrt();
            }
        }
        lambda = x.iter().zip(&y).map(|(p, q)| p * q).sum();
        if y.iter().all(|v| *v == 0.0) {
            return 0.0;
        }
        x = y;
    }
    lambda
}

/// The lowest elastic frequency at rest, rad/s, of the solid case that `inertia_from` of `m` names.
fn lowest_mode(case: &Case, m: &Value) -> Option<f64> {
    let file = m.get("inertia_from")?.get("solid_case")?.as_str()?;
    let solid = crate::inertia_from::linked_case(&case.base_dir, case.sandbox.as_deref(), file).ok()?;
    let setup = solid.build().ok()?;
    if !setup.superelements.is_empty() || setup.model.mesh().nodes().len() > MAX_NODES {
        return None;
    }
    cancel::point();
    let one = modal_analysis(&setup.model, &ModalOptions::new(1)).ok()?;
    let lambda = if one.rigid_free {
        let many = modal_analysis(&setup.model, &ModalOptions::new(7)).ok()?.eigenvalues;
        let floor = 1e-6 * many.last()?;
        many.into_iter().find(|l| *l > floor)?
    } else {
        *one.eigenvalues.first()?
    };
    (lambda > 0.0).then(|| lambda.sqrt())
}

/// The largest Courant number per unit rate and unit step of the rotor zone's cells, turning in fluid at rest.
fn turning_courant(settings: &Value, mesh: &Mesh) -> Option<f64> {
    let (zone, o, e) = crate::rotor_rules::sliding_frame(settings)?;
    let (sf, xf) = (mesh.face_area_vectors(), mesh.face_centres());
    let through = |f: usize| dot(cross(e, sub(xf[f], o)), sf[f]).abs();
    let cells = mesh.cell_zone(&zone)?.ids.iter();
    let of = |&c: &usize| mesh.cell_faces(c).iter().map(|&f| through(f)).sum::<f64>() / (2.0 * mesh.cell_volumes()[c]);
    Some(cells.map(of).fold(0.0, f64::max))
}

/// The checks of a flow case that the case parser takes and whose mesh was built; `graph` is its set-up graph.
pub(super) fn flow(case: &Case, settings: &Value, mesh: &Mesh, graph: &Value, input: &Input, out: &mut Vec<Value>) {
    let dt = number(settings, "solver.dt");
    if !matches!(text(settings, "solver.algorithm"), "piso" | "pimple") || dt.is_nan() || dt <= 0.0 {
        return;
    }
    let sliding = walk(settings, "mesh.sliding").is_some_and(Value::is_object);
    let motions = entries(settings, "motions");
    if !sliding && motions.is_empty() {
        return;
    }
    let mut named: BTreeMap<&str, By> = BTreeMap::new();
    for s in entries(settings, "sources").values() {
        named.insert(text(s, "motion"), By::Frame);
    }
    if walk(settings, "dynamic_mesh.enabled") == Some(&json!(true)) {
        named.insert(text(settings, "dynamic_mesh.region_motion"), By::DynamicMesh);
    }
    named.insert(text(settings, "mesh.sliding.motion"), By::Sliding);
    let mut k = Checks { input, dt, out };

    let connectors = entries(settings, "connectors");
    let edges = graph["edges"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut dofs: Vec<Dof> = Vec::new();
    // the speed of the sliding pair
    let mut pair = number(settings, "mesh.sliding.angular_velocity");
    for (&n, &m) in &motions {
        let by = named.get(n).copied();
        let turns_mesh = dof_of(m) == "rotation" && matches!(by, Some(By::Sliding | By::DynamicMesh));
        if text(m, "kind") == "prescribed" && turns_mesh {
            let speed = number(m, "angular_velocity");
            k.turn(n, speed, "its constant speed");
            if by == Some(By::Sliding) {
                pair = speed;
            }
        }
        if text(m, "kind") != "solved" {
            continue;
        }
        let id = format!("{n}.{}", dof_of(m));
        let walls: Vec<String> = match by {
            Some(By::Sliding) if text(settings, "mesh.sliding.rotor_walls") == "rest" => Vec::new(),
            Some(By::Sliding) => {
                let to = format!("dof:{id}");
                let loads = edges.iter().filter(|e| e["role"] == "loads" && e["to"] == to.as_str());
                let from = loads.filter_map(|e| text(e, "from").strip_prefix("patch:"));
                from.map(String::from).collect()
            }
            Some(By::DynamicMesh) => Some(list(m, "force_patches"))
                .filter(|l| !l.is_empty())
                .unwrap_or_else(|| list(settings, "dynamic_mesh.moving_patches")),
            _ => Vec::new(),
        };
        let given = number(m, "inertia").max(number(m, "mass"));
        let from = m.get("inertia_from").filter(|v| v.is_object());
        let inertia = match from.filter(|_| by.is_some()) {
            Some(v) => crate::inertia_from::parse(v, "").ok().and_then(|spec| {
                let (axis, origin) = (vector(m, "axis"), vector(m, "origin"));
                crate::inertia_from::resolve_in(&case.base_dir, case.sandbox.as_deref(), &spec, axis, origin, "").ok()
            }),
            None => Some(given),
        };
        dofs.push(Dof {
            name: n,
            m,
            by,
            inertia: inertia.filter(|x| *x > 0.0),
            fluid: by
                .filter(|_| !walls.is_empty())
                .map(|by| Fluid::of(settings, mesh, m, &walls, by))
                .unwrap_or_default(),
        });
    }

    // TS101 and TS104 of each driven DOF, and the lowest mode of its solid case
    let mut solids: BTreeSet<&str> = BTreeSet::new();
    for d in &dofs {
        let id = format!("{}.{}", d.name, dof_of(d.m));
        if dof_of(d.m) == "rotation" && matches!(d.by, Some(By::Sliding | By::DynamicMesh)) {
            let on = |c: &Value| text(c, "a") == id && matches!(text(c, "b"), "ground" | "");
            let grounded: Vec<(&str, &Value)> = connectors
                .iter()
                .filter(|(_, c)| on(c))
                .map(|(n, c)| (*n, *c))
                .collect();
            let (speed, why) = largest_speed(d, &grounded);
            k.turn(d.name, speed, &why);
            if d.by == Some(By::Sliding) {
                pair = speed;
            }
        }
        k.explicit(settings, d);
    }

    // TS102 and TS103 of each part with a driven DOF
    let place = |c: &Value, end: &str| {
        dofs.iter()
            .position(|d| format!("{}.{}", d.name, dof_of(d.m)) == text(c, end))
    };
    let mut part: Vec<usize> = (0..dofs.len()).collect();
    let mut springs: Vec<(&str, f64, usize, Option<usize>)> = Vec::new();
    for (n, c) in &connectors {
        let Some(a) = place(c, "a") else { continue };
        let b = place(c, "b");
        if let Some(b) = b {
            unite(&mut part, a, b);
        }
        if text(c, "type") == "spring" && number(c, "stiffness") > 0.0 {
            springs.push((n, number(c, "stiffness"), a, b));
        }
    }
    let part: Vec<usize> = (0..dofs.len()).map(|i| find(&mut part, i)).collect();
    let driven: BTreeSet<usize> = (0..dofs.len())
        .filter(|&i| dofs[i].by.is_some())
        .map(|i| part[i])
        .collect();
    for root in driven {
        let mine: Vec<usize> = (0..dofs.len()).filter(|&i| part[i] == root).collect();
        let Some(dry) = mine.iter().map(|&i| dofs[i].inertia).collect::<Option<Vec<f64>>>() else {
            continue;
        };
        let here = |i: usize| mine.iter().position(|&j| j == i).expect("a DOF of the part");
        let own: Vec<_> = springs.iter().filter(|s| part[s.2] == root).collect();
        let mut given = false;
        for (n, stiffness, a, b) in own.iter().copied() {
            let inverse = 1.0 / dry[here(*a)] + b.map_or(0.0, |b| 1.0 / dry[here(b)]);
            given |= k.period(
                "TS102",
                (stiffness * inverse).sqrt(),
                &format!("the spring '{n}'"),
                json!({"connector": n}),
            );
        }
        if given || own.is_empty() {
            continue;
        }
        let ends: Vec<_> = own.iter().map(|s| (s.1, here(s.2), s.3.map(here))).collect();
        let wet = |omega: Option<f64>| -> Vec<f64> {
            let added = |f: &Fluid| f.potential() + omega.map_or(0.0, |w| f.layer(w));
            mine.iter().zip(&dry).map(|(&i, m)| m + added(&dofs[i].fluid)).collect()
        };
        let first = largest_eigenvalue(&ends, &wet(None)).sqrt();
        if first > 0.0 {
            let omega = largest_eigenvalue(&ends, &wet(Some(first))).sqrt();
            let names: Vec<&str> = own.iter().map(|s| s.0).collect();
            k.period(
                "TS103",
                omega,
                &format!(
                    "the oscillation on the springs '{}' with the fluid's added inertia",
                    names.join("', '")
                ),
                json!({"connectors": names}),
            );
        }
    }
    for d in dofs.iter().filter(|d| d.by.is_some()) {
        let file =
            d.m.get("inertia_from")
                .map(|v| text(v, "solid_case"))
                .unwrap_or_default();
        if file.is_empty() || !solids.insert(file) {
            continue;
        }
        if let Some(omega) = lowest_mode(case, d.m) {
            let given = k.period(
                "TS103",
                omega,
                &format!("the lowest mode of the solid case '{file}'"),
                json!({"solid_case": file}),
            );
            if let Some(v) = k.out.last_mut().filter(|_| given) {
                let more = "; this run takes the solid as rigid, so it matters where its loads or its motion history go to that case";
                v["message"] = json!(format!("{}{more}", text(v, "message")));
            }
        }
    }

    // TS105: two correctors on a turning pair
    let planar = walk(settings, "mesh.sliding.planar").is_some_and(Value::is_object);
    let two = number(settings, "solver.n_correctors") == 2.0 && text(settings, "solver.time_scheme") == "euler";
    if !sliding || planar || !two || number(settings, "solver.max_courant") > 0.0 || pair == 0.0 {
        return;
    }
    let outer = if text(settings, "solver.algorithm") == "piso" {
        1.0
    } else {
        number(settings, "solver.n_outer")
    };
    let limit = two_correctors(outer);
    if let Some(unit) = turning_courant(settings, mesh) {
        let courant = unit * pair.abs() * dt;
        if courant > limit {
            let step = limit / (unit * pair.abs());
            k.give(
                "TS105",
                "solver.n_correctors",
                Some(step),
                format!("the turning mesh passes fluid at rest at a Courant number of {courant:.4}, above {limit}: with two pressure correctors and time_scheme = \"euler\" a sliding pair stayed bounded up to there and grew soon above it (ADR 1455 and ADR 1480, two meshes); the estimate before the run (SV301) looks at the mesh at rest and does not see the turning"),
                format!("set solver.n_correctors = 3, or solver.dt to at most {} s", down(step)),
                json!({"speed": pair, "courant": courant, "courant_limit": limit}),
            );
        }
    }
}
