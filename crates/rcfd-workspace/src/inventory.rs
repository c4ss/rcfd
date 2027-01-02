//! The region inventory of a mesh and the read-only query `inspect_mesh` (F-1023, ADR 0938): every cell zone, patch,
//! face zone and node set of a project case's mesh or of a mesh under `meshes/`, with its kind, tag, dimension, counts,
//! volume or area, centroid, bounding box, the normal of a planar face set, the radial and axial extent and the
//! surface-of-revolution measure of the MRF check about a given axis and origin, its adjacency, and suggested roles with
//! their evidence. Nothing here writes to the project, and no suggestion is applied.
//!
//! The revolution measure of a face of centre `c` and area vector `S` is `|(a x (c - o)) . S| / (|r_perp| |S|)`, the
//! expression of `rcfd_fv::sources::MrfZone::worst_non_axisymmetry` with the angular velocity divided out; a cell zone
//! takes the largest over the faces with exactly one side in the zone (faces of `Empty` patches left out), the face set
//! of that check without cyclic seams.
//!
//! F-1089 (ADR 1003): for a native mesh file (`*.rcfdmesh` with the container magic) the reply also carries the file's
//! origin (`mesh_origin`), its `recipe` and its `provided` structures ([`add_native`]); every other mesh gives the reply it gave before.
//!
//! F-1158 (ADR 1074 D1): a native file holding a solid mesh only is reported, not refused: its counts and blocks under
//! `solid` and its node, element and surface sets as regions of entity `solid_set` ([`solid_inventory`]), with the keys
//! of F-1089.
//!
//! F-1117 (ADR 1276 D6, D7): with a case, every region also has `roles`, its role in the case's physics derived from the
//! features that attach to it ([`rcfd_api::validate_case::participation`]), and a solid case is taken too.

use crate::create::invalid;
use crate::layer_report;
use crate::meshes::{refused_file, resolve_mesh_file};
use crate::{
    err, project_error as perr, text_len, RpcError, Workspace, NOT_FOUND, PARAMS, REFUSED, TEXT_BUDGET, VALIDATION,
};
use rcfd_api::case::Case;
use rcfd_api::solid_case::SolidCase;
use rcfd_api::validate_case::participation::{derive, Participation, RegionMesh};
use rcfd_fem::SolidMesh;
use rcfd_io::native_mesh::{self, Lattice, LayerStackRecord, NativeMesh, LAYERING};
use rcfd_io::region_roles::guess_kind_assignment;
use rcfd_mesh::narrow::{narrow_places, Bounds, Narrow};
use rcfd_mesh::wall_shape::FEATURE_ANGLE_DEG;
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_project::atomic;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

type V3 = [f64; 3];

/// Default `limit` of a page.
pub const DEFAULT_LIMIT: usize = 100;
/// Largest `limit`.
pub const MAX_LIMIT: usize = 500;
/// Revolution measure at or below which a surface counts as one of revolution (the MRF check's limit).
pub const REVOLUTION_TOL: f64 = 1e-6;
/// Largest face count of a patch tried for a rotational pair.
pub const PAIR_MAX_FACES: usize = 20_000;
/// Longest `bounds` list of a region.
pub const MAX_BOUNDS: usize = 50;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// The axis and origin of the radial and revolution measures.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// Unit axis.
    pub axis: V3,
    /// A point on the axis.
    pub origin: V3,
}

impl Frame {
    /// `axis` normalised; `None` for a zero or non-finite vector or a non-finite origin.
    pub fn new(axis: V3, origin: V3) -> Option<Frame> {
        let n = norm(axis);
        if !n.is_finite() || n == 0.0 || origin.iter().any(|x| !x.is_finite()) {
            return None;
        }
        Some(Frame {
            axis: scale(axis, 1.0 / n),
            origin,
        })
    }

    fn perp(&self, p: V3) -> V3 {
        let rel = sub(p, self.origin);
        sub(rel, scale(self.axis, dot(rel, self.axis)))
    }

    fn axial(&self, p: V3) -> f64 {
        dot(sub(p, self.origin), self.axis)
    }

    /// The revolution measure of one face (`None` where `|r_perp| |S|` is 0, as the MRF check skips it).
    pub fn face_measure(&self, c: V3, s: V3) -> Option<f64> {
        let rel = sub(c, self.origin);
        let denom = norm(self.perp(c)) * norm(s);
        (denom > 0.0).then(|| dot(cross(self.axis, rel), s).abs() / denom)
    }
}

/// Integer tags of a mesh file's regions by (dimension, name), and where they come from.
#[derive(Debug, Clone, Default)]
pub struct Tags {
    /// (dimension, name) to tag.
    pub by_name: BTreeMap<(u32, String), i64>,
    /// `physical` or `zone_id` for the tags of `by_name`.
    pub source: &'static str,
    /// The file is a Gmsh file (names `entity_<dim>_<tag>` carry an elementary tag).
    pub gmsh: bool,
}

/// The tags of an Exodus II file (F-1036, ADR 0951 D8): the IDs of its blocks (dimension 3), side sets (2) and node sets
/// (0).
pub fn exodus_tags(report: &rcfd_io::exodus::ExodusReport) -> Tags {
    let mut t = Tags {
        source: "exodus_id",
        ..Tags::default()
    };
    for (dim, list) in [(3, &report.blocks), (2, &report.side_sets), (0, &report.node_sets)] {
        for e in list {
            t.by_name.insert((dim, e.name.clone()), e.id);
        }
    }
    t
}

