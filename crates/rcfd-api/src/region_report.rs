//! Reports over a part of the volume (F-1605, ADR 1690) and the angular momentum of the gas (F-1499, ADR 1624 amendment 1):
//! the optional tables `[reports.<n>.region]` and `[reports.<n>.angular_momentum]`, evaluated by [`rcfd_post::region`].

use crate::case::{Case, Diagnostic};
use crate::cht::ChtModel;
use crate::opening::diag;
use crate::sim::{get_f, get_s, get_v};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::Result;
use rcfd_mesh::Mesh;
use rcfd_post::region::{Cells, Faces, Region};
use std::sync::{Arc, Mutex, PoisonError, Weak};

/// The report types that take a region of the volume.
pub const TYPES: [&str; 3] = ["volume_average", "mass_average", "angular_momentum"];

/// The report types that take the part of their patch in a region (F-1796, ADR 1852 D7).
pub const FACE_TYPES: [&str; 5] = ["area_average", "area_integral", "area_min", "area_max", "heat_flow"];

fn list(doc: &str) -> Schema {
    Schema::list(Schema::float(0.0)).doc(doc)
}

/// The optional table `reports.<n>.region`, absent from a case that does not write it.
pub fn region_schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Part of the volume that a volume_average, mass_average or angular_momentum report takes (F-1605, ADR 1690). Or part of the patch of an area_average, area_integral, area_min, area_max or heat_flow report (F-1796, ADR 1852). Absent = every cell, or the whole patch. A cell or a face on the edge of a box or a cylinder counts with the part of its volume or area inside; a face that lies in a side of the box is inside. A zone takes the faces of its cells. A box and a cylinder stand still when the mesh moves, a zone moves with its cells")
        .field(
            "shape",
            Schema::enumeration("unset", &["unset", "box", "cylinder", "zone"])
                .doc("Required: box (box_min, box_max), cylinder (start, end, radius) or zone (zone)"),
        )
        .field("box_min", list("shape = box: lower corner [x, y, z] [m]"))
        .field("box_max", list("shape = box: upper corner [x, y, z] [m]"))
        .field("start", list("shape = cylinder: one end of its axis [x, y, z] [m]"))
        .field("end", list("shape = cylinder: the other end of its axis [x, y, z] [m]"))
        .field(
            "radius",
            Schema::float(0.0).at_least(0.0).dim(Dimension::LENGTH).doc("shape = cylinder: radius [m]"),
        )
        .field("zone", Schema::string("").doc("shape = zone: name of a cell zone"))
}

/// The optional table `reports.<n>.angular_momentum`, absent from a case that does not write it.
pub fn angular_momentum_schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Axis of an angular_momentum report (F-1499, ADR 1624). axis and centre have no default: one that is not set is an error")
        .field("axis", list("The axis [x, y, z] the moment of momentum is taken about, any length above zero"))
        .field("centre", list("A point [x, y, z] [m] on the axis"))
        .field(
            "reference_speed",
            Schema::float(0.0).dim(Dimension::ANGULAR_VELOCITY).doc("Speed [rad/s]; its sign counts. Not zero: the report is the ratio to a body with the same mass distribution that turns at this speed, without a unit. 0 (default): the angular momentum [kg m^2/s]"),
        )
}

/// The numbers of the list at `path`, `None` unless they are three finite ones.
fn three(case: &Case, path: &str) -> Option<Vec3> {
    let v = case.get(path).ok()?;
    let v: Vec<f64> = v.as_array()?.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
    v.iter().all(|x| x.is_finite()).then_some(v)?.try_into().ok()
}

