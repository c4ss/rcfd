//! `build_mesh` (F-1088, ADR 0988): run the build code of a named mesh-build family and write the region-annotated mesh
//! `meshes/<name>.rcfdmesh` (the native file of ADR 0944) with its recipe `meshes/<name>.recipe.json` (the format of
//! ADR 0946 with a first step of kind `build`).
//!
//! The family's build code is today's generator code, reached unchanged through `rcfd_api::sim::build_mesh` of a case
//! that names the generator (D2). Both files are written new (`rcfd_project::atomic::write_new`), never replacing one,
//! with one journal line of kind `mesh_built` (D6). A refusal is error 1003 with the place in the call's arguments as a
//! JSON pointer in `data.diagnostics`, and nothing is written (D5). `verify = true` rebuilds the file from its recipe and
//! compares the bytes, writing nothing (D8).

use crate::inventory::{lattice_json, layer_stack_json};
use crate::journal::{append, reason_arg};
use crate::making::Making;
use crate::meshes::check_mesh_name;
use crate::{
    err, project_error as perr, str_arg, text_len, RpcError, Workspace, INTERNAL, REFUSED, TEXT_BUDGET, VALIDATION,
};
use rcfd_api::case::Case;
use rcfd_api::layer_record::LayerRecord;
use rcfd_io::native_mesh::{self, Lattice, NativeMesh, Provided};
use rcfd_mesh::Mesh;
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};

mod cad;
mod fan;
pub mod migrate;
mod migrate_text;
mod refined;
mod registry;
mod rotor_blade;
mod rotor_head;
mod script;
mod solid;
pub(crate) mod surface;
pub mod variant;

/// A mesh-build family: its name, its parameter names (sorted) and the generator it drives (ADR 0988 D1).
pub struct Family {
    /// The family's name.
    pub name: &'static str,
    /// Its parameters: the case keys under `mesh` the generator reads, and `nu`, the case key `physics.nu`, where it
    /// turns `target_y_plus` into a layer height (ADR 0999 D2).
    pub params: &'static [&'static str],
    /// The value of `mesh.generator` that builds it.
    pub generator: &'static str,
    /// Its cell counts, recorded as the native file's `recipe_counts` (`rcfd_api::refine::count_keys`; ADR 1008 D1).
    pub counts: &'static [&'static str],
}

