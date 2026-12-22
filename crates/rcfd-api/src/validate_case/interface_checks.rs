//! F-1078 (ADR 1329): the pairs of a set-up and what is wrong with them. Of a flow case: CP002 a gap between the surfaces of
//! an interface pair, CP003 cells on the wrong side of it, CP004 a sliding region that its pair does not cut free, CP006 and
//! CP007 the unit and the axis of the solid case that `inertia_from` names. Of the coupling pairs of a set-up file, which
//! alone names both surfaces: CP005 a wet surface without a wall, CP006, CP007, CP101 a wall in no pair, CP102 surfaces that
//! do not face each other. An interface pair is read on the mesh before its join, which refuses most of these faults as VC110.

use super::participation_checks::{linked_solid, Solid};
use super::{diag, setup_graph, walk, Input};
use crate::analysis_setup::Pair;
use crate::case::{locate_line, Case};
use rcfd_core::units::{Dimension, Quantity, Unit};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_fem::mesh::SolidMesh;
use rcfd_fv::cosim::{interface_rows, MapMethod, MapSettings, Unmapped};
use rcfd_mesh::mesh::{Mesh, Patch, PatchKind};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

const INTERFACES: &str = crate::mesh_interfaces::TABLE;
/// CP002: the gap over the height of the cell at the interface.
const GAP: f64 = 0.01;
/// CP002: the gap over the size of the interface that the join accepts between the two patches (1e-5 of its size from one
/// radius for each patch, ADR 1329 amendment 1).
const JOIN_GAP: f64 = 2e-5;
/// CP005: the distance of a wet face from the wall over the larger of the two faces.
const REACH: f64 = 0.25;
/// CP005 and CP102: the share of the area.
const SHARE: f64 = 0.05;
/// CP006: the relative difference of two scales.
const SAME_SCALE: f64 = 1e-6;
/// CP006: how far a ratio of sizes may be from a power of ten, and the three ratios from each other.
const NEAR_POWER: f64 = 1.1;
/// CP007: the sine of the angle, and the origin over the largest radius (ADR 1300 D5).
const AXIS: f64 = 1e-6;

/// A finding; `path` is a key of the set-up file, or of the flow case with `in_flow`.
pub(crate) struct Found {
    pub code: &'static str,
    pub severity: &'static str,
    pub path: String,
    pub in_flow: bool,
    pub region: String,
    pub message: String,
    pub suggestion: &'static str,
    /// Further fields of the diagnostic.
    pub extra: Vec<(&'static str, Value)>,
}

impl Found {
    fn new(code: &'static str, path: String, region: &str, message: String, suggestion: &'static str) -> Found {
        Found {
            code,
            severity: if code.starts_with("CP1") { "warning" } else { "error" },
            path,
            in_flow: false,
            region: region.into(),
            message,
            suggestion,
            extra: Vec::new(),
        }
    }

    fn with(mut self, key: &'static str, value: Value) -> Found {
        self.extra.push((key, value));
        self
    }
}

fn text<'v>(v: &'v Value, path: &str) -> &'v str {
    walk(v, path).and_then(Value::as_str).unwrap_or_default()
}

/// Three numbers at `path`; `None` for anything else.
fn three(v: &Value, path: &str) -> Option<Vec3> {
    let list = walk(v, path)?.as_array()?;
    let x: Vec<f64> = list.iter().filter_map(Value::as_f64).collect();
    (x.len() == 3 && list.len() == 3).then(|| [x[0], x[1], x[2]])
}

fn direction(a: Vec3) -> Option<Vec3> {
    let n = norm(a);
    (n.is_finite() && n > 1e-300).then(|| unit(a))
}

/// `p` without its part along the unit axis `a` through `o`.
fn off_axis(p: Vec3, o: Vec3, a: Vec3) -> Vec3 {
    let d = sub(p, o);
    sub(d, scale(a, dot(d, a)))
}

fn mean(points: impl Iterator<Item = Vec3>) -> Vec3 {
    let (sum, n) = points.fold(([0.0; 3], 0.0), |(s, n), p| (add(s, p), n + 1.0));
    scale(sum, 1.0 / n)
}

/// The box round the points.
fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(mut lo, mut hi), p| {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
        (lo, hi)
    })
}

