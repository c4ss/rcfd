//! F-1497 (ADR 1623): the family `surface` of `build_mesh`: a closed surface file of the project (STL, OBJ, glTF) whose
//! named regions become the patches of a mesh of tetrahedra. The chain is `rcfd_mesh::surface_volume::volume_mesh`; here
//! are its parameters, the files read with their hashes, the refusals with their places and the answer.

use super::{cad, Built, Refusal, RCFD_VERSION};
use crate::{RpcError, Workspace};
use rcfd_io::common::SurfaceImport;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_io::{gltf, obj, stl};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::surface::{box_surface, TriSurface};
use rcfd_mesh::surface_cut::{box_less_body, cut_at_planes, CutFault, CutReport};
use rcfd_mesh::surface_remesh::{SizeBox, SizeField};
use rcfd_mesh::surface_volume::{
    extent, fewest_cells, fewest_cells_in, join_vertices, orient_shells, surface_faults, volume_mesh, FaultKind,
    Shells, SurfaceFault, VolumeOptions,
};
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

/// The family's name.
pub(super) const NAME: &str = "surface";

/// The parameters in the order of ADR 1623 D1; the first three are required.
const PARAMS: [&str; 6] = ["file", "unit", "size", "size_min", "curvature_angle", "feature_angle"];

/// The parameters that a recipe records only when they are given: sizes inside the volume, a box around the surface, and the
/// distance within which vertices are joined (F-1527, ADR 1631).
const LATER: [&str; 5] = ["regions", "box", "join", "symmetry", "add"];

/// The patches of `box`, those of the family `box_3d`.
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// The patches of `symmetry`, one for each axis (ADR 1648 D2).
const PLANES: [&str; 3] = ["symmetry_x", "symmetry_y", "symmetry_z"];

/// Growth of a size for each metre away from its region: that of the remesher (ADR 1631 D2).
const GROWTH: f64 = 0.5;

/// The file types of `file`.
pub(crate) const EXTENSIONS: [&str; 8] = ["stl", "obj", "gltf", "glb", "step", "stp", "igs", "iges"];

/// Faults named in one refusal.
const MAX_FAULTS: usize = 20;

/// The angle whose share of faces the answer gives, degrees (ADR 1623 D5).
const REPORTED_ANGLE: f64 = 70.0;

/// A build and what the answer says beyond the other families.
pub(super) struct SurfaceBuild {
    /// The build.
    pub built: Built,
    /// The surface as it was read.
    pub surface: Value,
    /// The quality of the mesh.
    pub quality: Value,
}

/// The surface file type of `path`, or None.
pub(crate) fn file_type(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.')?.1.to_ascii_lowercase();
    EXTENSIONS.into_iter().find(|e| *e == ext)
}

/// Whether `path` has the ending of a CAD file.
pub(crate) fn is_cad_file(path: &str) -> bool {
    file_type(path).is_some_and(cad::is_cad)
}

fn at(p: &str) -> String {
    format!("/params/{p}")
}

/// Two corners of a box.
type Corners = ([f64; 3], [f64; 3]);

/// The options of a build.
struct Options {
    volume: VolumeOptions,
    /// The box around the surface, and whether its sides may cut the surface.
    around: Option<(Corners, bool)>,
    /// Planes that cut the volume: the side as in [`CutFault`], and the place.
    planes: Vec<(usize, f64)>,
    /// The files beside `file`.
    add: Vec<Added>,
    /// Vertices nearer than this are joined.
    join: Option<f64>,
    /// The parameters as the recipe records them.
    recorded: Map<String, Value>,
}

/// The corners `min` and `max` of `v` at `p`, an object with these keys and `more`.
fn corners(p: &str, v: &Value, more: &[&str]) -> Result<Corners, Refusal> {
    let keys = [&["min", "max"], more].concat();
    let what = format!("an object with {}, in metres", keys.join(", "));
    let Some(o) = v.as_object() else {
        return Err((p.into(), format!("{what}, not {v}")));
    };
    if let Some(k) = o.keys().find(|k| !keys.contains(&k.as_str())) {
        return Err((format!("{p}/{k}"), format!("unknown key '{k}': {what}")));
    }
    let point = |k: &str| -> Result<[f64; 3], Refusal> {
        let list = o.get(k).and_then(Value::as_array);
        let numbers: Option<Vec<f64>> = list.and_then(|a| a.iter().map(Value::as_f64).collect());
        match numbers.as_deref() {
            Some(&[x, y, z]) => Ok([x, y, z]),
            _ => Err((format!("{p}/{k}"), format!("{k}: [x, y, z] in metres"))),
        }
    };
    let (lo, hi) = (point("min")?, point("max")?);
    if (0..3).any(|k| lo[k] >= hi[k]) {
        return Err((p.into(), "min must be below max in x, y and z".into()));
    }
    Ok((lo, hi))
}