/// The tags of a mesh file's bytes: a Gmsh file's `$PhysicalNames`, a Fluent file's zone ids.
pub fn file_tags(bytes: &[u8]) -> Tags {
    let first = bytes.iter().copied().find(|b| !b.is_ascii_whitespace());
    if first == Some(b'(') || bytes.starts_with(&[0x1f, 0x8b]) {
        let mut t = Tags {
            source: "zone_id",
            ..Tags::default()
        };
        if let Ok((_, rep)) = rcfd_io::fluent::read_bytes(bytes, &rcfd_io::fluent::Options::default()) {
            for z in rep.zones {
                t.by_name.insert((2, z.name), z.id as i64);
            }
        }
        return t;
    }
    let mut t = Tags {
        source: "physical",
        gmsh: true,
        ..Tags::default()
    };
    let Some(at) = find(bytes, b"$PhysicalNames") else {
        return t;
    };
    let rest = &bytes[at..];
    let end = find(rest, b"$EndPhysicalNames").unwrap_or(rest.len());
    let text = String::from_utf8_lossy(&rest[..end]);
    for line in text.lines().skip(2) {
        let mut it = line.trim().splitn(3, char::is_whitespace);
        let (Some(d), Some(tag), Some(name)) = (it.next(), it.next(), it.next()) else {
            continue;
        };
        if let (Ok(d), Ok(tag)) = (d.parse::<u32>(), tag.parse::<i64>()) {
            t.by_name.insert((d, name.trim().trim_matches('"').to_string()), tag);
        }
    }
    t
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn tag_of(tags: &Tags, dim: u32, name: &str) -> (Value, Value) {
    if let Some(t) = tags.by_name.get(&(dim, name.to_string())) {
        return (json!(t), json!(tags.source));
    }
    if tags.gmsh {
        if let Some(rest) = name.strip_prefix("entity_") {
            let mut it = rest.splitn(2, '_');
            if let (Some(d), Some(t)) = (it.next(), it.next()) {
                if let (Ok(d), Ok(t)) = (d.parse::<u32>(), t.parse::<i64>()) {
                    if d == dim {
                        return (json!(t), json!("elementary"));
                    }
                }
            }
        }
    }
    (Value::Null, Value::Null)
}

/// Geometry of one face set or cell set, before it becomes JSON.
struct Geo {
    nodes: BTreeSet<usize>,
    measure: f64,
    at: Option<usize>,
}

/// Facts of one patch used by the suggestion rules.
struct PatchFacts {
    faces: usize,
    area: f64,
    centroid: V3,
    normal: Option<V3>,
    rmin: f64,
    rmax: f64,
    amin: f64,
    amax: f64,
    measure: f64,
    zones: BTreeSet<usize>,
}

fn node_extent(mesh: &Mesh, fr: &Frame, nodes: &BTreeSet<usize>) -> (V3, V3, f64, f64, f64, f64) {
    let pts = mesh.points();
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let (mut rmin, mut rmax, mut amin, mut amax) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &n in nodes {
        let p = pts[n];
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
        let r = norm(fr.perp(p));
        rmin = rmin.min(r);
        rmax = rmax.max(r);
        let a = fr.axial(p);
        amin = amin.min(a);
        amax = amax.max(a);
    }
    if nodes.is_empty() {
        return ([0.0; 3], [0.0; 3], 0.0, 0.0, 0.0, 0.0);
    }
    (lo, hi, rmin, rmax, amin, amax)
}

/// The diagonal of the mesh's bounding box.
fn diagonal(mesh: &Mesh) -> f64 {
    let pts = mesh.points();
    if pts.is_empty() {
        return 0.0;
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in pts {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    norm(sub(hi, lo))
}

/// A face set's area, centroid, planar normal and geometry.
fn face_set(mesh: &Mesh, fr: &Frame, faces: &[usize], l: f64) -> (f64, V3, Option<V3>, Geo) {
    let (fc, sf) = (mesh.face_centres(), mesh.face_area_vectors());
    let (mut area, mut c, mut s_sum) = (0.0, [0.0; 3], [0.0; 3]);
    let mut nodes = BTreeSet::new();
    let (mut measure, mut at) = (0.0, None);
    for &f in faces {
        let a = norm(sf[f]);
        area += a;
        c = add(c, scale(fc[f], a));
        s_sum = add(s_sum, sf[f]);
        nodes.extend(mesh.face_points(f).iter().copied());
        if let Some(m) = fr.face_measure(fc[f], sf[f]) {
            if m > measure {
                (measure, at) = (m, Some(f));
            }
        }
    }
    let centroid = if area > 0.0 { scale(c, 1.0 / area) } else { [0.0; 3] };
    let sn = norm(s_sum);
    let normal = (sn > 0.0).then(|| scale(s_sum, 1.0 / sn)).filter(|n| {
        let pts = mesh.points();
        nodes.iter().all(|&i| dot(sub(pts[i], centroid), *n).abs() <= 1e-9 * l)
    });
    (area, centroid, normal, Geo { nodes, measure, at })
}

fn place(mesh: &Mesh, at: Option<usize>) -> Value {
    match at {
        Some(f) => match mesh.patch_of_face(f) {
            Some(p) => json!(format!("patch '{}'", p.name)),
            None => json!("the interface to other cells"),
        },
        None => Value::Null,
    }
}

fn bounds_json(map: &BTreeMap<String, usize>, key: &str) -> (Value, usize) {
    let total = map.len();
    let list: Vec<Value> = map
        .iter()
        .take(MAX_BOUNDS)
        .map(|(n, c)| json!({key: n, "faces": c}))
        .collect();
    (json!(list), total)
}

fn kind_name(k: PatchKind) -> String {
    format!("{k:?}").to_lowercase()
}

fn suggestion(kind: &str, feature: &str, partner: Option<&str>, rule: &str, evidence: Value) -> Value {
    json!({"kind": kind, "feature": feature, "partner": partner, "rule": rule, "evidence": evidence, "applied": false})
}

/// The mesh-wide answer and the full list of regions of `mesh` about `fr`, with `tags` for the names of a file.
pub fn inventory(mesh: &Mesh, fr: &Frame, tags: &Tags) -> (Value, Vec<Value>) {
    let l = diagonal(mesh);
    let (fc, sf) = (mesh.face_centres(), mesh.face_area_vectors());
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let ni = mesh.n_internal_faces();
    let zones = mesh.cell_zones();
    let mut zone_of: Vec<Option<usize>> = vec![None; mesh.n_cells()];
    for (zi, z) in zones.iter().enumerate() {
        for &c in &z.ids {
            if zone_of[c].is_none() {
                zone_of[c] = Some(zi);
            }
        }
    }
    let zname = |z: Option<usize>| z.map_or("unzoned".to_string(), |i| zones[i].name.clone());
    let mut empty = vec![false; mesh.n_faces()];
    for p in mesh.patches() {
        if p.kind == PatchKind::Empty {
            for f in p.faces() {
                empty[f] = true;
            }
        }
    }

    // patches first (their facts feed the suggestions of every entity)
    let mut pfacts = Vec::new();
    let mut pjson = Vec::new();
    for p in mesh.patches() {
        let faces: Vec<usize> = p.faces().collect();
        let (area, centroid, normal, g) = face_set(mesh, fr, &faces, l);
        let (lo, hi, rmin, rmax, amin, amax) = node_extent(mesh, fr, &g.nodes);
        let mut by_zone: BTreeMap<String, usize> = BTreeMap::new();
        let mut zs = BTreeSet::new();
        for &f in &faces {
            *by_zone.entry(zname(zone_of[own[f]])).or_default() += 1;
            if let Some(z) = zone_of[own[f]] {
                zs.insert(z);
            }
        }
        let (bounds, bounds_total) = bounds_json(&by_zone, "zone");
        let (tag, tag_source) = tag_of(tags, 2, &p.name);
        pjson.push(json!({
            "entity": "patch", "name": p.name, "kind": kind_name(p.kind.clone()), "tag": tag, "tag_source": tag_source,
            "dimension": 2, "counts": {"faces": faces.len(), "nodes": g.nodes.len()}, "area": area,
            "centroid": centroid, "bbox": {"min": lo, "max": hi}, "normal": normal,
            "radial": {"min": rmin, "max": rmax}, "axial": {"min": amin, "max": amax},
            "revolution": g.measure, "revolution_at": place(mesh, g.at),
            "bounds": bounds, "bounds_total": bounds_total,
            "periodic_with": p.periodic_with,
        }));
        pfacts.push(PatchFacts {
            faces: faces.len(),
            area,
            centroid,
            normal,
            rmin,
            rmax,
            amin,
            amax,
            measure: g.measure,
            zones: zs,
        });
    }

    // cell zones
    let mut zjson = Vec::new();
    let mut zcentroid = Vec::new();
    let (cc, cv) = (mesh.cell_centres(), mesh.cell_volumes());
    for z in zones {
        let mut inside = vec![false; mesh.n_cells()];
        for &c in &z.ids {
            inside[c] = true;
        }
        let (mut vol, mut c, mut nodes) = (0.0, [0.0; 3], BTreeSet::new());
        let mut faces = BTreeSet::new();
        for &cell in &z.ids {
            vol += cv[cell];
            c = add(c, scale(cc[cell], cv[cell]));
            for &f in mesh.cell_faces(cell) {
                faces.insert(f);
                nodes.extend(mesh.face_points(f).iter().copied());
            }
        }
        let centroid = if vol != 0.0 { scale(c, 1.0 / vol) } else { [0.0; 3] };
        let (mut measure, mut at) = (0.0, None);
        let mut by_patch: BTreeMap<String, usize> = BTreeMap::new();
        for &f in &faces {
            if f >= ni {
                if let Some(p) = mesh.patch_of_face(f) {
                    *by_patch.entry(p.name.clone()).or_default() += 1;
                }
            }
            if empty[f] {
                continue;
            }
            let both = f < ni && inside[own[f]] && inside[nei[f]];
            if both {
                continue;
            }
            if let Some(m) = fr.face_measure(fc[f], sf[f]) {
                if m > measure {
                    (measure, at) = (m, Some(f));
                }
            }
        }
        let (lo, hi, rmin, rmax, amin, amax) = node_extent(mesh, fr, &nodes);
        let (bounds, bounds_total) = bounds_json(&by_patch, "patch");
        let (tag, tag_source) = tag_of(tags, 3, &z.name);
        zcentroid.push(centroid);
        zjson.push(json!({
            "entity": "cell_zone", "name": z.name, "kind": "cells", "tag": tag, "tag_source": tag_source,
            "dimension": 3, "counts": {"cells": z.ids.len(), "faces": faces.len(), "nodes": nodes.len()},
            "volume": vol, "centroid": centroid, "bbox": {"min": lo, "max": hi}, "normal": Value::Null,
            "radial": {"min": rmin, "max": rmax}, "axial": {"min": amin, "max": amax},
            "revolution": measure, "revolution_at": place(mesh, at),
            "bounds": bounds, "bounds_total": bounds_total,
        }));
    }

    // face zones
    let mut fjson = Vec::new();
    for z in mesh.face_zones() {
        let (area, centroid, normal, g) = face_set(mesh, fr, &z.ids, l);
        let (lo, hi, rmin, rmax, amin, amax) = node_extent(mesh, fr, &g.nodes);
        let mut by_zone: BTreeMap<String, usize> = BTreeMap::new();
        for &f in &z.ids {
            *by_zone.entry(format!("owner {}", zname(zone_of[own[f]]))).or_default() += 1;
            if f < ni {
                *by_zone
                    .entry(format!("neighbour {}", zname(zone_of[nei[f]])))
                    .or_default() += 1;
            }
        }
        let (bounds, bounds_total) = bounds_json(&by_zone, "side");
        let (tag, tag_source) = tag_of(tags, 2, &z.name);
        fjson.push(json!({
            "entity": "face_zone", "name": z.name, "kind": "faces", "tag": tag, "tag_source": tag_source,
            "dimension": 2, "counts": {"faces": z.ids.len(), "nodes": g.nodes.len()}, "area": area,
            "centroid": centroid, "bbox": {"min": lo, "max": hi}, "normal": normal,
            "radial": {"min": rmin, "max": rmax}, "axial": {"min": amin, "max": amax},
            "revolution": g.measure, "revolution_at": place(mesh, g.at),
            "bounds": bounds, "bounds_total": bounds_total,
        }));
    }

    // zone-to-zone interfaces
    let mut inter: BTreeMap<(String, String), (usize, f64)> = BTreeMap::new();
    for f in 0..ni {
        let (a, b) = (zone_of[own[f]], zone_of[nei[f]]);
        if a != b {
            let (x, y) = (zname(a), zname(b));
            let key = if x <= y { (x, y) } else { (y, x) };
            let e = inter.entry(key).or_insert((0, 0.0));
            e.0 += 1;
            e.1 += norm(sf[f]);
        }
    }
    let interfaces: Vec<Value> = inter
        .into_iter()
        .map(|((a, b), (n, area))| json!({"zones": [a, b], "faces": n, "area": area}))
        .collect();

    // suggestions
    let (psug, zsug) = suggest(mesh, fr, &pfacts, &zcentroid, l);
    for (j, s) in pjson.iter_mut().zip(psug) {
        j["suggestions"] = json!(s);
    }
    for (j, s) in zjson.iter_mut().zip(zsug) {
        j["suggestions"] = json!(s);
    }
    for j in &mut fjson {
        j["suggestions"] = json!([]);
    }

    // node sets (F-1036, ADR 0951 D8): listed only for a mesh that has them
    let mut njson = Vec::new();
    for z in mesh.node_sets() {
        let nodes: BTreeSet<usize> = z.ids.iter().copied().collect();
        let (lo, hi, rmin, rmax, amin, amax) = node_extent(mesh, fr, &nodes);
        let pts = mesh.points();
        let sum = nodes.iter().fold([0.0; 3], |a, &n| add(a, pts[n]));
        let centroid = if nodes.is_empty() {
            [0.0; 3]
        } else {
            scale(sum, 1.0 / nodes.len() as f64)
        };
        let (tag, tag_source) = tag_of(tags, 0, &z.name);
        njson.push(json!({
            "entity": "node_set", "name": z.name, "kind": "nodes", "tag": tag, "tag_source": tag_source,
            "dimension": 0, "counts": {"nodes": nodes.len()}, "centroid": centroid, "bbox": {"min": lo, "max": hi},
            "normal": Value::Null, "radial": {"min": rmin, "max": rmax}, "axial": {"min": amin, "max": amax},
            "suggestions": [],
        }));
    }

    let whole = json!({
        "cells": mesh.n_cells(), "faces": mesh.n_faces(), "internal_faces": ni,
        "boundary_faces": mesh.n_boundary_faces(), "points": mesh.n_points(), "volume": mesh.total_volume(),
        "interfaces_total": interfaces.len(), "interfaces": interfaces,
        "node_sets_note": "the mesh carries no node sets (rcfd_mesh::Mesh has patches, cell zones and face zones); a Gmsh boundary group used as a node set is listed as a patch",
    });
    let mut whole = whole;
    if !njson.is_empty() {
        whole["node_sets_note"] = json!("node sets are listed as regions of entity node_set");
    }
    let mut regions = zjson;
    regions.extend(pjson);
    regions.extend(fjson);
    regions.extend(njson);
    (whole, regions)
}

/// The rules of ADR 0938 D5: suggestions per patch and per cell zone, in order of preference.
fn suggest(mesh: &Mesh, fr: &Frame, pf: &[PatchFacts], zc: &[V3], l: f64) -> (Vec<Vec<Value>>, Vec<Vec<Value>>) {
    let patches = mesh.patches();
    let n = patches.len();
    let mut ps: Vec<Vec<Value>> = vec![Vec::new(); n];
    let mut zs: Vec<Vec<Value>> = vec![Vec::new(); zc.len()];
    let fc = mesh.face_centres();
    // rotational pairs (P1 declared, P2 found): (patch, partner, angle in radians or None)
    let mut pairs: Vec<(usize, usize, Option<f64>)> = Vec::new();
    let mut paired = vec![false; n];
    for (i, p) in patches.iter().enumerate() {
        if p.kind == PatchKind::Cyclic {
            if let Some(j) = p
                .periodic_with
                .as_ref()
                .and_then(|w| patches.iter().position(|q| &q.name == w))
            {
                let about = p
                    .rotation
                    .filter(|r| norm(cross(r.axis, fr.axis)) <= 1e-9)
                    .map(|r| r.angle);
                ps[i].push(suggestion(
                    "periodic",
                    "mesh.periodic_pairs",
                    Some(&patches[j].name),
                    "P1 declared periodic pair",
                    json!({"declared_partner": patches[j].name, "rotation_deg": p.rotation.map(|r| r.angle.to_degrees()),
                        "rotation_about_axis": about.is_some()}),
                ));
                paired[i] = true;
                if p.rotation.is_none() || about.is_some() {
                    pairs.push((i, j, about));
                }
            }
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            if paired[i] || paired[j] {
                continue;
            }
            let (a, b) = (&pf[i], &pf[j]);
            if a.faces == 0 || a.faces != b.faces || a.faces > PAIR_MAX_FACES {
                continue;
            }
            if (a.area - b.area).abs() > 1e-8 * a.area.max(b.area) {
                continue;
            }
            let (ra, rb) = (fr.perp(a.centroid), fr.perp(b.centroid));
            if norm(ra) <= 1e-9 * l || norm(rb) <= 1e-9 * l {
                continue;
            }
            let phi = dot(cross(ra, rb), fr.axis).atan2(dot(ra, rb));
            let rot = rcfd_mesh::PeriodicRotation {
                origin: fr.origin,
                axis: fr.axis,
                angle: phi,
            };
            let fa: Vec<V3> = patches[i].faces().map(|f| rot.apply_point(fc[f])).collect();
            let fb: Vec<V3> = patches[j].faces().map(|f| fc[f]).collect();
            let mut worst: f64 = 0.0;
            for p in &fa {
                let d = fb.iter().map(|q| norm(sub(*p, *q))).fold(f64::MAX, f64::min);
                worst = worst.max(d);
                if worst > 1e-6 * l {
                    break;
                }
            }
            if worst <= 1e-6 * l {
                paired[i] = true;
                paired[j] = true;
                pairs.push((i, j, Some(phi)));
                for (x, y) in [(i, j), (j, i)] {
                    ps[x].push(suggestion(
                        "periodic",
                        "mesh.periodic_pairs",
                        Some(&patches[y].name),
                        "P2 rotational pair about the axis",
                        json!({"angle_deg": if x == i { phi } else { -phi }.to_degrees(), "worst_distance": worst,
                            "limit": 1e-6 * l, "faces": a.faces}),
                    ));
                }
            }
        }
    }
    // P3 interface pairs
    let cyl = |f: &PatchFacts| f.measure <= REVOLUTION_TOL && f.rmax > 0.0 && f.rmax - f.rmin <= 1e-6 * f.rmax;
    let mut ipairs: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            if paired[i] || paired[j] {
                continue;
            }
            let (a, b) = (&pf[i], &pf[j]);
            if !(cyl(a) && cyl(b)) || a.zones.is_empty() || b.zones.is_empty() {
                continue;
            }
            if (a.rmax - b.rmax).abs() > 1e-6 * a.rmax.max(b.rmax) {
                continue;
            }
            if a.amax.min(b.amax) <= a.amin.max(b.amin) || !a.zones.is_disjoint(&b.zones) {
                continue;
            }
            paired[i] = true;
            paired[j] = true;
            ipairs.push((i, j));
            for (x, y) in [(i, j), (j, i)] {
                let zx: Vec<&str> = pf[x]
                    .zones
                    .iter()
                    .map(|&z| mesh.cell_zones()[z].name.as_str())
                    .collect();
                ps[x].push(suggestion(
                    "interface",
                    "mesh.interfaces",
                    Some(&patches[y].name),
                    "P3 interface pair of revolution",
                    json!({"radius": pf[x].rmax, "partner_radius": pf[y].rmax, "revolution": pf[x].measure,
                        "partner_revolution": pf[y].measure, "zones": zx}),
                ));
            }
        }
    }
    // P4 to P7 for the other patches
    let (amin_mesh, amax_mesh) = {
        let pts = mesh.points();
        let it = pts.iter().map(|p| fr.axial(*p));
        (it.clone().fold(f64::MAX, f64::min), it.fold(f64::MIN, f64::max))
    };
    for i in 0..n {
        if paired[i] {
            continue;
        }
        let p = &patches[i];
        let f = &pf[i];
        if let Some(role) = guess_kind_assignment([p.name.as_str()]).remove(&p.name) {
            ps[i].push(suggestion(
                &role.kind,
                &role.feature,
                None,
                "P4 name",
                json!({"name": p.name, "matched": "rcfd_io::common::guess_kind"}),
            ));
            continue;
        }
        if let Some(nrm) = f.normal.filter(|nrm| dot(*nrm, fr.axis).abs() >= 1.0 - 1e-9) {
            let a = fr.axial(f.centroid);
            let kind = if (a - amin_mesh).abs() <= 1e-9 * l {
                Some("inlet")
            } else if (a - amax_mesh).abs() <= 1e-9 * l {
                Some("outlet")
            } else {
                None
            };
            if let Some(kind) = kind {
                ps[i].push(suggestion(
                    kind,
                    "boundaries",
                    None,
                    "P5 opening at an axial end",
                    json!({"axial": a, "mesh_axial": [amin_mesh, amax_mesh], "normal": nrm,
                        "assumes": "the flow runs along +axis"}),
                ));
                continue;
            }
        }
        if cyl(f) {
            ps[i].push(suggestion(
                "wall",
                "boundaries",
                None,
                "P6 wall of revolution",
                json!({"radius": f.rmax, "revolution": f.measure}),
            ));
            continue;
        }
        ps[i].push(suggestion(
            "wall",
            "boundaries",
            None,
            "P7 other boundary patch",
            json!({"reason": "no other rule matched", "revolution": f.measure, "planar": f.normal.is_some()}),
        ));
    }
    // Z1, Z2 for cell zones
    let zones = mesh.cell_zones();
    let mut done = vec![false; zones.len()];
    for &(i, j) in &ipairs {
        let za: BTreeSet<usize> = pf[i].zones.union(&pf[j].zones).copied().collect();
        if za.len() != 2 {
            continue;
        }
        let v: Vec<usize> = za.into_iter().collect();
        let (r0, r1) = (norm(fr.perp(zc[v[0]])), norm(fr.perp(zc[v[1]])));
        let (rot, sta) = if r0 <= r1 { (v[0], v[1]) } else { (v[1], v[0]) };
        let ev = json!({"pair": [patches[i].name, patches[j].name], "centroid_radius": {zones[rot].name.clone(): r0.min(r1),
            zones[sta].name.clone(): r0.max(r1)}, "assumes": "the rotor is the inner zone"});
        if !done[rot] {
            zs[rot].push(suggestion(
                "rotor_zone",
                "mesh.interfaces",
                None,
                "Z1 inner zone of an interface pair",
                ev.clone(),
            ));
            done[rot] = true;
        }
        if !done[sta] {
            zs[sta].push(suggestion(
                "stator_zone",
                "none",
                None,
                "Z1 outer zone of an interface pair",
                ev,
            ));
            done[sta] = true;
        }
    }
    for &(i, j, angle) in &pairs {
        let Some(angle) = angle else { continue };
        for z in pf[i].zones.intersection(&pf[j].zones) {
            if !done[*z] {
                zs[*z].push(suggestion(
                    "rotor_zone",
                    "sources",
                    None,
                    "Z2 zone with a rotational pair about the axis",
                    json!({"pair": [patches[i].name, patches[j].name], "angle_deg": angle.to_degrees()}),
                ));
                done[*z] = true;
            }
        }
    }
    (ps, zs)
}

/// The page of `regions` from `offset`: regions are taken while fewer than `limit` are taken and the text of `whole`
/// with the page and its `next_offset` stays at most `budget` bytes. Returns the page and the next offset.
pub fn page(
    whole: &Value,
    regions: &[Value],
    offset: usize,
    limit: usize,
    budget: usize,
) -> (Vec<Value>, Option<usize>) {
    let mut probe = whole.clone();
    probe["regions"] = json!([]);
    probe["next_offset"] = json!(u64::MAX);
    let mut size = text_len(&probe);
    let mut out = Vec::new();
    let mut at = offset.min(regions.len());
    while at < regions.len() && out.len() < limit {
        let add = text_len(&regions[at]) + usize::from(!out.is_empty());
        if size + add > budget {
            break;
        }
        size += add;
        out.push(regions[at].clone());
        at += 1;
    }
    let next = (at < regions.len()).then_some(at);
    (out, next)
}

/// ADR 1003 D1: a file named `*.rcfdmesh` that starts with the container magic.
pub(crate) fn is_native(p: &std::path::Path) -> bool {
    p.is_file()
        && p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".rcfdmesh"))
        && native_mesh::has_magic(p)
}

