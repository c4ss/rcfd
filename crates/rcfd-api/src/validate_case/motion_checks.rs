//! F-1077 (ADR 1319): the diagnostics MO of ADR 0941's catalogue that no refusal of the case parser gives. MO004 a region
//! that is not in the mesh, MO005 an axis that misses its region, MO101 a solved motion without a wet wall, MO102 a DOF that
//! nothing moves, MO104 a driven rotation that nothing resists, MO201 a loop of springs without a damper. None is an error:
//! every one of these cases runs. [`nearest_dofs`] adds the nearest names to the parser's refusal of a connector's end.

use super::{find, nearest, strings, unite, walk, Input, MAX_VALID};
use crate::case::locate_line;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_mesh::mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The round-off allowed in a written axis, over the size of the region (ADR 1319, MO005).
const AXIS_TOL: f64 = 1e-6;
/// The round-off within which a spring is at its rest value (ADR 1319, MO102).
const REST_TOL: f64 = 1e-12;

pub(super) fn text<'v>(v: &'v Value, path: &str) -> &'v str {
    walk(v, path).and_then(Value::as_str).unwrap_or_default()
}

pub(super) fn number(v: &Value, path: &str) -> f64 {
    walk(v, path).and_then(Value::as_f64).unwrap_or_default()
}

pub(super) fn vector(v: &Value, path: &str) -> Vec3 {
    let a = walk(v, path).and_then(Value::as_array);
    let a: Vec<f64> = a.into_iter().flatten().filter_map(Value::as_f64).collect();
    a.try_into().unwrap_or_default()
}

pub(super) fn list(v: &Value, path: &str) -> Vec<String> {
    walk(v, path).map(strings).unwrap_or_default()
}

/// The entries of the named table at `path`, in name order.
pub(super) fn entries<'v>(v: &'v Value, path: &str) -> BTreeMap<&'v str, &'v Value> {
    let table = walk(v, path).and_then(Value::as_object);
    table.into_iter().flatten().map(|(n, e)| (n.as_str(), e)).collect()
}

pub(super) fn dof_of(motion: &Value) -> String {
    let dofs = motion.get("dofs").map(strings).unwrap_or_default();
    dofs.into_iter().next().unwrap_or_else(|| "rotation".into())
}

/// The solved DOFs, `<motion>.<dof>`, in name order.
fn solved_dofs(settings: &Value) -> Vec<String> {
    let motions = entries(settings, "motions").into_iter();
    motions
        .filter(|(_, m)| text(m, "kind") == "solved")
        .map(|(n, m)| format!("{n}.{}", dof_of(m)))
        .collect()
}

/// The valid names and the nearest three of a connector's end that is no solved DOF (MO002), on the diagnostics of the case
/// parser.
pub(super) fn nearest_dofs(settings: &Value, diagnostics: &mut [Value]) {
    let valid = solved_dofs(settings);
    for d in diagnostics {
        let path = text(d, "path").to_string();
        let mut name = text(settings, &path);
        match path.strip_prefix("connectors.").and_then(|p| p.rsplit_once('.')) {
            Some((_, "a" | "b")) => {}
            Some((_, "measured")) => match name.rsplit_once('.') {
                Some((dof, "speed" | "position")) => name = dof,
                _ => continue,
            },
            _ => continue,
        }
        if !valid.iter().any(|v| v == name) {
            d["valid"] = json!(valid.iter().take(MAX_VALID).collect::<Vec<_>>());
            d["valid_total"] = json!(valid.len());
            d["nearest"] = json!(nearest(name, &valid));
        }
    }
}

/// The technique that names a motion.
#[derive(Clone, Copy, PartialEq)]
enum By<'v> {
    Sliding,
    DynamicMesh,
    /// The frame of the cell zone (empty: another zone).
    Frame(&'v str),
}

/// A connector between solved DOFs, by their place among the solved motions.
struct Link<'v> {
    name: &'v str,
    c: &'v Value,
    a: usize,
    b: Option<usize>,
}