/// `box`: its corners, and `cut` (ADR 1644 D1).
fn box_of(v: &Value) -> Result<(Corners, bool), Refusal> {
    let c = corners(&at("box"), v, &["cut"])?;
    match v.get("cut") {
        None => Ok((c, false)),
        Some(Value::Bool(b)) => Ok((c, *b)),
        Some(_) => Err((
            at("box/cut"),
            "cut: true or false, whether the sides of the box may cut the surface".into(),
        )),
    }
}

/// `symmetry`: planes along the axes and the side of each that is kept (ADR 1648 D1).
fn planes_of(v: &Value) -> Result<Vec<(usize, f64)>, Refusal> {
    let what = "an object with an entry {at, keep} for one or more of x, y and z: at in metres, keep above or below";
    let Some(o) = v.as_object().filter(|o| !o.is_empty()) else {
        return Err((at("symmetry"), format!("symmetry: {what}")));
    };
    if let Some(k) = o.keys().find(|k| !["x", "y", "z"].contains(&k.as_str())) {
        return Err((at(&format!("symmetry/{k}")), format!("unknown axis '{k}': {what}")));
    }
    let plane = |(k, axis): (usize, &str)| {
        let e = o.get(axis)?;
        let p = at(&format!("symmetry/{axis}"));
        let only = e.as_object().is_some_and(|e| e.len() == 2);
        let side = match e["keep"].as_str() {
            Some("above") => 2 * k,
            Some("below") => 2 * k + 1,
            _ => return Some(Err((p, format!("symmetry: {what}")))),
        };
        Some(match e["at"].as_f64() {
            Some(x) if only => Ok((side, x)),
            _ => Err((p, format!("symmetry: {what}"))),
        })
    };
    ["x", "y", "z"].into_iter().enumerate().filter_map(plane).collect()
}

/// A further file of the surface (ADR 1643 D1).
struct Added {
    file: String,
    unit: String,
    name: Option<String>,
}

/// `add`: more files of the same surface.
fn added(v: &Value) -> Result<Vec<Added>, Refusal> {
    let what = "a list of {file, unit, name}, each a text, where name may be left out";
    let Some(list) = v.as_array().filter(|l| !l.is_empty()) else {
        return Err((at("add"), format!("add: {what}")));
    };
    let one = |(i, e): (usize, &Value)| {
        let p = format!("/params/add/{i}");
        let Some(o) = e.as_object() else {
            return Err((p, format!("add: {what}")));
        };
        if let Some(k) = o.keys().find(|k| !["file", "unit", "name"].contains(&k.as_str())) {
            return Err((format!("{p}/{k}"), format!("unknown key '{k}': {what}")));
        }
        let text = |k: &str| match o.get(k).and_then(Value::as_str) {
            Some(t) if !t.trim().is_empty() => Ok(t.to_string()),
            _ => Err((format!("{p}/{k}"), format!("{k} is required and a text: {what}"))),
        };
        let (file, unit) = (text("file")?, text("unit")?);
        rcfd_io::common::length_factor(&unit).map_err(|e| (format!("{p}/unit"), e.to_string()))?;
        let name = o.contains_key("name").then(|| text("name")).transpose()?;
        Ok(Added { file, unit, name })
    };
    list.iter().enumerate().map(one).collect()
}

/// `regions`: sizes in boxes.
fn regions_of(v: &Value) -> Result<Vec<SizeBox>, Refusal> {
    let Some(list) = v.as_array().filter(|l| !l.is_empty()) else {
        return Err((at("regions"), "regions: a list of {min, max, size}, in metres".into()));
    };
    let region = |(i, r): (usize, &Value)| {
        let p = format!("/params/regions/{i}");
        let (lo, hi) = corners(&p, r, &["size"])?;
        match r["size"].as_f64() {
            Some(h) if h > 0.0 => Ok(SizeBox {
                lo,
                hi,
                h,
                growth: GROWTH,
            }),
            _ => Err((
                format!("{p}/size"),
                "size: the edge length inside, in metres, above 0".into(),
            )),
        }
    };
    list.iter().enumerate().map(region).collect()
}