/// ADR 1003 D3: `built` for a recipe of form 1 whose first step is of kind `build`, `recipe` for any other recipe,
/// `imported` for none.
pub(crate) fn origin_of(nm: &NativeMesh) -> &'static str {
    match &nm.recipe {
        None => "imported",
        Some(r) if r["form"] == 1 && r.pointer("/steps/0/kind").and_then(Value::as_str) == Some("build") => "built",
        Some(_) => "recipe",
    }
}

/// The layer stack of a native file as counts and names, with the axis and the piston patch of its section
/// `provided/layering` where it has one (ADR 1361 D2).
pub(crate) fn layer_stack_json(stack: &LayerStackRecord, layering: Option<&[u8]>) -> Value {
    let mut v = match stack {
        LayerStackRecord::Planar(s) => {
            let n = s.xs.len().saturating_sub(1);
            json!({"form": "planar", "layers": n, "cross": s.cross, "cells": n * s.cross[0] * s.cross[1]})
        }
        LayerStackRecord::Extruded(s) => {
            let n = s.xs.len().saturating_sub(1);
            let sec = &s.section;
            json!({"form": "extruded", "layers": n, "section_points": sec.points.len(),
                "section_cells": sec.cells.len(),
                "section_patches": sec.patches.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>(),
                "cells": n * sec.cells.len()})
        }
    };
    if let Some(Value::Object(l)) = layering.and_then(|b| serde_json::from_slice(b).ok()) {
        for key in ["axis", "piston_patch"] {
            v[key] = l.get(key).cloned().unwrap_or(Value::Null);
        }
    }
    v
}

