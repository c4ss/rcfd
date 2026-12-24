//! The catalogue of every feature of the registry (ADR 1055, F-1114), read by the MCP tool `list_features` (F-1026,
//! ADR 0989).
//!
//! Built from the feature registry of F-1108 ([`crate::features`], read, never changed), the flow schema
//! ([`crate::schema::case_schema`]) and the solid schemas ([`crate::solid_case::schema`], `intermediate_schema`,
//! `nonlinear_schema`), and one table, [`MESH_NEEDS`]: the mesh needs that the registry does not hold yet (ADR 0989 D3,
//! question 2). An entry gives the feature's case path, switch, attachments with their region kinds, mesh needs, valid
//! variants (the enumerations of its switch and settings tables, ADR 0989 D5), validation status with its roadmap items,
//! and the switch's default and the registry's conflicts (ADR 1055 D2, D3).
//! Nothing is read from or written to a project or a case.

use crate::features::{FeatureRegistry, Off, BUILTIN_REGISTRY};
use rcfd_core::settings::{Kind, Schema};
use serde_json::{json, Value};

/// One mesh need of a feature that the registry does not hold (ADR 0989 D3).
#[derive(Debug, Clone, Copy)]
pub struct MeshNeed {
    /// The registry feature.
    pub feature: &'static str,
    /// What the mesh must provide.
    pub need: &'static str,
    /// The mesh property the check measures, if it is one.
    pub property: Option<&'static str>,
    /// Its limit, if it has one.
    pub limit: Option<f64>,
    /// The function that checks it today (`<file under crates/rcfd-api/src>::<fn>`).
    pub checked_by: &'static str,
}

/// The one table of mesh needs (ADR 0989 D3).
pub const MESH_NEEDS: &[MeshNeed] = &[
    MeshNeed {
        feature: "mrf",
        need: "a cell zone whose boundary is a surface of revolution about the rotation axis",
        property: Some("mrf_non_axisymmetry"),
        limit: Some(1e-6),
        checked_by: "sources.rs::from_case",
    },
    MeshNeed {
        feature: "dynamic_mesh",
        need: "the patches that dynamic_mesh.moving_patches, follow_patches, fixed_patches and rest_patches \
               name",
        property: Some("patches"),
        limit: None,
        checked_by: "dynmesh.rs::from_case",
    },
    MeshNeed {
        feature: "six_dof",
        need: "the patches of the body: dynamic_mesh.moving_patches, and dynamic_mesh.six_dof.force_patches \
               where given",
        property: Some("patches"),
        limit: None,
        checked_by: "dynmesh.rs::from_case",
    },
    MeshNeed {
        feature: "mesh_smoothing",
        need: "at least one moving patch; the patches of dynamic_mesh.fixed_patches stay and every other patch \
               slides in its plane",
        property: Some("patches"),
        limit: None,
        checked_by: "dynmesh.rs::from_case",
    },
    MeshNeed {
        feature: "layering",
        need: "a layer stack along x whose last plane, the patch xmax, is the piston: the generator box_3d \
               with at least 2 layers (mesh.nx >= 2), or a mesh file that build_mesh wrote for the family \
               box_3d, which records its layer stack; with piso or pimple the extruded stack \
               (mesh.box_3d.section, or section of the build, rectangles or triangles)",
        property: Some("layer_stack"),
        limit: None,
        checked_by: "dynmesh.rs::check_layering",
    },
    MeshNeed {
        feature: "remeshing",
        need: "the box of the generator box_3d, whose side xmax is the piston; the tetrahedral mesh is built \
               by the feature",
        property: None,
        limit: None,
        checked_by: "dynmesh.rs::check_remeshing",
    },
    MeshNeed {
        feature: "sliding",
        need: "an interface pair: the rotor and stator blocks of the generator \
               annulus_3d_cylindrical_interface or annulus_3d_sector_cylindrical_interface, or the slider and \
               stator halves of the generator box_2d with periodic_x = true (the planar pair, \
               [mesh.sliding.planar]), or, for a mesh file or recipe, the one pair of mesh.interfaces that \
               mesh.sliding.interface names",
        property: Some("interface_blocks"),
        limit: None,
        checked_by: "sim/sliding.rs::check",
    },
    MeshNeed {
        feature: "mixing_plane",
        need: "two patches: mixing_plane.upstream_patch and mixing_plane.downstream_patch, different from each \
               other",
        property: Some("patches"),
        limit: None,
        checked_by: "mixing_run.rs::check",
    },
    MeshNeed {
        feature: "periodic_pairs",
        need: "a mesh file or recipe with two patches a and b per pair, one the image of the other; they \
               become a cyclic pair",
        property: Some("patches"),
        limit: None,
        checked_by: "periodic_pairs.rs::check",
    },
    MeshNeed {
        feature: "interface_pairs",
        need: "a mesh file or recipe with two disconnected blocks: the cell zone rotor_zone with its patch \
               rotor_patch, and the other cells with stator_patch",
        property: Some("interface_blocks"),
        limit: None,
        checked_by: "mesh_interfaces.rs::check",
    },
    MeshNeed {
        feature: "adaptation",
        need: "a base lattice: the uniform box of the generator cavity_2d, box_2d or box_3d, or a mesh file that \
               build_mesh wrote for one of them and that records its lattice",
        property: Some("lattice"),
        limit: None,
        checked_by: "sim/adapt.rs::check",
    },
    MeshNeed {
        feature: "cosim",
        need: "the moving wall patch that cosim.patch names, and the patches of cosim.fixed_patches",
        property: Some("patches"),
        limit: None,
        checked_by: "cosim_case.rs::check",
    },
    MeshNeed {
        feature: "overset",
        need: "a background mesh of the generator box_2d, not periodic, that holds the component of [mesh.overset] at \
               every step; the component is the O-grid about a circular cylinder that the table generates (patches \
               c_cylinder, c_farfield, c_frontAndBack) (a mesh file is refused today)",
        property: None,
        limit: None,
        checked_by: "sim/overset.rs::check",
    },
    MeshNeed {
        feature: "periodic_x",
        need: "a box_2d mesh: its patches xmin and xmax become a cyclic pair",
        property: None,
        limit: None,
        checked_by: "sim.rs::check_mesh_options",
    },
    MeshNeed {
        feature: "periodic_y",
        need: "a box_2d mesh: its patches ymin and ymax become a cyclic pair",
        property: None,
        limit: None,
        checked_by: "sim.rs::check_mesh_options",
    },
    MeshNeed {
        feature: "periodic_z",
        need: "a pipe_sweep mesh: its patches zmin and zmax become a cyclic pair",
        property: None,
        limit: None,
        checked_by: "sim.rs::check_mesh_options",
    },
    MeshNeed {
        feature: "boundary_conditions",
        need: "an entry boundaries.<patch> for every mesh patch of kind generic, wall, inlet, outlet or symmetry; \
               patches of kind empty and cyclic take none",
        property: None,
        limit: None,
        checked_by: "sim.rs::from_geometry",
    },
];

