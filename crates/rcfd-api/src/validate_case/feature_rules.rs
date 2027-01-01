//! The feature registry's requirements and conflicts in `validate_case` (F-1116, ADR 1078).
//!
//! For every feature of the case's kind that is on, its requirements that do not hold (VC240) and its conflicts that hold
//! (VC250), evaluated by the F-240 engine of the registry on the settings the registry's own tests use: a flow case's
//! resolved tree (`read_flow`), a solid case's raw file (`features::solid_settings`). The diagnostics are appended after
//! the report's own, which are not changed; a case with no such fault gets nothing. Attachments to a region the mesh lacks
//! or of another kind are F-1032's VC200 and VC220 (ADR 1078 D5).

use super::{Input, Report};
use crate::case::locate_line;
use crate::features::{eval, mesh_properties, solid_settings, Condition, Feature, FeatureRegistry};
use serde_json::{json, Value};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

/// Append the VC240 and VC250 diagnostics of `input` to `report` (ADR 1078 D1).
pub(super) fn append(input: &Input, report: &mut Report) {
    report.diagnostics.extend(diagnostics(input));
}

/// The `path` and `count` keys a condition reads, anywhere in it (not the `@.` keys of a `where`).
fn reads(when: &Value, out: &mut Vec<String>) {
    match when {
        Value::Object(o) => {
            for (k, v) in o {
                if let ("path" | "count", Value::String(s)) = (k.as_str(), v) {
                    if !s.starts_with('@') && !out.contains(s) {
                        out.push(s.clone());
                    }
                }
                reads(v, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|v| reads(v, out)),
        _ => {}
    }
}

/// The mesh properties of the registry's mesh conditions (ADR 1078 D3), `None` when the mesh is refused or does not build.
fn mesh_of(input: &Input, case: &crate::case::Case, settings: &Value) -> Option<Value> {
    let text = |p: &str| super::walk(settings, p).map(super::text_of).unwrap_or_default();
    if text("mesh.source") == "file" && (input.confine)("mesh.file", &text("mesh.file")).is_err() {
        return None;
    }
    let mut later = crate::dynmesh::later_mesh_files(case).into_iter();
    if later.any(|(key, file)| (input.confine)(&key, &file).is_err()) {
        return None;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let mesh = crate::sim::build_mesh(case).ok()?;
        let geom = rcfd_fv::FvGeometry::new(Arc::new(mesh)).ok()?;
        Some(mesh_properties(case, &geom))
    }))
    .ok()
    .flatten()
}

/// One diagnostic of a requirement that does not hold or a conflict that holds (ADR 1078 D4).
fn diagnostic(input: &Input, f: &Feature, c: &Condition, requires: bool, with: Vec<String>) -> Value {
    let path = f.switch.path.as_str();
    let named = c.id.as_ref().map(|i| format!(" {i}")).unwrap_or_default();
    let (code, message, suggestion) = if requires {
        (
            "VC240",
            format!(
                "the feature '{}' is on ({path}) and its requirement{named} does not hold: {} (enforced by {})",
                f.name, c.when, c.enforced_by
            ),
            format!(
                "change the settings the condition reads so that it holds, or turn the feature off at {path} (list_features gives its switch)"
            ),
        )
    } else {
        let others = if with.is_empty() {
            "the settings it reads".to_string()
        } else {
            with.iter().map(|w| format!("'{w}'")).collect::<Vec<_>>().join(", ")
        };
        (
            "VC250",
            format!(
                "the feature '{}' is on ({path}) and conflicts with {others} (condition{named}): {} (enforced by {})",
                f.name, c.when, c.enforced_by
            ),
            "turn off one of the conflicting features, or change the settings the condition reads".to_string(),
        )
    };
    let mut d = super::diag(code, "error", "features", path, None, message, suggestion);
    d["feature"] = json!(f.name);
    d["condition"] = json!(c.id);
    d["enforced_by"] = json!(c.enforced_by);
    d["with"] = json!(with);
    if !input.is_json {
        if let Some(l) = locate_line(input.text, path) {
            d["line"] = json!(l);
        }
    }
    d
}

/// The VC240 and VC250 diagnostics of a case (ADR 1078 D2 and D3).
pub fn diagnostics(input: &Input) -> Vec<Value> {
    let (kind, settings, case) = if input.solid {
        match solid_settings(input.text) {
            Ok(s) => ("solid", s, None),
            Err(_) => return Vec::new(),
        }
    } else {
        match super::read_flow(input.text, input.is_json, input.base_dir, Some(input.root)) {
            Ok(c) => ("flow", c.tree.to_json(), Some(c)),
            Err(_) => return Vec::new(),
        }
    };
    let reg = FeatureRegistry::builtin();
    let on: Vec<&Feature> = reg
        .features
        .iter()
        .filter(|f| f.case == kind && FeatureRegistry::is_on(f, &settings))
        .collect();
    let needs_mesh = on.iter().any(|f| {
        f.requires
            .iter()
            .chain(&f.conflicts)
            .any(|c| c.when.to_string().contains("$mesh."))
    });
    let mesh = match (&case, needs_mesh) {
        (Some(c), true) => mesh_of(input, c, &settings),
        _ => None,
    };
    let mut out = Vec::new();
    for f in &on {
        for (requires, list, fires_when) in [(true, &f.requires, false), (false, &f.conflicts, true)] {
            for c in list {
                if eval(&c.when, &settings, mesh.as_ref()) != Some(fires_when) {
                    continue;
                }
                let mut paths = Vec::new();
                reads(&c.when, &mut paths);
                let with: Vec<String> = on
                    .iter()
                    .filter(|g| g.name != f.name && paths.contains(&g.switch.path))
                    .map(|g| g.name.clone())
                    .collect();
                out.push(diagnostic(input, f, c, requires, with));
            }
        }
    }
    out
}
