//! `migrate_case` (F-1102, ADR 1555): a case whose mesh comes from a generator as a new case on a built mesh file.
//!
//! [`translate`] plans it and writes nothing in the project; `Workspace::migrate_case` writes the mesh, its recipe and the
//! case as new files, all three or none. A family is translated only when the item that proved its built mesh equal to the
//! generator's is done ([`FAMILIES`]).

use super::migrate_text::{with_mesh_file, Path as Keys};
use super::{build_family, built_line, family, fan, solid, Refusal};
use crate::journal::{append, reason_arg};
use crate::meshes::check_mesh_name;
use crate::{err, project_error as perr, str_arg, RpcError, Workspace, REFUSED, VALIDATION};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::feature_toggle::document;
use rcfd_api::solid_case::SolidCase;
use rcfd_io::native_mesh::{mesh_differences, solid_differences};
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The command's name.
const TOOL: &str = "migrate_case";

/// The state of a generator family: the case kind, the value of `mesh.generator`, the roadmap item of its equivalence
/// check, and whether that item is done (ADR 1555 D2).
pub struct State {
    /// True for a solid case.
    pub solid: bool,
    /// The value of `mesh.generator`.
    pub generator: &'static str,
    /// The item that proves the built mesh equal to the generator's.
    pub item: &'static str,
    /// Whether the item is done, which enables the translation.
    pub enabled: bool,
}

const fn state(solid: bool, generator: &'static str, item: &'static str, enabled: bool) -> State {
    State {
        solid,
        generator,
        item,
        enabled,
    }
}

/// Every generator of the two case schemas.
pub const FAMILIES: [State; 18] = [
    state(false, "cavity_2d", "F-1088", true),
    state(false, "box_2d", "F-1090", true),
    state(false, "channel_2d", "F-1090", true),
    state(false, "channel_2d_interface", "F-1090", true),
    state(false, "wedge_2d", "F-1090", true),
    state(false, "nozzle_2d", "F-1090", true),
    state(false, "cylinder_ogrid", "F-1091", true),
    state(false, "annulus_3d", "F-1091", true),
    state(false, "annulus_3d_interface", "F-1091", true),
    state(false, "annulus_3d_stage", "F-1091", true),
    state(false, "annulus_3d_sector", "F-1091", true),
    state(false, "pipe_sweep", "F-1091", true),
    state(false, "box_3d", "F-1094", true),
    state(false, "axial_fan_sector", "F-1096", true),
    state(false, "annulus_3d_cylindrical_interface", "F-1093", false),
    state(false, "annulus_3d_sector_cylindrical_interface", "F-1093", false),
    state(true, "box", "F-1097", true),
    state(true, "fan_blade", "F-1097", true),
];

/// A case text to translate.
pub struct Source<'a> {
    /// The text.
    pub text: &'a str,
    /// JSON, else TOML.
    pub is_json: bool,
    /// A solid case, else a flow case.
    pub solid: bool,
    /// The folder of the case, for the files it names.
    pub base: &'a Path,
    /// The folder its data files must lie in.
    pub sandbox: Option<&'a Path>,
    /// The most cells of a flow mesh.
    pub max_cells: usize,
}

/// A planned translation.
pub struct Translation {
    /// The family.
    pub family: String,
    /// The text of the new case.
    pub text: String,
    /// The bytes of the mesh file.
    pub mesh: Vec<u8>,
    /// Its recipe.
    pub recipe: Value,
    /// The keys that were cut, as dotted paths.
    pub removed: Vec<String>,
    /// The mesh, by its counts.
    pub counts: Map<String, Value>,
    flow_mesh: Option<Mesh>,
}

fn refuse(code: i64, list: Vec<Refusal>) -> RpcError {
    let first: Vec<String> = list.iter().take(10).map(|(p, m)| format!("{p}: {m}")).collect();
    let diagnostics: Vec<Value> = list.iter().map(|(p, m)| json!({"path": p, "message": m})).collect();
    RpcError {
        code,
        message: format!("{TOOL}: {}; nothing was written", first.join("; ")),
        data: Some(json!({ "diagnostics": diagnostics })),
    }
}

fn at(code: i64, path: &str, message: impl Into<String>) -> RpcError {
    refuse(code, vec![(path.into(), message.into())])
}

/// Diagnostics of the case readers, with `what` before the first.
fn invalid(what: &str, list: Vec<Diagnostic>) -> RpcError {
    let mut list: Vec<Refusal> = list.into_iter().map(|d| (d.path, d.message)).collect();
    if let Some(first) = list.first_mut() {
        first.1 = format!("{what}: {}", first.1);
    }
    refuse(VALIDATION, list)
}

