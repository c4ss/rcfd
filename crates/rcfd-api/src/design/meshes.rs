//! A build parameter as the target of a design parameter (F-1292, ADR 1371): the path `recipe:<mesh>.<param>` of
//! [`crate::study::variant`]. Every candidate then has a mesh file of its own, built and checked before any of its
//! conditions runs; a candidate whose mesh does not build or fails the mesh check is a failed one, never run on another
//! mesh.

use super::study::StudyDef;
use crate::built::{self, Step};
use crate::case::Case;
use crate::study::variant::{normalised, recorded, PREFIX};
use crate::study::VariantMeshes;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// A builder that the evaluators of a study share.
pub type Builder = Arc<dyn VariantMeshes + Send>;

/// Why a study with a build parameter has no evaluator without a [`Builder`].
pub const NO_BUILDER: &str =
    "a recipe: target needs build_mesh, which only a project gives; use rcfd-mcp --project on the project of the base case";

/// Whether `path` names a build parameter.
pub fn is_build(path: &str) -> bool {
    path.starts_with(PREFIX)
}

/// Whether a parameter of `def` has a build parameter among its targets.
pub fn varies(def: &StudyDef) -> bool {
    targets(def).any(|(_, path)| is_build(path))
}

/// Every target: the parameter's name and the path.
fn targets(def: &StudyDef) -> impl Iterator<Item = (&str, &str)> {
    def.params
        .iter()
        .flat_map(|p| p.targets.iter().map(|t| (p.name.as_str(), t.path.as_str())))
}

/// Why the build parameters of `def` do not fit `base` (ADR 1371 D1); nothing is built.
pub fn check(base: &Case, def: &StudyDef) -> Result<(), String> {
    let chooses = |path: &str| matches!(path, "mesh" | "mesh.file" | "mesh.source");
    for c in &def.conditions {
        if let Some((path, _)) = c.set.iter().find(|(p, _)| is_build(p)) {
            return Err(format!(
                "condition '{}': {path}: a build parameter is a design parameter, not a condition",
                c.label
            ));
        }
    }
    if !varies(def) {
        return Ok(());
    }
    for (name, path) in targets(def) {
        if let Some(rest) = path.strip_prefix(PREFIX) {
            recorded(base, rest).map_err(|e| format!("parameter '{name}': {path}: {e}"))?;
        } else if chooses(path) {
            return Err(format!(
                "parameter '{name}': {path} and a {PREFIX} target both choose the mesh file; keep one of them"
            ));
        }
    }
    for c in &def.conditions {
        if let Some((path, _)) = c.set.iter().find(|(p, _)| chooses(p)) {
            return Err(format!(
                "condition '{}': {path} and a {PREFIX} target both choose the mesh file; keep one of them",
                c.label
            ));
        }
    }
    Ok(())
}

/// What the signature of a study with a build parameter holds beside the base case's fingerprint, which has only the mesh
/// file's name (D7): the family and parameters of the base mesh.
pub fn base_recipe(base: &Case) -> Value {
    built::step(base).map_or(Value::Null, |s| {
        let mut v = json!({"family": s.family, "params": s.params});
        // ADR 1758 D9: another script gives other meshes for the same numbers
        if let Some((_, hash)) = s.script() {
            v["script"] = json!(hash);
        }
        v
    })
}

/// A candidate's mesh once it was asked for.
#[derive(Debug, Clone)]
struct Made {
    /// The value of `mesh` in the store and the ledger (D5).
    record: Value,
    /// Why the candidate has no usable mesh.
    failure: Option<String>,
}

/// The mesh files of a study's candidates (D3). Clones share what was built.
#[derive(Clone)]
pub struct CandidateMeshes {
    base: Case,
    step: Step,
    builder: Builder,
    made: Arc<Mutex<BTreeMap<String, Made>>>,
}

impl std::fmt::Debug for CandidateMeshes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CandidateMeshes")
            .field("family", &self.step.family)
            .finish_non_exhaustive()
    }
}