impl Link<'_> {
    fn kind(&self) -> &str {
        text(self.c, "type")
    }

    fn get(&self, key: &str) -> f64 {
        number(self.c, key)
    }

    /// Whether it can move a DOF from rest.
    fn loads(&self) -> bool {
        match self.kind() {
            "constant" => self.get("value") != 0.0,
            "table" | "controller" => true,
            _ => false,
        }
    }

    /// Whether its load depends on the state of the DOFs, in a way that can hold a load. Between two DOFs it holds neither:
    /// they run away together (ADR 1319, Amendment 1).
    fn resists(&self) -> bool {
        match self.kind() {
            "controller" => {
                let e = text(self.c, "expression");
                text(self.c, "law") != "expression" || e.contains(".speed") || e.contains(".position")
            }
            _ if self.b.is_some() => false,
            "damper" => self.get("damping") > 0.0,
            "spring" => self.get("stiffness") > 0.0,
            "limit" => true,
            "brake" => self.get("torque") > 0.0,
            "table" => text(self.c, "against") != "time",
            _ => false,
        }
    }
}

struct Checks<'v> {
    input: &'v Input<'v>,
    settings: &'v Value,
    mesh: &'v Mesh,
    out: &'v mut Vec<Value>,
}

impl Checks<'_> {
    fn give(&mut self, code: &str, severity: &str, path: &str, region: &str, message: String, suggestion: &str) {
        let region = (!region.is_empty()).then(|| region.to_string());
        let mut v = super::diag(code, severity, "motion", path, region, message, suggestion.into());
        if let Some(l) = (!self.input.is_json)
            .then(|| locate_line(self.input.text, path))
            .flatten()
        {
            v["line"] = json!(l);
        }
        self.out.push(v);
    }

    /// MO004: the region of a motion that no technique names is no cell zone of the mesh.
    fn region(&mut self, n: &str, m: &Value) {
        let region = text(m, "region");
        if region.is_empty() || self.mesh.cell_zone(region).is_some() {
            return;
        }
        let valid: Vec<String> = self.mesh.cell_zones().iter().map(|z| z.name.clone()).collect();
        let excluded = list(self.settings, crate::mesh_exclude::ZONES)
            .iter()
            .any(|z| z == region);
        let why = if excluded {
            format!(
                "the cell zone '{region}' is taken out of the mesh by {}",
                crate::mesh_exclude::ZONES
            )
        } else {
            format!(
                "the mesh has no cell zone '{region}' (cell zones: {})",
                valid.join(", ")
            )
        };
        self.give(
            "MO004",
            "warning",
            &format!("motions.{n}.region"),
            region,
            format!("{why}; no technique names the motion '{n}', so the run does not read the region"),
            "name a cell zone of the mesh, or leave region empty for a lumped inertia",
        );
        if let Some(d) = self.out.last_mut() {
            d["nearest"] = json!(nearest(region, &valid));
            d["valid_total"] = json!(valid.len());
            d["valid"] = json!(valid.into_iter().take(MAX_VALID).collect::<Vec<_>>());
        }
    }

    /// MO005: the axis line misses the box of the region.
    fn axis(&mut self, n: &str, m: &Value, zone: &str) {
        let Some(z) = self.mesh.cell_zone(zone).filter(|z| !z.ids.is_empty()) else {
            return;
        };
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &f in z.ids.iter().flat_map(|&c| self.mesh.cell_faces(c)) {
            for &p in self.mesh.face_points(f) {
                let x = self.mesh.points()[p];
                lo = [0, 1, 2].map(|i| lo[i].min(x[i]));
                hi = [0, 1, 2].map(|i| hi[i].max(x[i]));
            }
        }
        let (axis, origin) = (unit(vector(m, "axis")), vector(m, "origin"));
        let (centre, tol) = (scale(add(lo, hi), 0.5), AXIS_TOL * norm(sub(hi, lo)));
        if meets(origin, axis, lo.map(|x| x - tol), hi.map(|x| x + tol)) {
            return;
        }
        // a sector: a part of a rotor, whose axis may lie outside its box
        let off = |x: Vec3| norm(cross(sub(x, origin), axis));
        let sector = self.mesh.patches().iter().any(|p| {
            let turned = p.rotation.as_ref().filter(|_| p.kind == PatchKind::Cyclic);
            turned.is_some_and(|r| {
                norm(cross(unit(r.axis), axis)) <= AXIS_TOL && off(r.origin) <= tol + AXIS_TOL * off(centre)
            })
        });
        if sector {
            return;
        }
        self.give(
            "MO005",
            "warning",
            &format!("motions.{n}.axis"),
            zone,
            format!("the axis {axis:?} through {origin:?} does not meet the box of the cell zone '{zone}', {lo:?} to {hi:?}: the region turns about a line outside itself"),
            &format!("check axis and origin (the centre of the box is {centre:?}); leave them if the region is a part of a rotor or orbits the axis"),
        );
    }

    /// MO101: the patches `load` of the motion hold no wall.
    fn walls(&mut self, n: &str, region: &str, load: &[String]) {
        let of = if load.is_empty() {
            "its region has no wall (velocity = \"fixed\" of value 0)".to_string()
        } else {
            format!("none of the patches '{}' is a wall", load.join("', '"))
        };
        self.give(
            "MO101",
            "warning",
            &format!("motions.{n}.force_patches"),
            region,
            format!("no wet wall loads the solved motion '{n}': {of}"),
            "give the region a wall and name it in force_patches; leave it so only for a motion that connectors alone drive",
        );
    }

    /// MO201: the loops of springs with no damper on any of their DOFs.
    fn loops(&mut self, links: &[Link], count: usize) {
        // the springs that are on a loop: their ends stay joined without them
        let springs: Vec<(&Link, usize)> = links
            .iter()
            .filter(|l| l.kind() == "spring" && l.get("stiffness") > 0.0)
            .filter_map(|l| l.b.map(|b| (l, b)))
            .collect();
        let on_loop = |skip: usize| {
            let mut p: Vec<usize> = (0..count).collect();
            for (_, (l, b)) in springs.iter().enumerate().filter(|(j, _)| *j != skip) {
                unite(&mut p, l.a, *b);
            }
            let (l, b) = springs[skip];
            find(&mut p, l.a) == find(&mut p, b)
        };
        let ring: Vec<(&Link, usize)> = (0..springs.len()).filter(|&i| on_loop(i)).map(|i| springs[i]).collect();
        let mut p: Vec<usize> = (0..count).collect();
        ring.iter().for_each(|(l, b)| unite(&mut p, l.a, *b));
        let mut damped = vec![false; count];
        for l in links.iter().filter(|l| l.kind() == "damper" && l.get("damping") > 0.0) {
            for end in [Some(l.a), l.b].into_iter().flatten() {
                damped[find(&mut p, end)] = true;
            }
        }
        let mut groups: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        for (l, _) in &ring {
            groups.entry(find(&mut p, l.a)).or_default().push(l.name);
        }
        for (_, names) in groups.iter().filter(|(root, _)| !damped[**root]) {
            self.give(
                "MO201",
                "info",
                &format!("connectors.{}", names[0]),
                "",
                format!("the springs '{}' form a closed loop between solved DOFs with no damper: an internal mode that does not decay", names.join("', '")),
                "add a damper between two DOFs of the loop if the mode should decay",
            );
            if let Some(d) = self.out.last_mut() {
                d["connectors"] = json!(names);
            }
        }
    }
}

