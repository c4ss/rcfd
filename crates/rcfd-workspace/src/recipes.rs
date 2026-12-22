//! `define_region` (F-1027, ADR 0946 D7): append one step to a mesh recipe `meshes/<name>.recipe.json`
//! (`rcfd_io::recipe`), creating the recipe over a mesh of `meshes/` when it does not exist yet.
//!
//! The recipe with the step appended is built first (source hash checked, every step applied); only if that succeeds is
//! it written, by the write rule (`rcfd_project::atomic::replace_if_hash_with`: the edit lock, the base hash, one line of
//! `.rcfd/edits.jsonl` naming `define_region`, the actor, the reason, the step and the region). A refusal is error 1003
//! with the place in the recipe as a JSON pointer in `data.diagnostics`; a stale base hash is error 1200; in both,
//! nothing is written. The reply carries the new region's entry of the region inventory (`crate::inventory`).

use crate::inventory::{inventory, Frame, Tags};
use crate::journal::reason_arg;
use crate::{err, project_error as perr, str_arg, RpcError, Workspace, PARAMS, REFUSED, VALIDATION};
use rcfd_io::recipe::{self, Recipe};
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Value};

/// The refusal of a recipe that does not build: 1003 with the pointer and message in `data.diagnostics`.
fn refused(e: &recipe::RecipeError) -> RpcError {
    RpcError {
        code: VALIDATION,
        message: format!("define_region: {e}; nothing was written"),
        data: Some(json!({"diagnostics": [{"path": e.at, "message": e.message}]})),
    }
}

/// The frame of the inventory entry: the step's selector's `axis` and `origin` where it has them, else +z through 0.
fn frame_of(step: &Value) -> Frame {
    let v = |k: &str, d: [f64; 3]| -> [f64; 3] {
        match step["select"][k].as_array() {
            Some(a) if a.len() == 3 => [
                a[0].as_f64().unwrap_or(d[0]),
                a[1].as_f64().unwrap_or(d[1]),
                a[2].as_f64().unwrap_or(d[2]),
            ],
            _ => d,
        }
    };
    Frame::new(v("axis", [0.0, 0.0, 1.0]), v("origin", [0.0; 3]))
        .or_else(|| Frame::new([0.0, 0.0, 1.0], [0.0; 3]))
        .expect("the +z frame")
}

impl Workspace {
    /// `define_region` (ADR 0946 D7).
    pub fn define_region(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let given = str_arg(args, "recipe");
        let path = self.project.resolve(given).map_err(perr)?;
        let rel = self.rel(&path);
        let name_ok = rel.starts_with("meshes/") && !rel["meshes/".len()..].contains('/') && recipe::is_recipe(&path);
        if !name_ok {
            return Err(err(
                REFUSED,
                format!("define_region: recipe '{rel}' is not meshes/<name>.recipe.json; nothing was written"),
            ));
        }
        if path.is_dir() {
            return Err(err(REFUSED, format!("define_region: {rel} is a directory")));
        }
        let Some(step) = args.get("step").filter(|s| s.is_object()) else {
            return Err(err(PARAMS, "step: one recipe step {kind, name, ...}"));
        };
        let source_arg = args.get("source").and_then(Value::as_str);
        let base = args.get("base_hash").and_then(Value::as_str);
        let exists = path.exists();
        let mut rec = if exists {
            let bytes = atomic::read(&path).map_err(perr)?;
            if base.is_none() {
                return Err(err(
                    PARAMS,
                    format!(
                        "base_hash: {rel} exists; give the hash read_project_file returned (now {})",
                        hash_bytes(&bytes)
                    ),
                ));
            }
            let text =
                std::str::from_utf8(&bytes).map_err(|e| err(VALIDATION, format!("{rel} is not UTF-8 text ({e})")))?;
            let rec = recipe::parse(text).map_err(|(at, message)| {
                refused(&recipe::RecipeError {
                    file: rel.clone(),
                    at,
                    message,
                })
            })?;
            if let Some(s) = source_arg {
                let sp = self.project.resolve(s).map_err(perr)?;
                let want = self.rel(&recipe::source_file(&path, &rec));
                if self.rel(&sp) != want {
                    return Err(err(
                        REFUSED,
                        format!("define_region: source '{s}' is not the recipe's source {want}; nothing was written"),
                    ));
                }
            }
            rec
        } else {
            if base.is_some() {
                return Err(err(
                    PARAMS,
                    format!("base_hash: {rel} does not exist yet; leave base_hash out to create it"),
                ));
            }
            let Some(s) = source_arg else {
                return Err(err(
                    PARAMS,
                    format!("source: {rel} does not exist yet; name the mesh of meshes/ it is made over"),
                ));
            };
            let sp = self.project.resolve(s).map_err(perr)?;
            let srel = self.rel(&sp);
            if !srel.starts_with("meshes/") || recipe::is_recipe(&sp) || !sp.exists() {
                return Err(err(
                    REFUSED,
                    format!("define_region: source '{srel}' is not a mesh under meshes/; nothing was written"),
                ));
            }
            let hash = recipe::source_hash(&sp).map_err(|m| err(VALIDATION, format!("define_region: {m}")))?;
            Recipe {
                source_path: srel["meshes/".len()..].to_string(),
                source_hash: hash,
                steps: Vec::new(),
            }
        };
        rec.steps.push(step.clone());
        let text = rec.to_text();
        let mesh = recipe::build(&path, &text).map_err(|mut e| {
            e.file = rel.clone();
            refused(&e)
        })?;
        let n = rec.steps.len();
        let kind = step["kind"].as_str().unwrap_or_default();
        let name = step["name"].as_str().unwrap_or_default();
        let entity = if kind == "cell_zone" { "cell_zone" } else { "patch" };
        let (_, regions) = inventory(&mesh, &frame_of(step), &Tags::default());
        let region = regions
            .into_iter()
            .find(|r| r["entity"] == entity && r["name"] == name)
            .unwrap_or(Value::Null);
        let mut extra = self.origin("define_region", reason).fields();
        extra.insert("step".into(), json!(n - 1));
        extra.insert("region".into(), json!({"entity": entity, "name": name}));
        let r = atomic::replace_if_hash_with(
            self.project.root(),
            &rel,
            base.filter(|_| exists),
            text.as_bytes(),
            "define_region",
            extra,
        )
        .map_err(perr)?;
        // the write is accepted: its bytes are a revision (F-1034, ADR 1250)
        let _ = crate::revisions::keep(self.project.root(), text.as_bytes());
        Ok(json!({
            "path": r.rel,
            "created": !exists,
            "old_hash": r.old_hash,
            "new_hash": r.new_hash,
            "steps": n,
            "source": {"path": format!("meshes/{}", rec.source_path), "hash": rec.source_hash},
            "region": region,
        }))
    }
}
