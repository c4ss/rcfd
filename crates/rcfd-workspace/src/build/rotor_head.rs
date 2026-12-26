//! F-1082 (ADR 1489): the bladed rotor head as the family `bladed_rotor_head` of `build_mesh`.
//!
//! The parameters are the fields of [`HeadSpec`]; no case key or generator holds them. The file has the two blocks of the
//! head unjoined and unpaired, so a case declares its pairs as for an imported mesh, and beside it the sidecar of
//! `import_mesh` (F-1024, ADR 0990) with the unit and the region inventory.

use super::{native_bytes, Built, Refusal, RCFD_VERSION};
use crate::import_report::SIDECAR_SUFFIX;
use crate::inventory::{inventory, Frame, Tags};
use crate::{err, RpcError, INTERNAL};
use rcfd_mesh::fan::FanError;
use rcfd_mesh::fan_mesh::quality_summary;
use rcfd_mesh::rotor_head::{self, HeadSpec};
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

const NAME: &str = "bladed_rotor_head";
/// The name of the interface pair and of its rotor zone in the reply's case entries.
const ROTOR: &str = "rotor";

pub(super) fn is_family(name: &str) -> bool {
    name == NAME
}

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(NAME)
}

/// A parameter's place in the specification.
enum Slot<'a> {
    Count(&'a mut usize),
    Length(&'a mut f64),
    /// A number, or a list with one value per station.
    Table(&'a mut Vec<f64>),
    Flag(&'a mut bool),
}

impl Slot<'_> {
    fn value(&self) -> Value {
        match self {
            Slot::Count(n) => json!(n),
            Slot::Length(x) => json!(x),
            Slot::Table(v) if v.len() == 1 => json!(v[0]),
            Slot::Table(v) => json!(v),
            Slot::Flag(b) => json!(b),
        }
    }

    /// Set from a JSON value, or say what it must be.
    fn set(&mut self, v: &Value) -> Result<(), &'static str> {
        match self {
            Slot::Count(n) => {
                **n = v
                    .as_u64()
                    .and_then(|x| x.try_into().ok())
                    .ok_or("a whole number, 0 or more")?
            }
            Slot::Length(x) => **x = v.as_f64().ok_or("a number")?,
            Slot::Flag(b) => **b = v.as_bool().ok_or("true or false")?,
            Slot::Table(t) => {
                **t = match v {
                    Value::Array(a) => a.iter().map(Value::as_f64).collect::<Option<_>>(),
                    v => v.as_f64().map(|x| vec![x]),
                }
                .ok_or("a number or a list of numbers")?
            }
        }
        Ok(())
    }
}

/// Every parameter with its place in `s`, by name.
fn slots(s: &mut HeadSpec) -> BTreeMap<&'static str, Slot<'_>> {
    BTreeMap::from([
        ("n_blades", Slot::Count(&mut s.n_blades)),
        ("r_hub", Slot::Length(&mut s.r_hub)),
        ("r_tip", Slot::Length(&mut s.r_tip)),
        ("r_interface", Slot::Length(&mut s.r_interface)),
        ("r_outer", Slot::Length(&mut s.r_outer)),
        ("axial_extent", Slot::Length(&mut s.axial_extent)),
        ("z_blade", Slot::Length(&mut s.z_blade)),
        ("station_radius", Slot::Table(&mut s.station_radius)),
        ("chord", Slot::Table(&mut s.chord)),
        ("twist", Slot::Table(&mut s.twist)),
        ("thickness", Slot::Table(&mut s.thickness)),
        ("passage", Slot::Flag(&mut s.passage)),
        ("n_up", Slot::Count(&mut s.n_up)),
        ("n_chord", Slot::Count(&mut s.n_chord)),
        ("n_down", Slot::Count(&mut s.n_down)),
        ("n_side", Slot::Count(&mut s.n_side)),
        ("n_mid", Slot::Count(&mut s.n_mid)),
        ("n_span", Slot::Count(&mut s.n_span)),
        ("n_gap", Slot::Count(&mut s.n_gap)),
        ("n_outer", Slot::Count(&mut s.n_outer)),
        ("n_theta_outer", Slot::Count(&mut s.n_theta_outer)),
        ("n_bl", Slot::Count(&mut s.n_bl)),
        ("growth", Slot::Length(&mut s.growth)),
        ("first_cell_height", Slot::Length(&mut s.first_cell_height)),
    ])
}

/// The specification of a call's parameters over the defaults, or every parameter `family` does not know or that is of
/// another type.
pub(super) fn spec_of(family: &str, params: &Map<String, Value>) -> Result<HeadSpec, Vec<Refusal>> {
    let mut spec = HeadSpec::default();
    let mut slots = slots(&mut spec);
    let valid = slots.keys().copied().collect::<Vec<_>>().join(", ");
    let mut out = Vec::new();
    for (k, v) in params {
        let problem = match slots.get_mut(k.as_str()) {
            None => format!("unknown parameter '{k}' of family {family}; valid: {valid}"),
            Some(slot) => match slot.set(v) {
                Ok(()) => continue,
                Err(want) => format!("{k} is {want}, not {v}"),
            },
        };
        out.push((format!("/params/{k}"), problem));
    }
    drop(slots);
    if out.is_empty() {
        Ok(spec)
    } else {
        Err(out)
    }
}

/// The cells of the head before it is built (F-1365); none for parameters that do not read.
pub(super) fn cells(params: &Map<String, Value>) -> Option<u64> {
    spec_of(NAME, params).ok().map(|s| s.cells())
}

/// The mesher's problems at their places in the call's arguments.
pub(super) fn located(problems: Vec<FanError>) -> Vec<Refusal> {
    problems
        .into_iter()
        .map(|e| match e.path.is_empty() {
            true => ("/params".to_string(), e.message),
            false => (format!("/params/{}", e.path), e.message),
        })
        .collect()
}

/// Every parameter with its value in `spec` and whether the call left it out, as the recipe records them.
pub(super) fn materialised(spec: &mut HeadSpec, params: &Map<String, Value>) -> Map<String, Value> {
    slots(spec)
        .iter()
        .map(|(k, s)| {
            (
                k.to_string(),
                json!({"value": s.value(), "default": !params.contains_key(*k)}),
            )
        })
        .collect()
}

/// The recipe of a build of `family` with the recorded `values`.
pub(super) fn recipe_of(family: &str, values: &Map<String, Value>) -> Value {
    json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": family,
            "params": Value::Object(values.clone()),
            "rcfd_version": RCFD_VERSION,
        }],
    })
}