/// `recipe:<mesh>.<param> = <value>` of each build parameter.
fn named(set: &[(String, String, Value)]) -> String {
    set.iter()
        .map(|(path, _, v)| format!("{path} = {v}"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl CandidateMeshes {
    /// The meshes of the candidates of `base`, or why `builder` cannot build for it.
    pub fn new(base: &Case, builder: Builder) -> Result<CandidateMeshes, String> {
        let step = built::step(base).ok_or("the base case's mesh has no build recipe")?;
        builder.place(base, &step, &[])?;
        Ok(CandidateMeshes {
            base: base.clone(),
            step,
            builder,
            made: Arc::default(),
        })
    }

    /// The build parameters of candidate `x`: path, parameter, value.
    fn set(&self, def: &StudyDef, x: &[f64]) -> Result<Vec<(String, String, Value)>, String> {
        let mut out = Vec::new();
        for (p, &v) in def.params.iter().zip(x) {
            for t in &p.targets {
                let Some(rest) = t.path.strip_prefix(PREFIX) else {
                    continue;
                };
                let old = recorded(&self.base, rest).map_err(|e| format!("parameter '{}': {}: {e}", p.name, t.path))?;
                let new = serde_json::Number::from_f64(t.scale * v + t.offset).map_or(Value::Null, Value::Number);
                let param = rest.rsplit_once('.').map_or(rest, |(_, p)| p);
                out.push((t.path.clone(), param.to_string(), normalised(&old, new)));
            }
        }
        Ok(out)
    }

    /// The value of `mesh.file` for candidate `x`, its build parameters by name and in words. Nothing is built.
    #[allow(clippy::type_complexity)]
    fn place(&self, def: &StudyDef, x: &[f64]) -> Result<(String, Vec<(String, Value)>, String), String> {
        let set = self.set(def, x)?;
        let what = named(&set);
        let set: Vec<(String, Value)> = set.into_iter().map(|(_, p, v)| (p, v)).collect();
        let file = self
            .builder
            .place(&self.base, &self.step, &set)
            .map_err(|e| format!("the mesh of {what}: {e}"))?;
        Ok((file, set, what))
    }

    /// The settings that name the mesh of candidate `x` in its case (D2). Nothing is built.
    pub fn settings(&self, def: &StudyDef, x: &[f64]) -> Result<Vec<(String, Value)>, String> {
        let mut out = vec![("mesh.file".to_string(), json!(self.place(def, x)?.0))];
        // `recipe:<mesh>` of a parametric study in the base case names the base's mesh
        if !self.base.tree.names("study.parameters").unwrap_or_default().is_empty() {
            out.push(("study.parameters".into(), json!({})));
        }
        Ok(out)
    }

    /// Make sure that the mesh of candidate `x` is there and passes the mesh check, once per file (D3); else the failure of
    /// the candidate (D4).
    pub fn ready(&self, def: &StudyDef, x: &[f64]) -> Result<(), String> {
        let (file, set, what) = self.place(def, x)?;
        // one candidate at a time: two may have one mesh
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        if !made.contains_key(&file) {
            let m = self.make(&file, &set, &what);
            made.insert(file.clone(), m);
        }
        made[&file].failure.clone().map_or(Ok(()), Err)
    }

    /// What [`Self::ready`] made for candidate `x` (D5); `None` before it.
    pub fn record(&self, def: &StudyDef, x: &[f64]) -> Option<Value> {
        let (file, ..) = self.place(def, x).ok()?;
        let made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        made.get(&file).map(|m| m.record.clone())
    }

    /// The refusal of candidate `x`'s mesh by its recipe's counts, before it is built (F-1359, ADR 1439 D4). What
    /// [`Self::record`] then gives has the count and no hash. None where the counts give no estimate.
    pub fn over_limit(&self, def: &StudyDef, x: &[f64], max_cells: usize) -> Option<String> {
        if max_cells == usize::MAX || !crate::mesh_exclude::zones(&self.base).is_empty() {
            return None;
        }
        let (file, set, _) = self.place(def, x).ok()?;
        let params = self.params(&set);
        let cells = crate::mesh_preview::cell_estimate(&built::generator_case(&self.step.family, &params)?)?;
        let message = crate::mesh_preview::over_limit(cells, max_cells)?;
        let record = json!({"file": file, "recipe": {"family": self.step.family, "params": params}, "cells": cells});
        let failure = Some(message.clone());
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        made.insert(file, Made { record, failure });
        Some(message)
    }

    /// The recipe's parameters with a candidate's values.
    fn params(&self, set: &[(String, Value)]) -> Map<String, Value> {
        let mut params = self.step.params.clone();
        for (p, v) in set {
            params.insert(p.clone(), json!({"value": v, "default": false}));
        }
        params
    }

    fn make(&self, file: &str, set: &[(String, Value)], what: &str) -> Made {
        let params = self.params(set);
        let mut record = json!({"file": file, "recipe": {"family": self.step.family, "params": params}});
        let failure = self.build(file, set, what, &mut record).err();
        Made { record, failure }
    }

    fn build(&self, file: &str, set: &[(String, Value)], what: &str, record: &mut Value) -> Result<(), String> {
        let got = self.builder.build(&self.base, &self.step, set)?;
        if got != file {
            return Err(format!("the mesh of {what} is {file}, but {got} was built"));
        }
        let path = self.base.base_dir.join(file);
        let unread = |e: String| format!("{file} ({what}) does not read: {e}");
        let (recipe, _) =
            rcfd_io::native_mesh::read_recipe(&path).ok_or_else(|| unread("it has no build recipe".into()))?;
        record["recipe"] = json!({
            "family": recipe["steps"][0]["family"], "params": recipe["steps"][0]["params"],
        });
        let mesh = rcfd_io::native_mesh::read_file(&path)
            .map_err(|e| unread(e.to_string()))?
            .mesh
            .ok_or_else(|| unread("it has no finite-volume mesh".into()))?;
        record["content_hash"] = json!(format!("{:016x}", mesh.content_hash()));
        record["cells"] = json!(mesh.n_cells());
        record["bytes"] = json!(std::fs::metadata(&path).map_or(0, |m| m.len()));
        let q = rcfd_mesh::quality::check_mesh(&mesh);
        if !q.is_ok() {
            return Err(format!(
                "{file} ({what}) fails the mesh checks: {}",
                q.errors.join("; ")
            ));
        }
        Ok(())
    }
}