/// A base lattice as counts and names.
pub(crate) fn lattice_json(l: &Lattice) -> Value {
    json!({
        "cells": l.coords.iter().map(|c| c.len().saturating_sub(1)).collect::<Vec<_>>(),
        "axes": l.axes, "max_level": l.max_level,
        "patches": l.patches.iter().map(|(n, k)| json!({"name": n, "kind": kind_name(k.clone())})).collect::<Vec<_>>(),
    })
}

/// ADR 1003 D2: the provided structures of a native file, as counts and names.
pub(crate) fn provided_json(nm: &NativeMesh) -> Value {
    let p = &nm.provided;
    let lattice = p.lattice.as_ref().map(lattice_json);
    let layer_stack = p
        .layer_stack
        .as_ref()
        .map(|s| layer_stack_json(s, nm.other.get(LAYERING).map(Vec::as_slice)));
    let block = |patch: &str, m: &Mesh| json!({"patch": patch, "cells": m.n_cells(), "faces": m.n_faces(), "points": m.n_points()});
    let interface_blocks = p
        .interface_blocks
        .as_ref()
        .map(|b| json!({"a": block(&b.a_patch, &b.a), "b": block(&b.b_patch, &b.b)}));
    let mut pairs = Vec::new();
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    if let Some(m) = &nm.mesh {
        for pt in m.patches() {
            if let Some(q) = &pt.periodic_with {
                if seen.contains(&(q.clone(), pt.name.clone())) {
                    continue;
                }
                seen.insert((pt.name.clone(), q.clone()));
                pairs.push(json!({"patch": pt.name, "partner": q, "rotation": pt.rotation.is_some()}));
            }
        }
    }
    json!({
        "recipe_counts": p.recipe_counts, "lattice": lattice, "layer_stack": layer_stack,
        "interface_blocks": interface_blocks, "periodic_pairs": pairs,
    })
}

