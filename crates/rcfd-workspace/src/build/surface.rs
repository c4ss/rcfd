//! F-1497 (ADR 1623): the family `surface` of `build_mesh`: a closed surface file of the project (STL, OBJ, glTF) whose
//! named regions become the patches of a mesh of tetrahedra. The chain is `rcfd_mesh::surface_volume::volume_mesh`; here
//! are its parameters, the files read with their hashes, the refusals with their places and the answer.

use super::{cad, script, Built, Refusal, RCFD_VERSION};
use crate::{layer_report, RpcError, Workspace};
use rcfd_io::common::SurfaceImport;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_io::{gltf, obj, stl};
use rcfd_mesh::boundary_layers::{
    boundary_surface, layers_on_whole_mesh, BarePlace, GroupReport, LayerLimit, LimitedPoints, Made, RegionLayers,
    WallLayers, BARE,
};
use rcfd_mesh::layer_table::layers_by_group;
use rcfd_mesh::narrow::{narrow_places, Bounds};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::surface_remesh::SizeField;
use rcfd_mesh::surface_volume::{
    extent, fewest_cells, orient_shells, surface_faults, volume_mesh, FaultKind, SurfaceFault, VolumeOptions,
};
use rcfd_mesh::tetmesh::TetOptions;
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The family's name.
pub(super) const NAME: &str = "surface";

/// The parameters in the order of ADR 1623 D1; the first three are required.
const PARAMS: [&str; 7] = [
    "file",
    "unit",
    "size",
    "size_min",
    "curvature_angle",
    "feature_angle",
    LAYERS,
];

/// Prism layers on named groups (F-1749, ADR 1805 D8): recorded only when they are given.
const LAYERS: &str = "layers";

/// The key of a group in `layers` that says what to do with a place without layers (F-1788, ADR 1844 D1).
const INCOMPLETE: &str = "incomplete";

/// The key of a group in `layers` that says what gives way where there is less room (F-1846, ADR 1902 D5).
const NARROW: &str = "narrow";

/// The mesh files that `file` may name: one file each, as a case reads it.
const MESHES: [&str; 7] = ["msh", "cas", "cgns", "exo", "e", "inp", "rcfdmesh"];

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

pub(super) fn at(p: &str) -> String {
    format!("/params/{p}")
}

/// Whether `path` has the ending of a finished mesh.
fn is_mesh_file(path: &str) -> bool {
    let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    ext.is_some_and(|e| MESHES.contains(&e.as_str()))
}

/// The stacks by group, the groups that must have layers at every point, and those with fewer layers where there is less room.
type Stacks = (BTreeMap<String, WallLayers>, BTreeSet<String>, BTreeSet<String>);

/// The stack for each group that `v` names.
fn wall_layers(v: &Value) -> Result<Stacks, Vec<Refusal>> {
    let form = "an object with an entry for each group, {\"wall\": {\"first\": 1e-4, \"growth\": 1.2, \"count\": 8}}";
    let Some(groups) = v.as_object().filter(|o| !o.is_empty()) else {
        return Err(vec![(at(LAYERS), format!("{LAYERS}: {form}, not {v}"))]);
    };
    let (mut out, mut whole, mut bad) = (BTreeMap::new(), BTreeSet::new(), Vec::new());
    let mut fewer = BTreeSet::new();
    for (name, w) in groups {
        let keys = ["first", "growth", "count", INCOMPLETE, NARROW];
        let known = |o: &&Map<String, Value>| o.keys().all(|k| keys.contains(&k.as_str()));
        // without the key a place without layers stops the build (ADR 1844 D1)
        let stop = match w.get(INCOMPLETE).map(Value::as_str) {
            None | Some(Some("stop")) => Some(true),
            Some(Some("allow")) => Some(false),
            _ => None,
        };
        let count_gives_way = match w.get(NARROW).map(Value::as_str) {
            None | Some(Some("growth")) => Some(false),
            Some(Some("count")) => Some(true),
            _ => None,
        };
        let stack = w.as_object().filter(known).and_then(|o| {
            stop?;
            count_gives_way?;
            Some(WallLayers {
                first: o.get("first")?.as_f64().filter(|x| *x > 0.0)?,
                growth: o.get("growth")?.as_f64().filter(|x| *x >= 1.0)?,
                count: usize::try_from(o.get("count")?.as_u64().filter(|n| *n > 0)?).ok()?,
            })
        });
        match stack {
            Some(s) => {
                out.insert(name.clone(), s);
                if stop == Some(true) {
                    whole.insert(name.clone());
                }
                if count_gives_way == Some(true) {
                    fewer.insert(name.clone());
                }
            }
            None => bad.push((
                format!("{}/{}", at(LAYERS), name.replace('~', "~0").replace('/', "~1")),
                format!(
                    "{LAYERS}: '{name}': first (the height of the cell at the wall, above 0), growth (at least 1), count (at \
                     least 1) and, if wanted, {INCOMPLETE} (\"stop\" or \"allow\") and {NARROW} (\"growth\" or \"count\"), not {w}"
                ),
            )),
        }
    }
    if bad.is_empty() {
        Ok((out, whole, fewer))
    } else {
        Err(bad)
    }
}