/// Boxes in the bins of a grid, to find those near a point.
struct Bins {
    boxes: Vec<(Vec3, Vec3)>,
    size: f64,
    map: HashMap<[i64; 3], Vec<usize>>,
    /// The boxes of many bins, asked every time.
    long: Vec<usize>,
}

impl Bins {
    fn new(boxes: Vec<(Vec3, Vec3)>) -> Bins {
        let longest = |&(lo, hi): &(Vec3, Vec3)| (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max);
        // a bin as large as the mean box: few bins per box, few boxes per bin
        let size = boxes.iter().map(longest).sum::<f64>() / boxes.len().max(1) as f64;
        let mut b = Bins {
            size: if size > 0.0 { size } else { 1.0 },
            boxes,
            map: HashMap::new(),
            long: Vec::new(),
        };
        for k in 0..b.boxes.len() {
            let (lo, hi) = b.boxes[k];
            if longest(&(lo, hi)) > 8.0 * b.size {
                b.long.push(k);
                continue;
            }
            for key in b.keys(lo, hi) {
                b.map.entry(key).or_default().push(k);
            }
        }
        b
    }

    fn keys(&self, lo: Vec3, hi: Vec3) -> Vec<[i64; 3]> {
        let at = |x: f64| (x / self.size).floor() as i64;
        let mut out = Vec::new();
        for i in at(lo[0])..=at(hi[0]) {
            for j in at(lo[1])..=at(hi[1]) {
                out.extend((at(lo[2])..=at(hi[2])).map(|k| [i, j, k]));
            }
        }
        out
    }

    /// The boxes that reach within `d` of `p` along every axis, in order.
    fn near(&self, p: Vec3, d: f64) -> Vec<usize> {
        let (lo, hi) = (p.map(|x| x - d), p.map(|x| x + d));
        let meets = |k: &usize| {
            let (a, b) = self.boxes[*k];
            (0..3).all(|i| a[i] <= hi[i] && b[i] >= lo[i])
        };
        // a reach of many bins: every box is asked
        if (2.0 * d / self.size + 2.0).powi(3) > self.boxes.len() as f64 {
            return (0..self.boxes.len()).filter(meets).collect();
        }
        let mut out: Vec<usize> = self
            .keys(lo, hi)
            .iter()
            .filter_map(|k| self.map.get(k))
            .flatten()
            .chain(&self.long)
            .copied()
            .filter(meets)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

// ---- the interface pairs of a flow case ----

/// The mesh of the case before the joins of `mesh.interfaces`; `None` where it does not build or its file is refused.
fn unjoined(case: &Case, settings: &Value, input: &Input) -> Option<Mesh> {
    (input.confine)("mesh.file", text(settings, "mesh.file")).ok()?;
    let mut bare = case.clone();
    for n in crate::mesh_interfaces::names(case) {
        bare.tree.remove_named(INTERFACES, &n).ok()?;
    }
    let built = catch_unwind(AssertUnwindSafe(|| crate::sim::build_untransformed_mesh(&bare)));
    built.ok()?.ok()
}

/// Which cells the zone `zone` holds; `None` without the zone.
fn flags(m: &Mesh, zone: &str) -> Option<Vec<bool>> {
    let mut out = vec![false; m.n_cells()];
    m.cell_zone(zone)?.ids.iter().for_each(|&c| out[c] = true);
    Some(out)
}

/// The points on faces of cells of both kinds.
fn shared_points(m: &Mesh, inside: &[bool]) -> Vec<bool> {
    let mut side = vec![0u8; m.n_points()];
    for f in 0..m.n_faces() {
        let bit = |c: usize| if inside[c] { 1 } else { 2 };
        let b = bit(m.owner()[f]) | m.neighbour().get(f).map_or(0, |&c| bit(c));
        m.face_points(f).iter().for_each(|&q| side[q] |= b);
    }
    side.iter().map(|&s| s == 3).collect()
}

/// An interface patch about the axis of its pair.
struct Ring {
    /// Point, radius and the height of the lowest cell on it, per point of the patch.
    points: Vec<(Vec3, f64, f64)>,
    /// The mean radius of the points.
    mean: f64,
    /// The smallest radius of a face centre and the largest of a point: the band of a surface of flat faces.
    band: (f64, f64),
    /// The extent along the axis.
    along: (f64, f64),
}

impl Ring {
    fn of(m: &Mesh, p: &Patch, o: Vec3, a: Vec3) -> Option<Ring> {
        let radius = |x: Vec3| norm(off_axis(x, o, a));
        let mut height: BTreeMap<usize, f64> = BTreeMap::new();
        let mut least = f64::INFINITY;
        for f in p.faces() {
            let h = m.cell_volumes()[m.owner()[f]] / m.face_area(f);
            least = least.min(radius(m.face_centres()[f]));
            for &q in m.face_points(f) {
                let e = height.entry(q).or_insert(f64::INFINITY);
                *e = e.min(h);
            }
        }
        if height.is_empty() {
            return None;
        }
        let points: Vec<_> = height
            .iter()
            .map(|(&q, &h)| (m.points()[q], radius(m.points()[q]), h))
            .collect();
        let z = |x: &(Vec3, f64, f64)| dot(sub(x.0, o), a);
        Some(Ring {
            mean: points.iter().map(|x| x.1).sum::<f64>() / points.len() as f64,
            band: (least, points.iter().map(|x| x.1).fold(0.0, f64::max)),
            along: points
                .iter()
                .map(z)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), z| (l.min(z), h.max(z))),
            points,
        })
    }
}

