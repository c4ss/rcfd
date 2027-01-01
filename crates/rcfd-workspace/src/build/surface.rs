//! F-1497 (ADR 1623): the family `surface` of `build_mesh`: a closed surface file of the project (STL, OBJ, glTF) whose
//! named regions become the patches of a mesh of tetrahedra. The chain is `rcfd_mesh::surface_volume::volume_mesh`; here
//! are its parameters, the files read with their hashes, the refusals with their places and the answer.

use super::{cad, script, Built, Refusal, RCFD_VERSION};
use crate::{RpcError, Workspace};
use rcfd_io::common::SurfaceImport;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_io::{gltf, obj, stl};
use rcfd_mesh::narrow::{narrow_places, Bounds};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::surface_remesh::SizeField;
use rcfd_mesh::surface_volume::{
    extent, fewest_cells, orient_shells, surface_faults, volume_mesh, FaultKind, SurfaceFault, VolumeOptions,
};
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

/// The family's name.
pub(super) const NAME: &str = "surface";

/// The parameters in the order of ADR 1623 D1; the first three are required.
const PARAMS: [&str; 6] = ["file", "unit", "size", "size_min", "curvature_angle", "feature_angle"];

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
    let values = [
        params["file"].clone(),
        params.get("unit").cloned().unwrap_or(Value::Null),
        json!(size),
        json!(size_min),
        json!(theta),
        json!(feature),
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
        refused(vec![("/params".into(), format!("the mesher: {e}{place}"))])
    })?;
    ws.within_limit(what, Some(made.mesh.n_cells() as u64))?;
    let quality = quality(&made.mesh).map_err(refused)?;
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
