//! F-1068 (ADR 1028 D5): a motion's inertia about its axis through its origin taken from an element set of a solid case
//! file, `inertia_from = { solid_case = "...", set = "..." }` of ADR 0941's data model.
//!
//! [`parse`] reads the inline table, [`resolve`] loads and builds the solid case (relative to the folder of the case that
//! names it), takes the set's mass properties (`SolidCase::set_mass_properties`, which names a material without density)
//! and returns the moment of inertia about the axis through the origin by the parallel-axis rule
//! (`rcfd_fem::mass::MassProperties::inertia_about`). Every problem is a [`Diagnostic`] at the dotted key the caller
//! gives. No case key calls this yet: the flow case's `[motions]` table is F-1069 (ADR 1028, open question 1).

use crate::case::Diagnostic;
use crate::solid_case::SolidCase;
use rcfd_core::vec3::Vec3;
use serde_json::Value;
use std::path::Path;

/// The keys of the inline table.
const KEYS: [&str; 2] = ["solid_case", "set"];

/// `inertia_from = { solid_case, set }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InertiaFrom {
    /// The solid case file, relative to the folder of the case that names it.
    pub solid_case: String,
    /// An element set of the solid case's mesh.
    pub set: String,
}

fn at(path: String, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path,
        line: None,
        message: message.into(),
    }
}

/// Reads the inline table at the dotted key `key`: exactly the keys `solid_case` and `set`, each a non-empty string.
pub fn parse(value: &Value, key: &str) -> Result<InertiaFrom, Vec<Diagnostic>> {
    let Some(obj) = value.as_object() else {
        return Err(vec![at(
            key.to_string(),
            "expected a table { solid_case = \"<file>\", set = \"<element set>\" }",
        )]);
    };
    let mut errs = Vec::new();
    for k in obj.keys() {
        if !KEYS.contains(&k.as_str()) {
            errs.push(at(
                format!("{key}.{k}"),
                format!("unknown key (valid: {})", KEYS.join(", ")),
            ));
        }
    }
    let mut get = |k: &str, what: &str| match obj.get(k) {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        Some(_) => {
            errs.push(at(format!("{key}.{k}"), format!("expected {what}, a non-empty string")));
            String::new()
        }
        None => {
            errs.push(at(format!("{key}.{k}"), format!("required: {what}")));
            String::new()
        }
    };
    let solid_case = get("solid_case", "the solid case file");
    let set = get("set", "an element set of the solid case");
    if errs.is_empty() {
        Ok(InertiaFrom { solid_case, set })
    } else {
        Err(errs)
    }
}

fn summary(diags: &[Diagnostic]) -> String {
    diags
        .iter()
        .map(|d| {
            if d.path.is_empty() {
                d.message.clone()
            } else {
                format!("{}: {}", d.path, d.message)
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The files the solid case `case` reads, each with its key and as the case writes it: `mesh.file` and the `file` of each of
/// its superelements.
pub(crate) fn files_read(case: &SolidCase) -> Vec<(String, String)> {
    let settings = case.tree.to_json();
    let mut files = Vec::new();
    if settings["mesh"]["source"] == "file" {
        files.push(("mesh.file".to_string(), &settings["mesh"]["file"]));
    }
    for (name, e) in settings["superelements"].as_object().into_iter().flatten() {
        files.push((format!("superelements.{name}.file"), &e["file"]));
    }
    files
        .into_iter()
        .map(|(key, f)| (key, f.as_str().unwrap_or_default().to_string()))
        .collect()
}

/// The files the solid case `case` reads that lie outside `root`, each at its key (ADR 1303 D3, ADR 1310 D2).
pub fn files_outside(case: &SolidCase, root: &Path) -> Vec<Diagnostic> {
    files_read(case)
        .into_iter()
        .filter_map(|(key, f)| {
            let m = crate::case::outside_sandbox(root, &case.base_dir, &f)?;
            Some(at(key, m))
        })
        .collect()
}

/// The solid case `file` that a flow case in `case_dir` names. With a `sandbox`, the file, its `mesh.file` and the `file` of
/// each of its superelements must lie inside it, each asked before it is read (F-1261, ADR 1303 D3).
pub(crate) fn linked_case(case_dir: &Path, sandbox: Option<&Path>, file: &str) -> Result<SolidCase, Vec<Diagnostic>> {
    if let Some(m) = sandbox.and_then(|root| crate::case::outside_sandbox(root, case_dir, file)) {
        return Err(vec![at(String::new(), m)]);
    }
    let case = SolidCase::load(case_dir.join(file))?;
    let refused = sandbox.map(|root| files_outside(&case, root)).unwrap_or_default();
    if refused.is_empty() {
        Ok(case)
    } else {
        Err(refused)
    }
}

/// The moment of inertia about `axis` through `origin` of the set `spec.set` of the solid case `spec.solid_case`, read
/// relative to `case_dir`; problems are located at `<key>.solid_case` (the file cannot be read or does not build),
/// `<key>.set` (an unknown set, a material without density) or `<key>` (the axis or the origin).
pub fn resolve(
    case_dir: &Path,
    spec: &InertiaFrom,
    axis: Vec3,
    origin: Vec3,
    key: &str,
) -> Result<f64, Vec<Diagnostic>> {
    resolve_in(case_dir, None, spec, axis, origin, key)
}

/// [`resolve`] with the files read confined to `sandbox` when given; a file outside is refused at `<key>.solid_case`.
pub fn resolve_in(
    case_dir: &Path,
    sandbox: Option<&Path>,
    spec: &InertiaFrom,
    axis: Vec3,
    origin: Vec3,
    key: &str,
) -> Result<f64, Vec<Diagnostic>> {
    let file_err = |d: Vec<Diagnostic>| {
        vec![at(
            format!("{key}.solid_case"),
            format!("{}: {}", spec.solid_case, summary(&d)),
        )]
    };
    let case = linked_case(case_dir, sandbox, &spec.solid_case).map_err(file_err)?;
    let setup = case.build().map_err(file_err)?;
    let props = case
        .set_mass_properties(&setup, &spec.set)
        .map_err(|m| vec![at(format!("{key}.set"), format!("{}: {m}", spec.solid_case))])?;
    props
        .inertia_about(axis, origin)
        .map_err(|e| vec![at(key.to_string(), format!("the motion's axis and origin: {e}"))])
}