/// The checks that need no mesh (ADR 1624 D4, ADR 1690 D5).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let tree = case.tree.to_json();
    for n in case.tree.names("reports").unwrap_or_default() {
        let kind = get_s(case, &format!("reports.{n}.type"));
        let written = |t: &str| tree["reports"][n.as_str()].get(t).is_some();
        let unused = |t: &str, types: &str| {
            diag(
                format!("reports.{n}.{t}"),
                format!("report type '{kind}' does not use this table; it is for {types}"),
            )
        };
        if written("region") {
            if TYPES.contains(&kind.as_str()) || FACE_TYPES.contains(&kind.as_str()) {
                check_region(case, &format!("reports.{n}.region"), &mut out);
            } else {
                out.push(unused("region", &[&TYPES[..], &FACE_TYPES[..]].concat().join(", ")));
            }
        }
        if kind == "angular_momentum" {
            check_axis(case, &format!("reports.{n}.angular_momentum"), &mut out);
        } else if written("angular_momentum") {
            out.push(unused("angular_momentum", "angular_momentum"));
        }
        if matches!(kind.as_str(), "mass_average" | "angular_momentum") && crate::vof::enabled(case) {
            out.push(diag(
                format!("reports.{n}.type"),
                format!("report type '{kind}' is not available with multiphase.enabled (it assumes one density)"),
            ));
        }
    }
    out
}

fn check_axis(case: &Case, t: &str, out: &mut Vec<Diagnostic>) {
    for (k, what) in [("axis", "the axis"), ("centre", "a point on the axis")] {
        let at = format!("{t}.{k}");
        match three(case, &at) {
            None => out.push(diag(
                at,
                format!("report type 'angular_momentum' needs {what} as [x, y, z]; it has no default"),
            )),
            Some(v) if k == "axis" && vec3::norm(v) == 0.0 => {
                out.push(diag(at, "the axis has length zero; give its direction"))
            }
            _ => {}
        }
    }
    let at = format!("{t}.reference_speed");
    if !get_f(case, &at).is_finite() {
        out.push(diag(at, "the reference speed must be a finite number"));
    }
}

fn check_region(case: &Case, t: &str, out: &mut Vec<Diagnostic>) {
    let at = |k: &str| format!("{t}.{k}");
    let shape = get_s(case, &at("shape"));
    let used: &[&str] = match shape.as_str() {
        "box" => &["box_min", "box_max"],
        "cylinder" => &["start", "end", "radius"],
        "zone" => &["zone"],
        _ => {
            out.push(diag(
                at("shape"),
                "name the shape of the region: \"box\", \"cylinder\" or \"zone\"",
            ));
            return;
        }
    };
    let before = out.len();
    for k in ["box_min", "box_max", "start", "end", "radius", "zone"] {
        let point = !matches!(k, "radius" | "zone");
        if used.contains(&k) {
            let set = match k {
                "zone" => !get_s(case, &at(k)).is_empty(),
                "radius" => get_f(case, &at(k)).is_finite() && get_f(case, &at(k)) > 0.0,
                _ => three(case, &at(k)).is_some(),
            };
            if !set {
                let what = match k {
                    "zone" => "the name of a cell zone",
                    "radius" => "a radius above zero",
                    _ => "a point [x, y, z]",
                };
                out.push(diag(
                    at(k),
                    format!("a region with shape = \"{shape}\" needs {what}; it has no default"),
                ));
            }
        } else if case.get(&at(k)).is_ok_and(|v| match k {
            _ if point => v.as_array().is_some_and(|a| !a.is_empty()),
            "zone" => v.as_str().is_some_and(|s| !s.is_empty()),
            _ => v.as_f64() != Some(0.0),
        }) {
            out.push(diag(
                at(k),
                format!("a region with shape = \"{shape}\" does not use this key; remove it"),
            ));
        }
    }
    if out.len() > before {
        return;
    }
    let point = |k: &str| get_v(case, &at(k), [0.0; 3]);
    if shape == "box" {
        let (lo, hi) = (point("box_min"), point("box_max"));
        if !(0..3).all(|k| lo[k] < hi[k]) {
            out.push(diag(
                at("box_max"),
                format!("the upper corner {hi:?} must be above the lower corner {lo:?} in x, y and z"),
            ));
        }
    } else if shape == "cylinder" && point("start") == point("end") {
        out.push(diag(at("end"), "the two ends of the axis are the same point"));
    }
}