/// The families of `build_mesh`: `cavity_2d` (F-1088), the 2-D block family (F-1090, ADR 0999 D1), the annulus and pipe
/// family (F-1091, ADR 1008 D1) and `box_3d` (F-1094, ADR 1361 D1); the other generators are their own items (F-1093 to
/// F-1098).
pub const FAMILIES: [Family; 13] = [
    Family {
        name: "cavity_2d",
        params: &["lx", "ly", "nx", "ny"],
        generator: "cavity_2d",
        counts: &["nx", "ny"],
    },
    Family {
        name: "box_2d",
        params: &[
            "first_layer_height",
            "grading",
            "layer_growth",
            "layer_reference_length",
            "layer_reference_velocity",
            "layer_u_tau",
            "layer_walls",
            "lx",
            "ly",
            "nu",
            "nx",
            "ny",
            "periodic_x",
            "periodic_y",
            "target_y_plus",
            "wall_layers",
        ],
        generator: "box_2d",
        counts: &["nx", "ny"],
    },
    Family {
        name: "channel_2d",
        params: &[
            "depth",
            "first_layer_height",
            "grading",
            "layer_growth",
            "layer_reference_length",
            "layer_reference_velocity",
            "layer_u_tau",
            "layer_walls",
            "lx",
            "ly",
            "nu",
            "nx",
            "ny",
            "target_y_plus",
            "wall_layers",
        ],
        generator: "channel_2d",
        counts: &["nx", "ny"],
    },
    Family {
        name: "channel_2d_interface",
        params: &["depth", "grading", "lx", "ly", "nx", "nx_right", "ny", "ny_right"],
        generator: "channel_2d_interface",
        counts: &["nx", "ny", "nx_right", "ny_right"],
    },
    Family {
        name: "wedge_2d",
        params: &["lx", "ly", "nx", "ny", "ramp_angle", "ramp_start"],
        generator: "wedge_2d",
        counts: &["nx", "ny"],
    },
    Family {
        name: "nozzle_2d",
        params: &["exit_height", "lx", "ly", "nx", "ny", "throat_height"],
        generator: "nozzle_2d",
        counts: &["nx", "ny"],
    },
    Family {
        name: "cylinder_ogrid",
        params: &["depth", "grading", "nx", "ny", "r_in", "r_out"],
        generator: "cylinder_ogrid",
        counts: &["nx", "ny"],
    },
    Family {
        name: "annulus_3d",
        params: &["grading", "lz", "nx", "ny", "nz", "r_in", "r_out"],
        generator: "annulus_3d",
        counts: &["nx", "ny", "nz"],
    },
    Family {
        name: "annulus_3d_interface",
        params: &[
            "grading", "lz", "nx", "ny", "ny_right", "nz", "nz_right", "r_in", "r_out",
        ],
        generator: "annulus_3d_interface",
        counts: &["nx", "ny", "nz", "ny_right", "nz_right"],
    },
    Family {
        name: "annulus_3d_stage",
        params: &[
            "grading", "lz", "nx", "nx_right", "ny", "ny_right", "nz", "nz_right", "r_in", "r_out",
        ],
        generator: "annulus_3d_stage",
        counts: &["nx", "ny", "nz", "nx_right", "ny_right", "nz_right"],
    },
    Family {
        name: "annulus_3d_sector",
        params: &["grading", "lz", "nx", "ny", "nz", "r_in", "r_out", "sector_angle"],
        generator: "annulus_3d_sector",
        counts: &["nx", "ny", "nz"],
    },
    Family {
        name: "pipe_sweep",
        params: &[
            "core_fraction",
            "grading",
            "lz",
            "nx",
            "ny",
            "nz",
            "periodic_z",
            "r_out",
        ],
        generator: "pipe_sweep",
        counts: &["nx", "ny", "nz"],
    },
    Family {
        name: "box_3d",
        params: &["lx", "ly", "lz", "nx", "ny", "nz", "section"],
        generator: "box_3d",
        counts: &["nx", "ny", "nz"],
    },
];

/// The recipe's version field: the workspace package version.
pub const RCFD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A located refusal: (JSON pointer into the call's arguments, message).
pub type Refusal = (String, String);

/// A family's build: the mesh, its materialised parameters and the native file's bytes.
pub struct Built {
    /// The mesh as the generator builds it.
    pub mesh: Mesh,
    /// `{p: {"value", "default"}}` for every parameter of the family.
    pub params: Map<String, Value>,
    /// The recipe (D3).
    pub recipe: Value,
    /// The native file's bytes (D4).
    pub bytes: Vec<u8>,
}

fn family(name: &str) -> Option<&'static Family> {
    FAMILIES.iter().find(|f| f.name == name)
}