/// The options with every default filled in, and the parameters as the recipe records them. An option that is added later
/// is recorded only when it is given, so that the files of today keep their bytes (ADR 1623, "The interface").
fn options(params: &Map<String, Value>) -> Result<Options, Vec<Refusal>> {
    let mut bad: Vec<Refusal> = params
        .keys()
        .filter(|k| !PARAMS.contains(&k.as_str()) && !LATER.contains(&k.as_str()))
        .map(|k| {
            let valid = [&PARAMS[..], &LATER[..]].concat().join(", ");
            let m = format!("unknown parameter '{k}' of family {NAME}; valid: {valid}");
            (at(k), m)
        })
        .collect();
    // a CAD file states its unit (ADR 1639 D3)
    let is_cad = params.get("file").and_then(Value::as_str).is_some_and(is_cad_file);
    for (k, what) in [
        (
            "file",
            "a surface file (.stl, .obj, .gltf, .glb) or CAD file (.step, .stp, .igs, .iges) of the project",
        ),
        ("unit", "the length unit of the file (m, mm, cm, in, ft)"),
    ] {
        match params.get(k) {
            Some(_) if is_cad && k == "unit" => {
                bad.push((at(k), "a STEP or IGES file states its unit: leave unit out".into()));
            }
            None if is_cad && k == "unit" => {}
            Some(Value::String(s)) if !s.trim().is_empty() => {}
            Some(v) => bad.push((at(k), format!("{k}: {what}, not {v}"))),
            None => bad.push((at(k), format!("{k} is required: {what}"))),
        }
    }
    if let Some(u) = params
        .get("unit")
        .and_then(Value::as_str)
        .filter(|u| !is_cad && !u.trim().is_empty())
    {
        if let Err(e) = rcfd_io::common::length_factor(u) {
            bad.push((at("unit"), e.to_string()));
        }
    }
    let mut number = |k: &str, default: Option<f64>, most: f64, what: &str| -> f64 {
        let given = match params.get(k) {
            None => default,
            Some(v) => v.as_f64(),
        };
        match given {
            Some(x) if x > 0.0 && x <= most => x,
            _ => {
                let range = match most.is_finite() {
                    true => format!("above 0 and at most {most}"),
                    false => "above 0".to_string(),
                };
                let m = match params.get(k) {
                    None => format!("{k} is required: {what}"),
                    Some(v) => format!("{k}: {what}, a number {range}, not {v}"),
                };
                bad.push((at(k), m));
                f64::NAN
            }
        }
    };
    let size = number("size", None, f64::INFINITY, "the longest edge wanted, in metres");
    let shortest = "the shortest edge that a curved part may ask for, in metres";
    // without a size its own refusal is enough
    let size_min = match size.is_nan() && !params.contains_key("size_min") {
        true => f64::NAN,
        false => number("size_min", Some(size / 10.0), f64::INFINITY, shortest),
    };
    let theta = number(
        "curvature_angle",
        Some(0.5),
        3.0,
        "the angle one edge spans on a curved part, in rad",
    );
    let feature = number("feature_angle", Some(40.0), 180.0, "sharper edges are kept, in degrees");
    if size_min > size {
        bad.push((
            at("size_min"),
            format!("size_min {size_min} is larger than size {size}"),
        ));
    }
    let mut take = |r: Refusal| bad.push(r);
    let around = params.get("box").and_then(|v| box_of(v).map_err(&mut take).ok());
    let regions = params
        .get("regions")
        .and_then(|v| regions_of(v).map_err(&mut take).ok());
    let planes = params
        .get("symmetry")
        .and_then(|v| planes_of(v).map_err(&mut take).ok());
    if planes.is_some() && params.contains_key("box") {
        let m = "symmetry does not go with box: a side of the box with \"cut\": true is the plane";
        take((at("symmetry"), m.into()));
    }
    let add = params.get("add").and_then(|v| added(v).map_err(&mut take).ok());
    let join = params.get("join").and_then(Value::as_f64);
    // without a size_min its own refusal is enough
    if params.contains_key("join") && !join.is_some_and(|j| j > 0.0 && (j < size_min || size_min.is_nan())) {
        take((
            at("join"),
            format!("join: vertices nearer than this become one, in metres, above 0 and below size_min {size_min}"),
        ));
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut opt = VolumeOptions::new(SizeField::Curvature {
        theta,
        h_min: size_min,
        h_max: size,
    });
    opt.remesh.feature_angle_deg = feature;
    opt.regions = regions.unwrap_or_default();
    let values = [
        params["file"].clone(),
        params.get("unit").cloned().unwrap_or(Value::Null),
        json!(size),
        json!(size_min),
        json!(theta),
        json!(feature),
    ];
    let given = LATER
        .iter()
        .filter_map(|k| Some((k.to_string(), json!({"value": params.get(*k)?, "default": false}))));
    let recorded = PARAMS
        .iter()
        .zip(values)
        .filter(|(_, v)| !v.is_null())
        .map(|(k, v)| (k.to_string(), json!({"value": v, "default": !params.contains_key(*k)})))
        .chain(given)
        .collect();
    Ok(Options {
        volume: opt,
        around,
        planes: planes.unwrap_or_default(),
        add: add.unwrap_or_default(),
        join,
        recorded,
    })
}

/// Put `s`, with the regions `names`, into the box `(lo, hi)`, whose sides become six more regions (ADR 1631 D4).
fn put_in_box(
    s: &mut TriSurface,
    names: &mut Vec<String>,
    (lo, hi): Corners,
    size: f64,
    gap: f64,
) -> Result<(), Refusal> {
    if let Some(n) = names.iter().find(|n| SIDES.contains(&n.as_str())) {
        let m = format!("the file has a region '{n}', which is the name of a side of the box");
        return Err((at("box"), m));
    }
    let (a, b) = extent(&s.points);
    if (0..3).any(|k| a[k] - lo[k] < gap || hi[k] - b[k] < gap) {
        let (a, b) = (place(a), place(b));
        let m = format!("the surface, from {a} to {b} m, must lie inside with a gap of at least size_min, {gap} m; a body that stands on a side or goes through it needs \"cut\": true in box");
        return Err((at("box"), m));
    }
    // the remesher splits what is still too long
    let n = [0, 1, 2].map(|k| ((hi[k] - lo[k]) / size).ceil().clamp(1.0, 64.0) as usize);
    let mut sides = box_surface(lo, hi, n);
    for i in 0..sides.n_tris() {
        let t = sides.tri_points(i);
        // the side whose plane is nearest to all three points
        let off = |d: usize| {
            let plane = if d % 2 == 0 { lo[d / 2] } else { hi[d / 2] };
            t.iter().map(|p| (p[d / 2] - plane).abs()).fold(0.0, f64::max)
        };
        let side = (1..6).fold(0, |a, d| if off(d) < off(a) { d } else { a });
        sides.tags[i] = (names.len() + side) as u32;
    }
    names.extend(SIDES.map(String::from));
    s.append(&sides);
    Ok(())
}

/// `[x, y, z]` with 7 digits: a place for a reader, in metres.
fn place(p: [f64; 3]) -> String {
    let c = p.map(|x| format!("{}", format!("{x:.6e}").parse::<f64>().unwrap_or(x)));
    format!("[{}]", c.join(", "))
}

fn regions(tags: &BTreeSet<u32>, names: &[String]) -> String {
    let n: Vec<String> = tags.iter().map(|&t| format!("'{}'", names[t as usize])).collect();
    n.join(", ")
}

fn say(f: &SurfaceFault, names: &[String]) -> String {
    let beside = regions(&f.tags, names);
    let within = format!("within {} to {} m", place(f.lo), place(f.hi));
    let (n, first) = (f.count, place(f.at));
    match f.kind {
        FaultKind::Hole => format!("the surface is open: a hole of {n} edges around {first} m, {within}, in {beside}"),
        FaultKind::OpenEdges => {
            format!("the surface is open: {n} edges with one triangle, the first at {first} m, {within}, in {beside}")
        }
        FaultKind::SharedEdges => {
            format!("{n} edges have more than two triangles, the first at {first} m, {within}, in {beside}")
        }
        FaultKind::TurnedTriangles => {
            format!(
                "{n} edges lie between triangles that point to different sides, the first at {first} m, {within}, in {beside}"
            )
        }
        FaultKind::TouchingSheets => {
            format!("two sheets touch in {n} vertices, the first at {first} m, {within}, in {beside}")
        }
    }
}

/// What the sides of the box, or the planes of symmetry, did to the surface.
struct Cut {
    report: CutReport,
    /// The names of the sides or planes that cut.
    by: Vec<&'static str>,
    /// The volume before planes of symmetry cut it.
    before: Option<f64>,
    /// Regions that lie outside.
    outside: Vec<String>,
    /// The regions of each shell that was turned before.
    turned: Vec<Vec<String>>,
}

/// Put `s` into the box as [`put_in_box`] does, but cut it at the sides that it meets (ADR 1644); the regions `names` that
/// lie outside go. None if the surface keeps its distance from every side.
fn cut_by_box(
    s: &mut TriSurface,
    names: &mut Vec<String>,
    (lo, hi): Corners,
    size: f64,
    gap: f64,
) -> Result<Option<Cut>, Refusal> {
    let (a, b) = extent(&s.points);
    if (0..3).all(|k| a[k] - lo[k] >= gap && hi[k] - b[k] >= gap) || names.iter().any(|n| SIDES.contains(&n.as_str())) {
        put_in_box(s, names, (lo, hi), size, gap)?;
        return Ok(None);
    }
    let turned = turned_regions(&orient_shells(s), names);
    let (all, report) = box_less_body(s, (lo, hi), names.len() as u32, size, gap).map_err(|f| {
        let m = match f {
            CutFault::Gap { side, gap: g } => format!(
                "the surface ends {g} m from {}, nearer than size_min, {gap} m: let it meet the side or keep the distance",
                SIDES[side]
            ),
            _ => cut_fault(f, |side| SIDES[side]),
        };
        (at("box"), m)
    })?;
    if all.tags.iter().all(|&t| t as usize >= names.len()) {
        let [a, b, lo, hi] = [a, b, lo, hi].map(place);
        let m = format!(
            "nothing of the surface, from {a} to {b} m, lies inside the box, from {lo} to {hi} m: is the unit right?"
        );
        return Err((at("box"), m));
    }
    names.extend(SIDES.map(String::from));
    *s = all;
    Ok(Some(Cut {
        by: report.sides.iter().map(|&i| SIDES[i]).collect(),
        before: None,
        report,
        outside: only_left(s, names),
        turned,
    }))
}

/// Why a cut is refused, but for a gap; `name` names the sides.
fn cut_fault(f: CutFault, name: impl Fn(usize) -> &'static str) -> String {
    match f {
        CutFault::Gap { side, gap } => format!("{gap} m between the surface and {}", name(side)),
        CutFault::Touches { side, at } => format!(
            "the surface touches {} in a point or along a line only, at {} m: move the side a little",
            name(side),
            place(at)
        ),
        CutFault::Rim { side, at } => format!(
            "where {} cuts the surface, the rim meets itself, at {} m: move the side a little, or the surface cuts itself there",
            name(side),
            place(at)
        ),
        CutFault::Covered { side } => format!("the surface covers the whole side {}", name(side)),
    }
}

/// Number the tags of `s` anew without the names that have no triangle, which are given back.
fn only_left(s: &mut TriSurface, names: &mut Vec<String>) -> Vec<String> {
    let left: BTreeSet<u32> = s.tags.iter().copied().collect();
    let gone = |i: &usize| !left.contains(&(*i as u32));
    let outside = (0..names.len()).filter(gone).map(|i| names[i].clone()).collect();
    *names = left.iter().map(|&i| names[i as usize].clone()).collect();
    for t in &mut s.tags {
        *t = left.range(..*t).count() as u32;
    }
    outside
}

/// Keep one side of each of `planes` of the volume in `s`, closed by the patches [`PLANES`] (ADR 1648 D3).
fn cut_by_planes(
    s: &mut TriSurface,
    names: &mut Vec<String>,
    planes: &[(usize, f64)],
    size: f64,
    gap: f64,
) -> Result<Cut, Refusal> {
    if let Some(n) = names.iter().find(|n| PLANES.contains(&n.as_str())) {
        let m = format!("the file has a region '{n}', which is the name of a plane of symmetry");
        return Err((at("symmetry"), m));
    }
    let turned = turned_regions(&orient_shells(s), names);
    let before = Some(s.enclosed_volume());
    let (a, b) = extent(&s.points);
    let (all, report) = cut_at_planes(s, planes, names.len() as u32, size, gap).map_err(|f| {
        let (CutFault::Gap { side, .. }
        | CutFault::Touches { side, .. }
        | CutFault::Rim { side, .. }
        | CutFault::Covered { side }) = f;
        let m = match f {
            CutFault::Gap { .. } => format!(
                "the plane must leave at least size_min, {gap} m, of the volume on both sides; the surface goes from {} to {} m",
                place(a),
                place(b)
            ),
            _ => cut_fault(f, |side| PLANES[side / 2]),
        };
        (at(&format!("symmetry/{}", ["x", "y", "z"][side / 2])), m)
    })?;
    let by: Vec<&str> = planes.iter().map(|p| PLANES[p.0 / 2]).collect();
    names.extend(by.iter().map(|n| n.to_string()));
    *s = all;
    Ok(Cut {
        by,
        before,
        report,
        outside: only_left(s, names),
        turned,
    })
}

fn faults(list: &[SurfaceFault], names: &[String]) -> Vec<Refusal> {
    let mut out: Vec<Refusal> = list
        .iter()
        .take(MAX_FAULTS)
        .map(|f| (at("file"), say(f, names)))
        .collect();
    if list.len() > MAX_FAULTS {
        out[0]
            .1
            .push_str(&format!(" ({} faults, {MAX_FAULTS} listed)", list.len()));
    }
    out
}

/// What the answer and the recipe say of a CAD file.
struct FromCad {
    /// The unit that the file states.
    unit: String,
    /// `{program, version}` of the program that made the triangles.
    converter: Value,
    iges: bool,
}

/// The surface, its sources and what a CAD file adds.
type Read = (SurfaceImport, Vec<Value>, Option<FromCad>);

/// Read `file` and the files it names: the surface, `[{path, hash}]` and, for a CAD file, its unit and the converter. The
/// triangles of a CAD file follow `size` and `angle`.
fn read(ws: &Workspace, file: &str, unit: &str, (size, angle): (f64, f64)) -> Result<Read, Vec<Refusal>> {
    let no = |m: String| vec![(at("file"), m)];
    let Some(kind) = file_type(file) else {
        return Err(no(format!(
            "file '{file}' is not a surface file; valid: .{}",
            EXTENSIONS.join(", .")
        )));
    };
    let path = ws.project.resolve(file).map_err(|e| no(e.to_string()))?;
    if cad::is_cad(kind) {
        let no = |e| no(format!("{file}: {e}"));
        let bytes = cad::bytes(&path).map_err(no)?;
        let c = cad::read(ws.project.root(), kind, &bytes, size, angle).map_err(no)?;
        let from = FromCad {
            unit: c.unit,
            converter: json!({"program": "gmsh", "version": c.version}),
            iges: cad::is_iges(kind),
        };
        return Ok((
            c.surface,
            vec![json!({"path": file, "hash": hash_bytes(&bytes)})],
            Some(from),
        ));
    }
    let bytes = std::fs::read(&path).map_err(|e| no(format!("{file}: {e}")))?;
    let mut sources = vec![json!({"path": file, "hash": hash_bytes(&bytes)})];
    let read = match kind {
        "stl" => stl::read_surface(&bytes, unit),
        "obj" => obj::read_bytes(&bytes, unit, &obj::ObjOptions::default()),
        _ => gltf::read_bytes(&bytes, unit, |rel| {
            let beside = match file.rfind(['/', '\\']) {
                Some(i) => format!("{}/{rel}", &file[..i]),
                None => rel.to_string(),
            };
            let p = ws
                .project
                .resolve(&beside)
                .map_err(|e| std::io::Error::other(e.to_string()))?;
            let b = std::fs::read(p).map_err(|e| std::io::Error::other(format!("{beside}: {e}")))?;
            sources.push(json!({"path": beside, "hash": hash_bytes(&b)}));
            Ok(b)
        }),
    };
    let s = read.map_err(|e| no(format!("{file}: {e}")))?;
    Ok((s, sources, None))
}

/// The surface of `first`, read already, and of the files `add`, as one (ADR 1643 D2, D3); `sources` gets their files.
fn read_more(
    ws: &Workspace,
    file: &str,
    first: SurfaceImport,
    add: &[Added],
    sources: &mut Vec<Value>,
) -> Result<SurfaceImport, Vec<Refusal>> {
    let mut parts = vec![(file, None, at("file"), first)];
    for (i, a) in add.iter().enumerate() {
        let p = format!("/params/add/{i}");
        // the places of `read` are those of the first file
        let here = |(at, m): Refusal| (at.replacen("/params", &p, 1), m);
        // a recipe records one converter, that of `file` (ADR 1639)
        if is_cad_file(&a.file) {
            let m = format!(
                "{}: a STEP or IGES file cannot be added: give it as file, or export it as STL",
                a.file
            );
            return Err(vec![(format!("{p}/file"), m)]);
        }
        let none = (f64::NAN, f64::NAN);
        let (part, more, _) =
            read(ws, &a.file, &a.unit, none).map_err(|l| l.into_iter().map(here).collect::<Vec<_>>())?;
        sources.extend(more);
        parts.push((&a.file, a.name.as_ref(), p, part));
    }
    let mut all = SurfaceImport {
        surface: TriSurface::new(Vec::new(), Vec::new()),
        patches: Vec::new(),
        notes: Vec::new(),
    };
    let mut soup = Vec::new();
    let mut tags = Vec::new();
    for (file, name, p, mut part) in parts {
        if let Some(n) = name {
            let [one] = &mut part.patches[..] else {
                let m = format!(
                    "{file} has the regions '{}': name is for a file with one",
                    part.patches.join("', '")
                );
                return Err(vec![(format!("{p}/name"), m)]);
            };
            one.clone_from(n);
        } else {
            let path = std::path::Path::new(file);
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let without = if file_type(file) == Some("obj") {
                "default"
            } else {
                stl::UNNAMED
            };
            for n in part.patches.iter_mut().filter(|n| *n == without) {
                n.clone_from(&stem);
            }
        }
        let from = all.patches.len() as u32;
        for n in part.patches {
            if all.patches.contains(&n) {
                let m =
                    format!("{file}: another file, or this one, has a region '{n}' already; give name, or rename it");
                return Err(vec![(p, m)]);
            }
            all.patches.push(n);
        }
        soup.extend((0..part.surface.n_tris()).map(|i| part.surface.tri_points(i)));
        tags.extend(part.surface.tags.iter().map(|t| t + from));
        all.notes.extend(part.notes.iter().map(|n| format!("{file}: {n}")));
    }
    all.surface = TriSurface::from_soup(&soup, 0.0);
    all.surface.tags = tags;
    Ok(all)
}

/// The native file of a mesh with its recipe.
fn native_bytes(mesh: &Mesh, recipe: &Value) -> Result<Vec<u8>, Vec<Refusal>> {
    let nm = NativeMesh {
        mesh: Some(mesh.clone()),
        recipe: Some(recipe.clone()),
        ..NativeMesh::default()
    };
    native_mesh::to_bytes(&nm).map_err(|e| vec![(String::new(), format!("the native mesh file: {e}"))])
}

fn quality(mesh: &Mesh) -> Result<Value, Vec<Refusal>> {
    let q = check_mesh(mesh);
    if !q.is_ok() {
        return Err(vec![(
            "/params".into(),
            format!("the mesh is not usable: {}", q.errors.join("; ")),
        )]);
    }
    let inner = mesh.n_internal_faces();
    let above = compute_metrics(mesh).non_orthogonality[..inner]
        .iter()
        .filter(|&&a| a > REPORTED_ANGLE)
        .count();
    Ok(json!({
        "max_non_orthogonality": q.max_non_orthogonality, "mean_non_orthogonality": q.mean_non_orthogonality,
        "faces_above_70": above, "share_above_70": above as f64 / inner.max(1) as f64,
        "max_skewness": q.max_skewness, "min_volume": q.min_volume,
    }))
}

/// The regions of each shell that was turned.
fn turned_regions(shells: &Shells, names: &[String]) -> Vec<Vec<String>> {
    let of = |t: &BTreeSet<u32>| t.iter().map(|&k| names[k as usize].clone()).collect();
    shells.turned.iter().map(of).collect()
}

/// Build the family with `params`; the cell limit of `ws` is judged before the mesh is made and on the mesh (D7).
pub(super) fn build(ws: &Workspace, what: &str, params: &Map<String, Value>) -> Result<SurfaceBuild, RpcError> {
    let refused = |l| super::refused("refused", l);
    let Options {
        volume: opt,
        around,
        planes,
        add,
        join,
        recorded,
    } = options(params).map_err(refused)?;
    let text = |k: &str| recorded[k]["value"].as_str().unwrap_or_default().to_string();
    let (file, unit) = (text("file"), text("unit"));
    let value = |k: &str| recorded[k]["value"].as_f64().unwrap_or(f64::NAN);
    let (size, size_min) = (value("size"), value("size_min"));
    let fine = (size, value("curvature_angle"));
    let (mut read, mut sources, from_cad) = read(ws, &file, &unit, fine).map_err(refused)?;
    let unit = from_cad.as_ref().map_or(unit, |c| c.unit.clone());
    if !add.is_empty() {
        read = read_more(ws, &file, read, &add, &mut sources).map_err(refused)?;
    }
    let (mut s, mut names) = (read.surface, read.patches);
    let joined = join.map(|tol| join_vertices(&mut s, tol));
    let found = surface_faults(&s);
    if !found.is_empty() {
        let mut list = faults(&found, &names);
        let open = |f: &SurfaceFault| matches!(f.kind, FaultKind::Hole | FaultKind::OpenEdges);
        if from_cad.as_ref().is_some_and(|c| c.iges) {
            let m = "; the faces of an IGES file often do not join: export the shape as STEP or STL";
            list[0].1.push_str(m);
        } else if join.is_none() && found.iter().any(open) {
            list[0]
                .1
                .push_str("; where vertices nearly touch, give join, a distance in metres");
        }
        return Err(refused(list));
    }
    let mut cut = None;
    if let Some((corners, may_cut)) = around {
        let done = match may_cut {
            true => cut_by_box(&mut s, &mut names, corners, size, size_min),
            false => put_in_box(&mut s, &mut names, corners, size, size_min).map(|_| None),
        };
        cut = done.map_err(|r| refused(vec![r]))?;
    }
    if !planes.is_empty() {
        cut = Some(cut_by_planes(&mut s, &mut names, &planes, size, size_min).map_err(|r| refused(vec![r]))?);
    }
    if cut.is_some() {
        let found = faults(&surface_faults(&s), &names);
        if !found.is_empty() {
            let by = if around.is_some() { "box" } else { "symmetry" };
            let after = |(_, m)| (at(by), format!("after the cut: {m}"));
            return Err(refused(found.into_iter().map(after).collect()));
        }
    }
    let names = &names;
    let shells = orient_shells(&mut s);
    let turned = match &cut {
        Some(c) => c.turned.clone(),
        None => turned_regions(&shells, names),
    };
    let fewest = fewest_cells(s.area(), size).max(fewest_cells_in(&s, &opt.regions));
    ws.within_limit(&format!("{what}: the sizes asked for need at least this"), Some(fewest))?;
    let patches = names.iter().enumerate().map(|(i, n)| (i as u32, n.clone())).collect();
    let made =
        volume_mesh(&s, &patches, &opt).map_err(|e| refused(vec![("/params".into(), format!("the mesher: {e}"))]))?;
    ws.within_limit(what, Some(made.mesh.n_cells() as u64))?;
    let quality = quality(&made.mesh).map_err(refused)?;
    let mut recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": NAME,
            "params": Value::Object(recorded.clone()),
            "sources": sources,
            "rcfd_version": RCFD_VERSION,
        }],
    });
    let mut converter = Value::Null;
    if let Some(c) = from_cad {
        converter = c.converter;
        recipe["steps"][0]["converter"] = converter.clone();
    }
    let bytes = native_bytes(&made.mesh, &recipe).map_err(refused)?;
    let (lo, hi) = extent(&s.points);
    let mut told = json!({
            "sources": sources, "unit": unit, "triangles": s.n_tris(), "triangles_meshed": made.surface.n_tris(),
            "area": s.area(), "volume": s.enclosed_volume(), "bounds": {"min": lo, "max": hi},
            "shells": shells.count, "volumes": shells.volumes, "turned": turned, "notes": read.notes,
    });
    if let Some(c) = cut {
        told["cut"] = json!({
            "sides": c.by, "vertices_moved": c.report.moved, "largest_move": c.report.largest,
            "regions_outside": c.outside,
        });
        if let Some(v) = c.before {
            told["cut"]["volume_before"] = json!(v);
        }
    }
    if let Some(j) = joined {
        told["joined"] = json!({"vertices": j.vertices, "triangles_dropped": j.triangles, "largest_move": j.largest});
    }
    if !converter.is_null() {
        told["converter"] = converter;
    }
    Ok(SurfaceBuild {
        surface: told,
        quality,
        built: Built {
            mesh: made.mesh,
            params: recorded,
            recipe,
            bytes,
        },
    })
}