/// CP002: the point of one patch farthest from the radius of the other, where it is a gap.
fn gap(name: &str, patches: [&str; 2], rings: &[Ring; 2]) -> Option<Found> {
    let (lo, hi) = (
        rings[0].along.0.min(rings[1].along.0),
        rings[0].along.1.max(rings[1].along.1),
    );
    let size = (2.0 * PI * rings[0].mean.max(rings[1].mean)).hypot(hi - lo);
    let mut worst: Option<(f64, Vec3, f64, usize)> = None;
    for k in 0..2 {
        for &(x, r, h) in &rings[k].points {
            let d = (r - rings[1 - k].mean).abs();
            if d > GAP * h && d > JOIN_GAP * size && worst.as_ref().is_none_or(|w| d > w.0) {
                worst = Some((d, x, h, k));
            }
        }
    }
    let (d, x, h, k) = worst?;
    let m = format!(
        "a point of the patch '{}' is {d:.6e} m from the radius {:.6e} m of the patch '{}', {:.3} of the height {h:.3e} m of its \
         cell (at most {GAP}); it is at {x:?}",
        patches[k],
        rings[1 - k].mean,
        patches[1 - k],
        d / h
    );
    let fix = "put both patches on one cylinder about the pair's axis: correct the pair's origin and axis, or the radius of one block";
    Some(
        Found::new("CP002", format!("{INTERFACES}.{name}"), patches[k], m, fix)
            .with("point", json!(x))
            .with("distance", json!(d)),
    )
}

/// The box of each cell.
fn cell_boxes(m: &Mesh, cells: &[usize]) -> Vec<(Vec3, Vec3)> {
    let points = |&c: &usize| {
        m.cell_faces(c)
            .iter()
            .flat_map(|&f| m.face_points(f))
            .map(|&q| m.points()[q])
    };
    cells.iter().map(|c| bounds(points(c))).collect()
}

/// Whether `x` is in the cell `c`, behind each of its faces.
fn holds(m: &Mesh, c: usize, x: Vec3) -> bool {
    m.cell_faces(c).iter().all(|&f| {
        let s = dot(m.face_area_vectors()[f], sub(x, m.face_centres()[f]));
        if m.owner()[f] == c {
            s < 0.0
        } else {
            s > 0.0
        }
    })
}