fn family_names() -> String {
    FAMILIES
        .iter()
        .map(|f| f.name)
        .chain(registry::names())
        .chain(solid::names())
        .chain(fan::names())
        .chain(rotor_head::names())
        .chain(rotor_blade::names())
        .chain(std::iter::once(surface::NAME))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The generator's diagnostics of the legacy case `{"mesh": {"generator": g, key: value}}` at `mesh.<key>`: the case
/// reader's first, then the generator's (`rcfd_api::sim::build_mesh`).
fn today_says(generator: &str, key: &str, value: &Value) -> Vec<String> {
    let mut m = Map::new();
    m.insert("source".into(), json!("generator"));
    m.insert("generator".into(), json!(generator));
    m.insert(key.into(), value.clone());
    let at = format!("mesh.{key}");
    let pick = |d: Vec<rcfd_api::case::Diagnostic>| -> Vec<String> {
        d.into_iter().filter(|d| d.path == at).map(|d| d.message).collect()
    };
    match Case::from_json(&json!({ "mesh": Value::Object(m) })) {
        Err(d) => pick(d),
        Ok(case) => match rcfd_api::sim::build_mesh(&case) {
            Err(d) => pick(d),
            Ok(_) => Vec::new(),
        },
    }
}

/// The case key of a parameter: `mesh.<p>`, `physics.nu` for `nu` (ADR 0999 D2), or `mesh.box_3d.section` for `section`
/// (ADR 1361 D1).
fn case_key(p: &str) -> String {
    match p {
        "nu" => "physics.nu".to_string(),
        "section" => rcfd_api::dynmesh::SECTION.to_string(),
        _ => format!("mesh.{p}"),
    }
}

/// The cells of the mesh `build_mesh` makes of a flow family with `params`, before it is built (F-1365, ADR 1448 D1). None
/// for the solid families, which have elements and no cell limit (D6), and for parameters the family refuses.
fn cells_of(name: &str, params: &Map<String, Value>) -> Option<u64> {
    if let Some(f) = registry::family(name) {
        return registry::cells(f, params);
    }
    if fan::is_family(name) {
        return fan::cells(params);
    }
    if rotor_head::is_family(name) {
        return rotor_head::cells(params);
    }
    let fam = family(name)?;
    let mut mesh = params.clone();
    if !mesh.keys().all(|k| fam.params.contains(&k.as_str())) {
        return None;
    }
    mesh.insert("source".into(), json!("generator"));
    mesh.insert("generator".into(), json!(fam.generator));
    // `nu` gives a layer height, not a count
    mesh.remove("nu");
    nest_section(&mut mesh);
    let case = Case::from_json(&json!({ "mesh": Value::Object(mesh) })).ok()?;
    rcfd_api::mesh_preview::mesh_cells(&case)
}

/// `section` in the `mesh` table `m` of a generator case, moved to the table `box_3d` it belongs to.
fn nest_section(m: &mut Map<String, Value>) {
    if let Some(section) = m.remove("section") {
        m.insert("box_3d".into(), json!({ "section": section }));
    }
}

/// The generator case of a recorded build of one of [`FAMILIES`].
fn recipe_case(recipe: &Value) -> Option<Case> {
    let (name, mut m) = recorded(recipe).ok()?;
    m.insert("source".into(), json!("generator"));
    m.insert("generator".into(), json!(family(&name)?.generator));
    nest_section(&mut m);
    let nu = m.remove("nu");
    let mut value = json!({ "mesh": m });
    if let Some(nu) = nu {
        value["physics"] = json!({ "nu": nu });
    }
    Case::from_json(&value).ok()
}

/// The layer stack that a recipe's build records (ADR 1361 D2): that of a `box_3d` with at least 2 layers.
fn layer_record(recipe: &Value) -> Option<LayerRecord> {
    rcfd_api::layer_record::of_generator(&recipe_case(recipe)?)
        .ok()
        .flatten()
}

/// The base lattice that a recipe's build records (ADR 1364 D1): that of a box which `[mesh.adapt]` takes.
fn lattice(recipe: &Value) -> Option<Lattice> {
    rcfd_api::lattice_record::of_generator(&recipe_case(recipe)?)
}

/// The native file `bytes` as a build before F-1095 wrote it, without the lattice (ADR 1364 D6).
fn without_lattice(bytes: &[u8]) -> Result<Vec<u8>, Vec<Refusal>> {
    native_mesh::from_bytes(bytes, "the rebuilt mesh")
        .and_then(|mut nm| {
            nm.provided.lattice = None;
            native_mesh::to_bytes(&nm)
        })
        .map_err(|e| vec![(String::new(), format!("the native mesh file: {e}"))])
}

/// D2 to D4: check the family and the parameters, build the mesh by the generator, materialise the parameters, make
/// the recipe and the native file's bytes.
pub fn build_family(name: &str, params: &Map<String, Value>) -> Result<Built, Vec<Refusal>> {
    let Some(fam) = family(name) else {
        let mut m = format!("unknown family '{name}'; valid: {}", family_names());
        if Case::from_json(&json!({"mesh": {"source": "generator", "generator": name}})).is_ok() {
            m.push_str(&format!(
                " ('{name}' is a generator of mesh.generator but not yet a build family)"
            ));
        }
        return Err(vec![("/family".into(), m)]);
    };
    let valid = fam.params.join(", ");
    let mut out = Vec::new();
    for (k, v) in params {
        if !fam.params.contains(&k.as_str()) {
            let mut m = format!("unknown parameter '{k}' of family {}; valid: {valid}", fam.name);
            for said in today_says(fam.generator, k, v) {
                m.push_str(&format!("; today's generator says: {said}"));
            }
            out.push((format!("/params/{k}"), m));
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    let mut m = params.clone();
    m.insert("source".into(), json!("generator"));
    m.insert("generator".into(), json!(fam.generator));
    nest_section(&mut m);
    let located = |d: Vec<rcfd_api::case::Diagnostic>| -> Vec<Refusal> {
        d.into_iter()
            .map(|d| {
                let at = match fam.params.iter().find(|p| case_key(p) == d.path) {
                    Some(p) => format!("/params/{p}"),
                    None => "/params".to_string(),
                };
                (at, d.message)
            })
            .collect()
    };
    let nu = m.remove("nu");
    let mut value = json!({ "mesh": Value::Object(m) });
    if let Some(nu) = nu {
        value["physics"] = json!({ "nu": nu });
    }
    let case = Case::from_json(&value).map_err(located)?;
    let mesh = rcfd_api::sim::build_mesh(&case).map_err(located)?;
    let mut materialised = Map::new();
    let mut counts = std::collections::BTreeMap::new();
    for p in fam.params {
        let v = case.get(&case_key(p)).unwrap_or(Value::Null);
        if fam.counts.contains(p) {
            if let Some(n) = v.as_u64() {
                counts.insert(p.to_string(), n);
            }
        }
        materialised.insert(p.to_string(), json!({"value": v, "default": !params.contains_key(*p)}));
    }
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": fam.name,
            "params": Value::Object(materialised.clone()),
            "rcfd_version": RCFD_VERSION,
        }],
    });
    let bytes = native_bytes(&mesh, counts, &recipe)?;
    Ok(Built {
        mesh,
        params: materialised,
        recipe,
        bytes,
    })
}

