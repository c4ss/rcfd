//! The build recipe behind a case's mesh file (F-1099, ADR 1343 D1): what refining, the coarse pre-solve and the cell
//! estimates need of a mesh that `build_mesh` wrote.
//!
//! The recipe of a native mesh file records the family and every parameter. For a family of [`crate::refine::count_keys`] the
//! family is the generator's name and the parameters are its `mesh` keys (`nu` is `physics.nu`; ADR 0999 D2), so the
//! recipe is a generator case again, and the code of the generator path serves the file. Only reads.

use crate::case::{Case, Diagnostic};
use crate::refine::count_keys;
use rcfd_mesh::Mesh;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The recipe of a case's built mesh.
#[derive(Debug, Clone)]
pub struct Built {
    /// The build family, which is the generator's name.
    pub family: String,
    /// The step's parameters as recorded: `{p: {"value", "default"}}`.
    pub params: Map<String, Value>,
    /// The generator case of the recipe: the mesh section alone, and `physics.nu` where the family has `nu`.
    pub case: Case,
}

/// The one build step of a mesh file's recipe, for any family.
#[derive(Debug, Clone)]
pub struct Step {
    /// The build family.
    pub family: String,
    /// The parameters as recorded: `{p: {"value", "default"}}`.
    pub params: Map<String, Value>,
    /// The files that the mesh was made from, `[{path, hash}]`; null for a family that reads none.
    pub sources: Value,
    /// The file's `recipe_counts`.
    counts: BTreeMap<String, u64>,
}

/// The mesh file that `case` names, when it is a file inside the case's sandbox and not a mesh recipe.
pub(crate) fn file_of(case: &Case) -> Option<PathBuf> {
    let text = |p: &str| case.get(p).ok().and_then(|v| v.as_str().map(String::from));
    if text("mesh.source")? != "file" {
        return None;
    }
    let file = text("mesh.file").filter(|f| !f.is_empty())?;
    if let Some(root) = &case.sandbox {
        if crate::case::outside_sandbox(root, &case.base_dir, &file).is_some() {
            return None;
        }
    }
    // `join` keeps an absolute file as it is
    let path = case.base_dir.join(&file);
    if rcfd_io::recipe::is_recipe(Path::new(&file)) || !path.is_file() {
        return None;
    }
    Some(path)
}

/// Whether `file` has the ending of a Gmsh script (F-1572).
pub fn is_script(file: &str) -> bool {
    file.rsplit_once('.')
        .is_some_and(|(_, e)| e.eq_ignore_ascii_case("geo"))
}

impl Step {
    /// The script `(path, hash)` of a mesh that a Gmsh script made (F-1572, ADR 1758 D9).
    pub fn script(&self) -> Option<(&str, &str)> {
        let s = self.sources.get(0)?;
        let path = s["path"].as_str().filter(|p| is_script(p))?;
        Some((path, s["hash"].as_str()?))
    }
}

/// The build step of `case`'s mesh file. `None` for a generator, a file outside the case's sandbox and a file without a
/// build recipe of one step.
pub fn step(case: &Case) -> Option<Step> {
    let path = file_of(case)?;
    let (recipe, counts) = rcfd_io::native_mesh::read_recipe(&path)?;
    let steps = recipe["steps"].as_array().filter(|s| s.len() == 1)?;
    if recipe["form"] != 1 || steps[0]["kind"] != "build" {
        return None;
    }
    Some(Step {
        family: steps[0]["family"].as_str()?.to_string(),
        params: steps[0]["params"].as_object()?.clone(),
        sources: steps[0]["sources"].clone(),
        counts,
    })
}

/// The recipe of `case`'s mesh file as a generator case. `None` where [`step`] gives none, for a family whose cells other
/// settings count, and for a recipe whose counts are not the file's `recipe_counts`: such a case is treated as any mesh
/// file.
pub fn of(case: &Case) -> Option<Built> {
    let Step {
        family, params, counts, ..
    } = step(case)?;
    let keys = count_keys(&family)?;
    let case = generator_case(&family, &params)?;
    let same = keys
        .iter()
        .all(|k| params.get(*k).and_then(|v| v["value"].as_u64()) == counts.get(*k).copied());
    if !same || !counts.keys().all(|k| keys.contains(&k.as_str())) {
        return None;
    }
    Some(Built { family, params, case })
}

/// The build parameters `params` of `family` as a generator case: the mesh section alone, and `physics.nu` where the
/// family has `nu`.
pub(crate) fn generator_case(family: &str, params: &Map<String, Value>) -> Option<Case> {
    let mut mesh = Map::new();
    mesh.insert("source".into(), json!("generator"));
    mesh.insert("generator".into(), json!(family));
    let mut value = json!({});
    for (p, v) in params {
        let v = v.get("value")?.clone();
        match p.as_str() {
            "nu" => value["physics"] = json!({ "nu": v }),
            // ADR 1361 D7: the one parameter that is a key of a table of its own
            "section" => {
                mesh.insert("box_3d".into(), json!({ "section": v }));
            }
            _ => {
                mesh.insert(p.clone(), v);
            }
        }
    }
    value["mesh"] = Value::Object(mesh);
    Case::from_json(&value).ok()
}

/// [`of`] for a cell count: none where the case excludes zones, since its run has fewer cells than the file (D4).
pub fn counted(case: &Case) -> Option<Built> {
    of(case).filter(|_| crate::mesh_exclude::zones(case).is_empty())
}

/// The mesh of `recipe` (a [`Built::case`], its counts changed or not) in the place of `case`'s mesh file: built in memory,
/// then taken through every step the file would be.
pub fn mesh_in_place(case: &Case, recipe: &Case) -> Result<Mesh, Vec<Diagnostic>> {
    let mesh = crate::sim::build_mesh(recipe)?;
    let mesh = crate::sim::finish_file_mesh(case, mesh)?;
    let mesh = crate::mesh_exclude::apply(case, mesh)?;
    crate::mesh_transform::apply(case, mesh)
}
