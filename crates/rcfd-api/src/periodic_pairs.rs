//! Periodic pairs of a mesh file or recipe from the case (F-1029, ADR 1021): the optional named table
//! `mesh.periodic_pairs.<name>` {a, b, type, origin, axis, angle, offset, tolerance} makes two patches of the mesh read
//! from `mesh.file` a rotationally or translationally periodic pair through `Mesh::set_periodic_rotation` or
//! `Mesh::set_periodic`, after `mesh.scale` and before `[mesh.transform]`.
//!
//! Before the pair is made its faces are matched (D4): every face centre of `a` mapped by the transform has a face
//! centre of `b` within the tolerance and the reverse, else the pair is refused with the worst mismatch and its place.
//! The matching is the solver's own (`rcfd_fv::FvGeometry`'s `periodic_map`): nearest face centres, a tolerance of
//! `1e-6 max(s, V^(1/3))`. A case without the table keeps its data, text, hash and mesh (the table is optional, ADR 1021
//! D2), and a generator's mesh is never touched (the key is refused on a generator, D3).

use crate::case::{Case, Diagnostic};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::{Mesh, PatchKind, PeriodicRotation};
use serde_json::Value;

/// Path of the table.
pub const TABLE: &str = "mesh.periodic_pairs";

const ANGLE_IS_A_NUMBER: &str =
    "give the angle as a plain number of degrees (a unit string such as \"40 deg\" would be read in radians)";

/// The optional named table `mesh.periodic_pairs` (absent from a case that does not write it).
pub fn schema() -> Schema {
    let len_list = |doc: &str| {
        Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
            .unit("m")
            .doc(doc)
    };
    Schema::named(
        Schema::object()
            .doc("A periodic pair of two patches of the mesh file (F-1029, ADR 1021)")
            .field("a", Schema::string("").doc("The patch whose faces are mapped onto b by the transform"))
            .field("b", Schema::string("").doc("The partner patch"))
            .field(
                "type",
                Schema::enumeration("rotational", &["rotational", "translational"])
                    .doc("rotational: b is a rotated by angle about axis through origin; translational: b is a shifted by offset"),
            )
            .field(
                "origin",
                len_list("A point [x, y, z] of the rotation axis, in m (rotational); empty = the origin"),
            )
            .field(
                "axis",
                Schema::list(Schema::float(0.0))
                    .doc("Direction [x, y, z] of the rotation axis, any length but zero (rotational; required)"),
            )
            .field(
                "angle",
                Schema::float(0.0).unit("deg").doc(
                    "Rotation from a to b in degrees, right-handed about axis (rotational; a plain number, not 0, below 360 in size)",
                ),
            )
            .field(
                "offset",
                len_list("Shift [x, y, z] from a to b, in m (translational; required, not zero)"),
            )
            .field(
                "tolerance",
                Schema::float(0.0)
                    .at_least(0.0)
                    .dim(Dimension::LENGTH)
                    .doc("Largest mismatch of the mapped face centres accepted, in m; 0 = the solver's own matching tolerance, 1e-6 max(shift, V^(1/3)); a larger value is refused"),
            ),
    )
    .optional()
    .doc("Periodic pairs of a mesh file or recipe (mesh.source = file; F-1029, ADR 1021): each entry makes the patches a and b a rotational or translational periodic pair, after mesh.scale and before mesh.transform, once their faces are checked to match within the tolerance. Absent = the mesh as read")
}

