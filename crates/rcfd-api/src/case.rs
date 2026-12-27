//! Case definition files (TOML or JSON) generated from, and validated
//! against, the settings schema (F-080).
//!
//! `Case::parse` reports *all* problems with their dotted setting path and,
//! for TOML, the source line, so `rcfd validate case.toml` can print precise
//! diagnostics.

use crate::schema::case_schema;
use rcfd_core::settings::{coerce, Kind, Schema, SettingsTree};
use rcfd_core::{Error, Result};
use serde::Serialize;
use serde_json::Value;
use std::fmt;
use std::path::Path;

/// One validation problem.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Diagnostic {
    /// Dotted setting path (empty for whole-file problems).
    pub path: String,
    /// 1-based source line when known.
    pub line: Option<usize>,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.path.is_empty()) {
            (Some(l), false) => write!(f, "line {l}: {}: {}", self.path, self.message),
            (Some(l), true) => write!(f, "line {l}: {}", self.message),
            (None, false) => write!(f, "{}: {}", self.path, self.message),
            (None, true) => write!(f, "{}", self.message),
        }
    }
}

/// Collect every schema violation of `value` (instead of stopping at the first).
pub fn collect_errors(schema: &Schema, value: &Value, path: &str, out: &mut Vec<Diagnostic>) {
    let join = |seg: &str| {
        if path.is_empty() {
            seg.to_string()
        } else {
            format!("{path}.{seg}")
        }
    };
    let mut push = |p: &str, m: String| {
        out.push(Diagnostic {
            path: p.into(),
            line: None,
            message: m,
        })
    };
    match &schema.kind {
        Kind::Object(fields) => {
            let Some(obj) = value.as_object() else {
                push(path, "expected a table".into());
                return;
            };
            for (k, v) in obj {
                match fields
                    .iter()
                    .find(|f| &f.name == k && !matches!(f.schema.kind, Kind::Command(_)))
                {
                    Some(f) => collect_errors(&f.schema, v, &join(k), out),
                    None => {
                        let known: Vec<&str> = fields
                            .iter()
                            .filter(|f| !matches!(f.schema.kind, Kind::Command(_)))
                            .map(|f| f.name.as_str())
                            .collect();
                        out.push(Diagnostic {
                            path: join(k),
                            line: None,
                            message: format!("unknown setting '{k}' (known: {})", known.join(", ")),
                        });
                    }
                }
            }
        }
        Kind::Named(item) => match value.as_object() {
            Some(obj) => {
                for (k, v) in obj {
                    collect_errors(item, v, &join(k), out);
                }
            }
            None => push(path, "expected a table of named entries".into()),
        },
        Kind::List(item) => match value.as_array() {
            Some(a) => {
                for (i, v) in a.iter().enumerate() {
                    collect_errors(item, v, &join(&i.to_string()), out);
                }
            }
            None => push(path, "expected a list".into()),
        },
        Kind::Command(_) => push(path, "commands cannot appear in a case file".into()),
        _ => {
            if let Err(e) = coerce(schema, value, path) {
                let msg = match e {
                    Error::InvalidValue { reason, .. } => reason,
                    other => other.to_string(),
                };
                push(path, msg);
            }
        }
    }
}

/// Best-effort 1-based line of `path` in TOML `text` (the value's own line,
/// else the nearest enclosing table header).
pub fn locate_line(text: &str, path: &str) -> Option<usize> {
    let mut header = String::new();
    let mut best: Option<(usize, usize)> = None; // (matched segments, line)
    let target: Vec<&str> = path.split('.').filter(|s| !s.is_empty()).collect();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with('[') && !line.starts_with("[[") {
            header = line.trim_matches(|c| c == '[' || c == ']').trim().to_string();
            let hs: Vec<&str> = header.split('.').collect();
            let n = hs.iter().zip(&target).take_while(|(a, b)| a.trim() == **b).count();
            if n == hs.len() && n > 0 && best.is_none_or(|(m, _)| n > m) {
                best = Some((n, i + 1));
            }
        } else if let Some((k, _)) = line.split_once('=') {
            if line.starts_with('#') {
                continue;
            }
            let full = if header.is_empty() {
                k.trim().to_string()
            } else {
                format!("{header}.{}", k.trim())
            };
            if full == path {
                return Some(i + 1);
            }
        }
    }
    best.map(|(_, l)| l)
}

