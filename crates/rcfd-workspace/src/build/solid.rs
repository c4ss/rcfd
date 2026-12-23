//! F-1097 (ADR 1012): the solid families `box` and `fan_blade` of `build_mesh`.
//!
//! The build is today's solid generator reached unchanged through the solid case reader (D2): a minimal solid case names
//! the family as `mesh.generator` with the given parameters (`mesh_map` as the top-level table `[mesh_map]` of ADR 0866)
//! and one material, and `SolidCase::build` makes the mesh exactly as the generator path does. The file is the native mesh
//! file with the `solid` section and the recipe (D5); refusals carry the reader's own messages (D3).

use super::{refused, write_error, Refusal, RCFD_VERSION};
use crate::journal::append;
use crate::{err, RpcError, Workspace, INTERNAL, REFUSED};
use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::SolidCase;
use rcfd_fem::SolidMesh;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::Path;

/// A solid family: its name and its parameters (sorted).
pub(super) struct SolidFamily {
    /// The family's name, the value of the solid case's `mesh.generator`.
    pub name: &'static str,
    /// Its parameters: keys of `[mesh]`, and `mesh_map` for the top-level table.
    pub params: &'static [&'static str],
}

/// The solid families (ADR 1012 D1).
pub(super) const SOLID_FAMILIES: [SolidFamily; 2] = [
    SolidFamily {
        name: "box",
        params: &["divisions", "element", "lengths", "mesh_map", "origin"],
    },
    SolidFamily {
        name: "fan_blade",
        params: &["blade", "divisions", "fan"],
    },
];

/// The solid family of this name.
pub(super) fn family(name: &str) -> Option<&'static SolidFamily> {
    SOLID_FAMILIES.iter().find(|f| f.name == name)
}

/// The names of the solid families.
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    SOLID_FAMILIES.iter().map(|f| f.name)
}

/// `v` without the `null` members and items (a `null` is an absent key; TOML has none).
fn strip_nulls(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(_, x)| !x.is_null())
                .map(|(k, x)| (k.clone(), strip_nulls(x)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().filter(|x| !x.is_null()).map(strip_nulls).collect()),
        x => x.clone(),
    }
}

/// D2: the minimal solid case of the family with `params` (`mesh_map` at the top level, the others under `[mesh]`).
fn case_text(fam: &str, params: &Map<String, Value>) -> Result<String, String> {
    let mut mesh = Map::new();
    mesh.insert("source".into(), json!("generator"));
    mesh.insert("generator".into(), json!(fam));
    let mut root = Map::new();
    for (k, v) in params {
        if v.is_null() {
            continue;
        }
        if k == "mesh_map" {
            root.insert(k.clone(), strip_nulls(v));
        } else {
            mesh.insert(k.clone(), strip_nulls(v));
        }
    }
    root.insert("mesh".into(), Value::Object(mesh));
    root.insert(
        "materials".into(),
        json!({"m": {"youngs_modulus": 1.0, "poisson_ratio": 0.3}}),
    );
    toml::to_string(&Value::Object(root)).map_err(|e| e.to_string())
}

/// The diagnostics of the minimal case with `params`: of the reading, else of the build; the case when it builds.
fn read_and_build(fam: &str, params: &Map<String, Value>) -> Result<SolidMesh, Vec<Diagnostic>> {
    let text = case_text(fam, params).map_err(|e| {
        vec![Diagnostic {
            path: String::new(),
            line: None,
            message: format!("the parameters are not a solid case: {e}"),
        }]
    })?;
    let case = SolidCase::parse_toml_in(&text, Path::new("."))?;
    let setup = case.build()?;
    Ok(setup.model.mesh().clone())
}

/// D3: a reader's diagnostic located in the call's arguments.
fn located(fam: &SolidFamily, d: Vec<Diagnostic>) -> Vec<Refusal> {
    d.into_iter()
        .map(|d| {
            let p = d.path.as_str();
            let first = |rest: &str| rest.split('.').next().unwrap_or_default().to_string();
            let at = if let Some(rest) = p.strip_prefix("mesh.") {
                if fam.params.contains(&first(rest).as_str()) {
                    format!("/params/{}", rest.replace('.', "/"))
                } else {
                    "/params".to_string()
                }
            } else if (p == "mesh_map" || p.starts_with("mesh_map.")) && fam.params.contains(&"mesh_map") {
                format!("/params/{}", p.replace('.', "/"))
            } else {
                "/params".to_string()
            };
            (at, d.message)
        })
        .collect()
}