/// The patch kinds that need an entry `boundaries.<patch>` (`sim.rs::from_geometry`).
pub const PATCH_KINDS_NEED_ENTRY: &[&str] = &["generic", "wall", "inlet", "outlet", "symmetry"];

/// The patch kinds that take no entry (`sim.rs::from_geometry`).
pub const PATCH_KINDS_NO_ENTRY: &[&str] = &["empty", "cyclic"];

/// The most entries of one page.
pub const MAX_LIMIT: usize = 100;

/// A page's text stays under this many bytes (the budget of every project tool, `rcfd_workspace::TEXT_BUDGET`).
pub const PAGE_BUDGET: usize = 36_000;

/// The schemas of a case kind.
pub(crate) fn roots(case: &str) -> Vec<Schema> {
    match case {
        "flow" => vec![crate::schema::case_schema()],
        "solid" => vec![
            crate::solid_case::schema(),
            crate::solid_case::intermediate_schema(),
            crate::solid_case::nonlinear_schema(),
        ],
        _ => Vec::new(),
    }
}

fn field<'a>(s: &'a Schema, name: &str) -> Option<&'a Schema> {
    match &s.kind {
        Kind::Object(fields) => fields.iter().find(|f| f.name == name).map(|f| &f.schema),
        _ => None,
    }
}

/// The schema node at a dotted path; `{name}` (or any segment) steps into a named collection.
pub(crate) fn node<'a>(roots: &'a [Schema], path: &str) -> Option<&'a Schema> {
    let segs: Vec<&str> = path.split('.').collect();
    let root = roots.iter().find(|r| field(r, segs[0]).is_some())?;
    let mut s = root;
    for seg in segs {
        s = match &s.kind {
            Kind::Named(item) => item,
            Kind::Object(_) => field(s, seg)?,
            _ => return None,
        };
    }
    Some(s)
}

pub(crate) fn allowed(s: &Schema) -> Option<&Vec<String>> {
    match &s.kind {
        Kind::Enum { allowed, .. } => Some(allowed),
        _ => None,
    }
}

/// The variants of a feature (ADR 0989 D5).
fn variants(roots: &[Schema], f: &crate::features::Feature) -> Vec<Value> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut push = |p: String, v: &Vec<String>| {
        if !out.iter().any(|(q, _)| *q == p) {
            out.push((p, v.clone()));
        }
    };
    let sw = &f.switch;
    if matches!(sw.off, Off::Value(_)) {
        if let Some(v) = node(roots, &sw.path).and_then(allowed) {
            push(sw.path.clone(), v);
        }
    }
    if let Some((key, _)) = &sw.variant {
        let p = format!("{}.{{name}}.{key}", sw.path);
        if let Some(v) = node(roots, &p).and_then(allowed) {
            push(p, v);
        }
    }
    for t in &f.settings {
        let Some(n) = node(roots, t) else { continue };
        let (base, item) = match &n.kind {
            Kind::Named(item) => (format!("{t}.{{name}}"), &**item),
            Kind::Object(_) => (t.clone(), n),
            _ => continue,
        };
        if let Kind::Object(fields) = &item.kind {
            for fl in fields {
                if let Some(v) = allowed(&fl.schema) {
                    push(format!("{base}.{}", fl.name), v);
                }
            }
        }
    }
    out.into_iter()
        .map(|(path, values)| json!({"path": path, "values": values}))
        .collect()
}