/// The refusals of a mesher's message at `path`: one for each place without layers, or the message.
fn no_layers(path: &str, said: &str) -> Vec<Refusal> {
    let Some((_, places)) = said.split_once(BARE) else {
        return vec![(path.to_string(), said.to_string())];
    };
    let mut out: Vec<Refusal> = places.lines().map(|l| (at(LAYERS), l.to_string())).collect();
    let n = out.len();
    if let Some(last) = out.last_mut() {
        last.1.push_str(&format!(
            " (places without layers: {n}; to get the mesh all the same, give the group with the layers \"{INCOMPLETE}\": \
             \"allow\")"
        ));
    }
    out
}

/// The options with every default filled in, and the parameters as the recipe records them. An option that is added later
/// is recorded only when it is given, so that the files of today keep their bytes (ADR 1623, "The interface").
fn options(params: &Map<String, Value>) -> Result<(VolumeOptions, Map<String, Value>), Vec<Refusal>> {
    let mut bad: Vec<Refusal> = params
        .keys()
        .filter(|k| !PARAMS.contains(&k.as_str()))
        .map(|k| {
            let m = format!("unknown parameter '{k}' of family {NAME}; valid: {}", PARAMS.join(", "));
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
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut opt = VolumeOptions::new(SizeField::Curvature {
        theta,
        h_min: size_min,
        h_max: size,
    });
    opt.remesh.feature_angle_deg = feature;
    if let Some(v) = params.get(LAYERS) {
        (opt.layers, opt.whole, opt.fewer) = wall_layers(v)?;
    }
    let values = [
        params["file"].clone(),
        params.get("unit").cloned().unwrap_or(Value::Null),
        json!(size),
        json!(size_min),
        json!(theta),
        json!(feature),
        params.get(LAYERS).cloned().unwrap_or(Value::Null),
    ];
    let recorded = PARAMS
        .iter()
        .zip(values)
        .filter(|(_, v)| !v.is_null())
        .map(|(k, v)| (k.to_string(), json!({"value": v, "default": !params.contains_key(*k)})))
        .collect();
    Ok((opt, recorded))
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
            "file '{file}' is not a surface file; valid: .{}, and .geo for a Gmsh script",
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

/// The native file of a mesh with its recipe.
pub(super) fn native_bytes(mesh: &Mesh, recipe: &Value) -> Result<Vec<u8>, Vec<Refusal>> {
    let nm = NativeMesh {
        mesh: Some(mesh.clone()),
        recipe: Some(recipe.clone()),
        ..NativeMesh::default()
    };
    native_mesh::to_bytes(&nm).map_err(|e| vec![(String::new(), format!("the native mesh file: {e}"))])
}

/// What helps where a mesh with layers is refused (ADR 1844 D9).
fn beside_layers(mut list: Vec<Refusal>) -> Vec<Refusal> {
    for (_, m) in &mut list {
        m.push_str("; where the layers leave little room for the cells beside them, ask for thinner layers or shorter edges there");
    }
    list
}

pub(super) fn quality(mesh: &Mesh) -> Result<Value, Vec<Refusal>> {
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

/// Build the family with `params`; the cell limit of `ws` is judged before the mesh is made and on the mesh (D7).
pub(super) fn build(ws: &Workspace, what: &str, params: &Map<String, Value>) -> Result<SurfaceBuild, RpcError> {
    if params
        .get("file")
        .and_then(Value::as_str)
        .is_some_and(script::is_script)
    {
        return script::build(ws, what, params);
    }
    let refused = |l| super::refused("refused", l);
    if let Some(file) = params.get("file").and_then(Value::as_str).filter(|f| is_mesh_file(f)) {
        return on_mesh(ws, what, file, params);
    }
    let (opt, recorded) = options(params).map_err(refused)?;
    // a CAD file has no `unit` here
    let text = |k: &str| {
        let value = recorded.get(k).and_then(|v| v["value"].as_str());
        value.unwrap_or_default().to_string()
    };
    let (file, unit) = (text("file"), text("unit"));
    let number = |k: &str| recorded[k]["value"].as_f64().unwrap_or(f64::NAN);
    let fine = (number("size"), number("curvature_angle"));
    let (read, sources, from_cad) = read(ws, &file, &unit, fine).map_err(refused)?;
    let unit = from_cad.as_ref().map_or(unit, |c| c.unit.clone());
    let names = &read.patches;
    let mut s = read.surface.clone();
    let found = surface_faults(&s);
    if !found.is_empty() {
        let mut list = faults(&found, names);
        if from_cad.as_ref().is_some_and(|c| c.iges) {
            let m = "; the faces of an IGES file often do not join: export the shape as STEP or STL";
            list[0].1.push_str(m);
        }
        return Err(refused(list));
    }
    let shells = orient_shells(&mut s);
    let size = recorded["size"]["value"].as_f64().unwrap_or(f64::NAN);
    ws.within_limit(
        &format!(
            "{what}: a surface of {:.4e} m2 with edges of {size} m needs at least this",
            s.area()
        ),
        Some(fewest_cells(s.area(), size)),
    )?;
    // ADR 1821 D6: places far narrower than the cells, told also where the mesher fails, as they may be the cause
    let narrow = narrow_places(&s, names, Bounds::Fluid, size, opt.remesh.feature_angle_deg);
    let made = volume_mesh(&s, &read.patch_names(), &opt).map_err(|e| {
        let place = narrow.worst().map_or(String::new(), |p| {
            format!(
                "; the surface has {}, which is narrow for cells of {size} m",
                p.say("m")
            )
        });
        refused(match e.to_string() {
            m if m.contains(BARE) => no_layers("/params", &m),
            m => vec![("/params".into(), format!("the mesher: {m}{place}"))],
        })
    })?;
    ws.within_limit(what, Some(made.mesh.n_cells() as u64))?;
    let quality = quality(&made.mesh).map_err(|e| refused(if made.layers.is_some() { beside_layers(e) } else { e }))?;
    let mut notes = read.notes.clone();
    if made.tet.edges_turned > 0 {
        notes.push(format!(
            "the surface could not be meshed as it is: {} edges between neighbouring triangles were turned, so between its points \
             the shape can differ a little",
            made.tet.edges_turned
        ));
    }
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
    let turned: Vec<Value> = shells
        .turned
        .iter()
        .map(|t| json!(t.iter().map(|&k| names[k as usize].clone()).collect::<Vec<_>>()))
        .collect();
    let mut surface = json!({
            "sources": sources, "unit": unit, "triangles": s.n_tris(), "triangles_meshed": made.surface.n_tris(),
            "area": s.area(), "volume": s.enclosed_volume(), "bounds": {"min": lo, "max": hi},
            "shells": shells.count, "volumes": shells.volumes, "turned": turned, "notes": notes,
    });
    if !converter.is_null() {
        surface["converter"] = converter;
    }
    if let Some(r) = &made.layers {
        surface[LAYERS] = with_table(told(r, &read.patch_names()), &made.mesh, r, &read.patch_names());
    }
    if let Some(first) = &made.tet.first_try {
        // the second try gave the mesh (ADR 1835 H4)
        surface["first_try"] = json!(first.why);
    }
    if narrow.total > 0 {
        surface["narrow"] = json!(narrow);
    }
    if let Some(h) = made.finest {
        // the first surface gave no mesh (ADR 1760 D9)
        surface["refined"] = json!({"tries": made.tries, "smallest_edge": h});
    }
    Ok(SurfaceBuild {
        surface,
        quality,
        built: Built {
            mesh: made.mesh,
            params: recorded,
            recipe,
            bytes,
        },
    })
}

/// `v` of [`told`] with the table by area for each wall and its warnings (ADR 1902 D2, D4).
fn with_table(mut v: Value, mesh: &Mesh, r: &GroupReport, names: &BTreeMap<u32, String>) -> Value {
    let wanted = r
        .walls
        .iter()
        .filter_map(|(w, g)| Some((names.get(&g.tag)?.clone(), w.total())));
    let table = layers_by_group(mesh, &wanted.collect());
    for wall in v["walls"].as_array_mut().into_iter().flatten() {
        if let Some(g) = table.iter().find(|g| wall["group"] == json!(g.name)) {
            wall["reached"] = layer_report::reached(g);
        }
    }
    let asked = table.iter().filter(|g| g.wanted.is_some());
    let more: Vec<Value> = asked
        .flat_map(|g| g.warnings())
        .map(|w| json!(format!("warning: {w}; see `reached`")))
        .collect();
    if !more.is_empty() {
        let mut notes = v["notes"].as_array().cloned().unwrap_or_default();
        notes.extend(more);
        v["notes"] = json!(notes);
    }
    v
}

/// What became of the layers (ADR 1805 D7): for each wall the area with the full stack and where and why it is lower, and for
/// each plane beside them how far its points are from it.
fn told(r: &GroupReport, names: &BTreeMap<u32, String>) -> Value {
    let name = |t: &u32| names.get(t).cloned().unwrap_or_default();
    let wall = |((asked, g), made): (&(WallLayers, RegionLayers), &Made)| {
        let limits: Vec<Value> = g
            .limits
            .iter()
            .map(|l| {
                let mut v = json!({"reason": l.reason.text(), "points": l.points, "stopped": l.stopped, "least": l.least,
                    "place": l.place});
                if !l.beside.is_empty() {
                    v["beside"] = json!(l.beside.iter().map(name).collect::<Vec<_>>());
                }
                v
            })
            .collect();
        json!({"group": name(&g.tag), "asked": {"first": asked.first, "growth": asked.growth, "count": asked.count},
            "area": g.area, "area_full": g.area_full, "area_count": g.area_count, "first": g.first, "total": g.total, "limits": limits,
            "first_cell": {"least": made.first[0], "largest": made.first[1], "place": made.highest},
            "step_to_free": {"median": made.step[0], "largest": made.step[1], "place": made.step_at}})
    };
    let mut v = json!({
        "walls": r.walls.iter().zip(&r.made).map(wall).collect::<Vec<_>>(),
        "planes": r.planes.iter().map(|(t, d)| json!({"group": name(t), "largest_distance": d})).collect::<Vec<_>>(),
        "tetrahedra": r.tets, "layer_cells": r.layer_cells,
        "kink": {"most": r.lever.most, "place": r.lever.place, "faces_above_1": r.lever.above_one},
    });
    if let Some(why) = &r.inside {
        v["inside"] = json!(why);
    }
    let close = |l: &&LimitedPoints| matches!(l.reason, LayerLimit::Gap | LayerLimit::Crossing);
    let close: usize = r
        .walls
        .iter()
        .flat_map(|(_, g)| &g.limits)
        .filter(close)
        .map(|l| l.points)
        .sum();
    if close > 0 {
        v["narrowed"] = json!({"points": close, "advice": "the layers are lower in a narrow place: a run there can need \
            solver.velocity_correction = \"face_flux\" with solver.linear_upwind_gradient = \"point_neighbours\""});
    }
    let bent: BTreeSet<u32> = r
        .walls
        .iter()
        .flat_map(|(_, g)| &g.limits)
        .flat_map(|l| l.beside.clone())
        .collect();
    let mut notes: Vec<String> = Vec::new();
    if !r.bare.is_empty() {
        let place = |p: &BarePlace| {
            let of = |t: &BTreeSet<u32>| t.iter().map(name).collect::<Vec<_>>();
            let mut v = json!({"groups": of(&p.groups), "reason": p.reason.text(), "points": p.points, "place": p.place,
                "size": p.size});
            if !p.beside.is_empty() {
                v["beside"] = json!(of(&p.beside));
            }
            v
        };
        v["without"] = json!(r.bare.iter().map(place).collect::<Vec<_>>());
        notes.push(format!(
            "warning: {} place(s) have no layers, and the wall cells round them are as high as the whole stack: y+, friction and \
             heat flux there are not to be trusted; see `without`",
            r.bare.len()
        ));
    }
    if !bent.is_empty() {
        let note = |t| {
            format!(
                "the layers stop at the edge of '{}', because that group is not plane; if it is made of several plane faces, one group \
                 for each of them gives the full stack there",
                name(t)
            )
        };
        notes.extend(bent.iter().map(note));
    }
    if !notes.is_empty() {
        v["notes"] = json!(notes);
    }
    v
}

/// Layers in a finished mesh (ADR 1805 D1, D8): its groups stay, its inside is made anew.
fn on_mesh(ws: &Workspace, what: &str, file: &str, params: &Map<String, Value>) -> Result<SurfaceBuild, RpcError> {
    let refused = |l| super::refused("refused", l);
    let mut bad: Vec<Refusal> = params
        .keys()
        .filter(|k| !["file", LAYERS].contains(&k.as_str()))
        .map(|k| {
            let m = match PARAMS.contains(&k.as_str()) {
                true => format!("{file} is a finished mesh, whose surface stays as it is: leave {k} out"),
                false => format!("unknown parameter '{k}' of family {NAME}; valid with a mesh: file, {LAYERS}"),
            };
            (at(k), m)
        })
        .collect();
    let (mut wanted, mut whole, mut fewer) = Stacks::default();
    match params.get(LAYERS).map(wall_layers) {
        Some(Ok(w)) => (wanted, whole, fewer) = w,
        Some(Err(l)) => bad.extend(l),
        None => bad.push((
            at(LAYERS),
            format!("{file} is a finished mesh: {LAYERS} is required, the prism layers for each group by its name"),
        )),
    }
    if !bad.is_empty() {
        return Err(refused(bad));
    }
    let no = |m: String| refused(vec![(at("file"), m)]);
    let path = ws.project.resolve(file).map_err(|e| no(e.to_string()))?;
    let bytes = std::fs::read(&path).map_err(|e| no(format!("{file}: {e}")))?;
    let sources = vec![json!({"path": file, "hash": hash_bytes(&bytes)})];
    drop(bytes);
    // the readers of a case's mesh file
    let text = format!("[mesh]\nsource = \"file\"\nfile = {}\n", json!(path.to_string_lossy()));
    let said = |d: Vec<rcfd_api::case::Diagnostic>| {
        let m: Vec<String> = d.into_iter().map(|d| d.message).collect();
        no(m.join("; "))
    };
    let brought = rcfd_api::case::Case::parse_toml(&text)
        .and_then(|c| rcfd_api::sim::build_mesh(&c))
        .map_err(said)?;
    ws.within_limit(what, Some(brought.n_cells() as u64))?;
    let (surface, names) = boundary_surface(&brought).map_err(|e| no(e.to_string()))?;
    let (mesh, r) = layers_on_whole_mesh(&brought, &wanted, &whole, &fewer, &TetOptions::default())
        .map_err(|e| refused(no_layers(&at(LAYERS), &e.to_string())))?;
    ws.within_limit(what, Some(mesh.n_cells() as u64))?;
    let quality = quality(&mesh).map_err(|e| refused(beside_layers(e)))?;
    let recorded: Map<String, Value> = params
        .iter()
        .map(|(k, v)| (k.clone(), json!({"value": v, "default": false})))
        .collect();
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": NAME,
            "params": Value::Object(recorded.clone()),
            "sources": sources,
            "rcfd_version": RCFD_VERSION,
        }],
    });
    let bytes = native_bytes(&mesh, &recipe).map_err(refused)?;
    let (lo, hi) = extent(&surface.points);
    let note = "the inside was made anew: its cells follow the edge lengths that the mesh had at each place, and are not its cells";
    let surface = json!({
        "sources": sources, "triangles": surface.n_tris(), "area": surface.area(), "volume": surface.enclosed_volume(),
        "bounds": {"min": lo, "max": hi}, "cells_brought": brought.n_cells(), "notes": [note], LAYERS: with_table(told(&r, &names), &mesh, &r, &names),
    });
    Ok(SurfaceBuild {
        surface,
        quality,
        built: Built {
            mesh,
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