/// D4: the native file of a build.
fn native_bytes(
    mesh: &Mesh,
    recipe_counts: std::collections::BTreeMap<String, u64>,
    recipe: &Value,
) -> Result<Vec<u8>, Vec<Refusal>> {
    let mut nm = NativeMesh {
        mesh: Some(mesh.clone()),
        provided: Provided {
            recipe_counts,
            ..Provided::default()
        },
        recipe: Some(recipe.clone()),
        ..NativeMesh::default()
    };
    nm.provided.lattice = lattice(recipe);
    if let Some(r) = layer_record(recipe) {
        nm.provided.layer_stack = Some(r.stack);
        nm.other
            .insert(native_mesh::LAYERING.into(), r.layering.to_string().into_bytes());
    }
    native_mesh::to_bytes(&nm).map_err(|e| vec![(String::new(), format!("the native mesh file: {e}"))])
}

/// The parameters a build recipe records: (family, `{p: value}`), or the place and message of what is wrong.
fn recorded(recipe: &Value) -> Result<(String, Map<String, Value>), Refusal> {
    let step = recipe
        .pointer("/steps/0")
        .filter(|_| recipe["form"] == 1)
        .ok_or_else(|| ("/steps/0".to_string(), "not a build recipe of form 1".to_string()))?;
    if step["kind"] != "build" {
        return Err(("/steps/0/kind".into(), "the first step is not of kind build".into()));
    }
    let fam = step["family"]
        .as_str()
        .ok_or_else(|| ("/steps/0/family".to_string(), "no family".to_string()))?;
    let params = step["params"]
        .as_object()
        .ok_or_else(|| ("/steps/0/params".to_string(), "no params".to_string()))?;
    let mut out = Map::new();
    for (k, v) in params {
        let value = v
            .get("value")
            .ok_or_else(|| (format!("/steps/0/params/{k}"), "no value".to_string()))?;
        out.insert(k.clone(), value.clone());
    }
    Ok((fam.to_string(), out))
}

/// A failed new-file write: an existing file 1004, anything else -32000.
fn write_error(rel: &str, e: rcfd_project::ProjectError) -> RpcError {
    match e {
        rcfd_project::ProjectError::Exists { .. } => err(REFUSED, format!("build_mesh: {rel} exists")),
        e => err(INTERNAL, format!("build_mesh: {rel}: {e}")),
    }
}

fn refused(what: &str, list: Vec<Refusal>) -> RpcError {
    let first = list.first().map(|r| format!("{}: {}", r.0, r.1)).unwrap_or_default();
    let diagnostics: Vec<Value> = list.iter().map(|(p, m)| json!({"path": p, "message": m})).collect();
    RpcError {
        code: VALIDATION,
        message: format!("build_mesh: {what}: {first}; nothing was written"),
        data: Some(json!({ "diagnostics": diagnostics })),
    }
}