fn off_value(off: &Off) -> Value {
    match off {
        Off::Absent => json!("absent"),
        Off::Empty => json!("empty"),
        Off::Value(v) => v.clone(),
    }
}

/// The default of a feature's switch (ADR 1055 D2): the schema's default of the switch key for a switch off at a value,
/// `"absent"` or `"empty"` otherwise.
fn default_of(roots: &[Schema], sw: &crate::features::Switch) -> Value {
    match &sw.off {
        Off::Value(_) => node(roots, &sw.path).map_or(Value::Null, Schema::default_value),
        off => off_value(off),
    }
}

/// Every entry of the catalogue, one per registry feature, in registry order (ADR 0989 D4, ADR 1055 D1 to D4).
pub fn catalogue() -> Vec<Value> {
    let reg = FeatureRegistry::builtin();
    let flow = roots("flow");
    let solid = roots("solid");
    let none: Vec<Schema> = Vec::new();
    let mut out = Vec::new();
    for f in &reg.features {
        let roots = match f.case.as_str() {
            "flow" => &flow,
            "solid" => &solid,
            _ => &none,
        };
        let needs: Vec<&MeshNeed> = MESH_NEEDS.iter().filter(|m| m.feature == f.name).collect();
        let sw = &f.switch;
        let case_path = if sw.off == Off::Empty {
            format!("{}.{{name}}", sw.path)
        } else {
            sw.path.clone()
        };
        let mut e = json!({
            "name": f.name,
            "case": f.case,
            "case_path": case_path,
            "switch": {
                "path": sw.path,
                "off": off_value(&sw.off),
                "on": sw.on.clone().unwrap_or(Value::Null),
                "variant": sw.variant.as_ref().map_or(Value::Null, |(k, v)| json!({"key": k, "value": v})),
            },
            "attachments": f.attachments.iter()
                .map(|a| json!({"path": a.path, "region_kinds": a.kinds}))
                .collect::<Vec<_>>(),
            "mesh_needs": needs.iter()
                .map(|m| json!({"need": m.need, "property": m.property, "limit": m.limit, "checked_by": m.checked_by}))
                .collect::<Vec<_>>(),
            "variants": variants(roots, f),
            "validation": {"status": f.status, "items": f.items},
        });
        if f.name == "boundary_conditions" {
            e["patch_kinds"] = json!({"needs_entry": PATCH_KINDS_NEED_ENTRY, "no_entry": PATCH_KINDS_NO_ENTRY});
        }
        e["default"] = default_of(roots, sw);
        e["conflicts"] = f
            .conflicts
            .iter()
            .map(|c| json!({"id": c.id, "when": c.when, "enforced_by": c.enforced_by}))
            .collect();
        out.push(e);
    }
    out
}

/// One page of the catalogue (ADR 0989 D6): `args` {`case`: `flow` or `solid`, `offset`, `limit` (1 to 100, default 100)}.
/// The first page also holds the motions, connectors and techniques of the flow case (F-1075, ADR 1275), unless `case` is
/// `solid`. A page also stops before an entry that would take its text over [`PAGE_BUDGET`] bytes, with at least one entry.
pub fn list(args: &Value) -> Result<Value, String> {
    let case = match args.get("case") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s == "flow" || s == "solid" => Some(s.as_str()),
        Some(v) => return Err(format!("list_features: case must be \"flow\" or \"solid\", not {v}")),
    };
    let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .map_or(MAX_LIMIT, |l| (l as usize).clamp(1, MAX_LIMIT));
    let all: Vec<Value> = catalogue()
        .into_iter()
        .filter(|e| case.is_none_or(|c| e["case"] == c))
        .collect();
    let doc: Value = serde_json::from_str(BUILTIN_REGISTRY).map_err(|e| e.to_string())?;
    let mut page = json!({
        "registry": {"format": doc["format"], "version": doc["version"]},
        "features_total": all.len(),
        "offset": offset,
        "next_offset": Value::Null,
        "features": [],
    });
    // F-1075, ADR 1275 D1: on the first page, counted before the entries that fill it
    if offset == 0 && case != Some("solid") {
        crate::motion_catalogue::add(&mut page, &all);
    }
    let mut size = page.to_string().len() + 40;
    let mut taken = Vec::new();
    for e in all.iter().skip(offset).take(limit) {
        let n = e.to_string().len() + 1;
        if !taken.is_empty() && size + n >= PAGE_BUDGET {
            break;
        }
        size += n;
        taken.push(e.clone());
    }
    let next = offset + taken.len();
    if next < all.len() {
        page["next_offset"] = json!(next);
    }
    page["features"] = Value::Array(taken);
    Ok(page)
}