/// ADR 1074 D1: the mesh-wide part and the regions of a native file holding a solid mesh only: the node and element
/// counts and the blocks under `solid`, and the sets (node, element, then surface sets, each in the mesh's order of
/// names) as regions of entity `solid_set`.
pub(crate) fn solid_inventory(s: &SolidMesh) -> (Value, Vec<Value>) {
    let blocks: Vec<Value> = s
        .blocks()
        .iter()
        .map(|b| json!({"kind": b.kind().name(), "elements": b.len()}))
        .collect();
    let whole = json!({"solid": {"nodes": s.nodes().len(), "elements": s.n_elements(), "blocks": blocks}});
    let set =
        |name: &str, kind: &str, size: usize| json!({"entity": "solid_set", "name": name, "kind": kind, "size": size});
    let mut regions = Vec::new();
    for n in s.node_set_names() {
        regions.push(set(n, "node", s.node_set(n).map_or(0, <[usize]>::len)));
    }
    for n in s.element_set_names() {
        regions.push(set(n, "element", s.element_set(n).map_or(0, <[usize]>::len)));
    }
    for n in s.surface_set_names() {
        regions.push(set(n, "surface", s.surface_set(n).map_or(0, |f| f.len())));
    }
    (whole, regions)
}

/// ADR 1276 D7: a region of [`solid_inventory`] in a solid case, under the entity the set-up graph gives it.
fn solid_case_entry(r: &Value) -> Value {
    let entity = format!("{}_set", r["kind"].as_str().unwrap_or_default());
    json!({"entity": entity, "name": r["name"], "size": r["size"]})
}