/// The bytes of a build and what is to say of its converter.
type Rebuilt = (Vec<u8>, Option<Value>);

/// The bytes of a recorded build, made again from the surface in the project (D8), and for a CAD file the converter's
/// version then and now (ADR 1639 D8); None for another family.
pub(super) fn rebuilt(
    ws: &Workspace,
    fam: &str,
    params: &Map<String, Value>,
    recipe: &Value,
) -> Result<Option<Rebuilt>, RpcError> {
    if fam != NAME {
        return Ok(None);
    }
    let changed: Vec<Refusal> = recipe["steps"][0]["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, s)| {
            let path = s["path"].as_str().unwrap_or_default();
            let now = ws.project.resolve(path).map_err(|e| e.to_string()).and_then(|p| {
                let b = std::fs::read(p).map_err(|e| e.to_string())?;
                Ok(hash_bytes(&b))
            });
            let m = match now {
                Ok(h) if s["hash"] == h => return None,
                Ok(h) => format!(
                    "{path} is not the file this mesh was made from: {h}, recorded {}",
                    s["hash"]
                ),
                Err(e) => format!("{path}: {e}"),
            };
            Some((format!("/steps/0/sources/{i}"), m))
        })
        .collect();
    if !changed.is_empty() {
        return Err(super::refused("verify", changed));
    }
    let b = build(ws, "build_mesh: verify", params)?;
    let converter = |r: &Value| r["steps"][0]["converter"]["version"].clone();
    let (then, now) = (converter(recipe), converter(&b.built.recipe));
    let told = (!now.is_null()).then(|| {
        let mut v = json!({
            "program": "gmsh", "version_recorded": then, "version_now": now, "same_version": then == now,
        });
        if then != now {
            v["note"] = json!(format!(
                "the mesh was made with Gmsh {}, this check with Gmsh {}: a difference may come from Gmsh alone",
                then.as_str().unwrap_or("of an unknown version"),
                now.as_str().unwrap_or_default()
            ));
        }
        v
    });
    // the recorded recipe, as the file holds it
    native_bytes(&b.built.mesh, recipe)
        .map(|b| Some((b, told)))
        .map_err(|l| super::refused("verify", l))
}
