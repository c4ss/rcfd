//! F-1096 (ADR 1029): the axial fan passage as the family `axial_fan_sector` of `build_mesh`.
//!
//! The parameters are the keys of the case section `mesh.fan` (`rcfd_api::fan_case::schema`, D1). The build is today's
//! generator reached unchanged: a case naming `mesh.generator = "axial_fan_sector"` with the parameters as its `mesh.fan`
//! table, built by `rcfd_api::sim::build_mesh`, which calls `rcfd_api::fan_case::build` (the station checks and both
//! topologies, D2). Refusals carry the case reader's and the generator's own messages, located at `/params/<key>` or, for
//! a station, `/params/<key>/<index>` (D3). The native file records the blade count, the sector angle and the rotor zone
//! as the section `provided/fan_sector` (D4); the file, the journal line and the reply are those of the flow families.

use super::{Built, Refusal, RCFD_VERSION};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_io::native_mesh::{self, NativeMesh, Provided};
use serde_json::{json, Map, Value};

/// The family's name: the generator's.
pub(super) const NAME: &str = "axial_fan_sector";

/// The section of the native file that records the fan's provided structures (D4).
pub(super) const SECTION: &str = "provided/fan_sector";

/// The family's parameters: every key of `mesh.fan` (sorted).
pub(super) const PARAMS: [&str; 56] = [
    "axial_extent",
    "c_grid_construction",
    "c_grid_grading",
    "camber_pos",
    "family",
    "first_cell_height",
    "front_gap",
    "growth",
    "hub_camber",
    "hub_chord",
    "hub_lean",
    "hub_stagger",
    "hub_sweep",
    "hub_thickness",
    "include_blade",
    "n_bl",
    "n_blades",
    "n_chord",
    "n_core",
    "n_down",
    "n_gap",
    "n_mid",
    "n_nose",
    "n_rear",
    "n_shaft",
    "n_side",
    "n_span",
    "n_up",
    "nu",
    "r_hub",
    "r_tip",
    "rear_radius",
    "rear_z",
    "ref_speed",
    "shaft_radius",
    "span_grading",
    "station_camber",
    "station_camber_pos",
    "station_chord",
    "station_lean",
    "station_radius",
    "station_stagger",
    "station_sweep",
    "station_thickness",
    "tip_camber",
    "tip_chord",
    "tip_clearance",
    "tip_lean",
    "tip_stagger",
    "tip_sweep",
    "tip_thickness",
    "topology",
    "trunc_le",
    "trunc_te",
    "y_plus",
    "z_le_root",
];

/// Whether `name` is this family.
pub(super) fn is_family(name: &str) -> bool {
    name == NAME
}

/// The family's name, for the list of valid names.
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(NAME)
}

/// The legacy case `{"mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan}}`.
fn legacy(fan: &Map<String, Value>) -> Result<Case, Vec<Diagnostic>> {
    Case::from_json(&json!({"mesh": {"source": "generator", "generator": NAME, "fan": Value::Object(fan.clone())}}))
}

/// The cells of the passage before it is built (F-1365, ADR 1448 D1); None for parameters the case reader refuses.
pub(super) fn cells(params: &Map<String, Value>) -> Option<u64> {
    legacy(params)
        .ok()
        .and_then(|case| rcfd_api::mesh_preview::mesh_cells(&case))
}

/// A case path located in the call's arguments: `mesh.fan.<k>` at `/params/<k>`, `mesh.fan.<k>[i]` at `/params/<k>/<i>`,
/// anything else at `/params`.
fn pointer(path: &str) -> String {
    let Some(rest) = path.strip_prefix("mesh.fan.") else {
        return "/params".into();
    };
    if PARAMS.contains(&rest) {
        return format!("/params/{rest}");
    }
    if let Some((k, i)) = rest.strip_suffix(']').and_then(|r| r.split_once('[')) {
        if PARAMS.contains(&k) && i.parse::<usize>().is_ok() {
            return format!("/params/{k}/{i}");
        }
    }
    "/params".into()
}

fn located(d: Vec<Diagnostic>) -> Vec<Refusal> {
    d.into_iter().map(|d| (pointer(&d.path), d.message)).collect()
}