/// ADR 1003 D2: the keys a native file adds to the mesh-wide part of the reply.
pub(crate) fn add_native(whole: &mut Value, nm: &NativeMesh) {
    whole["mesh_origin"] = json!(origin_of(nm));
    whole["recipe"] = nm.recipe.clone().unwrap_or(Value::Null);
    whole["provided"] = provided_json(nm);
}

/// `offset` and `limit` of a paged answer.
pub(crate) fn page_args(args: &Value) -> Result<(usize, usize), RpcError> {
    let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = match args.get("limit") {
        None | Some(Value::Null) => DEFAULT_LIMIT,
        Some(v) => match v.as_u64() {
            Some(n) if (1..=MAX_LIMIT as u64).contains(&n) => n as usize,
            _ => return Err(err(PARAMS, format!("limit: an integer from 1 to {MAX_LIMIT}"))),
        },
    };
    Ok((offset, limit))
}

fn vec3_arg(args: &Value, key: &str, default: V3) -> Result<V3, RpcError> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Array(a)) if a.len() == 3 && a.iter().all(|x| x.as_f64().is_some_and(f64::is_finite)) => Ok([
            a[0].as_f64().unwrap_or(0.0),
            a[1].as_f64().unwrap_or(0.0),
            a[2].as_f64().unwrap_or(0.0),
        ]),
        Some(_) => Err(err(PARAMS, format!("{key}: three finite numbers"))),
    }
}

/// What `inspect_mesh` found under a case or a path.
struct Inspected {
    mesh: Option<Mesh>,
    source: Value,
    tags: Tags,
    native: Option<NativeMesh>,
    /// The mesh of a solid case with its sets (ADR 1276 D7).
    solid: Option<SolidMesh>,
    /// The roles of a case's regions (ADR 1276 D6).
    roles: Option<Participation>,
    /// The cell zones a flow case excludes (ADR 1281 D8).
    excluded: Vec<String>,
    /// The height of the layers asked for, by group (ADR 1902 D3).
    wanted: BTreeMap<String, f64>,
}

/// Places of `inspect_mesh` that are narrow.
const NARROW_LISTED: usize = 5;

/// The ledges and other narrow places of the boundary of `mesh`, if there are any that are worth a warning and its faces are
/// triangles (ADR 1821 D6). The size is that of the boundary: the median over its area of the longest edge of a face.
fn narrow_of(mesh: &Mesh) -> Option<Narrow> {
    let triangles = |p: &rcfd_mesh::Patch| p.faces().all(|f| mesh.face_points(f).len() == 3);
    if !mesh.patches().iter().all(triangles) {
        return None;
    }
    let s = rcfd_io::named_surface::of_mesh(mesh).ok()?;
    let mut edges: Vec<(f64, f64)> = (0..s.surface.n_tris())
        .map(|i| {
            let [a, b, c] = s.surface.tri_points(i);
            let l = |p, q| norm(sub(q, p));
            let area = 0.5 * norm(cross(sub(b, a), sub(c, a)));
            (l(a, b).max(l(b, c)).max(l(c, a)), area)
        })
        .collect();
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = 0.5 * edges.iter().map(|e| e.1).sum::<f64>();
    let mut sum = 0.0;
    let size = edges.iter().find(|e| {
        sum += e.1;
        sum >= half
    })?;
    let mut n = narrow_places(&s.surface, &s.patches, Bounds::Fluid, size.0, FEATURE_ANGLE_DEG);
    n.places.truncate(NARROW_LISTED);
    n.worst().is_some().then_some(n)
}