/// A case: a validated settings tree plus where it came from.
#[derive(Debug, Clone)]
pub struct Case {
    /// The settings.
    pub tree: SettingsTree,
    /// Directory relative paths (mesh files, output) resolve against.
    pub base_dir: std::path::PathBuf,
    /// When set (service sandbox), data files referenced by the settings (lookup tables) must lie
    /// inside this directory.
    pub sandbox: Option<std::path::PathBuf>,
}

impl Default for Case {
    fn default() -> Self {
        Case::new()
    }
}

impl Case {
    /// Case with all defaults.
    pub fn new() -> Self {
        Case {
            tree: SettingsTree::new(case_schema()),
            base_dir: std::path::PathBuf::from("."),
            sandbox: None,
        }
    }

    /// Set a setting by dotted path (named entries such as `boundaries.lid` are created on demand).
    pub fn set(&mut self, path: &str, value: Value) -> Result<()> {
        if let Some(m) = crate::mesh_transform::string_angle(path, &value) {
            return Err(Error::InvalidValue {
                path: path.into(),
                reason: m,
            });
        }
        let segs: Vec<&str> = path.split('.').collect();
        // create the named entry for `<collection>.<name>.<field>` when it does not exist yet
        if segs.len() >= 3 && self.tree.get(&segs[..2].join(".")).is_err() {
            self.tree.add_named(segs[0], segs[1])?;
        }
        // named entries nested deeper (`study.parameters.<name>.path`); a path that is no collection is left
        // to the final `set`, which reports it
        for k in 2..segs.len().saturating_sub(1) {
            if self.tree.get(&segs[..=k].join(".")).is_err() {
                let _ = self.tree.add_named(&segs[..k].join("."), segs[k]);
            }
        }
        self.tree.set(path, value)
    }

    /// Get a setting by dotted path.
    pub fn get(&self, path: &str) -> Result<Value> {
        self.tree.get(path)
    }