fn diag(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

fn text(case: &Case, path: &str) -> String {
    case.get(path)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

fn number(case: &Case, path: &str) -> f64 {
    case.get(path).ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

/// The list at `path`: `None` when it is not a list of finite numbers.
fn list(case: &Case, path: &str) -> Option<Vec<f64>> {
    let v = case.get(path).ok()?;
    let a = v.as_array()?;
    let x: Vec<f64> = a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
    (x.len() == a.len()).then_some(x)
}

/// The names of the entries, in name order.
pub fn names(case: &Case) -> Vec<String> {
    case.tree().names(TABLE).unwrap_or_default()
}

/// One entry, read.
struct Pair {
    name: String,
    a: String,
    b: String,
    rotational: bool,
    origin: Vec3,
    axis: Vec3,
    angle_deg: f64,
    offset: Vec3,
    tolerance: f64,
}

fn vec_of(x: &[f64]) -> Vec3 {
    if x.len() == 3 {
        [x[0], x[1], x[2]]
    } else {
        [0.0; 3]
    }
}

fn read(case: &Case, name: &str) -> Pair {
    let p = |f: &str| format!("{TABLE}.{name}.{f}");
    Pair {
        name: name.to_string(),
        a: text(case, &p("a")),
        b: text(case, &p("b")),
        rotational: text(case, &p("type")) != "translational",
        origin: vec_of(&list(case, &p("origin")).unwrap_or_default()),
        axis: vec_of(&list(case, &p("axis")).unwrap_or_default()),
        angle_deg: number(case, &p("angle")),
        offset: vec_of(&list(case, &p("offset")).unwrap_or_default()),
        tolerance: number(case, &p("tolerance")),
    }
}

/// Settings checks of the table (no mesh needed, D3), located at the entry or its field.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let names = names(case);
    if names.is_empty() {
        return out;
    }
    let file = text(case, "mesh.source") == "file";
    let mut seen: Vec<String> = Vec::new();
    for n in &names {
        let at = format!("{TABLE}.{n}");
        let p = |f: &str| format!("{at}.{f}");
        if !file {
            out.push(diag(
                &at,
                "periodic pairs are made for a mesh file or recipe (mesh.source = \"file\"); a generator makes its own pairs (periodic_x, periodic_y, periodic_z or its fixed pairs)",
            ));
        }
        let (a, b) = (text(case, &p("a")), text(case, &p("b")));
        if a.is_empty() {
            out.push(diag(p("a"), "name the patch a of the pair"));
        }
        if b.is_empty() {
            out.push(diag(p("b"), "name the partner patch b of the pair"));
        } else if a == b {
            out.push(diag(
                p("b"),
                format!("b is the patch a ('{a}'); a pair needs two patches"),
            ));
        }
        for (key, patch) in [("a", &a), ("b", &b)] {
            if patch.is_empty() {
                continue;
            }
            if seen.contains(patch) {
                out.push(diag(
                    p(key),
                    format!("the patch '{patch}' is already in another entry of {TABLE}; a patch has one partner"),
                ));
            } else {
                seen.push(patch.clone());
            }
        }
        let len = |f: &str| {
            case.get(&p(f))
                .ok()
                .and_then(|v| v.as_array().map(Vec::len))
                .unwrap_or(0)
        };
        let three = |f: &str| list(case, &p(f)).is_some_and(|x| x.len() == 3);
        let nonzero = |f: &str| list(case, &p(f)).is_some_and(|x| x.len() == 3 && x.iter().any(|c| *c != 0.0));
        let angle = number(case, &p("angle"));
        if text(case, &p("type")) == "translational" {
            if !nonzero("offset") {
                out.push(diag(
                    p("offset"),
                    "a translational pair needs offset = [x, y, z], three finite numbers not all zero (the shift from a to b, in m)",
                ));
            }
            for f in ["axis", "origin"] {
                if len(f) > 0 {
                    out.push(diag(
                        p(f),
                        format!("{f} is for a rotational pair; a translational pair takes offset"),
                    ));
                }
            }
            if angle != 0.0 {
                out.push(diag(
                    p("angle"),
                    "angle is for a rotational pair; a translational pair takes offset",
                ));
            }
        } else {
            if !nonzero("axis") {
                out.push(diag(
                    p("axis"),
                    "a rotational pair needs axis = [x, y, z], three finite numbers not all zero",
                ));
            }
            if len("origin") > 0 && !three("origin") {
                out.push(diag(
                    p("origin"),
                    "expected 3 finite numbers [x, y, z] (or an empty list for the origin)",
                ));
            }
            if !(angle.is_finite() && angle != 0.0 && angle.abs() < 360.0) {
                out.push(diag(
                    p("angle"),
                    format!("a rotational pair needs an angle in degrees, not 0 and below 360 in size (got {angle})"),
                ));
            }
            if len("offset") > 0 {
                out.push(diag(
                    p("offset"),
                    "offset is for a translational pair; a rotational pair takes axis and angle",
                ));
            }
        }
    }
    out
}

/// An angle given as a string in a case document, before coercion turns it into a number (as ADR 0155 D7).
pub fn check_raw(value: &Value) -> Vec<Diagnostic> {
    let Some(Value::Object(m)) = value.pointer("/mesh/periodic_pairs") else {
        return Vec::new();
    };
    m.iter()
        .filter(|(_, e)| matches!(e.get("angle"), Some(Value::String(_))))
        .map(|(n, _)| diag(format!("{TABLE}.{n}.angle"), ANGLE_IS_A_NUMBER))
        .collect()
}

/// The worst mismatch of the pair under `t`: (distance, its place, the patch of that face, the face's index in it), and
/// whether the nearest-face map from `a` to `b` is one to one.
struct Mismatch {
    worst: f64,
    place: Vec3,
    patch: String,
    index: usize,
    injective: Option<(usize, usize, usize)>,
}

fn mismatch(mesh: &Mesh, a: &str, b: &str, t: &dyn Fn(Vec3) -> Vec3) -> Mismatch {
    let cf = mesh.face_centres();
    let (pa, pb) = (mesh.patch(a).unwrap(), mesh.patch(b).unwrap());
    let mapped: Vec<Vec3> = pa.faces().map(|f| t(cf[f])).collect();
    let mut out = Mismatch {
        worst: -1.0,
        place: [0.0; 3],
        patch: a.to_string(),
        index: 0,
        injective: None,
    };
    let mut nearest_of: Vec<Option<usize>> = vec![None; pb.size];
    for (i, f) in pa.faces().enumerate() {
        let (mut best, mut best_d) = (0usize, f64::INFINITY);
        for (j, g) in pb.faces().enumerate() {
            let d = vec3::norm(vec3::sub(cf[g], mapped[i]));
            if d < best_d {
                best_d = d;
                best = j;
            }
        }
        if best_d > out.worst {
            out.worst = best_d;
            out.place = cf[f];
            out.patch = a.to_string();
            out.index = i;
        }
        match nearest_of[best] {
            Some(k) if out.injective.is_none() => out.injective = Some((k, i, best)),
            Some(_) => {}
            None => nearest_of[best] = Some(i),
        }
    }
    for (j, g) in pb.faces().enumerate() {
        let d = mapped
            .iter()
            .map(|m| vec3::norm(vec3::sub(cf[g], *m)))
            .fold(f64::INFINITY, f64::min);
        if d > out.worst {
            out.worst = d;
            out.place = cf[g];
            out.patch = b.to_string();
            out.index = j;
        }
    }
    out
}

/// The solver's matching tolerance for the pair (`periodic_map` of `rcfd_fv::geometry`).
fn solver_tolerance(mesh: &Mesh, a: &str, b: &str, rotational: bool) -> f64 {
    let cf = mesh.face_centres();
    let mean = |r: std::ops::Range<usize>| {
        let mut m = [0.0; 3];
        let n = r.len() as f64;
        for f in r {
            vec3::axpy(&mut m, 1.0 / n, cf[f]);
        }
        m
    };
    let shift = if rotational {
        [0.0; 3]
    } else {
        vec3::sub(
            mean(mesh.patch(b).unwrap().faces()),
            mean(mesh.patch(a).unwrap().faces()),
        )
    };
    let scale = vec3::norm(shift).max(1e-30);
    1e-6 * scale.max(mesh.total_volume().cbrt())
}

fn periodic(mesh: &Mesh, name: &str) -> Option<String> {
    let p = mesh.patch(name)?;
    (p.kind == PatchKind::Cyclic || p.periodic_with.is_some() || p.rotation.is_some())
        .then(|| p.periodic_with.clone().unwrap_or_else(|| "?".into()))
}

fn pair_one(mesh: &mut Mesh, e: &Pair) -> Result<(), Diagnostic> {
    let at = format!("{TABLE}.{}", e.name);
    let p = |f: &str| format!("{at}.{f}");
    for (key, name) in [("a", &e.a), ("b", &e.b)] {
        if mesh.patch(name).is_none() {
            let names: Vec<&str> = mesh.patches().iter().map(|q| q.name.as_str()).collect();
            return Err(diag(
                p(key),
                format!(
                    "no patch named '{name}' in the mesh (the patches: {})",
                    names.join(", ")
                ),
            ));
        }
        if let Some(partner) = periodic(mesh, name) {
            return Err(diag(
                p(key),
                format!("the patch '{name}' is already periodic (its partner: '{partner}'); the mesh file pairs it"),
            ));
        }
    }
    let (na, nb) = (mesh.patch(&e.a).unwrap().size, mesh.patch(&e.b).unwrap().size);
    if na != nb {
        return Err(diag(
            &at,
            format!(
                "'{}' has {na} faces and '{}' has {nb}; a periodic pair pairs faces one to one",
                e.a, e.b
            ),
        ));
    }
    let tol_s = solver_tolerance(mesh, &e.a, &e.b, e.rotational);
    if e.tolerance > tol_s {
        return Err(diag(
            p("tolerance"),
            format!(
                "{:e} m is above the solver's matching tolerance {tol_s:e} m (1e-6 max(shift, V^(1/3))): the solver would refuse a pair that matches only within it",
                e.tolerance
            ),
        ));
    }
    let tol = if e.tolerance > 0.0 { e.tolerance } else { tol_s };
    let rotation = PeriodicRotation {
        origin: e.origin,
        axis: vec3::unit(e.axis),
        angle: e.angle_deg.to_radians(),
    };
    let offset = e.offset;
    let t: Box<dyn Fn(Vec3) -> Vec3> = if e.rotational {
        Box::new(move |x| rotation.apply_point(x))
    } else {
        Box::new(move |x| vec3::add(x, offset))
    };
    let m = mismatch(mesh, &e.a, &e.b, t.as_ref());
    if m.worst > tol {
        return Err(diag(
            &at,
            format!(
                "the faces of '{}' and '{}' do not match under the transform: worst mismatch {:e} m (tolerance {:e} m) at ({:e}, {:e}, {:e}), face {} of '{}'",
                e.a, e.b, m.worst, tol, m.place[0], m.place[1], m.place[2], m.index, m.patch
            ),
        ));
    }
    if let Some((i, k, j)) = m.injective {
        return Err(diag(
            &at,
            format!(
                "faces {i} and {k} of '{}' have the same nearest face {j} of '{}' under the transform",
                e.a, e.b
            ),
        ));
    }
    let made = if e.rotational {
        let angle = e.angle_deg.to_radians();
        mesh.set_periodic_rotation(&e.a, &e.b, e.origin, e.axis, angle)
    } else {
        mesh.set_periodic(&e.a, &e.b)
            .and_then(|()| mesh.set_periodic(&e.b, &e.a))
    };
    made.map_err(|x| diag(&at, x.to_string()))
}

/// The mesh with the case's pairs made (D4): `mesh` itself without the table; each entry in name order, refused at its
/// path when a patch is missing or already periodic, the face counts differ, the tolerance is above the solver's, or the
/// faces do not match.
pub fn apply(case: &Case, mut mesh: Mesh) -> Result<Mesh, Vec<Diagnostic>> {
    let names = names(case);
    if names.is_empty() {
        return Ok(mesh);
    }
    for n in &names {
        pair_one(&mut mesh, &read(case, n)).map_err(|d| vec![d])?;
    }
    Ok(mesh)
}
