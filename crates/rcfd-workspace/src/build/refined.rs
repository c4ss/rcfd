//! F-1099 (ADR 1343 D2): `refine_case_mesh` of a case on a built mesh. The mesh is built again from its recorded recipe with
//! every count doubled, written beside the others as `meshes/<stem>_x2.rcfdmesh` with its recipe, and named by the case
//! through `edit_case`'s rule. A refusal leaves no file.

use super::{build_family, built_line, case_key, cells_of, recipe_text, refused, Built};
use crate::journal::append;
use crate::meshes::check_mesh_name;
use crate::{err, project_error as perr, RpcError, Workspace, REFUSED};
use rcfd_api::case::Case;
use rcfd_api::facts;
use rcfd_api::refine::{self, Refinement};
use rcfd_project::atomic;
use serde_json::{json, Map, Value};
use std::path::Path;

/// The stem of the refined file: `a` gives `a_x2`, `a_x2` gives `a_x4`.
fn refined_stem(stem: &str) -> String {
    let last = stem
        .rsplit_once("_x")
        .and_then(|(s, n)| Some((s, n.parse::<u32>().ok()?, n)))
        .filter(|(s, k, n)| !s.is_empty() && *k >= 2 && k.is_power_of_two() && *n == k.to_string());
    match last.and_then(|(s, k, _)| Some((s, k.checked_mul(2)?))) {
        Some((s, k)) => format!("{s}_x{k}"),
        None => format!("{stem}_x2"),
    }
}

/// The parameters that build a recorded mesh again: those the recipe records as given and those whose recorded default is
/// no longer the default.
pub(super) fn given_again(params: &Map<String, Value>) -> Map<String, Value> {
    let now = Case::new();
    params
        .iter()
        .filter(|(p, v)| v["default"] != true || now.get(&case_key(p)).ok().as_ref() != v.get("value"))
        .map(|(p, v)| (p.clone(), v["value"].clone()))
        .collect()
}

/// The parameters of the refined build: the recorded ones and the doubled counts.
fn refined_params(params: &Map<String, Value>, r: &Refinement) -> Map<String, Value> {
    let mut out = given_again(params);
    for e in &r.edits {
        out.insert(e.path.trim_start_matches("mesh.").to_string(), json!(e.after));
    }
    out
}

impl Workspace {
    /// The refinement of the case file `rel`, read as `case` with the recipe `b` of its mesh file; `base` is the hash the
    /// caller read.
    pub(crate) fn refine_built_mesh(
        &self,
        (rel, path): (&str, &Path),
        case: &Case,
        b: &rcfd_api::built::Built,
        factor: u64,
        base: &str,
        reason: Option<String>,
    ) -> Result<Value, RpcError> {
        self.within_limit(rel, rcfd_api::mesh_preview::mesh_cells(&b.case))?;
        let r = refine::built_refinement(case, b, factor).map_err(|e| crate::facts::refine_error(rel, e))?;
        let old = case
            .get("mesh.file")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        let stem = Path::new(&old).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        let name = refined_stem(stem);
        check_mesh_name(&name, None)
            .map_err(|m| err(REFUSED, format!("{rel}: the refined mesh would be '{name}': {m}")))?;
        let mesh_rel = format!("meshes/{name}.rcfdmesh");
        let recipe_rel = format!("meshes/{name}.recipe.json");
        let up = "../".repeat(rel.matches('/').count());
        let new = format!("{up}{mesh_rel}");
        let mut edit = json!({"path": rel, "base_hash": base, "set": {"mesh.file": new}});
        if let Some(why) = &reason {
            edit["reason"] = json!(why);
        }
        // a case changed since it was read is refused by the edit (1200), before a mesh is built
        if !rcfd_project::records::hash_matches(base, &atomic::read(path).map_err(perr)?) {
            return self.edit_case(&edit);
        }
        let params = refined_params(&b.params, &r);
        self.within_limit(&format!("{rel}: the refined mesh"), cells_of(&b.family, &params))?;
        let built = build_family(&b.family, &params).map_err(|l| refused(&format!("{rel}: the refined mesh"), l))?;
        let mesh_path = self.project.resolve(&mesh_rel).map_err(perr)?;
        let recipe_path = self.project.resolve(&recipe_rel).map_err(perr)?;
        let reused = self.holds(&built, &mesh_path, &recipe_path)?;
        let files = match reused {
            true => Vec::new(),
            false if mesh_path.exists() || recipe_path.exists() => {
                return Err(err(
                    REFUSED,
                    format!(
                        "{rel}: {mesh_rel} or its recipe exists and is not this refinement; move it away or build the \
                         finer mesh with build_mesh under another name"
                    ),
                ))
            }
            false => self.write_built(&built, (&mesh_rel, &recipe_rel, &mesh_path, &recipe_path))?,
        };
        let written = match self.edit_case(&edit) {
            Ok(w) => w,
            Err(e) => {
                if !reused {
                    // the two files this call has just written, which nothing names
                    let _ = std::fs::remove_file(&mesh_path);
                    let _ = std::fs::remove_file(&recipe_path);
                }
                return Err(e);
            }
        };
        if !reused {
            append(
                self.project.root(),
                "mesh_built",
                &self.origin("refine_case_mesh", reason),
                built_line(&mesh_rel, &recipe_rel, &b.family, &files, &built.mesh),
            );
        }
        let mut out = r.to_json();
        out["counts"] = out["edits"].take();
        out["edits"] = json!([{"path": "mesh.file", "before": old, "after": new}]);
        out["mesh"] = json!({"path": mesh_rel, "recipe": recipe_rel, "family": b.family, "reused": reused});
        let (budgets, from) = self.budgets();
        out["memory_after"] = facts::memory_json(r.cells_after, &budgets, from);
        out["case"] = json!(rel);
        out["written"] = written;
        Ok(out)
    }

    /// Whether both files hold the bytes of `built`.
    fn holds(&self, built: &Built, mesh_path: &Path, recipe_path: &Path) -> Result<bool, RpcError> {
        let text = recipe_text(&built.recipe)?;
        let same = |p: &Path, want: &[u8]| std::fs::read(p).is_ok_and(|b| b == want);
        Ok(same(mesh_path, &built.bytes) && same(recipe_path, text.as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::refined_stem;

    #[test]
    fn a_refined_name_counts_the_factor() {
        for (a, b) in [("duct", "duct_x2"), ("duct_x2", "duct_x4"), ("duct_x4", "duct_x8")] {
            assert_eq!(refined_stem(a), b);
        }
        for a in ["duct_x3", "_x2", "duct_x02", "duct_x", "duct_x1", "x2"] {
            assert_eq!(refined_stem(a), format!("{a}_x2"));
        }
    }
}