/// The region of the report `name`, if it has one.
fn region(case: &Case, name: &str) -> Option<Region> {
    let at = |k: &str| format!("reports.{name}.region.{k}");
    let point = |k: &str| get_v(case, &at(k), [0.0; 3]);
    match get_s(case, &at("shape")).as_str() {
        "box" => Some(Region::Box {
            min: point("box_min"),
            max: point("box_max"),
        }),
        "cylinder" => Some(Region::Cylinder {
            start: point("start"),
            end: point("end"),
            radius: get_f(case, &at("radius")),
        }),
        "zone" => Some(Region::Zone(get_s(case, &at("zone")))),
        _ => None,
    }
}

/// The checks that need the mesh (ADR 1624 D4, ADR 1690 D5).
pub(crate) fn check_mesh(case: &Case, mesh: &Mesh, cht: Option<&ChtModel>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in case.tree.names("reports").unwrap_or_default() {
        let kind = get_s(case, &format!("reports.{n}.type"));
        let part = Part::from_case(case, &n);
        if FACE_TYPES.contains(&kind.as_str()) && part.has_region() {
            let patch = get_s(case, &format!("reports.{n}.patch"));
            // a patch that the mesh lacks is reported at its own key
            if mesh.patch(&patch).is_some() {
                if let Err(e) = part.make_faces(mesh, &patch) {
                    out.push(diag(format!("reports.{n}.region"), e.to_string()));
                }
            }
        }
        if !TYPES.contains(&kind.as_str()) {
            continue;
        }
        let cells = match part.make_cells(mesh) {
            Ok(c) => c,
            Err(e) => {
                let key = match part.region {
                    Some(Region::Zone(_)) => "region.zone",
                    _ => "region",
                };
                out.push(diag(format!("reports.{n}.{key}"), e.to_string()));
                continue;
            }
        };
        if kind == "volume_average" {
            continue;
        }
        if cht.is_some_and(|m| cells.0.iter().any(|&(c, _)| m.label[c] > 0)) {
            out.push(diag(
                format!("reports.{n}.region"),
                format!("report type '{kind}' has cells of a solid in its sum; give a region of the fluid"),
            ));
        }
        if kind == "angular_momentum" {
            out.extend(off_axis(case, mesh, &format!("reports.{n}.angular_momentum")));
        }
    }
    out
}

/// A rotationally periodic mesh is one sector of a turn. Its sum stands for all of them only about the axis of the turn.
fn off_axis(case: &Case, mesh: &Mesh, t: &str) -> Option<Diagnostic> {
    let rot = mesh.patches().iter().find_map(|p| p.rotation)?;
    let axis = vec3::unit(get_v(case, &format!("{t}.axis"), [0.0, 0.0, 1.0]));
    let turn = vec3::unit(rot.axis);
    let size = mesh
        .points()
        .iter()
        .map(|&x| vec3::norm(vec3::sub(x, rot.origin)))
        .fold(0.0, f64::max);
    let r = vec3::sub(get_v(case, &format!("{t}.centre"), [0.0; 3]), rot.origin);
    let (key, what) = if vec3::norm(vec3::cross(axis, turn)) > 1e-9 {
        ("axis", "the axis is not parallel to")
    } else if vec3::norm(vec3::cross(r, turn)) > 1e-9 * size {
        ("centre", "the centre is not on")
    } else {
        return None;
    };
    Some(diag(
        format!("{t}.{key}"),
        format!(
            "{what} the axis {turn:?} through {:?} of the rotationally periodic mesh: the sectors that the mesh leaves out would add \
             another sum, so the report needs the full mesh",
            rot.origin
        ),
    ))
}

/// What a report sums over, and the axis of an `angular_momentum` report.
#[derive(Debug, Clone)]
pub struct Part {
    region: Option<Region>,
    axis: Vec3,
    centre: Vec3,
    speed: f64,
    /// The cells or faces of the last evaluation and the mesh they were made on (ADR 1690 amendment 1). Copies of the report share it.
    kept: Arc<Mutex<Kept>>,
}

/// A run never changes its mesh in place: a step of a moving mesh, a refinement and a restart put a new one there. The weak
/// reference holds the address of the old one, so another address means another mesh.
type On<T> = Option<(Weak<Mesh>, Arc<T>)>;

#[derive(Debug, Default)]
struct Kept {
    cells: On<Cells>,
    faces: On<Faces>,
}