/// D2 and D3: check the parameters and build the mesh by the generator: (the legacy case, the mesh).
fn generate(params: &Map<String, Value>) -> Result<(Case, rcfd_mesh::Mesh), Vec<Refusal>> {
    let valid = PARAMS.join(", ");
    let mut out = Vec::new();
    for (k, v) in params {
        if !PARAMS.contains(&k.as_str()) {
            let mut m = format!("unknown parameter '{k}' of family {NAME}; valid: {valid}");
            let mut one = Map::new();
            one.insert(k.clone(), v.clone());
            if let Err(d) = legacy(&one) {
                let at = format!("mesh.fan.{k}");
                for said in d.into_iter().filter(|d| d.path == at) {
                    m.push_str(&format!("; today's generator says: {}", said.message));
                }
            }
            out.push((format!("/params/{k}"), m));
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    let case = legacy(params).map_err(located)?;
    let mesh = rcfd_api::sim::build_mesh(&case).map_err(located)?;
    Ok((case, mesh))
}

/// D4: the native file of a fan build: the mesh, the section of its provided structures (the blade count, the sector
/// angle `2 pi / N` of `rcfd_mesh::fan::AxialFan::sector_angle` as its bits, the seam pair and the rotor zone) and the
/// recipe.
fn fan_bytes(case: &Case, mesh: &rcfd_mesh::Mesh, recipe: &Value) -> Result<Vec<u8>, Vec<Refusal>> {
    let fan = rcfd_api::fan_case::fan_of(case);
    let record = json!({
        "n_blades": fan.n_blades,
        "sector_angle": fan.sector_angle().to_bits(),
        "seam_pair": ["seam_lo", "seam_hi"],
        "rotor_zone": "rotor",
    });
    let mut nm = NativeMesh {
        mesh: Some(mesh.clone()),
        provided: Provided::default(),
        recipe: Some(recipe.clone()),
        ..NativeMesh::default()
    };
    nm.other.insert(SECTION.into(), record.to_string().into_bytes());
    native_mesh::to_bytes(&nm).map_err(|e| vec![(String::new(), format!("the native mesh file: {e}"))])
}

/// D2 to D4: build the mesh, materialise the parameters, make the recipe and the native file's bytes.
pub(super) fn build(params: &Map<String, Value>) -> Result<Built, Vec<Refusal>> {
    let (case, mesh) = generate(params)?;
    let mut materialised = Map::new();
    for p in PARAMS {
        let v = case.get(&format!("mesh.fan.{p}")).unwrap_or(Value::Null);
        materialised.insert(p.to_string(), json!({"value": v, "default": !params.contains_key(p)}));
    }
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": NAME,
            "params": Value::Object(materialised.clone()),
            "rcfd_version": RCFD_VERSION,
        }],
    });
    let bytes = fan_bytes(&case, &mesh, &recipe)?;
    Ok(Built {
        mesh,
        params: materialised,
        recipe,
        bytes,
    })
}

/// The reply's `provided.fan_sector`: the section of the file's bytes with the sector angle also in radians; `None` when
/// the bytes hold no such section.
pub(super) fn provided(bytes: &[u8]) -> Option<Value> {
    let nm = native_mesh::from_bytes(bytes, "build_mesh").ok()?;
    let mut v: Value = serde_json::from_slice(nm.other.get(SECTION)?).ok()?;
    let rad = v["sector_angle"].as_u64().map(f64::from_bits)?;
    v["sector_angle_bits"] = v["sector_angle"].take();
    v["sector_angle"] = json!(rad);
    Some(v)
}

/// D5: the bytes a recorded fan recipe rebuilds (with the recorded recipe); `None` when the family is not this one.
pub(super) fn rebuilt(fam: &str, values: &Map<String, Value>, recipe: &Value) -> Result<Option<Vec<u8>>, Vec<Refusal>> {
    if !is_family(fam) {
        return Ok(None);
    }
    let (case, mesh) = generate(values)?;
    fan_bytes(&case, &mesh, recipe).map(Some)
}