/// CP003: the cells on the wrong side of the interface, in the groups that touch or overlap the other block.
fn wrong_side(
    name: &str,
    zone: &str,
    m: &Mesh,
    rotor: &[bool],
    rp: &Patch,
    rings: &[Ring; 2],
    line: (Vec3, Vec3),
) -> Option<Found> {
    let (o, a) = line;
    // the side of the rotor, from its own faces of the interface: the rotor may be outside its stator
    let (mut out, mut area) = (0.0, 0.0);
    for f in rp.faces().filter(|&f| rotor[m.owner()[f]]) {
        out += dot(m.face_area_vectors()[f], unit(off_axis(m.face_centres()[f], o, a)));
        area += m.face_area(f);
    }
    if out.abs() < 0.5 * area || area == 0.0 {
        return None; // no cylinder about this axis, which the join refuses
    }
    let along = (
        rings[0].along.0.min(rings[1].along.0),
        rings[0].along.1.max(rings[1].along.1),
    );
    let depth = |c: usize| {
        let x = m.cell_centres()[c];
        let (r, z) = (norm(off_axis(x, o, a)), dot(sub(x, o), a));
        if z <= along.0 || z >= along.1 {
            return 0.0;
        }
        // against the patch of the other block: a rotor cell beyond the stator's side, and the reverse
        let band = rings[usize::from(rotor[c])].band;
        if rotor[c] == (out > 0.0) {
            r - band.1
        } else {
            band.0 - r
        }
    };
    let wrong: Vec<bool> = (0..m.n_cells()).map(|c| depth(c) > 0.0).collect();
    if !wrong.iter().any(|w| *w) {
        return None;
    }
    let shared = shared_points(m, rotor);
    let blocks = [false, true].map(|side| {
        let cells: Vec<usize> = (0..m.n_cells()).filter(|&c| rotor[c] == side).collect();
        let bins = Bins::new(cell_boxes(m, &cells));
        (cells, bins)
    });
    let meets = |c: usize| {
        let x = m.cell_centres()[c];
        let (cells, bins) = &blocks[usize::from(!rotor[c])];
        m.cell_faces(c)
            .iter()
            .any(|&f| m.face_points(f).iter().any(|&q| shared[q]))
            || bins.near(x, 0.0).iter().any(|&k| holds(m, cells[k], x))
    };
    let mut seen = vec![false; m.n_cells()];
    let mut count = [0usize; 2];
    let mut worst: Option<(f64, usize)> = None;
    for first in (0..m.n_cells()).filter(|&c| wrong[c]) {
        if seen[first] {
            continue;
        }
        seen[first] = true;
        let mut group = vec![first];
        let mut k = 0;
        while k < group.len() {
            for n in m.cell_neighbours(group[k]) {
                if wrong[n] && !seen[n] && rotor[n] == rotor[first] {
                    seen[n] = true;
                    group.push(n);
                }
            }
            k += 1;
        }
        if !group.iter().any(|&c| meets(c)) {
            continue; // a cup-shaped rotor reaches round its stator and touches nothing
        }
        count[usize::from(rotor[first])] += group.len();
        for c in group {
            if worst.is_none_or(|w| depth(c) > w.0) {
                worst = Some((depth(c), c));
            }
        }
    }
    let (d, c) = worst?;
    let x = m.cell_centres()[c];
    let msg = format!(
        "{} cells of the zone '{zone}' and {} other cells lie on the wrong side of the interface, where they touch or overlap the \
         other block; the worst is cell {c} at {x:?}, {d:.3e} m beyond it",
        count[1], count[0]
    );
    let fix = "name in rotor_zone exactly the cells of the rotor block, and give the blocks meshes that meet at the interface";
    Some(
        Found::new("CP003", format!("{INTERFACES}.{name}.rotor_zone"), zone, msg, fix)
            .with("cells", json!(count[0] + count[1]))
            .with("worst_cell", json!(c)),
    )
}

/// CP002 and CP003 of each pair, and CP004 of the motion that the sliding pair follows.
fn pairs(case: &Case, settings: &Value, input: &Input, out: &mut Vec<Found>) {
    let names = crate::mesh_interfaces::names(case);
    let motion = text(settings, "mesh.sliding.motion");
    if text(settings, "mesh.source") != "file" || (names.is_empty() && motion.is_empty()) {
        return;
    }
    let Some(m) = unjoined(case, settings, input) else {
        return;
    };
    for n in &names {
        let p = |k: &str| format!("{INTERFACES}.{n}.{k}");
        let [zone, rp, sp] = ["rotor_zone", "rotor_patch", "stator_patch"].map(|k| text(settings, &p(k)));
        let origin = three(settings, &p("origin")).unwrap_or([0.0; 3]);
        let axis = three(settings, &p("axis")).and_then(direction);
        // a name that the mesh does not have is the build's to refuse
        let (Some(axis), Some(rotor), Some(a), Some(b)) = (axis, flags(&m, zone), m.patch(rp), m.patch(sp)) else {
            continue;
        };
        let (Some(ra), Some(rb)) = (Ring::of(&m, a, origin, axis), Ring::of(&m, b, origin, axis)) else {
            continue;
        };
        let rings = [ra, rb];
        out.extend(gap(n, [rp, sp], &rings));
        // `rings` by the block of the cell that is asked: a rotor cell against the stator's patch
        out.extend(wrong_side(n, zone, &m, &rotor, a, &rings, (origin, axis)));
    }
    let region = text(settings, &format!("motions.{motion}.region"));
    if let (false, Some(inside)) = (motion.is_empty(), flags(&m, region)) {
        let shared = shared_points(&m, &inside);
        let count = shared.iter().filter(|s| **s).count();
        if let Some(q) = shared.iter().position(|s| *s) {
            let x = m.points()[q];
            let msg = format!(
                "the region '{region}' slides, and {count} of its nodes are nodes of cells that do not move with it, the first at \
                 {x:?}; a conformal boundary cannot slide"
            );
            let fix = "split the mesh there into two surfaces and declare them as the pair of mesh.interfaces, or move the region by another technique";
            out.push(
                Found::new("CP004", format!("motions.{motion}.region"), region, msg, fix)
                    .with("nodes", json!(count))
                    .with("point", json!(x)),
            );
        }
    }
}