impl Workspace {
    /// `inspect_mesh` (ADR 0938 D6): the region inventory of a case's mesh or of a mesh under `meshes/`, paged.
    /// Reads only.
    pub fn inspect_mesh(&self, args: &Value) -> Result<Value, RpcError> {
        // F-1571 (ADR 1675 D14): the shape of a closed surface in place of the inventory
        if let Some(shape) = args.get("shape").filter(|v| !v.is_null()) {
            return self.inspect_shape(args, shape);
        }
        let case = args.get("case").and_then(Value::as_str);
        let path = args.get("path").and_then(Value::as_str);
        let axis = vec3_arg(args, "axis", [0.0, 0.0, 1.0])?;
        let origin = vec3_arg(args, "origin", [0.0; 3])?;
        let fr = Frame::new(axis, origin).ok_or_else(|| err(PARAMS, "axis: a non-zero vector"))?;
        let (offset, limit) = page_args(args)?;
        let Inspected {
            mesh,
            source,
            tags,
            native,
            solid,
            roles,
            excluded,
            wanted,
        } = match (case, path) {
            (Some(c), None) => self.inspect_case(c)?,
            (None, Some(p)) => {
                let (mesh, source, tags, native) = self.inspect_path(p)?;
                let recipe = native.as_ref().and_then(|n| n.recipe.as_ref());
                let wanted = recipe.map(layer_report::wanted).unwrap_or_default();
                Inspected {
                    mesh,
                    source,
                    tags,
                    native,
                    solid: None,
                    roles: None,
                    excluded: Vec::new(),
                    wanted,
                }
            }
            _ => return Err(err(PARAMS, "inspect_mesh: give exactly one of case and path")),
        };
        let native_solid = native.as_ref().and_then(|n| n.solid.as_ref());
        let (mut whole, mut regions) = match (&mesh, solid.as_ref().or(native_solid)) {
            (Some(m), _) => inventory(m, &fr, &tags),
            // ADR 1074 D1: a native file holding a solid mesh only; ADR 1276 D7: a solid case
            (None, Some(s)) => solid_inventory(s),
            (None, None) => return Err(err(VALIDATION, "inspect_mesh: no mesh to inventory")),
        };
        if let Some(nm) = &native {
            add_native(&mut whole, nm);
        }
        whole["source"] = source;
        if solid.is_some() {
            regions = regions.iter().map(solid_case_entry).collect();
        }
        // ADR 1281 D8: the zones the case excludes, which its mesh no longer has
        regions.extend(
            excluded
                .iter()
                .map(|z| json!({"entity": "cell_zone", "name": z, "size": 0, "state": "excluded"})),
        );
        if let Some(p) = &roles {
            regions.iter_mut().for_each(|r| p.mark_entry(r));
        }
        whole["axis"] = json!(fr.axis);
        whole["origin"] = json!(fr.origin);
        if let Some(n) = mesh.as_ref().and_then(narrow_of) {
            whole["narrow"] = json!(n);
        }
        if let Some(l) = mesh.as_ref().and_then(|m| layer_report::layers(m, || wanted)) {
            whole["layers"] = l;
        }
        whole["regions_total"] = json!(regions.len());
        whole["offset"] = json!(offset);
        // the mesh-wide interfaces leave at least a quarter of the budget to the regions
        while text_len(&whole) > TEXT_BUDGET * 3 / 4 {
            match whole["interfaces"].as_array_mut() {
                Some(a) if !a.is_empty() => {
                    a.pop();
                }
                _ => break,
            }
        }
        let (list, next) = page(&whole, &regions, offset, limit, TEXT_BUDGET);
        whole["regions"] = json!(list);
        whole["next_offset"] = json!(next);
        Ok(whole)
    }

    /// The flow mesh or the solid mesh of a case, as [`Workspace::inspect_mesh`] takes it.
    pub(crate) fn case_meshes(&self, given: &str) -> Result<(Option<Mesh>, Option<SolidMesh>), RpcError> {
        self.inspect_case(given).map(|i| (i.mesh, i.solid))
    }

    /// The flow mesh or the solid mesh of a mesh under `meshes/`, as [`Workspace::inspect_mesh`] takes it.
    pub(crate) fn path_meshes(&self, given: &str) -> Result<(Option<Mesh>, Option<SolidMesh>), RpcError> {
        self.inspect_path(given)
            .map(|(m, _, _, native)| (m, native.and_then(|n| n.solid)))
    }

    fn inspect_case(&self, given: &str) -> Result<Inspected, RpcError> {
        let p = self.project.resolve(given).map_err(perr)?;
        let rel = self.rel(&p);
        let is_json = match p.extension().and_then(|e| e.to_str()) {
            Some("toml") => false,
            Some("json") => true,
            _ => {
                return Err(err(
                    VALIDATION,
                    format!("{rel}: inspect_mesh reads .toml or .json case files"),
                ))
            }
        };
        if p.is_dir() {
            return Err(err(NOT_FOUND, format!("{rel} is a directory")));
        }
        let bytes = atomic::read(&p).map_err(perr)?;
        let text =
            std::str::from_utf8(&bytes).map_err(|e| err(VALIDATION, format!("{rel} is not UTF-8 text ({e})")))?;
        let root = self.project.root();
        let base = p.parent().unwrap_or(root);
        if !is_json && rcfd_runner::mesh::solid_case(&bytes, &p) {
            return self.inspect_solid_case(&rel, text, base);
        }
        let case = if is_json {
            Case::parse_json_with(text, base, Some(root))
        } else {
            Case::parse_toml_with(text, base, Some(root))
        }
        .map_err(|d| invalid(&format!("{rel}: the case is not valid"), d))?;
        let mut tags = Tags::default();
        let mut native_file = None;
        if case
            .get("mesh.source")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .as_deref()
            == Some("file")
        {
            let file = case
                .get("mesh.file")
                .ok()
                .and_then(|v| v.as_str().map(String::from))
                .unwrap_or_default();
            if let Ok((fp, _)) = resolve_mesh_file(root, &case.base_dir, &file) {
                if fp.is_file() {
                    tags = file_tags(&atomic::read(&fp).map_err(perr)?);
                }
                if is_native(&fp) {
                    native_file = Some(fp);
                }
            }
        }
        let (mesh, mut source) = self.build_case_mesh(&rel, &case)?;
        source["case"] = json!(rel);
        // ADR 1003 D2: the case's mesh is inventoried as before; the keys come from the native file it names
        let native = native_file.and_then(|fp| {
            let at = self.rel(&fp);
            atomic::read(&fp)
                .ok()
                .and_then(|b| native_mesh::from_bytes(&b, &at).ok())
        });
        let roles = Some(derive(&case.tree.to_json(), RegionMesh::Flow(&mesh)));
        let wanted = native
            .as_ref()
            .map(|n| layer_report::wanted_of(n, layer_report::scale(&case)));
        let wanted = wanted.unwrap_or_default();
        Ok(Inspected {
            mesh: Some(mesh),
            source,
            tags,
            native,
            solid: None,
            roles,
            excluded: rcfd_api::mesh_exclude::zones(&case),
            wanted,
        })
    }