const NOT_VALID: &str = "the case is not valid as it is";
const NOT_ON_FILE: &str = "the case is not valid on a mesh file";

/// The mesh of a case as its own reader builds it.
enum Built {
    Flow(Box<Mesh>),
    Solid(Box<rcfd_fem::SolidMesh>),
}

impl Source<'_> {
    fn flow(&self, text: &str, sandbox: Option<&Path>) -> Result<Case, Vec<Diagnostic>> {
        if self.is_json {
            Case::parse_json_with(text, self.base, sandbox)
        } else {
            Case::parse_toml_with(text, self.base, sandbox)
        }
    }

    fn built(&self, text: &str, sandbox: Option<&Path>) -> Result<Built, Vec<Diagnostic>> {
        if self.solid {
            let setup = SolidCase::parse_toml_in(text, self.base)?.build()?;
            Ok(Built::Solid(Box::new(setup.model.mesh().clone())))
        } else {
            rcfd_api::sim::build_mesh(&self.flow(text, sandbox)?).map(|m| Built::Flow(Box::new(m)))
        }
    }
}

/// A folder outside the project for the mesh file that is read back; removed at the end of the call, also of a cancelled
/// one.
struct Stage(PathBuf);

impl Stage {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rcfd-migrate-{}-{n}", std::process::id()));
        std::fs::create_dir(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The parameters of the family that the document gives, and the keys to cut.
fn parameters(solid: bool, generator: &str, doc: &Value) -> (Map<String, Value>, Vec<String>) {
    let mut params = Map::new();
    let mut cut: Vec<String> = ["source", "generator", "file"].map(|k| format!("mesh.{k}")).into();
    if fan::is_family(generator) {
        cut.push("mesh.fan".into());
        params = doc["mesh"]["fan"].as_object().cloned().unwrap_or_default();
        return (params, cut);
    }
    let names = if solid {
        solid::family(generator).map(|f| f.params)
    } else {
        family(generator).map(|f| f.params)
    };
    for p in names.unwrap_or_default() {
        let (from, key) = match (solid, *p) {
            (true, "mesh_map") => ("/mesh_map".to_string(), "mesh_map".to_string()),
            // the viscosity of the flow is a setting of its own and stays
            (false, "nu") => ("/physics/nu".into(), String::new()),
            (false, "section") => ("/mesh/box_3d/section".into(), "mesh.box_3d".into()),
            _ => (format!("/mesh/{p}"), format!("mesh.{p}")),
        };
        if let Some(v) = doc.pointer(&from) {
            params.insert(p.to_string(), v.clone());
        }
        if !key.is_empty() {
            cut.push(key);
        }
    }
    (params, cut)
}

/// `doc` without the keys `cut`, on the mesh file `file`.
fn expected(doc: &Value, cut: &[Keys], file: &str) -> Value {
    let mut doc = doc.clone();
    for path in cut {
        if let Some((last, table)) = path.split_last() {
            let table = table.iter().try_fold(&mut doc, |v, k| v.get_mut(k));
            if let Some(t) = table.and_then(Value::as_object_mut) {
                t.remove(last);
            }
        }
    }
    doc["mesh"]["source"] = json!("file");
    doc["mesh"]["file"] = json!(file);
    doc
}

/// The translation of a case onto the mesh file that it will name as `file` (ADR 1555 D2 to D5). Nothing is written but a
/// folder outside the project, which is removed again.
pub fn translate(src: &Source, file: &str) -> Result<Translation, RpcError> {
    let doc = document(src.text, src.is_json).unwrap_or_default();
    let (generator, on_file) = if src.solid {
        let case = SolidCase::parse_toml_in(src.text, src.base).map_err(|d| invalid(NOT_VALID, d))?;
        let mesh = case.tree.to_json()["mesh"].take();
        (str_arg(&mesh, "generator").to_string(), mesh["source"] == "file")
    } else {
        let case = src.flow(src.text, src.sandbox).map_err(|d| invalid(NOT_VALID, d))?;
        let mesh = case.get("mesh").unwrap_or_default();
        let on_file = mesh["source"] == "file";
        if !on_file {
            if mesh["scale"].as_f64().is_some_and(|s| s != 1.0) {
                let m = "a generator does not read mesh.scale, a mesh file does: the translated case would have another size; remove it first";
                return Err(at(REFUSED, "mesh.scale", m));
            }
            let cells = rcfd_api::mesh_preview::mesh_cells(&case);
            if let Some(m) = cells.and_then(|n| rcfd_api::mesh_preview::over_limit(n, src.max_cells)) {
                return Err(at(REFUSED, "mesh", m));
            }
        }
        (str_arg(&mesh, "generator").to_string(), on_file)
    };
    if on_file {
        return Err(at(REFUSED, "mesh.source", "the case is on a mesh file already"));
    }
    match FAMILIES
        .iter()
        .find(|s| s.solid == src.solid && s.generator == generator)
    {
        Some(s) if s.enabled => {}
        Some(s) => {
            let m = format!(
                "{generator} is not translated yet: {} has to show first that its built mesh is the generator's",
                s.item
            );
            return Err(at(REFUSED, "mesh.generator", m));
        }
        None => return Err(at(REFUSED, "mesh.generator", format!("{generator} is not translated"))),
    }
    let (params, removed) = parameters(src.solid, &generator, &doc);
    let cut: Vec<Keys> = removed
        .iter()
        .map(|p| p.split('.').map(String::from).collect())
        .collect();
    let text_on = |file: &str| {
        with_mesh_file(src.text, src.is_json, &cut, file)
            .filter(|t| document(t, src.is_json).is_some_and(|d| d == expected(&doc, &cut, file)))
            .ok_or_else(|| {
                let m = "the mesh settings cannot be cut out of the text's own lines (for example a table written inline); edit the file by hand";
                at(VALIDATION, "mesh", m)
            })
    };
    let text = text_on(file)?;
    let to_refusal = |l| refuse(VALIDATION, l);
    let mut counts = Map::new();
    let (bytes, recipe, flow_mesh) = if src.solid {
        let fam = solid::family(&generator).ok_or_else(|| at(REFUSED, "mesh.generator", "no such build family"))?;
        let b = solid::build(fam, &params).map_err(to_refusal)?;
        counts.insert("nodes".into(), json!(b.mesh.nodes().len()));
        counts.insert("elements".into(), json!(b.mesh.n_elements()));
        let bytes = solid::native_bytes(&b.mesh, &b.recipe).map_err(to_refusal)?;
        (bytes, b.recipe, None)
    } else {
        let b = if fan::is_family(&generator) {
            fan::build(&params)
        } else {
            build_family(&generator, &params)
        }
        .map_err(to_refusal)?;
        counts.insert("cells".into(), json!(b.mesh.n_cells()));
        counts.insert("faces".into(), json!(b.mesh.n_faces()));
        (b.bytes, b.recipe, Some(b.mesh))
    };
    // D5 (b): the new case is read with the mesh file as any case is, and its mesh compared with the original's
    let stage = Stage::new().map_err(|e| err(crate::INTERNAL, format!("{TOOL}: a folder for the check: {e}")))?;
    let staged = stage.0.join("mesh.rcfdmesh");
    std::fs::write(&staged, &bytes).map_err(|e| err(crate::INTERNAL, format!("{TOOL}: {}: {e}", staged.display())))?;
    let old = src.built(src.text, src.sandbox).map_err(|d| invalid(NOT_VALID, d))?;
    let on_stage = text_on(&staged.to_string_lossy().replace('\\', "/"))?;
    let new = src.built(&on_stage, None).map_err(|d| invalid(NOT_ON_FILE, d))?;
    let differences = match (&old, &new) {
        (Built::Flow(a), Built::Flow(b)) => mesh_differences(a, b),
        (Built::Solid(a), Built::Solid(b)) => solid_differences(a, b),
        _ => vec!["the kind".into()],
    };
    if !differences.is_empty() {
        let m = format!("the built mesh is not the generator's: {}", differences.join(", "));
        return Err(at(REFUSED, "mesh", m));
    }
    Ok(Translation {
        family: generator,
        text,
        mesh: bytes,
        recipe,
        removed,
        counts,
        flow_mesh,
    })
}

/// Whether a TOML text is a solid case: it has a table of materials of any kind, which no flow case has.
fn is_solid(text: &str) -> bool {
    const TABLES: [&str; 4] = [
        "materials",
        "orthotropic_materials",
        "viscoelastic_materials",
        "creep_materials",
    ];
    document(text, false).is_some_and(|d| TABLES.iter().any(|t| d.get(t).is_some()))
}

/// The first file of `dir` whose name is one of `names` but for the letter case.
fn taken(dir: &Path, names: &[String]) -> Option<String> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| names.iter().any(|x| x.eq_ignore_ascii_case(n)))
}