// ---- units and axes ----

/// The length unit that the import sidecar of the mesh file states, in metres; `None` for `unknown` and without one.
fn stated_unit(mesh_file: &Path) -> Option<(String, f64)> {
    let mut path = mesh_file.as_os_str().to_owned();
    path.push(crate::rotor_rules::SIDECAR_SUFFIX);
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let name = doc.get("length_unit")?.as_str()?;
    if name == "unknown" {
        return None;
    }
    let factor = Unit::parse(name).ok()?.to_si(1.0);
    Some((name.to_string(), factor))
}

/// CP006 by the two sidecars; a solid case has no `mesh.scale`.
fn units(path: String, region: &str, flow: &Path, flow_scale: f64, solid: &Path) -> Option<Found> {
    let ((fu, f), (su, s)) = (stated_unit(flow)?, stated_unit(solid)?);
    let factor = flow_scale * s / f;
    if (factor - 1.0).abs() <= SAME_SCALE {
        return None;
    }
    let m = format!(
        "one length is {factor:.6e} times as long in the flow mesh as in the solid mesh: their import records state '{fu}' (with \
         mesh.scale = {flow_scale}) and '{su}'"
    );
    Some(Found::new("CP006", path, region, m, SCALE_FIX).with("factor", json!(factor)))
}

const SCALE_FIX: &str = "bring both meshes to one length unit: set mesh.scale of the flow case, or export the solid mesh again in that unit";

/// Three lengths of a solid case file as written: numbers in metres or texts with a unit.
fn lengths(v: Option<&Value>) -> Vec3 {
    let one = |v: &Value| match v {
        Value::String(s) => Quantity::parse(s).ok()?.expect(Dimension::LENGTH).ok(),
        v => v.as_f64(),
    };
    let x: Vec<f64> = v
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(one)
        .collect();
    match x[..] {
        [a, b, c] => [a, b, c],
        _ => [0.0; 3],
    }
}

/// The axes about which the solid case turns, each with its key; no origin where the case leaves it to a motion's history.
fn solid_axes(file: &Value) -> Vec<(String, Vec3, Option<Vec3>)> {
    let mut tables = vec!["rotating".to_string(), "transient.speed_history".to_string()];
    let loads = walk(file, "loads").and_then(Value::as_object);
    let mut spun: Vec<String> = loads
        .into_iter()
        .flatten()
        .filter(|(_, l)| text(l, "kind") == "centrifugal")
        .map(|(n, _)| format!("loads.{n}"))
        .collect();
    spun.sort();
    tables.extend(spun);
    let axis = |t: String| {
        let a = direction(three(file, &format!("{t}.axis"))?)?;
        let has = |k: &str| walk(file, &format!("{t}.{k}")).is_some();
        let own = has("origin") || !(has("file") || has("run"));
        let origin = own.then(|| lengths(walk(file, &format!("{t}.origin"))));
        Some((t, a, origin))
    };
    tables.into_iter().filter_map(axis).collect()
}