    /// Validate a JSON value (a full or partial case) against the schema.
    pub fn check_json(value: &Value) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        collect_errors(&case_schema(), value, "", &mut out);
        // a degree given as a unit string would be stored in radians (ADR 0155 D7)
        out.extend(crate::mesh_transform::check_raw(value));
        out.extend(crate::periodic_pairs::check_raw(value));
        out
    }

    /// Build a case from a JSON value; all schema errors are returned together.
    pub fn from_json(value: &Value) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::from_json_in(value, Path::new("."))
    }

    /// Like [`Case::from_json`], resolving relative file names (lookup tables) against `base_dir`.
    pub fn from_json_in(value: &Value, base_dir: &Path) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::from_json_with(value, base_dir, None)
    }

    /// Like [`Case::from_json_in`], additionally confining data files to `sandbox`.
    pub fn from_json_with(
        value: &Value,
        base_dir: &Path,
        sandbox: Option<&Path>,
    ) -> std::result::Result<Case, Vec<Diagnostic>> {
        let errs = Self::check_json(value);
        if !errs.is_empty() {
            return Err(errs);
        }
        let tree = SettingsTree::from_json(case_schema(), value).map_err(|e| {
            vec![Diagnostic {
                path: String::new(),
                line: None,
                message: e.to_string(),
            }]
        })?;
        let case = Case {
            tree,
            base_dir: base_dir.to_path_buf(),
            sandbox: sandbox.map(Path::to_path_buf),
        };
        let sem = case.semantic_errors();
        if sem.is_empty() {
            Ok(case)
        } else {
            Err(sem)
        }
    }

    /// Parse TOML text; schema errors carry source lines.
    pub fn parse_toml(text: &str) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::parse_toml_in(text, Path::new("."))
    }

    /// Like [`Case::parse_toml`], resolving relative file names (lookup tables) against `base_dir`.
    pub fn parse_toml_in(text: &str, base_dir: &Path) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::parse_toml_with(text, base_dir, None)
    }

    /// Like [`Case::parse_toml_in`], additionally confining data files to `sandbox`.
    pub fn parse_toml_with(
        text: &str,
        base_dir: &Path,
        sandbox: Option<&Path>,
    ) -> std::result::Result<Case, Vec<Diagnostic>> {
        let v: Value = toml::from_str(text).map_err(|e| {
            let line = e
                .span()
                .map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
            vec![Diagnostic {
                path: String::new(),
                line,
                message: e.message().to_string(),
            }]
        })?;
        Self::from_json_with(&v, base_dir, sandbox).map_err(|mut errs| {
            for e in &mut errs {
                e.line = locate_line(text, &e.path);
            }
            errs
        })
    }

    /// Parse JSON text.
    pub fn parse_json(text: &str) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::parse_json_in(text, Path::new("."))
    }

    /// Like [`Case::parse_json`], resolving relative file names (lookup tables) against `base_dir`.
    pub fn parse_json_in(text: &str, base_dir: &Path) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::parse_json_with(text, base_dir, None)
    }

    /// Like [`Case::parse_json_in`], additionally confining data files to `sandbox`.
    pub fn parse_json_with(
        text: &str,
        base_dir: &Path,
        sandbox: Option<&Path>,
    ) -> std::result::Result<Case, Vec<Diagnostic>> {
        let v: Value = serde_json::from_str(text).map_err(|e| {
            vec![Diagnostic {
                path: String::new(),
                line: Some(e.line()),
                message: e.to_string(),
            }]
        })?;
        Self::from_json_with(&v, base_dir, sandbox)
    }

    /// Load a `.toml` or `.json` case file.
    pub fn load(path: impl AsRef<Path>) -> std::result::Result<Case, Vec<Diagnostic>> {
        Self::load_with(path, None)
    }

    /// Like [`Case::load`], additionally confining data files referenced by the case to `sandbox`.
    pub fn load_with(path: impl AsRef<Path>, sandbox: Option<&Path>) -> std::result::Result<Case, Vec<Diagnostic>> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| {
            vec![Diagnostic {
                path: String::new(),
                line: None,
                message: format!("cannot read {}: {e}", path.display()),
            }]
        })?;
        let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
        match path.extension().and_then(|e| e.to_str()) {
            Some("json") => Self::parse_json_with(&text, &base, sandbox),
            _ => Self::parse_toml_with(&text, &base, sandbox),
        }
    }

    /// Serialise as TOML.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(&self.tree.to_json()).unwrap_or_else(|e| format!("# serialisation failed: {e}\n"))
    }

    /// Serialise as pretty JSON.
    pub fn to_json_string(&self) -> String {
        self.tree.to_json_string()
    }

    /// Save as TOML or JSON by extension.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let text = match path.extension().and_then(|e| e.to_str()) {
            Some("json") => self.to_json_string(),
            _ => self.to_toml(),
        };
        std::fs::write(path, text)?;
        Ok(())
    }

    /// Cross-field checks that the per-field schema cannot express.
    pub fn semantic_errors(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let mut err = |path: &str, message: String| {
            out.push(Diagnostic {
                path: path.into(),
                line: None,
                message,
            })
        };
        let vec_ok = |v: &Value| v.as_array().is_some_and(|a| a.is_empty() || a.len() == 3);
        let p = "initial.velocity";
        if !self.tree.get(p).map(|v| vec_ok(&v)).unwrap_or(true) {
            err(p, "expected 3 components [x, y, z] (or an empty list for zero)".into());
        }
        if let Ok(names) = self.tree.names("boundaries") {
            for n in names {
                let p = format!("boundaries.{n}.velocity_value");
                if !self.tree.get(&p).map(|v| vec_ok(&v)).unwrap_or(true) {
                    err(&p, "expected 3 components [x, y, z] (or an empty list for zero)".into());
                }
            }
        }
        if let Ok(names) = self.tree.names("reports") {
            for n in names {
                for f in ["direction", "origin", "point"] {
                    let p = format!("reports.{n}.{f}");
                    if !self.tree.get(&p).map(|v| vec_ok(&v)).unwrap_or(true) {
                        err(
                            &p,
                            "expected 3 components [x, y, z] (or an empty list for the default)".into(),
                        );
                    }
                }
            }
        }
        let alg = self
            .tree
            .get("solver.algorithm")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        // ADR 0124: the field store reads the run; it cannot follow a moving mesh or a steady run's time
        let num = |p: &str| self.tree.get(p).ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        let store_dt = num("output.store_time_interval");
        if store_dt > 0.0 && matches!(alg.as_str(), "simple" | "simplec" | "coupled") {
            err(
                "output.store_time_interval",
                format!("a steady run (solver.algorithm = \"{alg}\") has no simulated time; use output.store_interval"),
            );
        }
        if (store_dt > 0.0 || num("output.store_interval") > 0.0)
            && self.tree.get("dynamic_mesh.enabled").ok().and_then(|v| v.as_bool()) == Some(true)
        {
            err(
                "output.store_interval",
                "the field store keeps the mesh once and does not support dynamic_mesh.enabled".into(),
            );
        }
        if matches!(alg.as_str(), "piso" | "pimple") {
            let dt = self.tree.get("solver.dt").ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
            let end = self
                .tree
                .get("solver.end_time")
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            if end > 0.0 && dt > end {
                err("solver.dt", format!("time step {dt} exceeds end_time {end}"));
            }
        }
        let p = "physics.gravity";
        if !self.tree.get(p).map(|v| vec_ok(&v)).unwrap_or(true) {
            err(
                p,
                "expected 3 components [gx, gy, gz] (or an empty list for zero)".into(),
            );
        }
        for p in ["solver.bulk_direction", "physics.body_force"] {
            if !self.tree.get(p).map(|v| vec_ok(&v)).unwrap_or(true) {
                err(
                    p,
                    "expected 3 components [x, y, z] (or an empty list for the default)".into(),
                );
            }
        }
        if matches!(alg.as_str(), "piso" | "pimple" | "compressible") {
            let bv = self
                .tree
                .get("solver.bulk_velocity")
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            if bv != 0.0 {
                err(
                    "solver.bulk_velocity",
                    format!("the bulk-velocity driver is available with the steady algorithms (simple, simplec) only, not with \"{alg}\""),
                );
            }
            let bf = self
                .tree
                .get("physics.body_force")
                .ok()
                .and_then(|v| v.as_array().map(|a| a.iter().any(|x| x.as_f64().unwrap_or(0.0) != 0.0)))
                .unwrap_or(false);
            if bf {
                err(
                    "physics.body_force",
                    format!("the uniform body force is available with the steady algorithms (simple, simplec) only, not with \"{alg}\""),
                );
            }
        }
        if alg == "coupled" {
            let why =
                "is not supported by solver.algorithm = \"coupled\" (laminar flow of a constant-property fluid only)";
            if self
                .tree
                .get("solver.bulk_velocity")
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                != 0.0
            {
                err("solver.bulk_velocity", format!("the bulk-velocity driver {why}"));
            }
            if self
                .tree
                .get("solver.non_orthogonal_correctors")
                .ok()
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                > 0
            {
                err(
                    "solver.non_orthogonal_correctors",
                    format!("non-orthogonal correction {why}"),
                );
            }
        }
        if self
            .tree
            .get("mesh.source")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            == Some("file".into())
            && self
                .tree
                .get("mesh.file")
                .ok()
                .and_then(|v| v.as_str().map(str::is_empty))
                .unwrap_or(true)
        {
            err("mesh.file", "mesh.source = \"file\" requires mesh.file".into());
        }
        if let Ok(names) = self.tree.names("convergence") {
            let mut monitors: Vec<String> = [
                "res_u",
                "res_p",
                "continuity",
                "courant",
                "dt",
                "res_T",
                "res_nut",
                "res_rho",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect();
            monitors.extend(self.tree.names("reports").unwrap_or_default());
            for s in ["scalars", "species"] {
                monitors.extend(
                    self.tree
                        .names(s)
                        .unwrap_or_default()
                        .iter()
                        .map(|n| format!("res_{n}")),
                );
            }
            for n in names {
                let p = format!("convergence.{n}.monitor");
                let m = self
                    .tree
                    .get(&p)
                    .ok()
                    .and_then(|v| v.as_str().map(String::from))
                    .unwrap_or_default();
                if !monitors.contains(&m) {
                    out.push(Diagnostic {
                        path: p,
                        line: None,
                        message: format!("unknown monitor '{m}' (known: {})", monitors.join(", ")),
                    });
                }
            }
        }
        out.extend(crate::bc_cat::check(self));
        out.extend(crate::turb::check(self));
        out.extend(crate::wall_opts::check(self));
        out.extend(crate::outer_opts::check(self));
        out.extend(crate::central_opt::check(self));
        out.extend(crate::periodic_ddt_opt::check(self));
        out.extend(crate::periodic_scheme_opt::check(self));
        out.extend(crate::numbering_opt::check(self));
        out.extend(crate::component_opt::check(self));
        out.extend(crate::symmetry_opt::check(self));
        out.extend(crate::porous_inlet::check(self));
        out.extend(crate::comp::check(self));
        out.extend(crate::vd::check(self));
        out.extend(crate::vof::check(self));
        out.extend(crate::exprs::check_case_expressions(self));
        out.extend(crate::udf::load_case_udfs(self).1);
        out.extend(crate::rheology::check(self));
        out.extend(crate::registers::check(self));
        out.extend(crate::init::check(self));
        out.extend(crate::sources::check(self));
        out.extend(crate::lumped::check(self));
        out.extend(crate::radiation::check(self));
        out.extend(crate::scalars::check(self));
        out.extend(crate::chemistry::check(self));
        out.extend(crate::zone_sources::check(self));
        out.extend(crate::regions::check(self));
        out.extend(crate::cht::check(self));
        out.extend(crate::electric::check(self));
        out.extend(crate::phase_change::check(self));
        out.extend(crate::particles::check(self));
        out.extend(crate::mixing_run::check(self));
        out.extend(crate::properties::check(self));
        out.extend(crate::stats::check(self));
        out.extend(crate::stats::check_output(self));
        out.extend(crate::decomp::check(self));
        out.extend(crate::linsolver::check(self));
        out.extend(crate::postproc::check(self));
        out.extend(crate::restart::check(self));
        out.extend(crate::chain::check(self));
        out.extend(crate::study::check(self));
        out.extend(crate::dynmesh::check(self));
        out.extend(crate::mesh_transform::check(self));
        out.extend(crate::periodic_pairs::check(self));
        out.extend(crate::mesh_interfaces::check(self));
        out.extend(crate::mesh_exclude::check(self));
        out.extend(crate::motions::check(self));
        out.extend(crate::opening::check(self));
        out.extend(crate::region_report::check(self));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
title = "cavity"

[mesh]
generator = "cavity_2d"
nx = 16
ny = 16

[physics]
nu = 0.01

[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.walls]
velocity = "fixed"

[solver]
algorithm = "simplec"
"#;

    #[test]
    fn good_case_parses_and_round_trips() {
        let c = Case::parse_toml(GOOD).unwrap();
        assert_eq!(c.tree.get("mesh.nx").unwrap(), serde_json::json!(16));
        assert_eq!(
            c.tree.get("boundaries.lid.velocity_value").unwrap(),
            serde_json::json!([1.0, 0.0, 0.0])
        );
        let again = Case::parse_toml(&c.to_toml()).unwrap();
        assert_eq!(again.tree.to_json(), c.tree.to_json());
        let from_json = Case::parse_json(&c.to_json_string()).unwrap();
        assert_eq!(from_json.tree.to_json(), c.tree.to_json());
    }

    #[test]
    fn errors_are_precise_complete_and_carry_lines() {
        let bad = r#"
[mesh]
nx = "sixteen"
nw = 3

[physics]
nu = "5 m"

[boundaries.lid]
velocity = "slippy"
velocity_value = [1.0, 0.0]

[solver]
algorithm = "simple"
alpha_u = 7.0
"#;
        let errs = Case::parse_toml(bad).unwrap_err();
        let by = |p: &str| {
            errs.iter()
                .find(|e| e.path == p)
                .unwrap_or_else(|| panic!("{p} not in {errs:?}"))
        };
        assert_eq!(by("mesh.nx").line, Some(3));
        assert!(by("mesh.nx").message.contains("expected integer"));
        assert!(by("mesh.nw").message.contains("unknown setting"));
        assert!(
            by("physics.nu").message.contains("dimension"),
            "{}",
            by("physics.nu").message
        );
        assert_eq!(by("boundaries.lid.velocity").line, Some(10));
        assert!(by("boundaries.lid.velocity").message.contains("not one of"));
        assert_eq!(by("solver.alpha_u").line, Some(15));
        // all problems at once; the 2-component vector is a semantic error reported once schema errors are fixed
        assert!(errs.len() >= 5, "{errs:?}");
        let shown = errs[0].to_string();
        assert!(shown.starts_with("line "), "{shown}");
    }

    #[test]
    fn semantic_checks_run_after_schema_checks() {
        let text =
            "[boundaries.lid]\nvelocity_value = [1.0, 0.0]\n[solver]\nalgorithm = \"piso\"\ndt = 5.0\nend_time = 1.0\n";
        let errs = Case::parse_toml(text).unwrap_err();
        assert!(errs.iter().any(|e| e.path == "boundaries.lid.velocity_value"));
        assert!(errs
            .iter()
            .any(|e| e.path == "solver.dt" && e.message.contains("exceeds")));
        let e = Case::parse_toml("[mesh]\nsource = \"file\"\n").unwrap_err();
        assert_eq!(e[0].path, "mesh.file");
    }

    #[test]
    fn toml_syntax_errors_report_the_line() {
        let e = Case::parse_toml("title = \"x\"\n[mesh\nnx = 3\n").unwrap_err();
        assert_eq!(e.len(), 1);
        assert!(e[0].line.is_some());
        let j = Case::parse_json("{\"title\": }").unwrap_err();
        assert_eq!(j[0].line, Some(1));
    }

    #[test]
    fn locate_line_prefers_exact_keys_then_table_headers() {
        let t = "a = 1\n[mesh]\nnx = 2\n[boundaries.lid]\nvelocity = \"x\"\n";
        assert_eq!(locate_line(t, "mesh.nx"), Some(3));
        assert_eq!(locate_line(t, "boundaries.lid"), Some(4));
        assert_eq!(locate_line(t, "boundaries.lid.missing"), Some(4));
        assert_eq!(locate_line(t, "nothing.here"), None);
    }

    #[test]
    fn save_and_load_files() {
        let dir = std::env::temp_dir().join(format!("rcfd_case_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let c = Case::parse_toml(GOOD).unwrap();
        for name in ["case.toml", "case.json"] {
            c.save(dir.join(name)).unwrap();
            let l = Case::load(dir.join(name)).unwrap();
            assert_eq!(l.tree.to_json(), c.tree.to_json());
            assert_eq!(l.base_dir, dir);
        }
        assert!(Case::load(dir.join("missing.toml")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// The folder of `--root` on a command line: one, given once, as `--root <dir>`; an error for any other form, so that the flag
/// is never dropped without a word (F-1294, ADR 1358 D4).
pub fn root_option(args: &[String]) -> std::result::Result<Option<&Path>, String> {
    let mut given = args.iter().enumerate();
    let Some((i, first)) = given.find(|(_, a)| *a == "--root" || a.starts_with("--root=")) else {
        return Ok(None);
    };
    let value = args.get(i + 1).filter(|v| !v.is_empty() && !v.starts_with("--"));
    match value {
        Some(dir) if first == "--root" && !given.any(|(_, a)| a == "--root" || a.starts_with("--root=")) => {
            Ok(Some(Path::new(dir)))
        }
        _ => Err("--root needs one folder, given once as `--root <dir>`".into()),
    }
}

/// Is the data file `file` (as written in the case, relative to `base`) inside the sandbox `root`? A `..`
/// component is outside; a file that does not exist counts as inside (reading it then fails with its own located
/// error). A root that cannot be resolved is an error: the check fails closed (ADR 0128 finding 16; the three
/// readers of data files used to treat it as inside).
pub(crate) fn sandbox_contains(root: &Path, base: &Path, file: &str) -> std::result::Result<bool, String> {
    if Path::new(file)
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Ok(false);
    }
    let root = root
        .canonicalize()
        .map_err(|e| format!("the sandbox root {} cannot be resolved: {e}", root.display()))?;
    Ok(base.join(file).canonicalize().map_or(true, |p| p.starts_with(root)))
}

/// Why the file `file` (as written in a case, relative to `base`) is refused under the sandbox `root`; `None` when it is
/// inside (F-1261, ADR 1303 D1, D2). Unlike [`sandbox_contains`] a `..` that stays inside is allowed, and a missing file is
/// judged by its nearest existing folder. Links count where they lead; a UNC, device or other verbatim prefix is refused by
/// name, without opening it, unless `root` lies on the same share.
pub(crate) fn outside_sandbox(root: &Path, base: &Path, file: &str) -> Option<String> {
    use std::path::{Component, Prefix};
    let root = match root.canonicalize() {
        Ok(r) => r,
        Err(e) => return Some(format!("the sandbox root {} cannot be resolved: {e}", root.display())),
    };
    let refused = || Some(format!("file '{file}' is outside the sandbox"));
    let share = |p: &Path| match p.components().next() {
        Some(Component::Prefix(x)) => match x.kind() {
            Prefix::UNC(s, d) | Prefix::VerbatimUNC(s, d) => Some((s.to_ascii_lowercase(), d.to_ascii_lowercase())),
            Prefix::DeviceNS(_) | Prefix::Verbatim(_) => Some(Default::default()),
            Prefix::Disk(_) | Prefix::VerbatimDisk(_) => None,
        },
        _ => None,
    };
    let given = share(Path::new(file));
    if given.is_some() && given != share(&root) {
        return refused();
    }
    let base = if base.as_os_str().is_empty() {
        Path::new(".")
    } else {
        base
    };
    // as the reader opens it; a missing file by name, up to its nearest existing folder
    let found = base.join(file).canonicalize().ok().or_else(|| {
        let mut path = std::path::PathBuf::new();
        for c in base.canonicalize().ok()?.join(file).components() {
            match c {
                // F-1297 (ADR 1374 D4): as the system takes it; a link that leads nowhere has no parent
                Component::ParentDir => match rcfd_project::paths::parent(&path) {
                    Some(p) => path = p,
                    None if path.file_name().is_some() => return None,
                    None => {}
                },
                Component::CurDir => {}
                c => path.push(c),
            }
        }
        path.ancestors().find_map(|p| p.canonicalize().ok())
    });
    match found {
        Some(p) if p.starts_with(&root) => None,
        _ => refused(),
    }
}

/// F-1297 (ADR 1374), M1: a file that is not there is judged in the folder where the system looks for it.
#[cfg(test)]
#[path = "../tests/links_f1297/mod.rs"]
mod links_f1297;

#[cfg(test)]
mod missing_file_tests {
    use super::links_f1297::{base::report, Links};
    use super::outside_sandbox;

    #[test]
    fn m1_a_missing_file_is_judged_where_the_system_looks() {
        let l = Links::new(&std::env::temp_dir(), "m1");
        let rows: Vec<(String, bool)> = l
            .seeds()
            .into_iter()
            .map(|(id, p)| {
                let got = outside_sandbox(&l.f.root(), &l.cases(), &format!("{p}none.msh"));
                let t = format!("{id}, the system looks in {}: {:?}", l.says(&p), got.is_some());
                (t, got.is_none() == l.inside(&p))
            })
            .collect();
        report("M1", &rows);
    }
}

/// ADR 0128 finding 16: the sandbox containment of data files (chemistry mechanism, lookup tables, UDF modules).
#[cfg(test)]
mod sandbox_tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    const BASE: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n[physics]\nnu = 0.01\n\
        [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n\
        [solver]\nalgorithm = \"simplec\"\n";

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rcfd_api_sandbox_{}_{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// The check the three readers used before (copied as it was): the oracle for resolvable roots.
    fn old_inside(root: &Path, base: &Path, file: &str) -> bool {
        let path = base.join(file);
        !Path::new(file)
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
            && path
                .canonicalize()
                .ok()
                .zip(root.canonicalize().ok())
                .is_none_or(|(p, r)| p.starts_with(r))
    }

    /// `link` -> directory `target` (a junction on Windows, which needs no privilege); false if not possible.
    fn dir_link(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).is_ok()
        }
        #[cfg(windows)]
        {
            std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(link)
                .arg(target)
                .output()
                .is_ok_and(|o| o.status.success())
        }
    }

    fn file_link(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).is_ok()
        }
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_file(target, link).is_ok()
        }
    }

    #[test]
    fn sandbox_helper_matches_the_old_check_on_resolvable_roots() {
        let d = scratch("table");
        let (root, outside) = (d.join("root"), d.join("outside"));
        let sub = root.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        for f in [
            root.join("a.csv"),
            sub.join("b.csv"),
            outside.join("c.csv"),
            d.join("top.csv"),
        ] {
            std::fs::write(f, "x").unwrap();
        }
        let links = [
            ("dir link out", dir_link(&outside, &root.join("link_out"))),
            ("dir link in", dir_link(&sub, &root.join("link_in"))),
            (
                "file link out",
                file_link(&outside.join("c.csv"), &root.join("f_out.csv")),
            ),
        ];
        let abs = |p: PathBuf| p.display().to_string();
        let files = [
            "a.csv".to_string(),
            "sub/b.csv".into(),
            "b.csv".into(),
            "missing.csv".into(),
            "sub/missing.csv".into(),
            "../outside/c.csv".into(),
            "../a.csv".into(),
            "./a.csv".into(),
            "sub/../a.csv".into(),
            "link_out/c.csv".into(),
            "link_in/b.csv".into(),
            "f_out.csv".into(),
            "root/a.csv".into(),
            "outside/c.csv".into(),
            "top.csv".into(),
            ".".into(),
            String::new(),
            abs(root.join("a.csv")),
            abs(outside.join("c.csv")),
            abs(outside.join("missing.csv")),
            abs(root.join("sub").join("missing.csv")),
        ];
        let (mut n, mut inside, mut mismatches) = (0, 0, Vec::new());
        for base in [&root, &sub, &d, &outside] {
            for f in &files {
                let old = old_inside(&root, base, f);
                let new = sandbox_contains(&root, base, f);
                n += 1;
                inside += usize::from(old);
                if new != Ok(old) {
                    mismatches.push(format!("base {} file {f:?}: old {old}, new {new:?}", base.display()));
                }
            }
        }
        eprintln!("16a: {n} (base, file) cases, {inside} inside, links {links:?}, mismatches {mismatches:#?}");
        assert!(
            n >= 30 && inside > 0 && inside < n,
            "set-up: {n} cases, {inside} inside"
        );
        assert!(mismatches.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// With a sandbox root that cannot be resolved, each of the three readers refuses its file at its own key.
    #[test]
    fn unresolvable_sandbox_root_is_refused_by_all_three() {
        let d = scratch("unresolvable");
        for f in ["mech.txt", "t.csv", "f.wasm"] {
            std::fs::write(d.join(f), "y,v\n0,0\n1,1\n").unwrap();
        }
        let mut case = Case::parse_toml_in(BASE, &d).unwrap();
        case.set("chemistry.model", json!("finite_rate")).unwrap();
        case.set("chemistry.mechanism", json!("mech.txt")).unwrap();
        case.set("tables.tab1.file", json!("t.csv")).unwrap();
        case.set("tables.tab1.inputs", json!(["y"])).unwrap();
        case.set("udf.f.file", json!("f.wasm")).unwrap();
        case.sandbox = Some(d.join("no-such-root"));
        let chem = crate::chemistry::check(&case);
        let (_, tables) = crate::exprs::load_tables(&case);
        let (_, udfs) = crate::udf::load_case_udfs(&case);
        let refused = |ds: &[Diagnostic], key: &str| {
            ds.iter()
                .any(|x| x.path == key && x.message.contains("sandbox root") && x.message.contains("no-such-root"))
        };
        let got = [
            refused(&chem, "chemistry.mechanism"),
            refused(&tables, "tables.tab1.file"),
            refused(&udfs, "udf.f.file"),
        ];
        eprintln!("16a unresolvable root: chemistry {chem:?}\n tables {tables:?}\n udf {udfs:?}\n refused {got:?}");
        assert_eq!(got, [true; 3]);
        let _ = std::fs::remove_dir_all(&d);
    }
}