impl Workspace {
    /// `migrate_case` (ADR 1555 D1, D6): the case `case` translated into the new files `<name>.<ext>` beside it,
    /// `meshes/<name>.rcfdmesh` and `meshes/<name>.recipe.json`.
    pub fn migrate_case(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let (path, norm, is_json) = self.case_target(TOOL, str_arg(args, "case"))?;
        let bytes = Self::case_bytes(&path, &norm, None)?;
        let text =
            std::str::from_utf8(&bytes).map_err(|e| at(VALIDATION, "", format!("{norm} is not UTF-8 text ({e})")))?;
        let (folder, file) = norm.rsplit_once('/').unwrap_or(("", &norm));
        let (stem, ext) = file.rsplit_once('.').unwrap_or((file, "toml"));
        let name = match args.get("name").and_then(Value::as_str) {
            Some(n) => n.to_string(),
            None => format!("{stem}-built"),
        };
        crate::cases::check_name(&name, ext, &[])
            .and_then(|_| check_mesh_name(&name, None))
            .map_err(|m| at(VALIDATION, "name", format!("'{name}': {m}; give the new case a name")))?;
        let root = self.project.root();
        let base = path.parent().unwrap_or(root);
        let slash = if folder.is_empty() { "" } else { "/" };
        let case_rel = format!("{folder}{slash}{name}.{ext}");
        let (mesh_rel, recipe_rel) = (format!("meshes/{name}.rcfdmesh"), format!("meshes/{name}.recipe.json"));
        for (dir, prefix, exts) in [
            (base.to_path_buf(), format!("{folder}{slash}"), ["toml", "json"]),
            (root.join("meshes"), "meshes/".to_string(), ["rcfdmesh", "recipe.json"]),
        ] {
            if let Some(other) = taken(&dir, &exts.map(|e| format!("{name}.{e}"))) {
                return Err(at(
                    REFUSED,
                    "name",
                    format!("{prefix}{other} exists; give another name"),
                ));
            }
        }
        let src = Source {
            text,
            is_json,
            solid: !is_json && is_solid(text),
            base,
            sandbox: Some(root),
            max_cells: self.max_cells,
        };
        let up = "../".repeat(norm.matches('/').count());
        let t = translate(&src, &format!("{up}{mesh_rel}"))?;
        let mesh_path = self.project.resolve(&mesh_rel).map_err(perr)?;
        let recipe_path = self.project.resolve(&recipe_rel).map_err(perr)?;
        let case_file = (case_rel.clone(), t.text.clone());
        let files = self
            .write_new_files(
                &t.mesh,
                &t.recipe,
                (&mesh_rel, &recipe_rel, &mesh_path, &recipe_path),
                Some(&case_file),
            )
            .map_err(|e| RpcError {
                message: e.message.replacen("build_mesh", TOOL, 1),
                ..e
            })?;
        let origin = self.origin(TOOL, reason);
        let line = match &t.flow_mesh {
            Some(m) => built_line(&mesh_rel, &recipe_rel, &t.family, &files[..2], m),
            None => {
                let mut line = t.counts.clone();
                line.insert("path".into(), json!(mesh_rel));
                line.insert("recipe".into(), json!(recipe_rel));
                line.insert("family".into(), json!(t.family));
                line.insert("files".into(), json!(files[..2]));
                line
            }
        };
        append(root, "mesh_built", &origin, line);
        let hash = hash_bytes(t.text.as_bytes());
        let mut line = Map::new();
        line.insert("path".into(), json!(case_rel));
        line.insert("hash".into(), json!(hash));
        line.insert("bytes".into(), json!(t.text.len()));
        line.insert("from".into(), json!(format!("{TOOL} {norm}")));
        line.insert("data_files".into(), json!([]));
        append(root, "case_created", &origin, line);
        // F-1034 D2: the write stands without its revision, as in new_case
        let _ = crate::revisions::keep(root, t.text.as_bytes());
        let mut v = json!({
            "case": case_rel, "hash": hash, "from": norm, "family": t.family, "mesh": mesh_rel, "recipe": recipe_rel,
            "mesh_file": format!("{up}{mesh_rel}"), "removed": t.removed, "files": files,
        });
        if let Some(o) = v.as_object_mut() {
            o.extend(t.counts);
        }
        Ok(v)
    }
}