/// CP007: the first axis of the solid case that is not the axis line of the motion `motion`.
fn axes(case: &Case, motion: &str, solid: &Solid, name: &str) -> Option<Found> {
    let (axis, origin) = crate::motions::axis_and_origin(case, motion)?;
    let a = direction(axis)?;
    let off = |p: Vec3| norm(off_axis(p, origin, a));
    let radius = solid.mesh.nodes().iter().map(|&p| off(p)).fold(0.0, f64::max);
    solid_axes(&solid.file).into_iter().find_map(|(key, b, o)| {
        let sine = norm(cross(a, b));
        let how = if sine > AXIS {
            format!("its direction {b:?} is off by {sine:.3e} (the sine of the angle, at most {AXIS:e})")
        } else {
            let o = o.filter(|&o| off(o) > AXIS * radius)?;
            format!(
                "its origin {o:?} is {:.3e} m off it (at most {AXIS:e} of the part's largest radius, {radius:.3e} m)",
                off(o)
            )
        };
        let m = format!("the solid case {name} turns about another axis than the motion '{motion}', {axis:?} through {origin:?}: at {key} {how}");
        let mut f = Found::new("CP007", format!("motions.{motion}.axis"), motion, m, "give the motion and the solid case one axis and origin");
        f.in_flow = true;
        Some(f)
    })
}

/// CP006 and CP007 of the solid cases that the solved motions take their inertia from.
fn links(case: &Case, settings: &Value, input: &Input, out: &mut Vec<Found>) {
    let motions = walk(settings, "motions").and_then(Value::as_object);
    let mut names: Vec<&String> = motions.into_iter().flat_map(|t| t.keys()).collect();
    names.sort();
    for n in names {
        let key = format!("motions.{n}.inertia_from.solid_case");
        let file = text(settings, &key);
        if text(settings, &format!("motions.{n}.kind")) != "solved" || file.is_empty() {
            continue;
        }
        let Ok(Some(solid)) = catch_unwind(AssertUnwindSafe(|| linked_solid(input, &key, file))) else {
            continue;
        };
        // both names are asked again with the ending of the sidecar
        let side = |f: &str| {
            let name = format!("{f}{}", crate::rotor_rules::SIDECAR_SUFFIX);
            (input.confine)("mesh.file", &name).is_ok()
        };
        let flow = text(settings, "mesh.file");
        let folder = Path::new(file).parent().unwrap_or(Path::new(""));
        let part = folder
            .join(text(&solid.file, "mesh.file"))
            .to_string_lossy()
            .replace('\\', "/");
        let files = [settings, &solid.file].iter().all(|s| text(s, "mesh.source") == "file");
        if files && side(flow) && side(&part) {
            let scale = walk(settings, "mesh.scale").and_then(Value::as_f64).unwrap_or(1.0);
            out.extend(units(
                key,
                file,
                &input.base_dir.join(flow),
                scale,
                &input.base_dir.join(part),
            ));
        }
        out.extend(axes(case, n, &solid, file));
    }
}

/// The diagnostics `out` of a flow case and those of ADR 1329 after them, whether or not its mesh was built.
pub(super) fn flow(case: &Case, settings: &Value, input: &Input, mut out: Vec<Value>) -> Vec<Value> {
    let mut found = Vec::new();
    pairs(case, settings, input, &mut found);
    links(case, settings, input, &mut found);
    for f in found {
        let mut v = diag(
            f.code,
            f.severity,
            "coupling",
            &f.path,
            Some(f.region),
            f.message,
            f.suggestion.into(),
        );
        for (k, x) in f.extra {
            v[k] = x;
        }
        if let Some(l) = (!input.is_json).then(|| locate_line(input.text, &f.path)).flatten() {
            v["line"] = json!(l);
        }
        out.push(v);
    }
    out
}

// ---- the coupling pairs of a set-up file ----

/// The flow side of a set-up: its case and the mesh that the run starts on.
pub(crate) struct FlowSide {
    pub case: Case,
    pub settings: Value,
    pub mesh: Mesh,
}

/// The wall patch of a pair as elements of at most four nodes, the patch of a sector repeated about its axis.
struct Wall {
    nodes: Vec<Vec3>,
    elements: Vec<Vec<usize>>,
    /// The size and the outward normal of the face of each element.
    faces: Vec<(f64, Vec3)>,
    bins: Bins,
    largest: f64,
}

