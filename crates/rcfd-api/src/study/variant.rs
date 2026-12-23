//! A build parameter as the variable of a study (F-1101, ADR 1355): the path `recipe:<mesh>.<param>`, the parameter
//! `<param>` of the recipe of the case's built mesh `<mesh>`. Each design point then runs on a mesh file of its own
//! parameters, which the caller's [`VariantMeshes`] builds: `build_mesh` is a layer above this crate.

use super::{diag, exit, Parameter, Plan, Point};
use crate::built::{self, Step};
use crate::case::{Case, Diagnostic};
use serde_json::{json, Value};
use std::path::Path;

/// What the path of a build parameter starts with.
pub const PREFIX: &str = "recipe:";

/// Names and builds the mesh files of a study's variants (ADR 1355 D3). `base` is the study's case and `step` the build
/// step of its mesh file's recipe; `set` holds the point's build parameters. Both give the value of `mesh.file` for the
/// variant's case, the same one.
pub trait VariantMeshes: Sync {
    /// The variant's file name. Nothing is built or written; an empty `set` asks whether files can be built for `base`.
    fn place(&self, base: &Case, step: &Step, set: &[(String, Value)]) -> Result<String, String>;
    /// Make sure the variant's file is there and holds the mesh of exactly these parameters, or say by name why not.
    fn build(&self, base: &Case, step: &Step, set: &[(String, Value)]) -> Result<String, String>;
}

/// The builder of a study's run with the base's build step, read once.
pub(super) struct Maker<'a> {
    pub step: Step,
    pub meshes: &'a dyn VariantMeshes,
}

/// The name of `case`'s mesh file: without its folder and extension.
fn mesh_name(case: &Case) -> Option<String> {
    let file = case.get("mesh.file").ok()?;
    Some(Path::new(file.as_str()?).file_stem()?.to_str()?.to_string())
}

/// The value recorded for the build parameter that `path` (without [`PREFIX`]) names in `case`, or why there is none.
pub(crate) fn recorded(case: &Case, path: &str) -> Result<Value, String> {
    let Some((mesh, param)) = path.rsplit_once('.').filter(|(m, p)| !m.is_empty() && !p.is_empty()) else {
        return Err(format!("expected {PREFIX}<mesh>.<param>, got '{PREFIX}{path}'"));
    };
    let Some(step) = built::step(case) else {
        return Err(format!(
            "{PREFIX}{path} needs a case whose mesh.file is a mesh that build_mesh wrote; this case's mesh has no build recipe"
        ));
    };
    let name = mesh_name(case).unwrap_or_default();
    if name != mesh {
        return Err(format!("the case's mesh is '{name}', not '{mesh}'"));
    }
    match step.params.get(param).and_then(|v| v.get("value")) {
        Some(v) => Ok(v.clone()),
        None => Err(format!(
            "unknown parameter '{param}' of family {}; valid: {}",
            step.family,
            step.params.keys().cloned().collect::<Vec<_>>().join(", ")
        )),
    }
}

/// A sweep value as the recipe stores it: a whole number for a parameter recorded as an integer is an integer.
pub(crate) fn normalised(recorded: &Value, v: Value) -> Value {
    match v.as_f64() {
        Some(x) if (recorded.is_i64() || recorded.is_u64()) && x.fract() == 0.0 && x.abs() < 9.0e15 => json!(x as i64),
        _ => v,
    }
}

/// The parameters that choose the mesh file themselves beside a build parameter.
pub(super) fn conflicts(params: &[Parameter]) -> Vec<Diagnostic> {
    if !params.iter().any(|p| p.path.starts_with(PREFIX)) {
        return Vec::new();
    }
    params
        .iter()
        .filter(|p| matches!(p.path.as_str(), "mesh" | "mesh.file" | "mesh.source"))
        .map(|p| {
            diag(
                format!("study.parameters.{}.path", p.name),
                format!(
                    "'{}' and a {PREFIX} parameter both choose the mesh file; sweep one of them",
                    p.path
                ),
            )
        })
        .collect()
}

impl Plan {
    /// Whether a parameter of the study is a build parameter, so that its run needs a [`VariantMeshes`].
    pub fn varies_a_recipe(&self) -> bool {
        self.first_recipe().is_some()
    }

    /// The first build parameter's name.
    fn first_recipe(&self) -> Option<&str> {
        self.params
            .iter()
            .find(|p| p.path.starts_with(PREFIX))
            .map(|p| p.name.as_str())
    }

    /// The build parameters of `point`: `(<param>, value)`.
    fn recipe_set(&self, point: &Point) -> Vec<(String, Value)> {
        point
            .values
            .iter()
            .filter_map(|(n, v)| {
                let rest = self.path_of(n).strip_prefix(PREFIX)?;
                Some((rest.rsplit_once('.')?.1.to_string(), v.clone()))
            })
            .collect()
    }

    /// The [`Maker`] of a run of `base`: none for a study without a build parameter, an error where the meshes cannot be
    /// built.
    pub(super) fn maker<'a>(
        &self,
        base: &Case,
        meshes: Option<&'a dyn VariantMeshes>,
    ) -> Result<Option<Maker<'a>>, Vec<Diagnostic>> {
        let Some(name) = self.first_recipe() else {
            return Ok(None);
        };
        let at = |m: String| vec![diag(format!("study.parameters.{name}.path"), m)];
        let meshes = meshes.ok_or_else(|| {
            at("a build parameter needs build_mesh, which this caller does not give; use rcfd study on a case of a project".into())
        })?;
        let step = built::step(base).ok_or_else(|| at("the case's mesh has no build recipe".into()))?;
        meshes.place(base, &step, &[]).map_err(at)?;
        Ok(Some(Maker { step, meshes }))
    }
}

/// The value of `mesh.file` for the case of `point`, without building it; `None` for a study without a build parameter.
pub(super) fn placed(
    base: &Case,
    plan: &Plan,
    point: &Point,
    maker: Option<&Maker>,
) -> Result<Option<String>, (u8, String)> {
    match maker {
        Some(m) => m
            .meshes
            .place(base, &m.step, &plan.recipe_set(point))
            .map(Some)
            .map_err(|e| (exit::INVALID, e)),
        None => Ok(None),
    }
}

/// Build the mesh file of `point`, whose case names `file`. An error fails the point: no other mesh takes its place
/// (ADR 1355 D4, D5).
pub(super) fn build(base: &Case, plan: &Plan, point: &Point, maker: &Maker, file: &str) -> Result<(), String> {
    let got = maker.meshes.build(base, &maker.step, &plan.recipe_set(point))?;
    if got == file {
        Ok(())
    } else {
        Err(format!("the variant's mesh is {file}, but {got} was built"))
    }
}

/// Name `file` in the case of a point and take the study's parameters out of it: `recipe:<mesh>` names the base's mesh
/// (D6).
pub(super) fn name_mesh(case: &mut Case, file: &str) -> Result<(), String> {
    case.set("mesh.file", json!(file))
        .map_err(|e| format!("mesh.file: {e}"))?;
    case.set("study.parameters", json!({}))
        .map_err(|e| format!("study.parameters: {e}"))
}