/// The messages today's generator path gives the legacy case with `key` at its place (`mesh.<key>` or `mesh_map`).
fn today_says(fam: &str, key: &str, value: &Value) -> Vec<String> {
    let at = if key == "mesh_map" {
        "mesh_map".to_string()
    } else {
        format!("mesh.{key}")
    };
    let mut m = Map::new();
    m.insert(key.to_string(), value.clone());
    match read_and_build(fam, &m) {
        Err(d) => d.into_iter().filter(|d| d.path == at).map(|d| d.message).collect(),
        Ok(_) => Vec::new(),
    }
}

/// A solid family's build: the mesh, its materialised parameters and the recipe (D2, D4).
pub(super) struct SolidBuilt {
    /// The mesh as the generator path builds it.
    pub mesh: SolidMesh,
    /// `{p: {"value", "default"}}` for every parameter of the family.
    pub params: Map<String, Value>,
    /// The recipe.
    pub recipe: Value,
}

/// D4: the value of `p` the recipe records.
fn materialised(fam: &str, p: &str, params: &Map<String, Value>, tree: &Value) -> Value {
    let given = params.get(p).filter(|v| !v.is_null());
    match (fam, p, given) {
        ("box", "origin", None) => json!([0.0, 0.0, 0.0]),
        ("box", "mesh_map", None) => Value::Null,
        ("box", "mesh_map", Some(m)) => {
            let kind = m.get("kind").cloned().unwrap_or(json!("polar"));
            let mut out = Map::new();
            if kind == "rotate_z" {
                out.insert("angle".into(), m.get("angle").cloned().unwrap_or(Value::Null));
            }
            out.insert("hex20".into(), m.get("hex20").cloned().unwrap_or(json!(false)));
            out.insert("kind".into(), kind);
            Value::Object(out)
        }
        ("fan_blade", "divisions", None) => json!([12, 2, 8]),
        ("fan_blade", "fan", g) => {
            let cf = match g {
                Some(v) => serde_json::from_value::<ComputerFan>(strip_nulls(v)).unwrap_or_default(),
                None => ComputerFan::default(),
            };
            serde_json::to_value(cf).unwrap_or(Value::Null)
        }
        _ => tree.get(p).cloned().unwrap_or(Value::Null),
    }
}

/// D2 to D4: check the parameters, build the mesh by the generator path, materialise the parameters, make the recipe.
pub(super) fn build(fam: &SolidFamily, params: &Map<String, Value>) -> Result<SolidBuilt, Vec<Refusal>> {
    let valid = fam.params.join(", ");
    let mut out = Vec::new();
    for (k, v) in params {
        if !fam.params.contains(&k.as_str()) {
            let mut m = format!("unknown parameter '{k}' of family {}; valid: {valid}", fam.name);
            for said in today_says(fam.name, k, v) {
                m.push_str(&format!("; today's generator says: {said}"));
            }
            out.push((format!("/params/{k}"), m));
        }
    }
    if !out.is_empty() {
        return Err(out);
    }
    let text = case_text(fam.name, params).map_err(|e| vec![("/params".to_string(), e)])?;
    let case = SolidCase::parse_toml_in(&text, Path::new(".")).map_err(|d| located(fam, d))?;
    let setup = case.build().map_err(|d| located(fam, d))?;
    let mesh = setup.model.mesh().clone();
    let tree = case.tree.to_json()["mesh"].clone();
    let mut values = Map::new();
    for p in fam.params {
        let value = materialised(fam.name, p, params, &tree);
        let default = !params.get(*p).is_some_and(|v| !v.is_null());
        values.insert(p.to_string(), json!({"value": value, "default": default}));
    }
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build",
            "family": fam.name,
            "params": Value::Object(values.clone()),
            "rcfd_version": RCFD_VERSION,
        }],
    });
    Ok(SolidBuilt {
        mesh,
        params: values,
        recipe,
    })
}

/// D5: the native file of a solid build with `recipe`.
pub(super) fn native_bytes(mesh: &SolidMesh, recipe: &Value) -> Result<Vec<u8>, Vec<Refusal>> {
    let nm = NativeMesh {
        solid: Some(mesh.clone()),
        recipe: Some(recipe.clone()),
        ..NativeMesh::default()
    };
    native_mesh::to_bytes(&nm).map_err(|e| vec![(String::new(), format!("the native mesh file: {e}"))])
}

/// D6: the bytes a recorded solid recipe rebuilds; `None` when the family is not solid.
pub(super) fn rebuilt(fam: &str, values: &Map<String, Value>, recipe: &Value) -> Result<Option<Vec<u8>>, RpcError> {
    let Some(f) = family(fam) else {
        return Ok(None);
    };
    let built = build(f, values).map_err(|l| refused("verify", l))?;
    native_bytes(&built.mesh, recipe)
        .map(Some)
        .map_err(|l| refused("verify", l))
}