/// The patches as `import_mesh` lists them.
fn patch_json(mesh: &Mesh) -> Vec<Value> {
    mesh.patches()
        .iter()
        .map(|p| json!({"name": p.name, "faces": p.size, "kind": format!("{:?}", p.kind)}))
        .collect()
}

/// The cell and face zones as `import_mesh` lists them.
fn zone_json(mesh: &Mesh) -> Vec<Value> {
    mesh.cell_zones()
        .iter()
        .map(|z| json!({"name": z.name, "kind": "cell", "size": z.ids.len()}))
        .chain(
            mesh.face_zones()
                .iter()
                .map(|z| json!({"name": z.name, "kind": "face", "size": z.ids.len()})),
        )
        .collect()
}

/// The node sets, in the shape of the zones.
fn set_json(mesh: &Mesh) -> Vec<Value> {
    mesh.node_sets()
        .iter()
        .map(|z| json!({"name": z.name, "kind": "node", "size": z.ids.len()}))
        .collect()
}

fn bounds(mesh: &Mesh) -> Value {
    let pts = mesh.points();
    if pts.is_empty() {
        return Value::Null;
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in pts {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    json!({"min": lo, "max": hi})
}

/// Drop entries from the end of `v[key]` until `v`'s text is at most the budget.
fn cut_to(v: &mut Value, key: &str) {
    while text_len(v) > TEXT_BUDGET {
        match v[key].as_array_mut() {
            Some(a) if !a.is_empty() => {
                a.pop();
            }
            _ => break,
        }
    }
}

/// The text of a recipe file.
fn recipe_text(recipe: &Value) -> Result<String, RpcError> {
    let text = serde_json::to_string_pretty(recipe).map_err(|e| err(INTERNAL, e.to_string()))?;
    Ok(format!("{text}\n"))
}

/// The fields of the `mesh_built` journal line of a build.
fn built_line(mesh_rel: &str, recipe_rel: &str, fam: &str, files: &[Value], mesh: &Mesh) -> Map<String, Value> {
    let mut line = Map::new();
    line.insert("path".into(), json!(mesh_rel));
    line.insert("recipe".into(), json!(recipe_rel));
    line.insert("family".into(), json!(fam));
    line.insert("files".into(), json!(files));
    line.insert("cells".into(), json!(mesh.n_cells()));
    line.insert("faces".into(), json!(mesh.n_faces()));
    line.insert("patches".into(), json!(mesh.patches().len()));
    line
}

impl Workspace {
    /// `build_mesh` (ADR 0988 D2 to D8).
    pub fn build_mesh(&self, args: &Value) -> Result<Value, RpcError> {
        // F-1596 (ADR 1681 D5): begun when the name is known to be good
        let mut making = None;
        let r = self.build_mesh_in_stages(args, &mut making);
        match making {
            Some(m) => m.end(r),
            None => r,
        }
    }

    fn build_mesh_in_stages<'a>(&'a self, args: &Value, making: &mut Option<Making<'a>>) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let name = str_arg(args, "name");
        let verify = args.get("verify").and_then(Value::as_bool).unwrap_or(false);
        let mut bad_name = check_mesh_name(name, None).err();
        if bad_name.is_none() && (name.ends_with(".rcfdmesh") || name.ends_with(".recipe.json")) {
            bad_name = Some("give the name without .rcfdmesh or .recipe.json".into());
        }
        if let Some(m) = bad_name {
            return Err(refused("name", vec![("/name".into(), format!("name '{name}': {m}"))]));
        }
        let mesh_rel = format!("meshes/{name}.rcfdmesh");
        let recipe_rel = format!("meshes/{name}.recipe.json");
        let mesh_path = self.project.resolve(&mesh_rel).map_err(perr)?;
        let recipe_path = self.project.resolve(&recipe_rel).map_err(perr)?;
        if verify {
            for k in ["family", "params"] {
                if args.get(k).is_some() {
                    return Err(refused(
                        "verify",
                        vec![(
                            format!("/{k}"),
                            format!("verify reads {k} from the recipe; leave it out"),
                        )],
                    ));
                }
            }
            return self.verify_built(&mesh_rel, &recipe_rel, &mesh_path, &recipe_path);
        }
        let making = making.insert(self.making(&format!("{name}.rcfdmesh"), "build_mesh"));
        making.step("surface", "not made", Value::Null);
        making.step("inside", "now", Value::Null);
        let fam = str_arg(args, "family");
        let empty = Map::new();
        let params = match args.get("params") {
            None => &empty,
            Some(Value::Object(m)) => m,
            Some(_) => {
                return Err(refused(
                    "params",
                    vec![("/params".into(), "params is an object".into())],
                ))
            }
        };
        let solid = match solid::family(fam) {
            Some(f) => Some(solid::build(f, params)),
            None if rotor_blade::is_family(fam) => Some(rotor_blade::build(params)),
            None => None,
        };
        if let Some(built) = solid {
            let built = built.map_err(|l| refused("refused", l))?;
            return self.build_solid(&built, reason, (&mesh_rel, &recipe_rel, &mesh_path, &recipe_path));
        }
        let mut from_surface = Map::new();
        let built = if fam == surface::NAME {
            let b = surface::build(self, "build_mesh", params)?;
            from_surface.insert("surface".into(), b.surface);
            from_surface.insert("quality".into(), b.quality);
            b.built
        } else {
            self.within_limit("build_mesh", cells_of(fam, params))?;
            match registry::family(fam) {
                Some(f) => registry::build(f, params),
                None if fan::is_family(fam) => fan::build(params),
                None if rotor_head::is_family(fam) => rotor_head::build(params),
                None => build_family(fam, params),
            }
            .map_err(|l| refused("refused", l))?
        };
        let paths = (&*mesh_rel, &*recipe_rel, &*mesh_path, &*recipe_path);
        let sidecar = match rotor_head::is_family(fam) {
            true => Some(rotor_head::sidecar(&built, &mesh_rel)?),
            false => None,
        };
        let mesh = &built.mesh;
        making.step(
            "inside",
            "done",
            json!({"cells": mesh.n_cells(), "points": mesh.n_points()}),
        );
        match built
            .params
            .get("wall_layers")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)
        {
            Some(n) => making.step("layers", "done", json!({"layers": n})),
            None => making.step("layers", "not made", Value::Null),
        }
        let files = self.write_built_beside(&built, paths, sidecar.as_ref())?;
        making.quality(mesh);
        let patches = patch_json(mesh);
        append(
            self.project.root(),
            "mesh_built",
            &self.origin("build_mesh", reason),
            built_line(&mesh_rel, &recipe_rel, fam, &files, mesh),
        );
        let zones = zone_json(mesh);
        let sets = set_json(mesh);
        let fam_counts = family(fam).map(|f| f.counts).unwrap_or_default();
        let counts = built.recipe["steps"][0]["params"]
            .as_object()
            .map(|p| {
                fam_counts
                    .iter()
                    .filter_map(|k| p.get(*k).map(|v| (k.to_string(), v["value"].clone())))
                    .collect::<Map<String, Value>>()
            })
            .unwrap_or_default();
        let files_reply: Vec<Value> = files
            .into_iter()
            .map(|mut f| {
                f["written"] = json!(true);
                f
            })
            .collect();
        let layer_stack =
            layer_record(&built.recipe).map(|r| layer_stack_json(&r.stack, Some(r.layering.to_string().as_bytes())));
        let mut v = json!({
            "path": mesh_rel, "recipe": recipe_rel, "family": fam, "params": Value::Object(built.params.clone()),
            "files": files_reply,
            "cells": mesh.n_cells(), "faces": mesh.n_faces(), "internal_faces": mesh.n_internal_faces(),
            "points": mesh.n_points(), "patches_total": patches.len(), "patches": patches,
            "zones_total": zones.len(), "zones": zones, "sets_total": sets.len(), "sets": sets,
            "bounds": bounds(mesh), "content_hash": format!("{:016x}", mesh.content_hash()),
            "provided": {"recipe_counts": counts, "lattice": lattice(&built.recipe).map(|l| lattice_json(&l)), "layer_stack": layer_stack, "interface_blocks": null},
            "mesh_file": format!("../{mesh_rel}"),
        });
        if let Some(p) = fan::provided(&built.bytes) {
            v["provided"]["fan_sector"] = p;
        }
        if let Some((rel, _)) = &sidecar {
            rotor_head::add_to_reply(&mut v, &built, rel);
        }
        for (k, x) in from_surface {
            v[k] = x;
        }
        for k in ["sets", "zones", "patches"] {
            cut_to(&mut v, k);
        }
        Ok(v)
    }

    /// D6: write a build's two new files, or refuse and leave neither; their paths, sizes and hashes.
    fn write_built(
        &self,
        built: &Built,
        paths: (&str, &str, &std::path::Path, &std::path::Path),
    ) -> Result<Vec<Value>, RpcError> {
        self.write_built_beside(built, paths, None)
    }

    /// [`Workspace::write_built`] with a sidecar (its path in the project and its text) as the third file (ADR 1489 D7).
    fn write_built_beside(
        &self,
        built: &Built,
        paths: (&str, &str, &std::path::Path, &std::path::Path),
        sidecar: Option<&(String, String)>,
    ) -> Result<Vec<Value>, RpcError> {
        self.write_new_files(&built.bytes, &built.recipe, paths, sidecar)
    }

    /// The mesh file `bytes`, its `recipe` and a third file, all new, or none of them.
    fn write_new_files(
        &self,
        bytes: &[u8],
        recipe: &Value,
        (mesh_rel, recipe_rel, mesh_path, recipe_path): (&str, &str, &std::path::Path, &std::path::Path),
        sidecar: Option<&(String, String)>,
    ) -> Result<Vec<Value>, RpcError> {
        let beside = match sidecar {
            Some((rel, text)) => Some((rel.as_str(), self.project.resolve(rel).map_err(perr)?, text.as_bytes())),
            None => None,
        };
        let recipe_text = recipe_text(recipe)?;
        // D6: never replace; a name differing only in letter case is the same file on Windows
        let root = self.project.root();
        let third = beside.as_ref().map(|(rel, path, _)| (*rel, path.as_path()));
        for (rel, path) in [(mesh_rel, mesh_path), (recipe_rel, recipe_path)]
            .into_iter()
            .chain(third)
        {
            if path.exists() {
                return Err(err(
                    REFUSED,
                    format!("build_mesh: {rel} exists; build the mesh under another name"),
                ));
            }
            let file = rel.trim_start_matches("meshes/");
            if let Ok(rd) = std::fs::read_dir(root.join("meshes")) {
                for e in rd.flatten() {
                    let other = e.file_name().to_string_lossy().into_owned();
                    if other != file && other.eq_ignore_ascii_case(file) {
                        return Err(err(
                            REFUSED,
                            format!("build_mesh: meshes/{other} exists; {rel} would be the same file on Windows"),
                        ));
                    }
                }
            }
        }
        if let Some(dir) = mesh_path.parent() {
            rcfd_api::cancel::begin_write();
            std::fs::create_dir_all(dir).map_err(|e| err(INTERNAL, format!("build_mesh: {}: {e}", dir.display())))?;
        }
        atomic::write_new(mesh_path, bytes).map_err(|e| write_error(mesh_rel, e))?;
        if let Err(e) = atomic::write_new(recipe_path, recipe_text.as_bytes()) {
            let _ = std::fs::remove_file(mesh_path);
            return Err(write_error(recipe_rel, e));
        }
        if let Some((rel, path, text)) = &beside {
            // a case file is one that edit_case replaces later (ADR 0835)
            let write = if rel.starts_with("meshes/") {
                atomic::write_new
            } else {
                atomic::write_new_case
            };
            if let Err(e) = write(path, text) {
                let _ = std::fs::remove_file(mesh_path);
                let _ = std::fs::remove_file(recipe_path);
                return Err(write_error(rel, e));
            }
        }
        let mut files = vec![
            json!({"path": mesh_rel, "bytes": bytes.len(), "hash": hash_bytes(bytes)}),
            json!({"path": recipe_rel, "bytes": recipe_text.len(), "hash": hash_bytes(recipe_text.as_bytes())}),
        ];
        files.extend(
            beside
                .iter()
                .map(|(rel, _, text)| json!({"path": rel, "bytes": text.len(), "hash": hash_bytes(text)})),
        );
        Ok(files)
    }

    /// D8: rebuild `meshes/<name>.rcfdmesh` from its recipe and compare the bytes; writes nothing.
    fn verify_built(
        &self,
        mesh_rel: &str,
        recipe_rel: &str,
        mesh_path: &std::path::Path,
        recipe_path: &std::path::Path,
    ) -> Result<Value, RpcError> {
        let read = |rel: &str, p: &std::path::Path| {
            std::fs::read(p).map_err(|e| err(REFUSED, format!("build_mesh: verify: {rel}: {e}")))
        };
        let file = read(mesh_rel, mesh_path)?;
        let text = read(recipe_rel, recipe_path)?;
        let recipe: Value = serde_json::from_slice(&text)
            .map_err(|e| refused("verify", vec![("".into(), format!("{recipe_rel} is not JSON: {e}"))]))?;
        let (fam, values) =
            recorded(&recipe).map_err(|r| refused("verify", vec![(format!("{recipe_rel}#{}", r.0), r.1)]))?;
        if let Some(rebuilt) = solid::rebuilt(&fam, &values, &recipe)? {
            return Ok(solid::compared(mesh_rel, recipe_rel, &file, &rebuilt, &recipe));
        }
        if let Some(rebuilt) = rotor_blade::rebuilt(&fam, &values, &recipe).map_err(|l| refused("verify", l))? {
            return Ok(solid::compared(mesh_rel, recipe_rel, &file, &rebuilt, &recipe));
        }
        if let Some((rebuilt, converter)) = surface::rebuilt(self, &fam, &values, &recipe)? {
            let mut v = solid::compared(mesh_rel, recipe_rel, &file, &rebuilt, &recipe);
            if let Some(c) = converter {
                v["converter"] = c;
            }
            return Ok(v);
        }
        self.within_limit("build_mesh: verify", cells_of(&fam, &values))?;
        if let Some(rebuilt) = registry::rebuilt(&fam, &values, &recipe).map_err(|l| refused("verify", l))? {
            return Ok(solid::compared(mesh_rel, recipe_rel, &file, &rebuilt, &recipe));
        }
        if let Some(rebuilt) = fan::rebuilt(&fam, &values, &recipe).map_err(|l| refused("verify", l))? {
            return Ok(solid::compared(mesh_rel, recipe_rel, &file, &rebuilt, &recipe));
        }
        if let Some(rebuilt) = rotor_head::rebuilt(&fam, &values, &recipe).map_err(|l| refused("verify", l))? {
            return Ok(solid::compared(mesh_rel, recipe_rel, &file, &rebuilt, &recipe));
        }
        let fam_def = family(&fam).ok_or_else(|| {
            refused(
                "verify",
                vec![(
                    format!("{recipe_rel}#/steps/0/family"),
                    format!("unknown family '{fam}'; valid: {}", family_names()),
                )],
            )
        })?;
        let built = build_family(fam_def.name, &values).map_err(|l| refused("verify", l))?;
        let counts = built
            .params
            .iter()
            .filter(|(k, _)| fam_def.counts.contains(&k.as_str()))
            .filter_map(|(k, v)| v["value"].as_u64().map(|n| (k.clone(), n)))
            .collect();
        let mut rebuilt = native_bytes(&built.mesh, counts, &recipe).map_err(|l| refused("verify", l))?;
        // ADR 1364 D6: a file built before the lattice was recorded is compared as it was built
        if native_mesh::read_lattice(mesh_path) == Some(None) {
            rebuilt = without_lattice(&rebuilt).map_err(|l| refused("verify", l))?;
        }
        let first = file
            .iter()
            .zip(&rebuilt)
            .position(|(a, b)| a != b)
            .or_else(|| (file.len() != rebuilt.len()).then(|| file.len().min(rebuilt.len())));
        Ok(json!({
            "path": mesh_rel, "recipe": recipe_rel, "equal": first.is_none(),
            "bytes_file": file.len(), "bytes_rebuilt": rebuilt.len(),
            "hash_file": hash_bytes(&file), "hash_rebuilt": hash_bytes(&rebuilt),
            "first_difference": first,
            "rcfd_version_recorded": recipe.pointer("/steps/0/rcfd_version").cloned().unwrap_or(Value::Null),
            "rcfd_version_now": RCFD_VERSION,
        }))
    }
}