impl Wall {
    fn of(m: &Mesh, p: &Patch) -> Wall {
        let turn = m
            .patches()
            .iter()
            .filter(|q| q.kind == PatchKind::Cyclic)
            .find_map(|q| q.rotation)
            .filter(|r| r.angle != 0.0);
        let copies = turn.map_or(1, |r| (2.0 * PI / r.angle.abs()).round().max(1.0) as usize);
        let (mut nodes, mut elements, mut faces) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..copies {
            let at = |x: Vec3| match turn {
                Some(r) if k > 0 => rcfd_mesh::mesh::PeriodicRotation {
                    angle: k as f64 * r.angle,
                    ..r
                }
                .apply_point(x),
                _ => x,
            };
            let zero = at([0.0; 3]);
            for f in p.faces() {
                let first = nodes.len();
                nodes.extend(m.face_points(f).iter().map(|&q| at(m.points()[q])));
                let n = nodes.len() - first;
                let face = (m.face_area(f).sqrt(), sub(at(unit(m.face_area_vectors()[f])), zero));
                let split: Vec<Vec<usize>> = if n <= 4 {
                    vec![(first..first + n).collect()]
                } else {
                    (1..n - 1).map(|i| vec![first, first + i, first + i + 1]).collect()
                };
                faces.extend(split.iter().map(|_| face));
                elements.extend(split);
            }
        }
        let boxes = elements.iter().map(|e| bounds(e.iter().map(|&i| nodes[i]))).collect();
        Wall {
            bins: Bins::new(boxes),
            largest: faces.iter().map(|f| f.0).fold(0.0, f64::max),
            nodes,
            elements,
            faces,
        }
    }

    /// The elements within `REACH` of the larger face of `x`, the centre of a solid face of size `size`, by the
    /// nearest-element map of F-362.
    fn near(&self, x: Vec3, size: f64) -> Vec<usize> {
        let within = |e: &usize| {
            let nodes: Vec<Vec3> = self.elements[*e].iter().map(|&i| self.nodes[i]).collect();
            let settings = MapSettings {
                method: MapMethod::Projection { correct_offset: false },
                max_distance: REACH * size.max(self.faces[*e].0),
                unmapped: Unmapped::Nearest,
            };
            interface_rows(&nodes, &[(0..nodes.len()).collect()], &[x], &settings)
                .is_ok_and(|(_, r)| r.outside.is_empty())
        };
        let boxes = self.bins.near(x, REACH * size.max(self.largest));
        boxes.into_iter().filter(within).collect()
    }
}

/// The factor by which the box `a` is larger than `b` when it is near a power of ten other than 1 and one along every axis.
fn power_of_ten(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> Option<f64> {
    let (la, lb) = (sub(a.1, a.0), sub(b.1, b.0));
    let most = |l: Vec3| l.into_iter().fold(0.0, f64::max);
    let flat = |l: Vec3, i: usize| l[i] <= 1e-6 * most(l);
    let mut ratios = Vec::new();
    for i in 0..3 {
        match (flat(la, i), flat(lb, i)) {
            (true, true) => {}
            (false, false) => ratios.push(la[i] / lb[i]),
            _ => return None,
        }
    }
    let (lo, hi) = ratios
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(l, h), &r| (l.min(r), h.max(r)));
    let factor = most(la) / most(lb);
    let power = factor.log10().round();
    let near = |x: f64| (1.0 / NEAR_POWER..=NEAR_POWER).contains(&x);
    (!ratios.is_empty() && power != 0.0 && near(factor / 10f64.powf(power)) && near(hi / lo)).then_some(factor)
}