/// The sets of a solid mesh: node, element and surface sets, each kind in the mesh's order of names.
fn set_json(m: &SolidMesh) -> Vec<Value> {
    let mut out = Vec::new();
    for n in m.node_set_names() {
        out.push(json!({"name": n, "kind": "node", "size": m.node_set(n).map_or(0, <[usize]>::len)}));
    }
    for n in m.element_set_names() {
        out.push(json!({"name": n, "kind": "element", "size": m.element_set(n).map_or(0, <[usize]>::len)}));
    }
    for n in m.surface_set_names() {
        out.push(json!({"name": n, "kind": "surface", "size": m.surface_set(n).map_or(0, |s| s.len())}));
    }
    out
}

fn bounds(m: &SolidMesh) -> Value {
    let pts = m.nodes();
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

/// The paths of a build: (mesh_rel, recipe_rel, mesh_path, recipe_path).
pub(super) type Paths<'a> = (&'a str, &'a str, &'a Path, &'a Path);

impl Workspace {
    /// D5: build a solid family into `meshes/<name>.rcfdmesh` and its recipe, never replacing a file.
    pub(super) fn build_solid(
        &self,
        fam: &SolidFamily,
        params: &Map<String, Value>,
        reason: Option<String>,
        paths: Paths<'_>,
    ) -> Result<Value, RpcError> {
        let (mesh_rel, recipe_rel, mesh_path, recipe_path) = paths;
        let built = build(fam, params).map_err(|l| refused("refused", l))?;
        let bytes = native_bytes(&built.mesh, &built.recipe).map_err(|l| refused("refused", l))?;
        let recipe_text = format!(
            "{}\n",
            serde_json::to_string_pretty(&built.recipe).map_err(|e| err(INTERNAL, e.to_string()))?
        );
        let root = self.project.root();
        for (rel, path) in [(mesh_rel, mesh_path), (recipe_rel, recipe_path)] {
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
        atomic::write_new(mesh_path, &bytes).map_err(|e| write_error(mesh_rel, e))?;
        if let Err(e) = atomic::write_new(recipe_path, recipe_text.as_bytes()) {
            let _ = std::fs::remove_file(mesh_path);
            return Err(write_error(recipe_rel, e));
        }
        let files = vec![
            json!({"path": mesh_rel, "bytes": bytes.len(), "hash": hash_bytes(&bytes)}),
            json!({"path": recipe_rel, "bytes": recipe_text.len(), "hash": hash_bytes(recipe_text.as_bytes())}),
        ];
        let mesh = &built.mesh;
        let mut line = Map::new();
        line.insert("path".into(), json!(mesh_rel));
        line.insert("recipe".into(), json!(recipe_rel));
        line.insert("family".into(), json!(fam.name));
        line.insert("files".into(), json!(files));
        line.insert("nodes".into(), json!(mesh.nodes().len()));
        line.insert("elements".into(), json!(mesh.n_elements()));
        append(root, "mesh_built", &self.origin("build_mesh", reason), line);
        let files_reply: Vec<Value> = files
            .into_iter()
            .map(|mut f| {
                f["written"] = json!(true);
                f
            })
            .collect();
        let blocks: Vec<Value> = mesh
            .blocks()
            .iter()
            .map(|b| json!({"kind": b.kind().name(), "elements": b.len()}))
            .collect();
        let sets = set_json(mesh);
        let mut v = json!({
            "path": mesh_rel, "recipe": recipe_rel, "family": fam.name, "params": Value::Object(built.params.clone()),
            "files": files_reply, "solid": true,
            "nodes": mesh.nodes().len(), "elements": mesh.n_elements(), "blocks": blocks,
            "sets_total": sets.len(), "sets": sets, "bounds": bounds(mesh),
            "provided": {"recipe_counts": {}, "lattice": null, "layer_stack": null, "interface_blocks": null},
            "mesh_file": format!("../{mesh_rel}"),
        });
        super::cut_to(&mut v, "sets");
        Ok(v)
    }
}

/// D6: the reply of verify for a solid file, as `verify_built` gives it for a flow family (ADR 0988 D8).
pub(super) fn compared(mesh_rel: &str, recipe_rel: &str, file: &[u8], rebuilt: &[u8], recipe: &Value) -> Value {
    let first = file
        .iter()
        .zip(rebuilt)
        .position(|(a, b)| a != b)
        .or_else(|| (file.len() != rebuilt.len()).then(|| file.len().min(rebuilt.len())));
    json!({
        "path": mesh_rel, "recipe": recipe_rel, "equal": first.is_none(),
        "bytes_file": file.len(), "bytes_rebuilt": rebuilt.len(),
        "hash_file": hash_bytes(file), "hash_rebuilt": hash_bytes(rebuilt),
        "first_difference": first,
        "rcfd_version_recorded": recipe.pointer("/steps/0/rcfd_version").cloned().unwrap_or(Value::Null),
        "rcfd_version_now": RCFD_VERSION,
    })
}