/// What `kept` holds for `mesh`, else what `make` gives, which is then held.
fn keep<T>(kept: &mut On<T>, mesh: &Arc<Mesh>, make: impl FnOnce() -> Result<T>) -> Result<Arc<T>> {
    if let Some((at, v)) = kept {
        if Weak::as_ptr(at) == Arc::as_ptr(mesh) {
            return Ok(v.clone());
        }
    }
    let v = Arc::new(make()?);
    *kept = Some((Arc::downgrade(mesh), v.clone()));
    Ok(v)
}

impl Part {
    /// The tables of the report `name`.
    pub fn from_case(case: &Case, name: &str) -> Part {
        let at = |k: &str| format!("reports.{name}.angular_momentum.{k}");
        Part {
            region: region(case, name),
            axis: get_v(case, &at("axis"), [0.0; 3]),
            centre: get_v(case, &at("centre"), [0.0; 3]),
            speed: get_f(case, &at("reference_speed")),
            kept: Arc::default(),
        }
    }

    /// Whether the report has a region.
    pub(crate) fn has_region(&self) -> bool {
        self.region.is_some()
    }

    /// Whether an `angular_momentum` report is a ratio, without a unit.
    pub(crate) fn is_ratio(&self) -> bool {
        self.speed != 0.0
    }

    fn make_cells(&self, mesh: &Mesh) -> Result<Cells> {
        match &self.region {
            Some(r) => r.cells(mesh),
            None => Ok(Cells::all(mesh)),
        }
    }

    /// The cells of the report on `mesh`, each with the volume it counts with; made again when `mesh` is another one than last time.
    pub(crate) fn cells(&self, mesh: &Arc<Mesh>) -> Result<Arc<Cells>> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        keep(&mut kept.cells, mesh, || self.make_cells(mesh))
    }

    fn make_faces(&self, mesh: &Mesh, patch: &str) -> Result<Faces> {
        match &self.region {
            Some(r) => r.faces(mesh, patch),
            None => Faces::all(mesh, patch),
        }
    }

    /// The faces of the report on `patch`, each with the area it counts with, kept as [`Part::cells`] are. A report has one patch.
    pub(crate) fn faces(&self, mesh: &Arc<Mesh>, patch: &str) -> Result<Arc<Faces>> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        keep(&mut kept.faces, mesh, || self.make_faces(mesh, patch))
    }

    /// The angular momentum of the cell fields `rho` and `u`, or its ratio to the reference speed.
    pub(crate) fn angular_momentum(&self, mesh: &Arc<Mesh>, rho: &[f64], u: &[Vec3]) -> Result<f64> {
        let sum = self
            .cells(mesh)?
            .angular_momentum(mesh, rho, u, self.centre, self.axis)?;
        if self.is_ratio() {
            sum.ratio(self.speed)
        } else {
            Ok(sum.momentum)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_mesh::gen::{box_mesh, Grading};
    use rcfd_mesh::motion::moved_mesh;

    /// A8 of ADR 1690 amendment 1.
    #[test]
    fn a8_the_cells_are_kept_until_the_mesh_is_another_one() {
        let first = Arc::new(box_mesh([4; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap());
        let points = first.points().iter().map(|&x| vec3::add(x, [0.1, 0.0, 0.0])).collect();
        let moved = Arc::new(moved_mesh(&first, points).unwrap());
        let part = Part {
            region: Some(Region::Box {
                min: [0.3; 3],
                max: [0.9; 3],
            }),
            axis: [0.0; 3],
            centre: [0.0; 3],
            speed: 0.0,
            kept: Arc::default(),
        };
        let one = part.cells(&first).unwrap();
        assert!(Arc::ptr_eq(&one, &part.cells(&first).unwrap()), "kept");
        assert!(
            Arc::ptr_eq(&one, &part.clone().cells(&first).unwrap()),
            "shared by a copy"
        );
        let two = part.cells(&moved).unwrap();
        assert_eq!(*two, part.make_cells(&moved).unwrap());
        assert_ne!(*one, *two);
        let back = part.cells(&first).unwrap();
        assert!(!Arc::ptr_eq(&one, &back));
        assert_eq!(*one, *back);
    }
}