    /// The sets of a solid case's mesh, its own node sets with them (ADR 1276 D7); the mesh file confined to the project.
    fn inspect_solid_case(&self, rel: &str, text: &str, base: &std::path::Path) -> Result<Inspected, RpcError> {
        let refused = |d| invalid(&format!("{rel}: the solid case is not valid"), d);
        let case = SolidCase::parse_toml_in(text, base).map_err(refused)?;
        let get = |k: &str| {
            let v = case.tree.get(k).ok();
            v.and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
        };
        let source = if get("mesh.source") == "file" {
            let (_, file) =
                resolve_mesh_file(self.project.root(), base, &get("mesh.file")).map_err(|m| refused_file(rel, m))?;
            json!({"source": "file", "file": file, "case": rel})
        } else if !case.body_names().is_empty() {
            // F-1576 (ADR 1677): each file of [bodies] confined as mesh.file is
            for (key, file) in case.body_files() {
                resolve_mesh_file(self.project.root(), base, &file)
                    .map_err(|m| refused_file(rel, m.replacen("mesh.file", &key, 1)))?;
            }
            json!({"source": "bodies", "bodies": case.body_names(), "case": rel})
        } else {
            json!({"source": "generator", "generator": get("mesh.generator"), "case": rel})
        };
        let solid = case.mesh_with_sets().map_err(refused)?;
        let settings = rcfd_api::features::solid_settings(text).map_err(|e| err(VALIDATION, format!("{rel}: {e}")))?;
        let roles = Some(derive(&settings, RegionMesh::Solid(&solid)));
        Ok(Inspected {
            mesh: None,
            source,
            tags: Tags::default(),
            native: None,
            solid: Some(solid),
            roles,
            excluded: Vec::new(),
            wanted: BTreeMap::new(),
        })
    }

    /// The mesh of the file or folder `rel` in `meshes/`; `None` for solid elements only (F-1596).
    pub(crate) fn mesh_of_file(&self, rel: &str) -> Result<Option<Mesh>, RpcError> {
        self.inspect_path(rel).map(|(mesh, ..)| mesh)
    }

    fn inspect_path(&self, given: &str) -> Result<(Option<Mesh>, Value, Tags, Option<NativeMesh>), RpcError> {
        let p = self.project.resolve(given).map_err(perr)?;
        let rel = self.rel(&p);
        if !rel.starts_with("meshes/") {
            return Err(err(REFUSED, format!("inspect_mesh: {rel} is not under meshes/")));
        }
        if !p.exists() {
            return Err(err(NOT_FOUND, format!("inspect_mesh: {rel}: no such file or folder")));
        }
        if p.is_dir() {
            let sub = p.join("polyMesh");
            let dir = if sub.is_dir() { sub } else { p.clone() };
            let mesh = rcfd_io::openfoam::read_dir(&dir).map_err(|e| {
                err(
                    VALIDATION,
                    format!("inspect_mesh: {rel} is not an OpenFOAM polyMesh folder: {e}"),
                )
            })?;
            return Ok((
                Some(mesh),
                json!({"path": rel, "format": "openfoam"}),
                Tags::default(),
                None,
            ));
        }
        let bytes = atomic::read(&p).map_err(perr)?;
        if is_native(&p) {
            // ADR 1003 D2: a native mesh file, read with its located refusals
            let nm =
                native_mesh::from_bytes(&bytes, &rel).map_err(|e| err(VALIDATION, format!("inspect_mesh: {e}")))?;
            let Some(mesh) = nm.mesh.clone() else {
                if nm.solid.is_none() {
                    return Err(err(
                        VALIDATION,
                        format!("inspect_mesh: {rel}: the native mesh file holds a solid mesh only; inspect_mesh lists the regions of a finite-volume mesh"),
                    ));
                }
                // ADR 1074 D1: a solid mesh only, reported from the file
                return Ok((
                    None,
                    json!({"path": rel, "format": "rcfdmesh"}),
                    Tags::default(),
                    Some(nm),
                ));
            };
            return Ok((
                Some(mesh),
                json!({"path": rel, "format": "rcfdmesh"}),
                Tags::default(),
                Some(nm),
            ));
        }
        if rcfd_io::exodus::claims(&p, &bytes) {
            // F-1036 (ADR 0951 D8): an Exodus II file, its IDs as tags
            let (mesh, report) = rcfd_io::exodus::read_bytes_with_report(&bytes)
                .map_err(|e| err(VALIDATION, format!("inspect_mesh: {rel}: {e}")))?;
            return Ok((
                Some(mesh),
                json!({"path": rel, "format": "exodus"}),
                exodus_tags(&report),
                None,
            ));
        }
        if rcfd_io::calculix::claims(&p) {
            // F-1037 (ADR 0954 D8): a CalculiX input deck; its sets have names and no integer IDs
            let mesh = std::str::from_utf8(&bytes)
                .map_err(|e| {
                    err(
                        VALIDATION,
                        format!("inspect_mesh: {rel}: calculix: the deck is not UTF-8 text: {e}"),
                    )
                })
                .and_then(|t| {
                    rcfd_io::calculix::read_str(t).map_err(|e| err(VALIDATION, format!("inspect_mesh: {rel}: {e}")))
                })?;
            return Ok((
                Some(mesh),
                json!({"path": rel, "format": "calculix"}),
                Tags::default(),
                None,
            ));
        }
        if rcfd_io::cgns::claims(&p, &bytes) {
            // F-1232 (ADR 1242 D4): a `.cgns` file with the HDF5 signature
            let mesh =
                rcfd_io::cgns::read_bytes(bytes).map_err(|e| err(VALIDATION, format!("inspect_mesh: {rel}: {e}")))?;
            return Ok((
                Some(mesh),
                json!({"path": rel, "format": "cgns"}),
                Tags::default(),
                None,
            ));
        }
        let (mesh, _) = rcfd_io::read_msh_with_notes(&p)
            .map_err(|e| err(VALIDATION, format!("inspect_mesh: {rel}: no mesh reader reads it: {e}")))?;
        let tags = file_tags(&bytes);
        let format = if tags.gmsh { "gmsh" } else { "fluent" };
        Ok((Some(mesh), json!({"path": rel, "format": format}), tags, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 0938 C12 (U1): pages stay under the budget, join to the whole list in order, and `limit` is honoured.
    #[test]
    fn page_cuts_to_the_budget() {
        let whole = json!({"cells": 1, "interfaces": []});
        let regions: Vec<Value> = (0..200)
            .map(|i| json!({"name": format!("r{i}"), "pad": "x".repeat(1000)}))
            .collect();
        let (mut at, mut joined, mut pages) = (0, Vec::new(), 0);
        loop {
            let (list, next) = page(&whole, &regions, at, MAX_LIMIT, TEXT_BUDGET);
            let mut v = whole.clone();
            v["regions"] = json!(list);
            v["next_offset"] = json!(next);
            let len = text_len(&v);
            assert!(len <= TEXT_BUDGET, "page of {len} bytes");
            assert!(!list.is_empty());
            pages += 1;
            joined.extend(list);
            match next {
                Some(n) => at = n,
                None => break,
            }
        }
        println!("U1: {pages} pages, {} regions joined", joined.len());
        assert!(pages > 1);
        assert_eq!(joined, regions);
        let (list, next) = page(&whole, &regions, 0, 7, TEXT_BUDGET);
        assert_eq!(list.len(), 7);
        assert_eq!(next, Some(7));
        let (list, next) = page(&whole, &regions, 196, 7, TEXT_BUDGET);
        assert_eq!(list.len(), 4);
        assert_eq!(next, None);
    }
}