/// CP005, CP006 and CP102 of the pair `p`; `by_unit` when its sidecars have already given CP006.
fn surfaces(p: &Pair, flow: &Mesh, patch: &Patch, solid: &SolidMesh, by_unit: bool, out: &mut Vec<Found>) {
    let path = format!("coupling.pairs.{}", p.name);
    let set = p.solid_set.as_str();
    let wall = Wall::of(flow, patch);
    let (mut total, mut dry, mut same_way) = (0.0, 0.0, 0.0);
    let mut dry_points = Vec::new();
    let mut points = Vec::new();
    for &f in solid.surface_set(set).unwrap_or_default() {
        let x: Vec<Vec3> = solid.face_nodes(f).iter().map(|&n| solid.nodes()[n]).collect();
        let area = solid.face_area(f);
        total += area;
        let near = wall.near(mean(x.iter().copied()), area.sqrt());
        let n = solid.face_area_vector(f);
        if near.is_empty() {
            dry += area;
            dry_points.extend(x.iter().copied());
        } else if !near.iter().any(|&e| dot(wall.faces[e].1, n) < 0.0) {
            same_way += area;
        }
        points.extend(x);
    }
    if total <= 0.0 {
        return;
    }
    if dry > SHARE * total && !by_unit {
        let ratio = power_of_ten(bounds(points.iter().copied()), bounds(wall.nodes.iter().copied()));
        if let Some(factor) = ratio {
            let m = format!(
                "the surface set '{set}' is {factor:.6e} times as large as the patch '{}', near a power of ten, and {:.1} % of its \
                 area has no wall near it: the two meshes are in different length units",
                p.flow_patch,
                100.0 * dry / total
            );
            out.push(Found::new("CP006", path.clone(), set, m, SCALE_FIX).with("factor", json!(factor)));
        } else {
            let (lo, hi) = bounds(dry_points.into_iter());
            let m = format!(
                "{dry:.6e} m2 of the {total:.6e} m2 of the surface set '{set}' ({:.1} %, at most {:.0} %) have no face of the patch \
                 '{}' within {REACH} of a face size; they lie between {lo:?} and {hi:?}",
                100.0 * dry / total,
                100.0 * SHARE,
                p.flow_patch
            );
            let fix = "name the patch that wets this surface, or a surface set that holds only wetted faces";
            out.push(
                Found::new("CP005", format!("{path}.solid_set"), set, m, fix)
                    .with("unmapped_area", json!(dry))
                    .with("area", json!(total))
                    .with("bbox", json!([lo, hi])),
            );
        }
    }
    let wet = total - dry;
    if wet > 0.0 && same_way > SHARE * wet {
        let share = same_way / wet;
        let m = format!(
            "{:.1} % of the area of the surface set '{set}' that lies on the patch '{}' has its outward normal the same way as the \
             fluid's; the fluid and the solid must face each other",
            100.0 * share,
            p.flow_patch
        );
        let fix = "name the side of the part that the fluid wets, or turn the normals of the shell elements of the set";
        out.push(Found::new("CP102", path, set, m, fix).with("share", json!(share)));
    }
}

/// The checks of the coupling pairs of a set-up (ADR 1329). `files` are the mesh files of the two cases, `None` where a sidecar
/// may not be read.
pub(crate) fn coupled(pairs: &[&Pair], flow: &FlowSide, solid: &Solid, files: Option<[&Path; 2]>) -> Vec<Found> {
    let mut out = Vec::new();
    let m = &flow.mesh;
    let plane = m.patches().iter().any(|p| p.kind == PatchKind::Empty);
    for p in pairs {
        let Some(patch) = m.patch(&p.flow_patch) else { continue };
        let by_unit = files.and_then(|[f, s]| {
            let scale = walk(&flow.settings, "mesh.scale")
                .and_then(Value::as_f64)
                .unwrap_or(1.0);
            units(format!("coupling.pairs.{}", p.name), &p.solid_set, f, scale, s)
        });
        let known = by_unit.is_some();
        out.extend(by_unit);
        if !plane {
            surfaces(p, m, patch, &solid.mesh, known, &mut out);
        }
    }
    // the motions whose region a pair wets
    for n in flow.case.tree.names("motions").unwrap_or_default() {
        let at = |k: &str| text(&flow.settings, &format!("motions.{n}.{k}"));
        let Some(inside) = flags(m, at("region")) else { continue };
        let on_it = |p: &&&Pair| {
            m.patch(&p.flow_patch)
                .is_some_and(|q| q.faces().any(|f| inside[m.owner()[f]]))
        };
        if at("kind") == "fixed" || !pairs.iter().any(|p| on_it(&p)) {
            continue;
        }
        out.extend(axes(&flow.case, &n, solid, "of the set-up"));
        for w in setup_graph::rotor_walls(&flow.settings, m, at("region")) {
            if pairs.iter().any(|p| p.flow_patch == w) {
                continue;
            }
            let msg = format!(
                "the wall '{w}' of the moving region '{}' is in no coupling pair, while other walls of the region are",
                at("region")
            );
            let fix = "add the wall to a pair of the set-up, or leave it out on purpose: its part is then rigid and takes no load";
            let mut f = Found::new("CP101", format!("boundaries.{w}"), &w, msg, fix);
            f.in_flow = true;
            out.push(f);
        }
    }
    out
}