/// The mesh of `params`, the specification and its cell counts.
fn generate(params: &Map<String, Value>) -> Result<(HeadSpec, rcfd_mesh::Mesh, BTreeMap<String, u64>), Vec<Refusal>> {
    let mut spec = spec_of(NAME, params)?;
    let (mesh, _) = rotor_head::build(&spec).map_err(located)?;
    let counts = slots(&mut spec)
        .iter()
        .filter_map(|(k, s)| match s {
            Slot::Count(n) => Some((k.to_string(), **n as u64)),
            _ => None,
        })
        .collect();
    Ok((spec, mesh, counts))
}

pub(super) fn build(params: &Map<String, Value>) -> Result<Built, Vec<Refusal>> {
    let (mut spec, mesh, counts) = generate(params)?;
    let materialised = materialised(&mut spec, params);
    let recipe = recipe_of(NAME, &materialised);
    let bytes = native_bytes(&mesh, counts, &recipe)?;
    Ok(Built {
        mesh,
        params: materialised,
        recipe,
        bytes,
    })
}

/// The bytes a recorded recipe rebuilds; `None` when the family is not this one.
pub(super) fn rebuilt(fam: &str, values: &Map<String, Value>, recipe: &Value) -> Result<Option<Vec<u8>>, Vec<Refusal>> {
    if !is_family(fam) {
        return Ok(None);
    }
    let (_, mesh, counts) = generate(values)?;
    native_bytes(&mesh, counts, recipe).map(Some)
}

/// The sidecar of the mesh file `mesh_rel` in the form of `import_mesh` (ADR 0990 D5): its path and its text.
pub(super) fn sidecar(built: &Built, mesh_rel: &str) -> Result<(String, String), RpcError> {
    let frame = Frame::new([0.0, 0.0, 1.0], [0.0; 3]).ok_or_else(|| err(INTERNAL, "build_mesh: no axis"))?;
    let (mut inv, regions) = inventory(&built.mesh, &frame, &Tags::default());
    inv["axis"] = json!(frame.axis);
    inv["origin"] = json!(frame.origin);
    inv["regions_total"] = json!(regions.len());
    inv["regions"] = json!(regions);
    let doc = json!({
        "form": 1, "mesh": mesh_rel, "length_unit": "m", "source": null, "source_hash": null, "format": "rcfdmesh",
        "files": [{"path": mesh_rel, "bytes": built.bytes.len(), "hash": hash_bytes(&built.bytes)}],
        "inventory": inv, "warnings": [], "notes": [],
    });
    let text = serde_json::to_string_pretty(&doc).map_err(|e| err(INTERNAL, e.to_string()))?;
    Ok((format!("{mesh_rel}{SIDECAR_SUFFIX}"), format!("{text}\n")))
}

/// The reply's fields of this family: the sidecar, the mesh quality, and the entries with which a case joins the blocks
/// and pairs a passage's seams, as `edit_case` sets them.
pub(super) fn add_to_reply(v: &mut Value, built: &Built, sidecar_rel: &str) {
    let q = quality_summary(&built.mesh);
    v["sidecar"] = json!(sidecar_rel);
    v["length_unit"] = json!("m");
    v["quality"] = json!({
        "max_non_orthogonality": q.max_non_orthogonality,
        "mean_non_orthogonality": q.mean_non_orthogonality,
        "max_skewness": q.max_skewness,
        "max_aspect_ratio": q.max_aspect_ratio,
        "min_volume": q.min_volume,
    });
    let (origin, axis) = ([0.0; 3], [0.0, 0.0, 1.0]);
    v["case_entries"] = json!({"mesh.interfaces": {ROTOR: {
        "rotor_zone": ROTOR, "rotor_patch": "rotor_side", "stator_patch": "stator_side", "origin": origin, "axis": axis,
    }}});
    let of = |k: &str| &built.params[k]["value"];
    if let (Some(true), Some(n)) = (of("passage").as_bool(), of("n_blades").as_u64()) {
        v["case_entries"]["mesh.periodic_pairs"] = json!({"seam": {
            "a": "theta_min", "b": "theta_max", "type": "rotational", "origin": origin, "axis": axis,
            "angle": rotor_head::passage_angle(n as usize),
        }});
    }
}