/// Whether the line through `o` along `a` meets the box `lo` to `hi`.
fn meets(o: Vec3, a: Vec3, lo: Vec3, hi: Vec3) -> bool {
    let (mut from, mut to) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        if a[i] == 0.0 {
            if o[i] < lo[i] || o[i] > hi[i] {
                return false;
            }
            continue;
        }
        let (s, t) = ((lo[i] - o[i]) / a[i], (hi[i] - o[i]) / a[i]);
        from = from.max(s.min(t));
        to = to.min(s.max(t));
    }
    from <= to
}

/// The checks of a flow case that the case parser takes and whose mesh was built; `graph` is its set-up graph.
pub(super) fn flow(settings: &Value, mesh: &Mesh, graph: &Value, input: &Input, out: &mut Vec<Value>) {
    let motions = entries(settings, "motions");
    if motions.is_empty() {
        return;
    }
    let mut named: BTreeMap<&str, By> = BTreeMap::new();
    if walk(settings, "dynamic_mesh.enabled") == Some(&json!(true)) {
        named.insert(text(settings, "dynamic_mesh.region_motion"), By::DynamicMesh);
    }
    for s in entries(settings, "sources").values() {
        let zone = (text(s, "zone") == "cell_zone").then(|| text(s, "cell_zone"));
        named.insert(text(s, "motion"), By::Frame(zone.unwrap_or_default()));
    }
    named.insert(text(settings, "mesh.sliding.motion"), By::Sliding);
    let mut k = Checks {
        input,
        settings,
        mesh,
        out,
    };
    for (n, m) in &motions {
        let by = named.get(n).copied();
        if by.is_none() {
            k.region(n, m);
        }
        let zone = match by {
            Some(By::Frame(zone)) => zone,
            _ => text(m, "region"),
        };
        if by != Some(By::Sliding) && text(m, "kind") != "fixed" && dof_of(m) == "rotation" {
            k.axis(n, m, zone);
        }
    }

    // the solved DOFs, one for each solved motion, and the parts that the connectors join
    let solved: Vec<(&str, &Value)> = motions
        .iter()
        .filter(|(_, m)| text(m, "kind") == "solved")
        .map(|(n, m)| (*n, *m))
        .collect();
    let dofs: Vec<String> = solved.iter().map(|(n, m)| format!("{n}.{}", dof_of(m))).collect();
    let place = |c: &Value, end: &str| dofs.iter().position(|d| d == text(c, end));
    let links: Vec<Link> = entries(settings, "connectors")
        .into_iter()
        .filter_map(|(name, c)| {
            let (a, b) = (place(c, "a")?, place(c, "b"));
            Some(Link { name, c, a, b })
        })
        .collect();
    let mut part: Vec<usize> = (0..solved.len()).collect();
    for l in &links {
        if let Some(b) = l.b {
            unite(&mut part, l.a, b);
        }
    }
    let part: Vec<usize> = (0..part.len()).map(|i| find(&mut part, i)).collect();

    let edges = graph["edges"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut fluid = vec![false; solved.len()];
    for (i, (n, m)) in solved.iter().enumerate() {
        let to = format!("dof:{}", dofs[i]);
        let edge = edges
            .iter()
            .any(|e| e["role"] == "loads" && e["to"] == to.as_str() && text(e, "from").starts_with("patch:"));
        let by = named.get(n);
        fluid[i] = edge || matches!(by, Some(By::DynamicMesh | By::Frame(_)));
        if by == Some(&By::Sliding) && !edge {
            k.walls(n, text(m, "region"), &[]);
        }
        if by == Some(&By::DynamicMesh) {
            // the moving patches, which load it otherwise, are walls (VC120)
            let load = list(m, "force_patches");
            let open = |p: &String| {
                let kind = walk(settings, "boundaries").and_then(|b| b.get(p));
                let kind = kind.map(|b| text(b, "velocity")).unwrap_or_default();
                matches!(kind, "zero_gradient" | "symmetry" | "freestream")
            };
            if !load.is_empty() && load.iter().all(open) {
                k.walls(n, "", &load);
            }
        }
    }

    // MO102 and MO104, of a part as a whole
    let position = |i: usize| {
        let m = solved[i].1;
        if dof_of(m) == "rotation" {
            number(m, "initial.angle")
        } else {
            dot(unit(vector(m, "axis")), vector(m, "origin")) + number(m, "initial.position")
        }
    };
    let off_rest = |l: &Link| {
        let (a, b, rest) = (position(l.a), l.b.map_or(0.0, position), l.get("rest"));
        let size = a.abs().max(b.abs()).max(rest.abs());
        l.kind() == "spring" && l.get("stiffness") > 0.0 && (a - b - rest).abs() > REST_TOL * size
    };
    for (i, (n, m)) in solved.iter().enumerate() {
        let mine = |j: usize| part[j] == part[i];
        let wet = (0..solved.len()).any(|j| mine(j) && fluid[j]);
        let moving = (0..solved.len()).any(|j| {
            let rate = |key| number(solved[j].1, key) != 0.0;
            mine(j) && (rate("initial.angular_velocity") || rate("initial.velocity"))
        });
        let joined: Vec<&Link> = links.iter().filter(|l| mine(l.a)).collect();
        let region = text(m, "region");
        if !wet && !moving && !joined.iter().any(|l| l.loads() || off_rest(l)) {
            k.give(
                "MO102",
                "warning",
                &format!("motions.{n}"),
                region,
                format!("nothing moves the solved motion '{n}': no fluid load, no load connector, no spring off its rest value and no initial speed; it stays at rest"),
                "add a load connector or an initial speed, or let the flow reach its walls through a technique that names it",
            );
        }
        let driven: Vec<&str> = joined
            .iter()
            .filter(|l| (l.a == i || l.b == Some(i)) && l.loads() && !l.resists())
            .map(|l| l.name)
            .collect();
        if dof_of(m) == "rotation" && !driven.is_empty() && !wet && !joined.iter().any(|l| l.resists()) {
            k.give(
                "MO104",
                "warning",
                &format!("motions.{n}"),
                region,
                format!("the load '{}' drives the rotation '{n}' and nothing resists it: no limit, brake, damper, load against the speed or fluid load; a runaway is found only in the motion's history", driven.join("', '")),
                "add a limit connector if a runaway should stop the run, or a brake, a damper or a table against the speed",
            );
        }
    }
    k.loops(&links, solved.len());
}
