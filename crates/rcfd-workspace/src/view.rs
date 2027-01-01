//! Claude's canvas (F-976, ADR 0805): the view specification `rcfd-view` version 1, its validation with located errors
//! (D1), the commands `show_view` and `read_view` (D2), and the registry of the open Studios of a project (D3).
//!
//! A specification names what to show (`case`, `run`, `field`, `mesh`, `plot`, `monitor`, `table`), of which case or
//! run, and the layout. `show_view` checks it against the project, counts the project's live canvases, and writes it to
//! `.rcfd/views/current.json` with one journal line `view_shown`; every open Studio reads that line from the change
//! feed (ADR 0188) and the view with `read_view`. Nothing is written for a refused specification or when no Studio is
//! open.
//!
//! F-979 (ADR 0807 D1, D2) adds three forms, by addition: a `mesh` panel with `case` (the picture of the case's mesh), the
//! kind `setting` (`case`, `setting`: one setting's value, which `read_view` gives as `settings`), and a `monitor` panel
//! with `case` (the monitor of the newest run of the case, which the Studio follows as the runner writes it).
//!
//! F-977 (ADR 0817 D1 to D3) adds, by addition, the view of a run: `{version: 1, run}` with no `panels`, which
//! `show_view` shows as the layout of the category of the run's case ([`flow_category`], [`category_of_text`],
//! [`Workspace::layout_of_run`]), recording the choice as `chosen` in the shown file.
//!
//! F-986 (ADR 0859 D1) adds two forms, by addition: a `plot` panel with `case` and a `field` panel with `case` (and
//! `field`), which the Studio draws for the newest run of the case, the field at that run's latest snapshot.

use crate::{err, journal, project_error, RpcError, Workspace, BAD_STATE, INTERNAL, VALIDATION};
use rcfd_api::case::Case;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
mod pictures;

/// The version of the specification this engine reads.
pub const VERSION: u64 = 1;
/// The kinds of panel, in the order of the acceptance of F-976.
pub const KINDS: [&str; 7] = ["case", "run", "field", "mesh", "plot", "monitor", "table"];
/// Most panels of one view.
pub const MAX_PANELS: usize = 8;
/// Most columns of the layout.
pub const MAX_COLUMNS: u64 = 4;
/// Most runs of a table.
pub const MAX_TABLE_RUNS: usize = 10;
/// Longest title, in characters.
pub const MAX_TITLE: usize = 200;
/// Most errors listed in a refusal (`errors_total` counts all).
pub const MAX_ERRORS: usize = 20;
/// The shown view, project-relative.
pub const CURRENT: &str = ".rcfd/views/current.json";
/// The journal kind of a shown view.
pub const VIEW_SHOWN: &str = "view_shown";
/// Pages of `list_meshes` a mesh reference is looked for in (100 entries each).
const MESH_PAGES: usize = 20;
/// The executable whose processes are canvases (`rcfd-mcp --canvas`).
pub const CANVAS_EXE: &str = "rcfd-mcp";
/// The kinds of panel F-979 adds after the seven of F-976 (ADR 0807 D1).
pub const KINDS_F979: [&str; 1] = ["setting"];
/// Longest setting path of a `setting` panel, in characters.
pub const MAX_SETTING: usize = 200;
/// The kind of panel F-978 adds (ADR 0826 D1): the process of a case, from its creation to its last result.
pub const KINDS_F978: [&str; 1] = ["process"];
/// Most steps a process panel is given (ADR 0826 D2, the feed's `KEEP`); `steps_total` counts all.
pub const MAX_STEPS: usize = 1000;
/// The kinds of panel F-984 adds (ADR 0854 D1): a derived picture of `derive_picture`, and the picture of a mesh of
/// `meshes/`.
pub const KINDS_F984: [&str; 2] = ["picture", "mesh_picture"];
/// The derived pictures a `picture` panel names (`derive_picture`'s kinds, ADR 0738).
pub const PICTURES: [&str; 4] = ["iso", "streamlines", "slice", "cut_surface"];
/// Most seeds of a `picture` panel's streamlines (the Studio data port's `MAX_RAKE_SEEDS`).
pub const MAX_PICTURE_SEEDS: u64 = 1000;

/// One located error of a specification: the dotted path of the value and the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewError {
    /// `version`, `layout.columns`, `panels[2].kind`, ...
    pub key: String,
    /// What is wrong, in a sentence.
    pub reason: String,
}

fn e(errors: &mut Vec<ViewError>, key: impl Into<String>, reason: impl Into<String>) {
    errors.push(ViewError {
        key: key.into(),
        reason: reason.into(),
    });
}

/// Keys of `o` that are not in `allowed`, each an error at `<at>.<key>`.
fn extra_keys(o: &Map<String, Value>, allowed: &[&str], at: &str, errors: &mut Vec<ViewError>) {
    for k in o.keys().filter(|k| !allowed.contains(&k.as_str())) {
        let key = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
        e(
            errors,
            key,
            format!(
                "is not a key of the view specification here (allowed: {})",
                allowed.join(", ")
            ),
        );
    }
}

fn title(o: &Map<String, Value>, at: &str, errors: &mut Vec<ViewError>) {
    let key = if at.is_empty() {
        "title".to_string()
    } else {
        format!("{at}.title")
    };
    match o.get("title") {
        None => {}
        Some(Value::String(t)) => {
            let n = t.chars().count();
            if n == 0 || n > MAX_TITLE || t.chars().any(char::is_control) {
                e(
                    errors,
                    key,
                    format!("a title is 1 to {MAX_TITLE} characters with no control character"),
                );
            }
        }
        Some(_) => e(errors, key, "a title is a string"),
    }
}

impl Workspace {
    /// The located errors of view specification `v` against this project (empty: valid), in the order of the keys.
    pub fn view_errors(&self, v: &Value) -> Vec<ViewError> {
        let mut errors = Vec::new();
        let Some(o) = v.as_object() else {
            e(&mut errors, "", "a view specification is a JSON object");
            return errors;
        };
        // ADR 0817 D3: the key `run` is checked below; every other key as F-976 checks it, with F-976's reason
        let mut top = o.clone();
        top.remove("run");
        extra_keys(&top, &["version", "title", "layout", "panels"], "", &mut errors);
        match o.get("version") {
            None => e(&mut errors, "version", "is required (1)"),
            Some(x) if x.as_u64() == Some(VERSION) => {}
            Some(x) => e(
                &mut errors,
                "version",
                format!("{x} is not a version this engine reads (1)"),
            ),
        }
        title(o, "", &mut errors);
        match o.get("layout") {
            None => {}
            Some(Value::Object(l)) => {
                extra_keys(l, &["columns"], "layout", &mut errors);
                match l.get("columns") {
                    None => {}
                    Some(c) if c.as_u64().is_some_and(|c| (1..=MAX_COLUMNS).contains(&c)) => {}
                    Some(c) => e(
                        &mut errors,
                        "layout.columns",
                        format!("{c} is not an integer 1 to {MAX_COLUMNS}"),
                    ),
                }
            }
            Some(_) => e(&mut errors, "layout", "a layout is an object {columns}"),
        }
        match (o.get("panels"), o.get("run")) {
            // ADR 0817 D3: a view of a run takes the layout of its case's category
            (Some(_), Some(_)) => e(
                &mut errors,
                "panels",
                "a view with run takes the layout of its case's category: give run or panels, not both",
            ),
            (None, Some(r)) => {
                self.run_ref(Some(r), "run", &mut errors);
            }
            _ => self.panels_errors(o, &mut errors),
        }
        errors
    }

    fn panels_errors(&self, o: &Map<String, Value>, errors: &mut Vec<ViewError>) {
        match o.get("panels") {
            None => e(errors, "panels", "is required: an array of 1 to 8 panels"),
            Some(Value::Array(p)) if p.is_empty() || p.len() > MAX_PANELS => e(
                errors,
                "panels",
                format!("holds {} panels; a view has 1 to {MAX_PANELS}", p.len()),
            ),
            Some(Value::Array(p)) => {
                for (i, panel) in p.iter().enumerate() {
                    self.panel_errors(panel, &format!("panels[{i}]"), errors);
                }
            }
            Some(_) => e(errors, "panels", "is an array of panels"),
        }
    }

    fn panel_errors(&self, panel: &Value, at: &str, errors: &mut Vec<ViewError>) {
        let Some(o) = panel.as_object() else {
            e(errors, at, "a panel is a JSON object with a kind");
            return;
        };
        let all = || {
            format!(
                "{}, {}, {}, {}",
                KINDS.join(", "),
                KINDS_F979.join(", "),
                KINDS_F978.join(", "),
                KINDS_F984.join(", ")
            )
        };
        let kind = match o.get("kind").and_then(Value::as_str) {
            Some(k)
                if KINDS.contains(&k)
                    || KINDS_F979.contains(&k)
                    || KINDS_F978.contains(&k)
                    || KINDS_F984.contains(&k) =>
            {
                k
            }
            Some(k) => {
                e(
                    errors,
                    format!("{at}.kind"),
                    format!("'{k}' is not a kind (one of {})", all()),
                );
                return;
            }
            None => {
                e(errors, format!("{at}.kind"), format!("is required, one of {}", all()));
                return;
            }
        };
        let picture_keys;
        let keys: &[&str] = match kind {
            // ADR 0854 D1: a derived picture's keys are those of the picture it names
            "picture" => {
                picture_keys = picture_keys_of(o);
                &picture_keys
            }
            "mesh_picture" => &["kind", "title", "mesh"],
            "case" => &["kind", "title", "case"],
            // ADR 0807 D1: a mesh panel names a mesh of meshes/ or a case whose mesh is drawn
            "mesh" => &["kind", "title", "mesh", "case"],
            "run" => &["kind", "title", "run"],
            // ADR 0859 D1: a plot or field panel names a run, or a case whose newest run it follows
            "plot" => &["kind", "title", "run", "case"],
            "field" => &["kind", "title", "run", "field", "snapshot", "case"],
            // ADR 0807 D1: a monitor panel names a run, or a case whose newest run it follows
            "monitor" => &["kind", "title", "run", "monitor", "case"],
            "setting" => &["kind", "title", "case", "setting"],
            // ADR 0826 D1: the process of a case
            "process" => &["kind", "title", "case"],
            _ => &["kind", "title", "runs"],
        };
        extra_keys(o, keys, at, errors);
        title(o, at, errors);
        match kind {
            "picture" => self.picture_ref(o, at, errors),
            "mesh_picture" => self.mesh_picture_ref(o.get("mesh"), &format!("{at}.mesh"), errors),
            "case" => self.case_ref(o.get("case"), &format!("{at}.case"), errors),
            "mesh" if o.contains_key("case") => {
                if o.contains_key("mesh") {
                    e(
                        errors,
                        format!("{at}.case"),
                        "a mesh panel names its mesh or its case, not both",
                    );
                } else {
                    self.case_read(o.get("case"), &format!("{at}.case"), errors);
                }
            }
            "mesh" => self.mesh_ref(o.get("mesh"), &format!("{at}.mesh"), errors),
            "process" => {
                self.case_read(o.get("case"), &format!("{at}.case"), errors);
            }
            "setting" => {
                if let Some(case) = self.case_read(o.get("case"), &format!("{at}.case"), errors) {
                    setting_ref(&case, o.get("setting"), &format!("{at}.setting"), errors);
                }
            }
            "monitor" if o.contains_key("case") => {
                if o.contains_key("run") {
                    e(
                        errors,
                        format!("{at}.case"),
                        "a monitor panel names its run or its case, not both",
                    );
                } else if let Some(case) = self.case_read(o.get("case"), &format!("{at}.case"), errors) {
                    report_ref(&case, o.get("monitor"), &format!("{at}.monitor"), errors);
                }
            }
            "plot" if o.contains_key("case") => {
                if o.contains_key("run") {
                    e(
                        errors,
                        format!("{at}.case"),
                        "a plot panel names its run or its case, not both",
                    );
                } else {
                    self.case_read(o.get("case"), &format!("{at}.case"), errors);
                }
            }
            "field" if o.contains_key("case") => {
                if o.contains_key("run") {
                    e(
                        errors,
                        format!("{at}.case"),
                        "a field panel names its run or its case, not both",
                    );
                } else if o.contains_key("snapshot") {
                    e(
                        errors,
                        format!("{at}.snapshot"),
                        "a field panel of a case shows the latest snapshot of the case's newest run; name a run to show a chosen snapshot",
                    );
                } else if let Some(case) = self.case_read(o.get("case"), &format!("{at}.case"), errors) {
                    store_field_ref(&case, o.get("field"), &format!("{at}.field"), errors);
                }
            }
            "table" => {
                let key = format!("{at}.runs");
                match o.get("runs").and_then(Value::as_array) {
                    None => e(
                        errors,
                        key,
                        format!("is required: an array of 1 to {MAX_TABLE_RUNS} run ids"),
                    ),
                    Some(r) if r.is_empty() || r.len() > MAX_TABLE_RUNS => e(
                        errors,
                        key,
                        format!("holds {} runs; a table has 1 to {MAX_TABLE_RUNS}", r.len()),
                    ),
                    Some(r) => {
                        for (j, id) in r.iter().enumerate() {
                            let k = format!("{key}[{j}]");
                            if r[..j].contains(id) {
                                e(errors, k, format!("{id} is named twice"));
                            } else {
                                self.run_ref(Some(id), &k, errors);
                            }
                        }
                    }
                }
            }
            _ => {
                let key = format!("{at}.run");
                let Some(dir) = self.run_ref(o.get("run"), &key, errors) else {
                    return;
                };
                if kind == "field" {
                    self.field_ref(o, &dir, at, errors);
                } else if kind == "monitor" {
                    self.monitor_ref(o.get("monitor"), &dir, &format!("{at}.monitor"), errors);
                }
            }
        }
    }

    /// A run id whose `runs/<id>/run.json` exists: its folder, or an error at `key`.
    fn run_ref(&self, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) -> Option<PathBuf> {
        let Some(id) = v.and_then(Value::as_str) else {
            e(errors, key, "is required: a run id (see list_runs)");
            return None;
        };
        match self.project.run_dir(id) {
            Ok(d) if d.join("run.json").is_file() => Some(d),
            Ok(_) => {
                e(
                    errors,
                    key,
                    format!("{id}: no such run (runs/{id}/run.json is missing)"),
                );
                None
            }
            Err(x) => {
                e(errors, key, format!("{id}: not a run id ({x})"));
                None
            }
        }
    }

    fn case_ref(&self, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) {
        let Some(p) = v.and_then(Value::as_str) else {
            e(errors, key, "is required: a project-relative case file under cases/");
            return;
        };
        let norm = p.replace('\\', "/");
        let ext = Path::new(&norm).extension().and_then(|x| x.to_str()).unwrap_or("");
        if !norm.starts_with("cases/") || !(ext == "toml" || ext == "json") {
            e(
                errors,
                key,
                format!("{p}: a case is a .toml or .json file under cases/"),
            );
            return;
        }
        match rcfd_project::paths::resolve_in(self.project.root(), &norm) {
            Ok(f) if f.is_file() => {}
            Ok(_) => e(errors, key, format!("{p}: no such case file")),
            Err(x) => e(errors, key, format!("{p}: {x}")),
        }
    }

    /// ADR 0807 D1: a case as `case_ref` checks it that also reads as a case (`read_case_text`): the case, or errors at `key`.
    fn case_read(&self, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) -> Option<Case> {
        let before = errors.len();
        self.case_ref(v, key, errors);
        if errors.len() > before {
            return None;
        }
        let p = v.and_then(Value::as_str).unwrap_or_default().replace('\\', "/");
        let path = rcfd_project::paths::resolve_in(self.project.root(), &p).ok()?;
        match self.read_case_text(&path) {
            Ok((case, _)) => Some(case),
            Err(x) => {
                e(errors, key, format!("{p}: does not read as a case ({})", x.message));
                None
            }
        }
    }

    /// ADR 0807 D2: the value of each `setting` panel of view `v`, read from its case file now.
    fn setting_values(&self, v: &Value) -> Vec<Value> {
        let mut out = Vec::new();
        for (i, p) in v["panels"].as_array().into_iter().flatten().enumerate() {
            if p["kind"] != "setting" {
                continue;
            }
            let case = p["case"].as_str().unwrap_or_default().replace('\\', "/");
            let setting = p["setting"].as_str().unwrap_or_default();
            let read = rcfd_project::paths::resolve_in(self.project.root(), &case)
                .map_err(|x| x.to_string())
                .and_then(|f| self.read_case_text(&f).map_err(|x| x.message))
                .and_then(|(c, _)| c.get(setting).map_err(|x| x.to_string()));
            let mut one = json!({"panel": i, "case": case, "setting": setting});
            match read {
                Ok(value) => one["value"] = value,
                Err(x) => one["error"] = json!(x),
            }
            out.push(one);
        }
        out
    }

    fn mesh_ref(&self, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) {
        let Some(p) = v.and_then(Value::as_str) else {
            e(errors, key, "is required: a mesh of meshes/ (see list_meshes)");
            return;
        };
        let want = p.replace('\\', "/");
        let mut offset = 0u64;
        for _ in 0..MESH_PAGES {
            let page = match self.list_meshes(&json!({"offset": offset, "limit": 100})) {
                Ok(r) => r,
                Err(x) => {
                    e(
                        errors,
                        key,
                        format!("{p}: the meshes could not be listed ({})", x.message),
                    );
                    return;
                }
            };
            let listed = page["meshes"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|m| m["path"].as_str() == Some(want.as_str()));
            if listed {
                return;
            }
            match page["next_offset"].as_u64() {
                Some(n) => offset = n,
                None => break,
            }
        }
        e(
            errors,
            key,
            format!("{p}: not a mesh of meshes/ (list_meshes does not list it)"),
        );
    }

    fn field_ref(&self, o: &Map<String, Value>, dir: &Path, at: &str, errors: &mut Vec<ViewError>) {
        use rcfd_tsstore::{Reader, STORE_FILE};
        let key = format!("{at}.field");
        let Some(field) = o.get("field").and_then(Value::as_str) else {
            e(errors, key, "is required: a field stored in the run's field store");
            return;
        };
        let store = dir.join("fields");
        if !store.join(STORE_FILE).is_file() {
            e(
                errors,
                format!("{at}.run"),
                "the run has no stored fields (runs/<id>/fields)",
            );
            return;
        }
        let mut r = match Reader::open(&store) {
            Ok(r) => r,
            Err(x) => {
                e(
                    errors,
                    format!("{at}.run"),
                    format!("the run's field store does not read: {x}"),
                );
                return;
            }
        };
        let n = r.snapshots().len();
        if n == 0 {
            e(
                errors,
                format!("{at}.run"),
                "the run's field store holds no snapshot yet",
            );
            return;
        }
        let i = match o.get("snapshot") {
            None => n - 1,
            Some(s) => match s.as_u64() {
                Some(s) if (s as usize) < n => s as usize,
                _ => {
                    e(
                        errors,
                        format!("{at}.snapshot"),
                        format!("{s} is not a snapshot index (0 to {})", n - 1),
                    );
                    return;
                }
            },
        };
        match r.fields(i) {
            Ok(f) if f.iter().any(|f| f.name == field) => {}
            Ok(f) => {
                let names: Vec<String> = f.iter().map(|f| f.name.clone()).collect();
                e(
                    errors,
                    key,
                    format!("'{field}' is not stored at snapshot {i} (stored: {})", names.join(", ")),
                );
            }
            Err(x) => e(errors, key, format!("snapshot {i} does not read: {x}")),
        }
    }

    fn monitor_ref(&self, v: Option<&Value>, dir: &Path, key: &str, errors: &mut Vec<ViewError>) {
        let Some(name) = v.and_then(Value::as_str) else {
            e(
                errors,
                key,
                "is required: a monitor of the run (monitors.<name> of read_residuals)",
            );
            return;
        };
        let bytes = std::fs::read(dir.join("residuals.jsonl")).unwrap_or_default();
        let (series, _, _) = crate::residual_series(&bytes, 0, Some(2));
        let full = format!("monitors.{name}");
        if !series.contains_key(&full) {
            let have: Vec<&str> = series.keys().filter_map(|k| k.strip_prefix("monitors.")).collect();
            e(
                errors,
                key,
                format!("'{name}' is not a monitor of the run (monitors: {})", have.join(", ")),
            );
        }
    }

    /// `show_view {view, reason?}` (ADR 0805 D2): validate, count the open Studios, write the view and its journal line.
    pub fn show_view(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = journal::reason_arg(args)?;
        let view = args.get("view").cloned().unwrap_or(Value::Null);
        let errors = self.view_errors(&view);
        if let Some(first) = errors.first() {
            let list: Vec<Value> = errors
                .iter()
                .take(MAX_ERRORS)
                .map(|x| json!({"key": x.key, "reason": x.reason}))
                .collect();
            return Err(RpcError {
                code: VALIDATION,
                message: format!("view.{}: {}", first.key, first.reason).replace("view.: ", "view: "),
                data: Some(json!({"errors": list, "errors_total": errors.len()})),
            });
        }
        let (studios, screens) = canvases(self.project.root());
        if studios == 0 && screens > 0 {
            // ADR 1625 D7: such a Studio has windows and no canvas for a view
            return Err(err(
                BAD_STATE,
                "no Studio has this project open with a place for a view: the one that is open shows windows only. Show it with open_window instead (nothing was written)",
            ));
        }
        if studios == 0 {
            return Err(err(
                BAD_STATE,
                "no Studio has this project open, so there is nowhere to show the view: open the project folder in the Studio, then call show_view again (nothing was written)",
            ));
        }
        // ADR 0817 D3: a view of a run is shown as the layout of its case's category
        let (view, chosen) = match view.get("run").and_then(Value::as_str) {
            Some(run) => {
                let (v, c) = self.layout_of_run(run, view.get("title"), view.get("layout"))?;
                let errors = self.view_errors(&v);
                if let Some(first) = errors.first() {
                    return Err(err(
                        INTERNAL,
                        format!(
                            "the layout of {run} is not a valid view: {}: {}",
                            first.key, first.reason
                        ),
                    ));
                }
                (v, Some(c))
            }
            None => (view, None),
        };
        let mut file = Map::new();
        file.insert("format".into(), json!("rcfd-view-shown"));
        file.insert("version".into(), json!(VERSION));
        file.insert("shown".into(), json!(rcfd_project::time::now()));
        if let Some(a) = &self.actor {
            file.insert("actor".into(), a.to_json());
        }
        if let Some(r) = &reason {
            file.insert("reason".into(), json!(r));
        }
        if let Some(c) = &chosen {
            file.insert("chosen".into(), c.clone());
        }
        file.insert("view".into(), view.clone());
        let bytes = serde_json::to_vec_pretty(&Value::Object(file)).map_err(|x| err(INTERNAL, x.to_string()))?;
        let path = self.project.root().join(CURRENT);
        rcfd_api::cancel::begin_write();
        std::fs::create_dir_all(path.parent().expect("has a parent"))
            .map_err(|x| err(INTERNAL, format!("{CURRENT}: {x}")))?;
        rcfd_project::atomic::atomic_write(&path, &bytes).map_err(project_error)?;
        let hash = rcfd_project::records::hash_bytes(&bytes);
        let kinds: Vec<Value> = view["panels"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| p["kind"].clone())
            .collect();
        let mut line = Map::new();
        line.insert("path".into(), json!(CURRENT));
        line.insert("hash".into(), json!(hash));
        line.insert("panels".into(), json!(kinds));
        line.insert("studios".into(), json!(studios));
        journal::append(self.project.root(), VIEW_SHOWN, &self.origin("show_view", reason), line);
        let mut out = json!({"shown": true, "id": hash, "path": CURRENT, "hash": hash, "studios": studios, "panels": kinds.len()});
        if let Some(c) = &chosen {
            out["category"] = c["category"].clone();
            out["rule"] = c["rule"].clone();
        }
        Ok(out)
    }

    /// `read_view {}` (ADR 0805 D2): the view shown last, or `exists: false`.
    pub fn read_view(&self) -> Result<Value, RpcError> {
        let path = self.project.root().join(CURRENT);
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(x) if x.kind() == std::io::ErrorKind::NotFound => {
                return Ok(json!({"exists": false, "path": CURRENT, "view": null}))
            }
            Err(x) => return Err(err(INTERNAL, format!("{CURRENT}: {x}"))),
        };
        let v: Value = serde_json::from_slice(&bytes).map_err(|x| err(INTERNAL, format!("{CURRENT}: {x}")))?;
        let hash = rcfd_project::records::hash_bytes(&bytes);
        let mut out = json!({"exists": true, "path": CURRENT, "id": hash, "hash": hash, "shown": v["shown"],
            "actor": v.get("actor").cloned().unwrap_or(Value::Null), "reason": v.get("reason").cloned().unwrap_or(Value::Null),
            "view": v["view"]});
        // ADR 0807 D2: each shown setting's value, only for a view that has a setting panel
        let settings = self.setting_values(&v["view"]);
        if !settings.is_empty() {
            out["settings"] = Value::Array(settings);
        }
        // ADR 0817 D3: how a view of a run was chosen, only for such a view
        if let Some(c) = v.get("chosen") {
            out["chosen"] = c.clone();
        }
        // ADR 0826 D5: the steps of each process panel, only for a view that has one
        let process: Vec<Value> = v["view"]["panels"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, p)| p["kind"] == "process")
            .map(|(i, p)| {
                let mut one = self.process_steps(p["case"].as_str().unwrap_or_default());
                one["panel"] = json!(i);
                one
            })
            .collect();
        if !process.is_empty() {
            out["process"] = Value::Array(process);
        }
        Ok(out)
    }
}

/// ADR 0854 D1: the keys a `picture` panel may have, by the picture it names.
fn picture_keys_of(o: &Map<String, Value>) -> Vec<&'static str> {
    let mut keys = vec!["kind", "title", "run", "field", "snapshot", "picture"];
    keys.extend_from_slice(match o.get("picture").and_then(Value::as_str) {
        Some("iso") => &["level"][..],
        Some("slice") => &["axis", "at"][..],
        Some("cut_surface") => &["axis", "at", "keep", "vectors"][..],
        Some("streamlines") => &["axis", "seeds"][..],
        _ => &[][..],
    });
    keys
}

/// ADR 0854 D1: an axis key, `x`, `y` or `z`: its index, `None` when absent, or an error at `key`.
fn axis_key(v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) -> Option<usize> {
    let a = v?;
    match a.as_str() {
        Some("x") => Some(0),
        Some("y") => Some(1),
        Some("z") => Some(2),
        _ => {
            e(errors, key, format!("{a} is not an axis (x, y or z)"));
            None
        }
    }
}

/// ADR 0854 D1: a finite number, or an error at `key`.
fn finite_key(v: &Value, key: &str, errors: &mut Vec<ViewError>) -> Option<f64> {
    let x = v.as_f64().filter(|x| x.is_finite());
    if x.is_none() {
        e(errors, key, format!("{v} is not a finite number"));
    }
    x
}

impl Workspace {
    /// ADR 0854 D1: a `picture` panel: the run's stored field as a `field` panel checks it, the picture it names and
    /// that picture's keys, against the store (what the field view and `derive_picture` would refuse).
    fn picture_ref(&self, o: &Map<String, Value>, at: &str, errors: &mut Vec<ViewError>) {
        use rcfd_tsstore::{Location, Reader};
        let k = |s: &str| format!("{at}.{s}");
        let before = errors.len();
        let dir = self.run_ref(o.get("run"), &k("run"), errors);
        if let Some(dir) = &dir {
            self.field_ref(o, dir, at, errors);
        }
        let pic = match o.get("picture") {
            None => {
                e(
                    errors,
                    k("picture"),
                    format!("is required: one of {}", PICTURES.join(", ")),
                );
                return;
            }
            Some(p) => match p.as_str() {
                Some(s) if PICTURES.contains(&s) => s,
                _ => {
                    e(
                        errors,
                        k("picture"),
                        format!("{p} is not a picture (one of {})", PICTURES.join(", ")),
                    );
                    return;
                }
            },
        };
        let Some(dir) = dir else { return };
        if errors.len() > before {
            return;
        }
        // field_ref read the store; it is read again for the snapshot's fields, the mesh and its layers
        let Ok(mut r) = Reader::open(&dir.join("fields")) else {
            return;
        };
        let n = r.snapshots().len();
        let i = o
            .get("snapshot")
            .and_then(Value::as_u64)
            .map_or(n.saturating_sub(1), |s| s as usize);
        let field = o.get("field").and_then(Value::as_str).unwrap_or_default().to_string();
        let (Ok(fields), Ok(mesh)) = (r.fields(i), r.mesh_at(i)) else {
            return;
        };
        let n_cells = mesh.n_cells();
        let is_cell = |name: &str| {
            fields
                .iter()
                .any(|f| f.name == name && f.location == Location::Cell && f.n == n_cells)
        };
        let cell = is_cell(&field);
        let velocity = is_cell("ux") && is_cell("uy");
        let Ok(surface) = rcfd_post::picture::store_surface(&mesh) else {
            return;
        };
        let layers = rcfd_post::picture::mesh_layers(&surface, n_cells);
        // `at` strictly inside the stored surface's bounds along `axis`, compared as the f32 a cut holds
        let at_inside = |axis: usize, x: f64, errors: &mut Vec<ViewError>| {
            let (lo, hi, a) = (layers.min[axis] as f32, layers.max[axis] as f32, x as f32);
            if !(a > lo && a < hi) {
                e(
                    errors,
                    k("at"),
                    format!(
                        "{x} is not inside the stored mesh along {} ({lo} to {hi} m)",
                        ["x", "y", "z"][axis]
                    ),
                );
            }
        };
        let point_field = |errors: &mut Vec<ViewError>| {
            e(
                errors,
                k("field"),
                format!("'{field}' is a point field; a {pic} is drawn of a cell field"),
            );
        };
        let no_velocity = format!("need the stored velocity (cell fields ux and uy) at snapshot {i}");
        match pic {
            "iso" => {
                if !cell {
                    point_field(errors);
                }
                if layers.two_d {
                    e(
                        errors,
                        k("picture"),
                        "a 2D store (one cell layer) has no volume for an iso-surface",
                    );
                }
                match o.get("level") {
                    None => e(
                        errors,
                        k("level"),
                        "is required for an iso-surface: a value inside the field's range",
                    ),
                    Some(v) => {
                        if let (Some(level), true) = (finite_key(v, &k("level"), errors), cell) {
                            let Ok(values) = r.read_field(i, &field) else {
                                return;
                            };
                            let (lo, hi) = values
                                .iter()
                                .filter(|x| x.is_finite())
                                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
                            if !(level > lo && level < hi) {
                                e(
                                    errors,
                                    k("level"),
                                    format!(
                                        "{level} is not inside the range of '{field}' at snapshot {i}, {lo} to {hi}"
                                    ),
                                );
                            }
                        }
                    }
                }
            }
            "slice" => {
                if !cell {
                    point_field(errors);
                }
                let axis = axis_key(o.get("axis"), &k("axis"), errors);
                if !o.contains_key("axis") {
                    e(errors, k("axis"), "is required for a slice: x, y or z");
                }
                match o.get("at") {
                    None => e(errors, k("at"), "is required for a slice: the plane's coordinate (m)"),
                    Some(v) => {
                        if let (Some(x), Some(a)) = (finite_key(v, &k("at"), errors), axis) {
                            at_inside(a, x, errors);
                        }
                    }
                }
            }
            "cut_surface" => {
                let axis = axis_key(o.get("axis"), &k("axis"), errors);
                match (o.contains_key("axis"), o.contains_key("at")) {
                    (true, false) => e(errors, k("at"), "a cut names its plane by axis and at together"),
                    (false, true) => e(errors, k("axis"), "a cut names its plane by axis and at together"),
                    _ => {}
                }
                if let Some(a) = axis {
                    if layers.two_d {
                        e(
                            errors,
                            k("axis"),
                            "a 2D store (one cell layer) is drawn whole: a cut plane would only hide part of it",
                        );
                    } else if let Some(x) = o.get("at").and_then(|v| finite_key(v, &k("at"), errors)) {
                        at_inside(a, x, errors);
                    }
                }
                if let Some(keep) = o.get("keep") {
                    if !o.contains_key("axis") {
                        e(errors, k("keep"), "is given with a cut (axis and at)");
                    } else if keep != "below" && keep != "above" {
                        e(errors, k("keep"), format!("{keep} is not a side (below or above)"));
                    }
                }
                let vectors = match o.get("vectors") {
                    None => false,
                    Some(Value::Bool(b)) => *b,
                    Some(v) => {
                        e(errors, k("vectors"), format!("{v} is not a boolean"));
                        false
                    }
                };
                if vectors && !velocity {
                    e(errors, k("vectors"), format!("arrows {no_velocity}"));
                }
                if !o.contains_key("axis") && !o.contains_key("at") && !vectors {
                    e(
                        errors,
                        k("picture"),
                        "a cut_surface panel names a cut (axis and at) or vectors: true",
                    );
                }
            }
            _ => {
                axis_key(o.get("axis"), &k("axis"), errors);
                if let Some(s) = o.get("seeds") {
                    if !s.as_u64().is_some_and(|n| (1..=MAX_PICTURE_SEEDS).contains(&n)) {
                        e(
                            errors,
                            k("seeds"),
                            format!("{s} is not an integer 1 to {MAX_PICTURE_SEEDS}"),
                        );
                    }
                }
                if !velocity {
                    e(errors, k("picture"), format!("streamlines {no_velocity}"));
                }
            }
        }
    }

    /// ADR 0854 D1 and amendment 1: a `mesh_picture` panel's mesh, an entry of `list_meshes` that builds as the mesh of
    /// the case `{mesh: {source: "file", file}}`.
    fn mesh_picture_ref(&self, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) {
        let before = errors.len();
        self.mesh_ref(v, key, errors);
        if errors.len() > before {
            return;
        }
        let m = v.and_then(Value::as_str).unwrap_or_default().replace('\\', "/");
        let built = Case::from_json_in(&json!({"mesh": {"source": "file", "file": m}}), self.project.root())
            .map_err(|d| d.first().map(|d| d.message.clone()).unwrap_or_default())
            .and_then(|case| {
                self.build_case_mesh(&m, &case).map(|_| ()).map_err(|x| {
                    let first = x
                        .data
                        .as_ref()
                        .and_then(|d| d["diagnostics"][0]["message"].as_str().map(String::from));
                    first.unwrap_or(x.message)
                })
            });
        if let Err(x) = built {
            e(errors, key, format!("{m}: does not read as a mesh ({x})"));
        }
    }
}

/// ADR 0807 D1: `setting` of a `setting` panel, a path that `Case::get` reads in `case`.
fn setting_ref(case: &Case, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) {
    let Some(s) = v.and_then(Value::as_str) else {
        e(
            errors,
            key,
            "is required: a dotted setting path of the case (as edit_case takes it)",
        );
        return;
    };
    if s.is_empty() || s.chars().count() > MAX_SETTING || s.chars().any(char::is_control) {
        e(
            errors,
            key,
            format!("a setting path is 1 to {MAX_SETTING} characters with no control character"),
        );
        return;
    }
    if let Err(x) = case.get(s) {
        e(errors, key, format!("'{s}' is not a setting of the case ({x})"));
    }
}

/// ADR 0807 D1: `monitor` of a `monitor` panel with `case`, a report of the case (`reports.<monitor>`).
/// ADR 0859 D1: the field of a field panel of a case: a non-empty name, one of the case's `output.store_fields` where
/// the case gives a list of names.
fn store_field_ref(case: &Case, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) {
    let Some(f) = v.and_then(Value::as_str).filter(|f| !f.is_empty()) else {
        e(
            errors,
            key,
            "is required: a field the case stores (output.store_fields)",
        );
        return;
    };
    if let Ok(Value::Array(a)) = case.get("output.store_fields") {
        let names: Vec<&str> = a.iter().filter_map(Value::as_str).collect();
        if !names.is_empty() && !names.contains(&f) {
            e(
                errors,
                key,
                format!(
                    "'{f}' is not a field the case stores (output.store_fields: {})",
                    names.join(", ")
                ),
            );
        }
    }
}

fn report_ref(case: &Case, v: Option<&Value>, key: &str, errors: &mut Vec<ViewError>) {
    let Some(name) = v.and_then(Value::as_str) else {
        e(errors, key, "is required: a report of the case (reports.<name>)");
        return;
    };
    if name.is_empty() || name.contains('.') || case.get(&format!("reports.{name}")).is_err() {
        let have: Vec<String> = case
            .get("reports")
            .ok()
            .and_then(|r| r.as_object().map(|m| m.keys().cloned().collect()))
            .unwrap_or_default();
        e(
            errors,
            key,
            format!("'{name}' is not a report of the case (reports: {})", have.join(", ")),
        );
    }
}

/// The categories of a case (ADR 0817 D1): id and label, in the order of the rule.
pub const CATEGORIES: [(&str, &str); 6] = [
    ("multiphase", "Multiphase"),
    ("heat_transfer", "Heat transfer"),
    ("internal_flow_and_turbomachinery", "Internal flow and turbomachinery"),
    ("external_aerodynamics", "External aerodynamics"),
    ("structural", "Structural"),
    ("general", "General"),
];

/// The category of a case and the test of the rule that gave it (ADR 0817 D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    /// One of the ids of [`CATEGORIES`].
    pub id: &'static str,
    /// The rule text: the setting that decided, as the reply of `show_view` names it.
    pub rule: String,
}

fn category(id: &'static str, rule: impl Into<String>) -> Category {
    Category { id, rule: rule.into() }
}

/// The label of category `id` (`General` for an id that is not one).
pub fn category_label(id: &str) -> &'static str {
    CATEGORIES.iter().find(|(i, _)| *i == id).map_or("General", |(_, l)| l)
}

fn is_true(case: &Case, path: &str) -> bool {
    case.get(path).ok().and_then(|v| v.as_bool()) == Some(true)
}

fn text_of(case: &Case, path: &str) -> String {
    case.get(path)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn names(case: &Case, collection: &str) -> Vec<String> {
    let mut n = case.tree.names(collection).unwrap_or_default();
    n.sort();
    n
}

/// ADR 0817 D1, tests 3 to 12, and ADR 1366 after test 9: the category of a flow case.
pub fn flow_category(case: &Case) -> Category {
    for path in ["multiphase.enabled", "particles.enabled"] {
        if is_true(case, path) {
            return category("multiphase", format!("{path} = true"));
        }
    }
    for path in ["energy.enabled", "phase_change.enabled"] {
        if is_true(case, path) {
            return category("heat_transfer", format!("{path} = true"));
        }
    }
    for s in names(case, "sources") {
        let t = text_of(case, &format!("sources.{s}.type"));
        if t == "rotating_frame" || t == "mrf" {
            return category("internal_flow_and_turbomachinery", format!("sources.{s}.type = {t}"));
        }
    }
    if is_true(case, "mixing_plane.enabled") {
        return category("internal_flow_and_turbomachinery", "mixing_plane.enabled = true");
    }
    if text_of(case, "mesh.source") == "generator" && text_of(case, "mesh.generator") == "axial_fan_sector" {
        return category("internal_flow_and_turbomachinery", "mesh.generator = axial_fan_sector");
    }
    // ADR 1366 D1: a built or imported passage, in the place of its generator
    if let Some(rule) = rcfd_api::rotor_region::of_mesh_file(case) {
        return category("internal_flow_and_turbomachinery", rule);
    }
    let patches = names(case, "boundaries");
    for p in &patches {
        for key in ["velocity", "pressure"] {
            if text_of(case, &format!("boundaries.{p}.{key}")) == "freestream" {
                return category("external_aerodynamics", format!("boundaries.{p}.{key} = freestream"));
            }
        }
    }
    if !patches.is_empty() {
        return category(
            "internal_flow_and_turbomachinery",
            format!("boundaries: {} named, none freestream", patches.len()),
        );
    }
    category("general", "no boundaries are named")
}

/// ADR 0817 D1: the category of case text `text` (relative paths against `dir`, data files inside `sandbox`): read as a
/// flow case, or else as a solid case file. The flow case is returned with it when the text reads as one.
pub fn category_of_text(text: &str, dir: &Path, sandbox: Option<&Path>) -> (Option<Case>, Category) {
    match crate::plan::parse_case(text, dir, sandbox) {
        Ok(case) => {
            let c = flow_category(&case);
            (Some(case), c)
        }
        Err(d) => {
            if rcfd_api::solid_case::SolidCase::parse_toml_in(text, dir).is_ok() {
                return (
                    None,
                    category("structural", "a solid case file (docs/solid-case-file.md)"),
                );
            }
            let first = d
                .first()
                .map_or_else(|| "no diagnostic".to_string(), |x| x.message.clone());
            (
                None,
                category("general", format!("the case of the run does not read ({first})")),
            )
        }
    }
}

/// ADR 0817 D2: the report types of a category's monitors, in their order, and how many.
fn monitor_types(id: &str) -> (&'static [&'static str], usize) {
    match id {
        "external_aerodynamics" => (&["force_coefficient", "force", "moment"], 2),
        "internal_flow_and_turbomachinery" => (&["mass_flow", "area_average", "moment", "force"], 3),
        "heat_transfer" => (&["heat_flow", "expression"], 2),
        "multiphase" => (&["volume_integral", "volume_average"], 2),
        _ => (&[], 0),
    }
}

/// One template of a layout (ADR 0817 D2).
#[derive(Clone, Copy)]
enum Template {
    Case,
    Mesh,
    Field(&'static str),
    Monitors,
    /// ADR 0840 D5: one monitor panel per name whose series is in `residuals.jsonl`.
    Reported(&'static [&'static str]),
    Plot,
    Table,
}

fn templates(id: &str) -> &'static [Template] {
    use Template::*;
    match id {
        "external_aerodynamics" => &[Field("ux"), Field("p"), Monitors, Plot, Table],
        "internal_flow_and_turbomachinery" => &[Mesh, Field("ux"), Field("p"), Monitors, Plot],
        "heat_transfer" => &[Field("T"), Field("ux"), Monitors, Plot, Table],
        "multiphase" => &[Field("alpha"), Field("ux"), Field("p"), Monitors, Plot, Table],
        // ADR 0840 D5: the stored displacement and stress of a solid run and its report's values
        "structural" => &[
            Case,
            Field("u_magnitude"),
            Field("von_mises"),
            Reported(&["displacement_max_magnitude", "von_mises_max"]),
            Table,
        ],
        _ => &[Case, Plot, Table],
    }
}

/// The names of the fields of the last snapshot of the store at `dir/fields` (empty when there is none).
fn last_fields(dir: &Path) -> Vec<String> {
    use rcfd_tsstore::{Reader, STORE_FILE};
    let store = dir.join("fields");
    if !store.join(STORE_FILE).is_file() {
        return Vec::new();
    }
    let Ok(mut r) = Reader::open(&store) else {
        return Vec::new();
    };
    let n = r.snapshots().len();
    if n == 0 {
        return Vec::new();
    }
    r.fields(n - 1)
        .map(|f| f.into_iter().map(|f| f.name).collect())
        .unwrap_or_default()
}

impl Workspace {
    /// ADR 0817 D1: the category of run `run` (its folder `dir`, its `run.json` case `kase`), read from the run's
    /// `case.snapshot`, or the case file where there is none; also the case it read and the record it read it from.
    fn run_category(&self, run: &str, dir: &Path, kase: &str) -> (Option<Case>, Category, String) {
        let root = self.project.root();
        let case_dir = root.join(Path::new(kase).parent().unwrap_or(Path::new("")));
        let snap = dir.join("case.snapshot");
        let (text, from) = match std::fs::read(&snap) {
            Ok(b) => (b, format!("runs/{run}/case.snapshot")),
            Err(_) => match rcfd_project::paths::resolve_in(root, kase).and_then(|f| rcfd_project::atomic::read(&f)) {
                Ok(b) => (b, kase.to_string()),
                Err(x) => {
                    return (
                        None,
                        category("general", format!("the case of the run does not read ({x})")),
                        kase.to_string(),
                    )
                }
            },
        };
        let Ok(text) = String::from_utf8(text) else {
            return (
                None,
                category("general", "the case of the run does not read (not UTF-8 text)"),
                from,
            );
        };
        let (case, c) = category_of_text(&text, &case_dir, Some(root));
        (case, c, from)
    }

    /// ADR 0817 D2, D3: the view of the layout of run `run`'s category, and what `show_view` records of the choice.
    pub fn layout_of_run(
        &self,
        run: &str,
        title: Option<&Value>,
        layout: Option<&Value>,
    ) -> Result<(Value, Value), RpcError> {
        let dir = self
            .project
            .run_dir(run)
            .map_err(|x| err(VALIDATION, format!("{run}: not a run id ({x})")))?;
        let record: Value = std::fs::read(dir.join("run.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .ok_or_else(|| err(VALIDATION, format!("{run}: runs/{run}/run.json does not read")))?;
        let kase = record["case"].as_str().unwrap_or_default().replace('\\', "/");
        let (case, cat, from) = self.run_category(run, &dir, &kase);
        let mut none = Vec::new();
        let case_ok = {
            self.case_ref(Some(&json!(kase)), "case", &mut none);
            none.is_empty()
        };
        let mesh_ok = case_ok && self.case_read(Some(&json!(kase)), "case", &mut none).is_some();
        let fields = last_fields(&dir);
        let residuals = std::fs::read(dir.join("residuals.jsonl")).unwrap_or_default();
        let (series, _, _) = crate::residual_series(&residuals, 0, Some(2));
        let mut panels = Vec::new();
        for t in templates(cat.id) {
            match *t {
                Template::Case if case_ok => panels.push(json!({"kind": "case", "title": "Case", "case": kase})),
                Template::Mesh if mesh_ok => panels.push(json!({"kind": "mesh", "title": "Mesh", "case": kase})),
                Template::Field(f) if fields.iter().any(|n| n == f) => {
                    panels.push(json!({"kind": "field", "title": f, "run": run, "field": f}))
                }
                Template::Monitors => {
                    let (types, k) = monitor_types(cat.id);
                    let Some(case) = &case else { continue };
                    let reports = names(case, "reports");
                    let mut chosen = Vec::new();
                    for ty in types {
                        for r in &reports {
                            if text_of(case, &format!("reports.{r}.type")) == *ty
                                && series.contains_key(&format!("monitors.{r}"))
                                && chosen.len() < k
                            {
                                chosen.push(r.clone());
                            }
                        }
                    }
                    for r in chosen {
                        panels.push(json!({"kind": "monitor", "title": r, "run": run, "monitor": r}));
                    }
                }
                Template::Reported(names) => {
                    for r in names.iter().filter(|r| series.contains_key(&format!("monitors.{r}"))) {
                        panels.push(json!({"kind": "monitor", "title": r, "run": run, "monitor": r}));
                    }
                }
                Template::Plot if !residuals.is_empty() => {
                    panels.push(json!({"kind": "plot", "title": "Residuals", "run": run}))
                }
                Template::Table => panels.push(json!({"kind": "table", "title": "Run", "runs": [run]})),
                _ => {}
            }
        }
        let label = category_label(cat.id);
        let title = title
            .cloned()
            .unwrap_or_else(|| json!(format!("{label}: {kase} ({run})")));
        let layout = layout.cloned().unwrap_or_else(|| json!({"columns": 2}));
        let view = json!({"version": VERSION, "title": title, "layout": layout, "panels": panels});
        let chosen = json!({"run": run, "case": kase, "category": cat.id, "rule": cat.rule, "from": from});
        Ok((view, chosen))
    }
}

/// The registry folder of the canvases of the project at canonical `root` (ADR 0805 D3).
pub fn registry_dir(root: &Path) -> PathBuf {
    let h = rcfd_project::records::hash_bytes(root.display().to_string().as_bytes());
    let hex = h.trim_start_matches("fnv64:");
    std::env::temp_dir().join("rcfd-canvas").join(hex)
}

/// The canvas registration of this process: its registry file, removed when it is dropped.
#[derive(Debug)]
pub struct Canvas {
    file: PathBuf,
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // ADR 1773 D8: why the project could not be read stays for the next tool that asks for a window
        if !entry(&self.file)["failed"].is_string() {
            let _ = std::fs::remove_file(&self.file);
        }
    }
}

/// One entry of the registry; null when it cannot be read.
fn entry(file: &Path) -> Value {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// How long the entry of a Studio that could not read the project is kept (ADR 1773 D8).
pub const FAILED_KEEP: std::time::Duration = std::time::Duration::from_secs(600);

/// The canvas of this process, if it is one, is reading the project for the first time (`Some(None)`), could not
/// (`Some(Some(why))`), or has read it (`None`) (ADR 1773 D8).
pub(crate) fn tell_reading(root: &Path, reading: Option<Option<&str>>) {
    let dir = registry_dir(root);
    let pid = std::process::id();
    let file = dir.join(format!("{pid}.json"));
    let Value::Object(mut body) = entry(&file) else { return };
    body.remove("reading");
    body.remove("failed");
    match reading {
        Some(None) => drop(body.insert("reading".into(), json!(true))),
        Some(Some(why)) => drop(body.insert("failed".into(), json!(why))),
        None => {}
    }
    let _ = write_entry(&dir, &file, &Value::Object(body));
}

/// Write this process's entry whole or not at all: whoever looks takes away an entry that cannot be read (ADR 1773,
/// addendum 1). It is not made in the folder itself, where every file is an entry.
fn write_entry(dir: &Path, file: &Path, body: &Value) -> std::io::Result<()> {
    let made = dir.with_extension(format!("{}.tmp", std::process::id()));
    let r = std::fs::write(&made, body.to_string()).and_then(|()| std::fs::rename(&made, file));
    if r.is_err() {
        let _ = std::fs::remove_file(&made);
    }
    r
}

/// Register this process as a canvas of the project at canonical `root` (`rcfd-mcp --canvas`).
pub fn register_canvas(root: &Path) -> std::io::Result<Canvas> {
    register(root, false)
}

/// [`register_canvas`] of a Studio that shows windows only (`rcfd-mcp --canvas --screens`, ADR 1625 D6, D7); refused when a
/// Studio shows them already.
pub fn register_screens(root: &Path) -> std::io::Result<Canvas> {
    if live_canvases(root) > 0 {
        return Err(std::io::Error::other(
            "a Studio shows the windows of this project already",
        ));
    }
    register(root, true)
}

fn register(root: &Path, screens: bool) -> std::io::Result<Canvas> {
    let dir = registry_dir(root);
    std::fs::create_dir_all(&dir)?;
    let pid = std::process::id();
    // ADR 1773 D8: this one reads the project anew, so what kept the one before from it is over
    for f in std::fs::read_dir(&dir)?.flatten() {
        if !lives(&entry(&f.path())) {
            let _ = std::fs::remove_file(f.path());
        }
    }
    let file = dir.join(format!("{pid}.json"));
    let mut body = json!({"pid": pid, "root": root.display().to_string(), "started": rcfd_project::time::now()});
    if screens {
        body["screens"] = json!(true);
    }
    write_entry(&dir, &file, &body)?;
    Ok(Canvas { file })
}

/// The number of live canvases of the project at canonical `root`; registry files of processes that are gone are removed.
pub fn live_canvases(root: &Path) -> usize {
    let (views, screens) = canvases(root);
    views + screens
}

/// [`live_canvases`], those with a place for a view and those that show windows only (ADR 1625 D7).
fn canvases(root: &Path) -> (usize, usize) {
    let s = studios(root);
    (s.views, s.screens)
}

/// Whether the process of a registry entry still runs.
fn lives(body: &Value) -> bool {
    body["pid"]
        .as_u64()
        .is_some_and(|pid| rcfd_runner::sys::pid_alive(pid as u32, CANVAS_EXE))
}

/// The Studios of a project, as the registry has them.
#[derive(Debug, Default)]
pub(crate) struct Studios {
    /// Those with a place for a view.
    pub views: usize,
    /// Those that show windows only.
    pub screens: usize,
    /// How many of both are still reading the project (ADR 1773 D8).
    pub reading: usize,
    /// Why one that is gone could not read it.
    pub failed: Option<String>,
}

#[cfg(test)]
thread_local! {
    /// How often this thread has called [`studios`].
    pub(crate) static LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn studios(root: &Path) -> Studios {
    #[cfg(test)]
    LOOKS.set(LOOKS.get() + 1);
    let mut s = Studios::default();
    let Ok(rd) = std::fs::read_dir(registry_dir(root)) else {
        return s;
    };
    for f in rd.flatten() {
        let p = f.path();
        let body = entry(&p);
        let reading = body["reading"] == true;
        if lives(&body) {
            match body["screens"] == true {
                true => s.screens += 1,
                false => s.views += 1,
            }
            s.reading += usize::from(reading);
            continue;
        }
        let why = match body["failed"].as_str() {
            Some(why) => Some(why.to_string()),
            None if reading => Some("its engine ended while it was still reading".into()),
            None => None,
        };
        let kept = f.metadata().and_then(|m| m.modified());
        if why.is_some() && kept.is_ok_and(|t| t.elapsed().map_or(true, |age| age <= FAILED_KEEP)) {
            s.failed = why;
        } else {
            let _ = std::fs::remove_file(&p);
        }
    }
    s
}

// ---- ADR 0823 (F-980): a view exported as one self-contained styled HTML page ----

/// The journal kind of an exported view (ADR 0823 D1).
pub const VIEW_EXPORTED: &str = "view_exported";
/// The project folder of exported pages.
pub const EXPORTS: &str = "exports";
/// Samples per series, as the Studio reads them (`SERIES_POINTS` of apps/studio-web/src/shared/run.ts).
pub const SERIES_POINTS: u64 = 800;
/// The page's Content-Security-Policy (ADR 0823 D2): nothing is fetched; styles are inline, pictures `data:` only;
/// ADR 1037 (F-994): fonts `data:` only.
pub const EXPORT_CSP: &str = "default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:";
/// Longest `out` of `export_view`, in characters.
pub const MAX_OUT: usize = 200;
/// The Studio's stylesheets the page carries (ADR 0823 D2), in this order.
pub const EXPORT_STYLES: [(&str, &str); 4] = [
    (
        "design/tokens.css",
        include_str!("../../../apps/studio-web/src/renderer/design/tokens.css"),
    ),
    (
        "base.css",
        include_str!("../../../apps/studio-web/src/renderer/base.css"),
    ),
    (
        "canvas/canvas.css",
        include_str!("../../../apps/studio-web/src/renderer/canvas/canvas.css"),
    ),
    (
        "canvas/export.css",
        include_str!("../../../apps/studio-web/src/renderer/canvas/export.css"),
    ),
];
/// ADR 1037 (F-994) D2: the Archivo faces the Studio shows (400, 500, 700), as the Studio's build writes them
/// (`npm run fonts:export`, apps/studio-web/scripts/write-export-fonts.mjs): their rules, each source `url(./<file>)`.
pub const EXPORT_FONT_CSS: &str = include_str!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo.css");
/// ADR 1037 D2: the nine font files `EXPORT_FONT_CSS` names, by name.
pub const EXPORT_FONTS: [(&str, &[u8]); 9] = [
    (
        "archivo-vietnamese-400-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-vietnamese-400-normal.woff2"),
    ),
    (
        "archivo-latin-ext-400-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-latin-ext-400-normal.woff2"),
    ),
    (
        "archivo-latin-400-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-latin-400-normal.woff2"),
    ),
    (
        "archivo-vietnamese-500-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-vietnamese-500-normal.woff2"),
    ),
    (
        "archivo-latin-ext-500-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-latin-ext-500-normal.woff2"),
    ),
    (
        "archivo-latin-500-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-latin-500-normal.woff2"),
    ),
    (
        "archivo-vietnamese-700-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-vietnamese-700-normal.woff2"),
    ),
    (
        "archivo-latin-ext-700-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-latin-ext-700-normal.woff2"),
    ),
    (
        "archivo-latin-700-normal.woff2",
        include_bytes!("../../../apps/studio-web/src/renderer/canvas/export-fonts/archivo-latin-700-normal.woff2"),
    ),
];
/// ADR 1037 D3: the fonts' licence (SIL Open Font License 1.1, the package's `LICENSE`), which every page carries.
pub const EXPORT_FONT_LICENCE: &str = include_str!("../../../apps/studio-web/src/renderer/canvas/export-fonts/LICENSE");

/// ADR 1037 D2: `EXPORT_FONT_CSS` with each `url(./<file>)` replaced by the file as a `data:` URL.
pub fn export_font_faces() -> String {
    let mut css = EXPORT_FONT_CSS.to_string();
    for (name, bytes) in EXPORT_FONTS {
        css = css.replace(
            &format!("url(./{name})"),
            &format!("url(data:font/woff2;base64,{})", rcfd_api::service::base64(bytes)),
        );
    }
    css
}

/// Width of a picture's view box.
const PIC_W: f64 = 480.0;
/// Greatest height of a picture's view box.
const PIC_H: f64 = 360.0;

/// Text for HTML: `&`, `<`, `>`, `"` and `'` escaped.
pub(crate) fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// ADR 0823 amendment 4: a number as the Studio writes it, JavaScript's `String(x)` (ECMA-262 `Number::toString`): the
/// shortest digits that read back as the same `f64`, of two equally near the even one; `null` when not finite.
fn num(x: f64) -> String {
    if !x.is_finite() {
        return "null".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    let e = format!("{:e}", x.abs());
    let (m, p) = e.split_once('e').unwrap_or((&e, "0"));
    let mut digits: Vec<u8> = m.bytes().filter(|b| *b != b'.').collect();
    let mut n = p.parse::<i32>().unwrap_or(0) + 1;
    let k = digits.len();
    // of two shortest texts equally near x, the even one: x lies halfway when its exact expansion has k + 1 digits
    // ending in 5
    let exact = format!("{:.800e}", x.abs());
    let (em, _) = exact.split_once('e').unwrap_or((&exact, "0"));
    let all: Vec<u8> = em.bytes().filter(|b| *b != b'.').collect();
    let sig = all.iter().rposition(|b| *b != b'0').map_or(0, |i| i + 1);
    if sig == k + 1 && all[k] == b'5' {
        let mut down = all[..k].to_vec();
        if (down[k - 1] - b'0') % 2 == 1 {
            // the even neighbour is the one above: add one in the last place
            let mut i = k;
            loop {
                if i == 0 {
                    down.insert(0, b'1');
                    n += 1;
                    break;
                }
                i -= 1;
                if down[i] == b'9' {
                    down[i] = b'0';
                } else {
                    down[i] += 1;
                    break;
                }
            }
        }
        while down.len() > 1 && down.last() == Some(&b'0') {
            down.pop();
        }
        digits = down;
    }
    let k = digits.len() as i32;
    let d = String::from_utf8(digits).unwrap_or_default();
    let body = if k <= n && n <= 21 {
        format!("{d}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &d[..n as usize], &d[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{d}", "0".repeat((-n) as usize))
    } else {
        let s = if n - 1 < 0 { '-' } else { '+' };
        let mant = if k == 1 {
            d.clone()
        } else {
            format!("{}.{}", &d[..1], &d[1..])
        };
        format!("{mant}e{s}{}", (n - 1).abs())
    };
    format!("{}{body}", if x < 0.0 { "-" } else { "" })
}

/// ADR 0823 amendment 4: a value as the Studio's `JSON.stringify` writes it: JSON, each `f64` by [`num`].
fn js_json(v: &Value) -> String {
    match v {
        Value::Number(x) if x.is_f64() => num(x.as_f64().unwrap_or(f64::NAN)),
        Value::Array(a) => format!("[{}]", a.iter().map(js_json).collect::<Vec<_>>().join(",")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!("{}:{}", Value::String(k.clone()), js_json(x)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => other.to_string(),
    }
}

/// ADR 1032 (F-993): a step as the Studio shows it, an integer: the decimal digits of a finite integral `x` below 2^53
/// in magnitude (`-0` writes `0`), else [`num`] (`String(x)`).
fn step_text(x: f64) -> String {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 {
        format!("{}", x as i64)
    } else {
        num(x)
    }
}

/// One located refusal of `export_view` (error 1003, as `show_view`'s).
fn refusal(errors: &[ViewError]) -> RpcError {
    let first = &errors[0];
    let list: Vec<Value> = errors
        .iter()
        .take(MAX_ERRORS)
        .map(|x| json!({"key": x.key, "reason": x.reason}))
        .collect();
    RpcError {
        code: VALIDATION,
        message: format!("view.{}: {}", first.key, first.reason)
            .replace("view.out: ", "out: ")
            .replace("view.: ", "view: "),
        data: Some(json!({"errors": list, "errors_total": errors.len()})),
    }
}

/// ADR 0823 D1: the errors of `out`, a project-relative `exports/<name>.html`.
fn out_errors(out: &Value) -> Vec<ViewError> {
    let mut errors = Vec::new();
    let reason = format!(
        "is a project-relative path exports/<name>.html, 1 to {MAX_OUT} characters, the name of A-Z a-z 0-9 . _ - only"
    );
    let ok = out.as_str().is_some_and(|o| {
        let name = o.strip_prefix("exports/").unwrap_or("");
        o.chars().count() <= MAX_OUT
            && name.len() > ".html".len()
            && name.ends_with(".html")
            && !name.starts_with('.')
            && !name.contains("..")
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
    });
    if !ok {
        e(&mut errors, "out", reason);
    }
    errors
}

/// The colour of table entry `k` of 256 (`colormap.ts`: entry k is `colormap(k / 255)`), as `#rrggbb`.
fn lut_hex(k: usize) -> String {
    let [r, g, b] = rcfd_post::render::colormap(k as f64 / 255.0);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The table entry of value `v` in the range `lo..hi`, as the Studio's shader finds it (`colormap.ts` lines 10 to 13).
fn lut_index(v: f32, lo: f32, hi: f32) -> usize {
    let inv = if hi > lo {
        (1.0 / (f64::from(hi) - f64::from(lo))) as f32
    } else {
        1.0
    };
    let t = ((v - lo) * inv).clamp(0.0, 1.0);
    let t = if t.is_nan() { 0.0 } else { t };
    ((t * 255.0 + 0.5).floor() as usize).min(255)
}

/// Projected surface for an exported SVG: drawn solid triangles (`order`, `tris`, Lambert `shades`), optional
/// translucent context wireframe triangles (`wire`, for 3D fluid-envelope boundaries around internal solid walls),
/// `is_3d`, and viewBox.
struct ProjectedSurface {
    order: Vec<usize>,
    tris: Vec<[[f64; 2]; 3]>,
    shades: Vec<f64>,
    wire: Vec<[[f64; 2]; 3]>,
    is_3d: bool,
    width: f64,
    height: f64,
}

/// Patch role for 3D surface rendering: `0` = internal solid wall, `1` = outer shroud/casing ring, `2` = open fluid
/// cap or periodic seam.
fn patch_role(p: &rcfd_mesh::Patch) -> u8 {
    if p.kind != rcfd_mesh::PatchKind::Wall {
        return 2;
    }
    let name = p.name.to_ascii_lowercase();
    if matches!(name.as_str(), "shroud" | "casing") {
        1
    } else if matches!(name.as_str(), "farfield" | "inlet" | "outlet" | "seam_lo" | "seam_hi") {
        2
    } else {
        0
    }
}

/// Triangle-to-role classification matching `rcfd_post::picture::store_surface`'s boundary-face iteration order.
fn surface_patch_roles(mesh: &rcfd_mesh::Mesh, n_triangles: usize) -> Vec<u8> {
    let t = mesh.topology();
    let mut roles = Vec::with_capacity(n_triangles);
    for f in t.neighbour.len()..t.owner.len() {
        let role = mesh.patch_of_face(f).map_or(0, patch_role);
        let n_corners = t.face_offsets[f + 1] - t.face_offsets[f];
        for _ in 0..n_corners.saturating_sub(2) {
            roles.push(role);
        }
    }
    roles
}

/// Rotational periodicity of a sector mesh (e.g. one blade passage of an `X`-blade axial fan), returning the
/// rotation definition and full-360° copy count `X` when the cyclic angle cleanly divides `2π`.
fn periodic_rotor(mesh: &rcfd_mesh::Mesh) -> Option<(rcfd_mesh::PeriodicRotation, usize)> {
    for p in mesh.patches() {
        if p.kind == rcfd_mesh::PatchKind::Cyclic {
            if let Some(rot) = p.rotation {
                let ang = rot.angle.abs();
                if ang > 1e-4 {
                    let n = (std::f64::consts::TAU / ang).round() as usize;
                    if (2..=36).contains(&n) && (n as f64 * ang - std::f64::consts::TAU).abs() < 0.05 {
                        return Some((rot, n));
                    }
                }
            }
        }
    }
    None
}

/// Rotate point `pt` by angle `theta` (radians, right-handed) about the axis `axis` (unit) through `origin`.
fn rotate_about(pt: [f64; 3], origin: [f64; 3], axis: [f64; 3], theta: f64) -> [f64; 3] {
    let (s, c) = theta.sin_cos();
    let t = 1.0 - c;
    let r = [pt[0] - origin[0], pt[1] - origin[1], pt[2] - origin[2]];
    let d = axis[0] * r[0] + axis[1] * r[1] + axis[2] * r[2];
    let cx = [
        axis[1] * r[2] - axis[2] * r[1],
        axis[2] * r[0] - axis[0] * r[2],
        axis[0] * r[1] - axis[1] * r[0],
    ];
    [
        origin[0] + r[0] * c + cx[0] * s + axis[0] * d * t,
        origin[1] + r[1] * c + cx[1] * s + axis[1] * d * t,
        origin[2] + r[2] * c + cx[2] * s + axis[2] * d * t,
    ]
}

/// Project `s` for SVG export: face-on orthographic along the thin axis for 2D stores, and 3D isometric (Studio's
/// fitted `(1, -1.6, 1.1)` direction) for 3D stores. When a 3D mesh has internal solid walls (e.g. a fan blade and
/// hub) inside a fluid envelope, the solid walls are drawn back-to-front in full colour; rotationally periodic
/// sectors are replicated `X` times around 360° into the full rotor with a translucent circular shroud ring.
fn projected(s: &rcfd_post::picture::StoreSurface, mesh: &rcfd_mesh::Mesh) -> ProjectedSurface {
    let layers = rcfd_post::picture::mesh_layers(s, mesh.n_cells());
    if layers.two_d {
        let w = layers.thin;
        let sign = rcfd_post::picture::FRONT_SIGN[w];
        let (mut a, mut b) = ((w + 1) % 3, (w + 2) % 3);
        if sign < 0.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let mut keep: Vec<(f64, usize)> = Vec::new();
        for t in 0..s.n_triangles() {
            let p: Vec<[f64; 3]> = (0..3).map(|k| s.corner(t, k).map(f64::from)).collect();
            let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            if n[w] * sign > 0.0 {
                keep.push((sign * (p[0][w] + p[1][w] + p[2][w]) / 3.0, t));
            }
        }
        keep.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        let (mut amin, mut amax, mut bmin, mut bmax) =
            (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for &(_, t) in &keep {
            for k in 0..3 {
                let c = s.corner(t, k);
                amin = amin.min(f64::from(c[a]));
                amax = amax.max(f64::from(c[a]));
                bmin = bmin.min(f64::from(c[b]));
                bmax = bmax.max(f64::from(c[b]));
            }
        }
        let (ra, rb) = ((amax - amin).max(1e-30), (bmax - bmin).max(1e-30));
        let scale = (PIC_W / ra).min(PIC_H / rb);
        let (width, height) = (ra * scale, rb * scale);
        let tris = keep
            .iter()
            .map(|&(_, t)| {
                [0, 1, 2].map(|k| {
                    let c = s.corner(t, k);
                    [(f64::from(c[a]) - amin) * scale, (bmax - f64::from(c[b])) * scale]
                })
            })
            .collect();
        let n_keep = keep.len();
        return ProjectedSurface {
            order: keep.iter().map(|k| k.1).collect(),
            tris,
            shades: vec![1.0; n_keep],
            wire: Vec::new(),
            is_3d: false,
            width,
            height,
        };
    }

    let norm = |v: [f64; 3]| {
        let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-30);
        [v[0] / m, v[1] / m, v[2] / m]
    };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };

    let roles = surface_patch_roles(mesh, s.n_triangles());
    let has_solid = roles.len() == s.n_triangles() && roles.contains(&0);
    let has_env = roles.len() == s.n_triangles() && roles.iter().any(|&r| r > 0);
    let split_solid = has_solid && has_env;
    let rotor = if split_solid { periodic_rotor(mesh) } else { None };

    let ext = [
        layers.max[0] - layers.min[0],
        layers.max[1] - layers.min[1],
        layers.max[2] - layers.min[2],
    ];
    let (view, up0) = if rotor.is_some() {
        // Front 3/4 view (~26 deg off-axis) looking into the circular face of the full 360° rotor.
        (norm([0.28, -0.34, -0.90]), [0.0, 1.0, 0.0])
    } else if ext[2] > ext[0] && ext[2] > ext[1] {
        (norm([0.65, -0.55, -1.15]), [1.0, 0.0, 0.0])
    } else {
        (norm([1.0, -1.6, 1.1]), [0.0, 0.0, 1.0])
    };
    let right = norm(cross(up0, view));
    let up = cross(view, right);
    let light = norm([
        0.55 * view[0] + 0.45 * up[0] - 0.35 * right[0],
        0.55 * view[1] + 0.45 * up[1] - 0.35 * right[1],
        0.55 * view[2] + 0.45 * up[2] - 0.35 * right[2],
    ]);

    let (n_copies, origin, axis, step) = match rotor {
        Some((rot, n)) => (n, rot.origin, norm(rot.axis), std::f64::consts::TAU / n as f64),
        None => (1, [0.0; 3], [0.0, 0.0, 1.0], 0.0),
    };

    let mut solid: Vec<(f64, usize, [[f64; 3]; 3], f64)> = Vec::new();
    let mut wire_pts: Vec<[[f64; 3]; 3]> = Vec::new();
    for copy in 0..n_copies {
        let theta = copy as f64 * step;
        for t in 0..s.n_triangles() {
            let role = if split_solid { roles[t] } else { 0 };
            if split_solid && n_copies > 1 && role == 2 {
                // Omit internal periodic seams and inlet/outlet caps when tiling the full 360° rotor.
                continue;
            }
            let p = [0, 1, 2].map(|k| {
                let c = s.corner(t, k).map(f64::from);
                if copy == 0 {
                    c
                } else {
                    rotate_about(c, origin, axis, theta)
                }
            });
            let u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let n = cross(u, v);
            let facing = dot(n, view);
            if split_solid {
                if role == 0 {
                    // Boundary normals point out of the fluid (into the solid), so fluid-facing solid faces have facing < 0.
                    if facing < 0.0 {
                        let depth = (dot(p[0], view) + dot(p[1], view) + dot(p[2], view)) / 3.0;
                        let n_out = norm([-n[0], -n[1], -n[2]]);
                        let lambert = dot(n_out, light).clamp(0.0, 1.0);
                        let shade = 0.42 + 0.58 * lambert;
                        solid.push((depth, t, p, shade));
                    }
                } else {
                    wire_pts.push(p);
                }
            } else if facing > 0.0 {
                let depth = (dot(p[0], view) + dot(p[1], view) + dot(p[2], view)) / 3.0;
                let n_out = norm(n);
                let shade = 0.42 + 0.58 * dot(n_out, light).clamp(0.0, 1.0);
                solid.push((depth, t, p, shade));
            }
        }
    }
    // Close the front circular face of a periodic rotor hub (unmeshed motor nose) so rear blades never bleed
    // through an open cylinder. Uses sentinel index `usize::MAX` so field plots never assign a synthetic scalar value.
    if n_copies > 1 && !solid.is_empty() {
        let mut r_hub = f64::INFINITY;
        let mut z_min = f64::INFINITY;
        let mut z_max = f64::NEG_INFINITY;
        for &(_, _, p, _) in &solid {
            for c in p {
                let d = [c[0] - origin[0], c[1] - origin[1], c[2] - origin[2]];
                let z = dot(d, axis);
                let rad =
                    ((d[0] - z * axis[0]).powi(2) + (d[1] - z * axis[1]).powi(2) + (d[2] - z * axis[2]).powi(2)).sqrt();
                if rad > 1e-6 {
                    r_hub = r_hub.min(rad);
                }
                z_min = z_min.min(z);
                z_max = z_max.max(z);
            }
        }
        if r_hub.is_finite() && z_min.is_finite() {
            let z_front = if dot(axis, view) < 0.0 { z_min } else { z_max };
            let cap_n = if dot(axis, view) < 0.0 {
                [-axis[0], -axis[1], -axis[2]]
            } else {
                axis
            };
            let cap_shade = 0.42 + 0.58 * dot(cap_n, light).clamp(0.0, 1.0);
            let center = [
                origin[0] + z_front * axis[0],
                origin[1] + z_front * axis[1],
                origin[2] + z_front * axis[2],
            ];
            // Build an orthonormal basis (e1, e2) perpendicular to `axis`.
            let ref_v = if axis[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let e1 = norm(cross(axis, ref_v));
            let e2 = cross(axis, e1);
            let segs = (n_copies * 4).max(36);
            let ring_pt = |i: usize| {
                let a = std::f64::consts::TAU * (i as f64) / (segs as f64);
                let (sa, ca) = a.sin_cos();
                [
                    center[0] + r_hub * (ca * e1[0] + sa * e2[0]),
                    center[1] + r_hub * (ca * e1[1] + sa * e2[1]),
                    center[2] + r_hub * (ca * e1[2] + sa * e2[2]),
                ]
            };
            for i in 0..segs {
                let p = [center, ring_pt(i), ring_pt((i + 1) % segs)];
                let depth = (dot(p[0], view) + dot(p[1], view) + dot(p[2], view)) / 3.0;
                solid.push((depth, usize::MAX, p, cap_shade));
            }
        }
    }
    solid.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));

    let (mut umin, mut umax, mut vmin, mut vmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in solid.iter().map(|x| &x.2).chain(wire_pts.iter()) {
        for c in p {
            let pu = dot(*c, right);
            let pv = dot(*c, up);
            umin = umin.min(pu);
            umax = umax.max(pu);
            vmin = vmin.min(pv);
            vmax = vmax.max(pv);
        }
    }
    let (ru, rv) = ((umax - umin).max(1e-30), (vmax - vmin).max(1e-30));
    let pad = 14.0;
    let scale = ((PIC_W - 2.0 * pad) / ru).min((PIC_H - 2.0 * pad) / rv);
    let (width, height) = (ru * scale + 2.0 * pad, rv * scale + 2.0 * pad);
    let to_2d = |p: &[[f64; 3]; 3]| {
        [0, 1, 2].map(|k| {
            [
                pad + (dot(p[k], right) - umin) * scale,
                pad + (vmax - dot(p[k], up)) * scale,
            ]
        })
    };
    let tris = solid.iter().map(|x| to_2d(&x.2)).collect();
    let shades = solid.iter().map(|x| x.3).collect();
    let wire = wire_pts.iter().map(to_2d).collect();
    ProjectedSurface {
        order: solid.iter().map(|x| x.1).collect(),
        tris,
        shades,
        wire,
        is_3d: true,
        width,
        height,
    }
}

fn points(c: &[[f64; 2]; 3]) -> String {
    format!(
        "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
        c[0][0], c[0][1], c[1][0], c[1][1], c[2][0], c[2][1]
    )
}

/// One series as the Studio reads it (`readRunSeries`): its source name and samples.
struct Series {
    name: String,
    x: Vec<f64>,
    y: Vec<f64>,
}

/// Drawn and skipped samples of `s` by `Extent.add` of the Studio's plots (`plots/range.ts`).
fn counts(s: &Series, log: bool) -> (usize, usize) {
    let mut drawn = 0;
    for (x, y) in s.x.iter().zip(&s.y) {
        let py = if log {
            if *y > 0.0 {
                y.log10()
            } else {
                f64::NAN
            }
        } else {
            *y
        };
        if x.is_finite() && py.is_finite() {
            drawn += 1;
        }
    }
    (drawn, s.x.len() - drawn)
}

/// An SVG of lines (the drawable samples joined, a sample that cannot be drawn breaking the line), `log` on y.
fn lines_svg(series: &[&Series], log: bool, height: f64) -> String {
    let pick = |s: &Series| -> Vec<Option<[f64; 2]>> {
        s.x.iter()
            .zip(&s.y)
            .map(|(x, y)| {
                let py = if log {
                    if *y > 0.0 {
                        y.log10()
                    } else {
                        f64::NAN
                    }
                } else {
                    *y
                };
                (x.is_finite() && py.is_finite()).then_some([*x, py])
            })
            .collect()
    };
    let all: Vec<Vec<Option<[f64; 2]>>> = series.iter().map(|s| pick(s)).collect();
    let (mut xlo, mut xhi, mut ylo, mut yhi) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in all.iter().flatten().flatten() {
        xlo = xlo.min(p[0]);
        xhi = xhi.max(p[0]);
        ylo = ylo.min(p[1]);
        yhi = yhi.max(p[1]);
    }
    let pad = 4.0;
    let sx = (PIC_W - 2.0 * pad) / (xhi - xlo).max(1e-300);
    let sy = (height - 2.0 * pad) / (yhi - ylo).max(1e-300);
    let mut out = format!(
        "<svg class=\"xv-plot\" viewBox=\"0 0 {PIC_W} {height}\" role=\"img\" aria-label=\"{}\">",
        if log { "lines on a log scale" } else { "a line" }
    );
    for (i, s) in all.iter().enumerate() {
        let mut run: Vec<String> = Vec::new();
        let flush = |run: &mut Vec<String>, out: &mut String| {
            if !run.is_empty() {
                out.push_str(&format!(
                    "<polyline class=\"xv-line xv-line-{}\" points=\"{}\"/>",
                    i % 6,
                    run.join(" ")
                ));
                run.clear();
            }
        };
        for p in s {
            match p {
                Some([x, y]) => run.push(format!(
                    "{:.2},{:.2}",
                    pad + (x - xlo) * sx,
                    height - pad - (y - ylo) * sy
                )),
                None => flush(&mut run, &mut out),
            }
        }
        flush(&mut run, &mut out);
    }
    out.push_str("</svg>");
    out
}

impl Workspace {
    /// A project tool's answer as a value (the commands of [`crate::COMMANDS`]).
    fn answer(&self, name: &str, args: &Value) -> Result<Value, RpcError> {
        match self.call(name, args) {
            Some(Ok(crate::Answer::Value(v))) => Ok(v),
            Some(Ok(_)) => Err(err(INTERNAL, format!("{name} answered with a picture"))),
            Some(Err(x)) => Err(x),
            None => Err(err(INTERNAL, format!("{name} is not a command"))),
        }
    }

    /// Every series of run `run` as the Studio reads it (`readRunSeries`): the names (2 samples), then each with
    /// [`SERIES_POINTS`].
    fn studio_series(&self, run: &str) -> Result<Vec<Series>, RpcError> {
        let names = self.answer("read_residuals", &json!({"run": run, "max_points": 2}))?;
        let mut out = Vec::new();
        for name in names["series"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k.clone())
        {
            let r = self.answer(
                "read_residuals",
                &json!({"run": run, "names": [name], "max_points": SERIES_POINTS}),
            )?;
            let s = &r["series"][&name];
            let arr = |k: &str| -> Vec<f64> {
                s[k].as_array()
                    .into_iter()
                    .flatten()
                    .map(|v| v.as_f64().unwrap_or(f64::NAN))
                    .collect()
            };
            if s.is_object() {
                out.push(Series {
                    name,
                    x: arr("x"),
                    y: arr("y"),
                });
            }
        }
        Ok(out)
    }

    /// The runs of the project as `list_runs` lists them.
    fn run_entries(&self) -> Result<Vec<Value>, RpcError> {
        let v = self.answer("list_runs", &json!({"limit": 1000}))?;
        Ok(v["runs"].as_array().cloned().unwrap_or_default())
    }

    /// ADR 0823 D1: `export_view {view?, out?, reason?}`: check the view (or take the view shown last), build the page
    /// (D2) and write it under `exports/` with one journal line `view_exported`.
    pub fn export_view(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = journal::reason_arg(args)?;
        if let Some(o) = args.get("out") {
            let errors = out_errors(o);
            if !errors.is_empty() {
                return Err(refusal(&errors));
            }
        }
        let (view, id, shown_actor) = match args.get("view") {
            Some(v) => {
                let bytes = serde_json::to_vec(v).map_err(|x| err(INTERNAL, x.to_string()))?;
                (v.clone(), rcfd_project::records::hash_bytes(&bytes), None)
            }
            None => {
                let shown = self.read_view()?;
                if shown["exists"] != json!(true) {
                    return Err(err(
                        crate::NOT_FOUND,
                        "no view has been shown in this project (.rcfd/views/current.json does not exist): give view, or show one with show_view first (nothing was written)",
                    ));
                }
                let id = shown["id"].as_str().unwrap_or_default().to_string();
                (shown["view"].clone(), id, Some(shown["actor"].clone()))
            }
        };
        // ADR 0848 D1 (F-996): a process panel is drawn (D2), no longer refused
        let errors = self.view_errors(&view);
        if !errors.is_empty() {
            return Err(refusal(&errors));
        }
        // ADR 1070 (F-1006): the kinds of F-984 and a field panel of a case are drawn (pictures.rs), no longer refused
        let view = match view.get("run").and_then(Value::as_str) {
            Some(run) => {
                let (v, _) = self.layout_of_run(run, view.get("title"), view.get("layout"))?;
                let errors = self.view_errors(&v);
                if let Some(first) = errors.first() {
                    return Err(err(
                        INTERNAL,
                        format!(
                            "the layout of {run} is not a valid view: {}: {}",
                            first.key, first.reason
                        ),
                    ));
                }
                v
            }
            None => view,
        };
        let page = self.page_of(&view, &id, shown_actor.as_ref())?;
        let rel = match args.get("out").and_then(Value::as_str) {
            Some(o) => o.to_string(),
            None => format!("{EXPORTS}/view-{}.html", id.trim_start_matches("fnv64:")),
        };
        let bytes = page.into_bytes();
        let path = self.project.root().join(&rel);
        rcfd_api::cancel::begin_write();
        std::fs::create_dir_all(path.parent().expect("has a parent"))
            .map_err(|x| err(INTERNAL, format!("{EXPORTS}: {x}")))?;
        rcfd_project::atomic::atomic_write(&path, &bytes).map_err(project_error)?;
        let hash = rcfd_project::records::hash_bytes(&bytes);
        let kinds: Vec<Value> = view["panels"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| p["kind"].clone())
            .collect();
        let mut line = Map::new();
        line.insert("path".into(), json!(rel));
        line.insert("hash".into(), json!(hash));
        line.insert("bytes".into(), json!(bytes.len()));
        line.insert("panels".into(), json!(kinds));
        journal::append(
            self.project.root(),
            VIEW_EXPORTED,
            &self.origin("export_view", reason),
            line,
        );
        Ok(json!({"exported": true, "id": id, "path": rel, "hash": hash, "bytes": bytes.len(), "panels": kinds.len()}))
    }

    /// ADR 0823 D2 + G22 four-layer quiet architecture: the page of valid view `view` (with panels), its id `id`.
    ///
    /// Visible pixels carry only the glance layer (short titles, graphics, compact 3–4 sig-fig readouts/ticks with
    /// units, and tables). Provenance, exact hashes, actor/PID, export timestamp, per-panel facts and the JSON spec
    /// live in `data-*` attributes and collapsed `<details class="xv-audit">` blocks (G17, G22 Layers 1–3).
    fn page_of(&self, view: &Value, id: &str, shown_actor: Option<&Value>) -> Result<String, RpcError> {
        let info = self.answer("project_info", &json!({}))?;
        let project = info["name"].as_str().unwrap_or("project").to_string();
        let panels = view["panels"].as_array().cloned().unwrap_or_default();
        let columns = view["layout"]["columns"]
            .as_u64()
            .unwrap_or_else(|| panels.len().min(2) as u64)
            .clamp(1, MAX_COLUMNS);
        let title = view["title"].as_str();
        let runs = self.run_entries()?;
        let settings = self.setting_values(view);
        let version = env!("CARGO_PKG_VERSION");
        let mut actor = self
            .actor
            .as_ref()
            .map(|a| a.to_json().to_string())
            .unwrap_or_else(|| "none".into());
        if let Some(a) = shown_actor.filter(|a| !a.is_null()) {
            actor.push_str(&format!("; the view was shown by {a}"));
        }
        let mut h = String::with_capacity(1 << 20);
        h.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
        h.push_str(&format!(
            "<meta http-equiv=\"Content-Security-Policy\" content=\"{EXPORT_CSP}\">\n"
        ));
        h.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
        h.push_str(&format!(
            "<title>{}</title>\n<style>\n",
            esc(&format!("{} - {project}", title.unwrap_or("View")))
        ));
        for (name, css) in EXPORT_STYLES {
            h.push_str(&format!("/* apps/studio-web/src/renderer/{name} */\n"));
            h.push_str(css);
            h.push('\n');
        }
        // ADR 1037 (F-994) D2: the Studio's Archivo faces, as data
        h.push_str(
            "/* apps/studio-web/src/renderer/canvas/export-fonts/archivo.css: Archivo, SIL Open Font License 1.1 */\n",
        );
        h.push_str(&export_font_faces());
        h.push('\n');
        h.push_str("</style>\n</head>\n<body>\n");
        h.push_str(&format!(
            "<main class=\"xv\" data-export-view=\"{}\" data-engine=\"{version}\">\n",
            esc(id)
        ));
        let spec = serde_json::to_string_pretty(view).unwrap_or_default();
        let heading = title.unwrap_or(&project);
        h.push_str(&format!(
            "<header class=\"xv-head\"><h1 class=\"xv-project\" data-project=\"{}\" data-words=\"data\">{}</h1><details class=\"xv-audit xv-head-audit\"><summary>Provenance</summary><p class=\"xv-note\">Project {}; exported {} by export_view of rcfd {version} (actor {}); view {}.</p><pre>{}</pre></details></header>\n",
            esc(&project),
            esc(heading),
            esc(&project),
            esc(&rcfd_project::time::now()),
            esc(&actor),
            esc(id),
            esc(&spec)
        ));
        h.push_str(&format!(
            "<section class=\"cv\" aria-label=\"{}\" data-panels=\"{}\">\n",
            esc(heading),
            panels.len()
        ));
        h.push_str(&format!("<div class=\"cv-grid\" data-columns=\"{columns}\">\n"));
        for (i, p) in panels.iter().enumerate() {
            let panel = self.panel_html(p, i, &runs, &settings)?;
            let mut hashes = Vec::new();
            for s in &panel.sources {
                let b = std::fs::read(self.project.root().join(s)).unwrap_or_default();
                hashes.push(rcfd_project::records::hash_bytes(&b));
            }
            h.push_str(&format!(
                "<div class=\"cv-panel\" data-canvas-panel=\"{i}\" data-kind=\"{}\" data-sources=\"{}\" data-hashes=\"{}\">\n",
                esc(p["kind"].as_str().unwrap_or_default()),
                esc(&panel.sources.join(" ")),
                hashes.join(" ")
            ));
            if let Some(t) = p["title"].as_str() {
                h.push_str(&format!("<h3 class=\"cv-panel-title\">{}</h3>\n", esc(t)));
            }
            h.push_str(&panel.glance);
            let (lines, folded) = self.said_on_page(p, &panel.sources, &runs);
            h.push_str(&lines);
            let listed: Vec<String> = panel
                .sources
                .iter()
                .zip(&hashes)
                .map(|(s, x)| format!("{} ({x})", esc(s)))
                .collect();
            let facts_html = panel
                .audit_facts
                .map(|f| format!("<p class=\"xv-facts\">{f}</p>"))
                .unwrap_or_default();
            h.push_str(&format!(
                "<details class=\"xv-audit xv-panel-audit\"><summary aria-label=\"Panel provenance\">ⓘ</summary>{facts_html}<p class=\"xv-sources\">From {}; rcfd {version}.</p>{folded}</details>\n</div>\n",
                listed.join(", ")
            ));
        }
        h.push_str("</div>\n</section>\n</main>\n");
        // ADR 1037 D3: the fonts' licence, collapsed; the `:` after http written as a reference, so the page names no URL
        h.push_str(&format!(
            "<details class=\"xv-audit xv-fonts\"><summary>Fonts</summary><pre>{}</pre></details>\n",
            esc(EXPORT_FONT_LICENCE)
                .replace("https:", "https&#58;")
                .replace("http:", "http&#58;")
        ));
        h.push_str("</body>\n</html>\n");
        Ok(h)
    }

    /// The typed glance/audit markup of panel `p` (index `i`) and the project-relative files it read (G22 Layer 3).
    fn panel_html(&self, p: &Value, i: usize, runs: &[Value], settings: &[Value]) -> Result<PanelOutput, RpcError> {
        let s = |k: &str| p[k].as_str().unwrap_or_default().replace('\\', "/");
        let run_files = |run: &str| {
            let mut v = vec![format!("runs/{run}/run.json")];
            if self.project.root().join(format!("runs/{run}/status.json")).exists() {
                v.push(format!("runs/{run}/status.json"));
            }
            v
        };
        let entry = |run: &str| {
            runs.iter()
                .find(|r| r["id"] == json!(run))
                .cloned()
                .unwrap_or(Value::Null)
        };
        Ok(match p["kind"].as_str().unwrap_or_default() {
            "case" => {
                let kase = s("case");
                let text = std::fs::read_to_string(self.project.root().join(&kase)).unwrap_or_default();
                PanelOutput {
                    glance: format!(
                        "<div class=\"xv-case\" data-path=\"{}\"><pre class=\"xv-text\">{}</pre></div>\n",
                        esc(&kase),
                        esc(&text)
                    ),
                    audit_facts: Some(esc(&kase)),
                    sources: vec![kase],
                }
            }
            "mesh" if p.get("case").is_some() => {
                let kase = s("case");
                let mut none = Vec::new();
                let case = self
                    .case_read(Some(&json!(kase)), "case", &mut none)
                    .ok_or_else(|| err(INTERNAL, format!("{kase}: does not read as a case")))?;
                let (mesh, _) = self.build_case_mesh(&kase, &case)?;
                let surf = rcfd_post::picture::store_surface(&mesh).map_err(|x| err(INTERNAL, x.to_string()))?;
                let proj = projected(&surf, &mesh);
                let mut svg = format!(
                    "<svg class=\"xv-picture\" viewBox=\"0 0 {:.1} {:.1}\" role=\"img\" aria-label=\"the mesh of {}\">",
                    proj.width,
                    proj.height,
                    esc(&kase)
                );
                for c in &proj.wire {
                    svg.push_str(&format!("<polygon class=\"xv-env-tri\" points=\"{}\"/>", points(c)));
                }
                for ((t, c), shade) in proj.order.iter().zip(&proj.tris).zip(&proj.shades) {
                    let cls = if *t == usize::MAX { "xv-hub-cap" } else { "xv-mesh-tri" };
                    svg.push_str(&format!(
                        "<polygon class=\"{cls}\" data-s=\"{shade:.2}\" points=\"{}\"/>",
                        points(c)
                    ));
                }
                svg.push_str("</svg>");
                PanelOutput {
                    glance: format!(
                        "<div class=\"xv-mesh\" data-case=\"{}\" data-triangles=\"{}\">{svg}<div class=\"xv-keys\"><span class=\"xv-num\">{} cells</span></div></div>\n",
                        esc(&kase),
                        surf.n_triangles(),
                        mesh.n_cells()
                    ),
                    audit_facts: Some(format!(
                        "The mesh of {}: {} cells, {} surface triangles ({} facing the viewer drawn).",
                        esc(&kase),
                        mesh.n_cells(),
                        surf.n_triangles(),
                        proj.tris.len()
                    )),
                    sources: vec![kase],
                }
            }
            "mesh" => {
                let m = s("mesh");
                PanelOutput {
                    glance: format!(
                        "<div class=\"xv-meshentry\" data-path=\"{}\"><span class=\"xv-keys\">{}</span></div>\n",
                        esc(&m),
                        esc(&m)
                    ),
                    audit_facts: Some(format!("Mesh file {}", esc(&m))),
                    sources: vec![m],
                }
            }
            "setting" => {
                let got = settings.iter().find(|x| x["panel"] == json!(i));
                let value = got.and_then(|g| g.get("value")).map(js_json);
                let error = got.and_then(|g| g.get("error")).and_then(Value::as_str);
                let mut out = format!(
                    "<div class=\"cv-setting\" data-setting=\"{}\"{}><div class=\"cv-setting-value\"><span class=\"cv-setting-path\">{}</span> = <output>{}</output></div>",
                    esc(&s("setting")),
                    value.as_ref().map(|v| format!(" data-value=\"{}\"", esc(v))).unwrap_or_default(),
                    esc(&s("setting")),
                    esc(value.as_deref().unwrap_or(""))
                );
                if let Some(x) = error {
                    out.push_str(&format!("<p class=\"cv-change\" role=\"alert\">{}</p>", esc(x)));
                }
                out.push_str("</div>\n");
                PanelOutput {
                    glance: out,
                    audit_facts: None,
                    sources: vec![s("case")],
                }
            }
            "table" => {
                let want: Vec<String> = p["runs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|r| r.as_str().map(String::from))
                    .collect();
                let mut out = String::from(
                    "<table class=\"xv-table\"><thead><tr><th scope=\"col\">Case</th><th scope=\"col\">State</th><th scope=\"col\">Step</th><th scope=\"col\">Time</th></tr></thead><tbody>",
                );
                let mut files = Vec::new();
                for r in runs.iter().filter(|r| want.iter().any(|w| r["id"] == json!(w))) {
                    let rid = r["id"].as_str().unwrap_or_default();
                    let case_rel = r["case"].as_str().unwrap_or_default();
                    let case_short = case_rel
                        .strip_prefix("cases/")
                        .unwrap_or(case_rel)
                        .strip_suffix(".toml")
                        .or_else(|| {
                            case_rel
                                .strip_prefix("cases/")
                                .unwrap_or(case_rel)
                                .strip_suffix(".json")
                        })
                        .unwrap_or(case_rel);
                    let time_disp = r["time"]
                        .as_f64()
                        .map(fmt_glance)
                        .unwrap_or_else(|| js_json(&r["time"]));
                    out.push_str(&format!(
                        "<tr data-run=\"{}\" data-step=\"{}\"><th scope=\"row\">{}</th><td>{}</td><td class=\"xv-num\">{}</td><td class=\"xv-num\">{}</td></tr>",
                        esc(rid),
                        js_json(&r["step"]),
                        esc(case_short),
                        esc(r["state"].as_str().unwrap_or_default()),
                        js_json(&r["step"]),
                        esc(&time_disp)
                    ));
                    files.extend(run_files(rid));
                }
                out.push_str("</tbody></table>\n");
                PanelOutput {
                    glance: out,
                    audit_facts: None,
                    sources: files,
                }
            }
            "run" => {
                let run = s("run");
                let r = entry(&run);
                let snaps = rcfd_tsstore::Reader::open(&self.project.root().join(format!("runs/{run}/fields")))
                    .map(|x| x.snapshots().len().to_string())
                    .unwrap_or_else(|_| "none".into());
                let case_rel = r["case"].as_str().unwrap_or_default();
                let case_short = case_rel.strip_prefix("cases/").unwrap_or(case_rel);
                PanelOutput {
                    glance: format!(
                        "<div class=\"xv-run\" data-run=\"{}\" data-step=\"{}\" data-snapshots=\"{}\"><dl class=\"xv-grid\"><dt>Case</dt><dd>{}</dd><dt>State</dt><dd>{}</dd><dt>Steps</dt><dd class=\"xv-num\">{}</dd><dt>Snapshots</dt><dd class=\"xv-num\">{}</dd></dl></div>\n",
                        esc(&run),
                        js_json(&r["step"]),
                        snaps,
                        esc(case_short),
                        esc(r["state"].as_str().unwrap_or_default()),
                        js_json(&r["step"]),
                        snaps
                    ),
                    audit_facts: Some(format!("Run {} ({})", esc(&run), esc(case_rel))),
                    sources: run_files(&run),
                }
            }
            "picture" => self.picture_html(p)?,
            "mesh_picture" => self.mesh_picture_html(p)?,
            "field" if p.get("case").is_some() => self.case_field_html(p, i, runs, settings)?,
            "field" => {
                let run = s("run");
                let field = s("field");
                let rel = format!("runs/{run}/fields");
                let tserr = |x: &dyn std::fmt::Display| err(INTERNAL, format!("{rel}: {x}"));
                let mut r = rcfd_tsstore::Reader::open(&self.project.root().join(&rel)).map_err(|x| tserr(&x))?;
                let n = r.snapshots().len();
                let snap = p["snapshot"]
                    .as_u64()
                    .map(|x| x as usize)
                    .unwrap_or(n.saturating_sub(1));
                let (step, time) = (r.snapshots()[snap].step, r.snapshots()[snap].time);
                let unit = r
                    .known_fields(snap)
                    .map_err(|x| tserr(&x))?
                    .into_iter()
                    .find(|f| f.name == field)
                    .map(|f| f.unit)
                    .filter(|u| u != "unknown");
                let values: Vec<f32> = r
                    .read_field(snap, &field)
                    .map_err(|x| tserr(&x))?
                    .iter()
                    .map(|&v| v as f32)
                    .collect();
                let mesh = r.mesh_at(snap).map_err(|x| tserr(&x))?;
                let surf = rcfd_post::picture::store_surface(&mesh).map_err(|x| err(INTERNAL, x.to_string()))?;
                let at = |c: u32| values.get(c as usize).copied().unwrap_or(f32::NAN);
                let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
                for &c in &surf.cells {
                    let v = at(c);
                    if v < lo {
                        lo = v;
                    }
                    if v > hi {
                        hi = v;
                    }
                }
                let proj = projected(&surf, &mesh);
                let mut svg = format!(
                    "<svg class=\"xv-picture\" viewBox=\"0 0 {:.1} {:.1}\" role=\"img\" aria-label=\"{} of {} at snapshot {snap}\">",
                    proj.width,
                    proj.height,
                    esc(&field),
                    esc(&run)
                );
                for c in &proj.wire {
                    svg.push_str(&format!("<polygon class=\"xv-env-tri\" points=\"{}\"/>", points(c)));
                }
                let tri_class = if proj.is_3d { " class=\"xv-solid-tri\"" } else { "" };
                for (t, c) in proj.order.iter().zip(&proj.tris) {
                    if *t == usize::MAX {
                        svg.push_str(&format!("<polygon class=\"xv-hub-cap\" points=\"{}\"/>", points(c)));
                    } else {
                        let k = lut_index(at(surf.cells[*t]), lo, hi);
                        svg.push_str(&format!(
                            "<polygon{tri_class} points=\"{}\" fill=\"{}\"/>",
                            points(c),
                            lut_hex(k)
                        ));
                    }
                }
                svg.push_str("</svg>");
                let mut legend =
                    String::from("<svg viewBox=\"0 0 256 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\">");
                for k in 0..256 {
                    legend.push_str(&format!(
                        "<rect x=\"{k}\" width=\"1\" height=\"1\" fill=\"{}\"/>",
                        lut_hex(k)
                    ));
                }
                legend.push_str("</svg>");
                let (lo64, hi64) = (f64::from(lo), f64::from(hi));
                let unit_span = unit
                    .as_deref()
                    .map(|u| format!("<span class=\"xv-unit\">{}</span>", esc(u)))
                    .unwrap_or_default();
                let unit_text = unit.map(|u| format!(", {u}")).unwrap_or_default();
                PanelOutput {
                    glance: format!(
                        "<div class=\"xv-field\" data-field=\"{}\" data-lo=\"{}\" data-hi=\"{}\" data-snapshot=\"{snap}\" data-step=\"{}\">{svg}<div class=\"xv-legend\"><span class=\"xv-num\">{}</span>{legend}<span class=\"xv-num\">{}</span>{unit_span}</div></div>\n",
                        esc(&field),
                        num(lo64),
                        num(hi64),
                        step,
                        esc(&fmt_glance(lo64)),
                        esc(&fmt_glance(hi64))
                    ),
                    audit_facts: Some(format!(
                        "{}{} of {} at snapshot {snap} (step {}, time {}); range {} to {}.",
                        esc(&field),
                        esc(&unit_text),
                        esc(&run),
                        step,
                        num(time),
                        num(lo64),
                        num(hi64)
                    )),
                    sources: vec![format!("{rel}/store.rts")],
                }
            }
            kind @ ("plot" | "monitor") => {
                let run = match p.get("run").and_then(Value::as_str) {
                    Some(r) => r.to_string(),
                    None => followed_run(runs, &s("case")).unwrap_or_default(),
                };
                let series = if run.is_empty() {
                    Vec::new()
                } else {
                    self.studio_series(&run)?
                };
                let files = if run.is_empty() {
                    Vec::new()
                } else {
                    vec![format!("runs/{run}/residuals.jsonl")]
                };
                if kind == "plot" {
                    let res: Vec<&Series> = series.iter().filter(|x| x.name.starts_with("residuals.")).collect();
                    let (mut d, mut k) = (0, 0);
                    for x in &res {
                        let (a, b) = counts(x, true);
                        d += a;
                        k += b;
                    }
                    let chips: Vec<String> = res
                        .iter()
                        .enumerate()
                        .map(|(idx, x)| {
                            let last = x.y.last().copied().unwrap_or(f64::NAN);
                            let short = esc(x.name.trim_start_matches("residuals."));
                            format!(
                                "<span class=\"xv-key\"><span class=\"xv-swatch xv-swatch-{}\" aria-hidden=\"true\"></span>{short} <span class=\"xv-num\">{}</span></span>",
                                idx % 6,
                                esc(&fmt_glance(last))
                            )
                        })
                        .collect();
                    let names: Vec<String> = res
                        .iter()
                        .map(|x| {
                            let last = x.y.last().copied().unwrap_or(f64::NAN);
                            format!("{} {}", esc(x.name.trim_start_matches("residuals.")), num(last))
                        })
                        .collect();
                    PanelOutput {
                        glance: format!(
                            "<div class=\"xv-series\" data-run=\"{}\" data-drawn=\"{d}\" data-skipped=\"{k}\">{}<div class=\"xv-keys\">{}</div></div>\n",
                            esc(&run),
                            lines_svg(&res, true, 120.0),
                            chips.join("")
                        ),
                        audit_facts: Some(format!(
                            "Residuals of {} (last values): {}; {d} samples drawn, {k} not drawn.",
                            esc(&run),
                            names.join(", ")
                        )),
                        sources: files,
                    }
                } else {
                    let m = s("monitor");
                    let one = series.iter().find(|x| x.name == format!("monitors.{m}"));
                    let last = one.and_then(|x| Some((*x.x.last()?, *x.y.last()?)));
                    let (d, k) = one.map(|x| counts(x, false)).unwrap_or((0, 0));
                    let attrs = last
                        .map(|(x, y)| format!(" data-last-step=\"{}\" data-last-value=\"{}\"", step_text(x), num(y)))
                        .unwrap_or_default();
                    let kpi = last
                        .map(|(_, y)| {
                            format!(
                                "<div class=\"xv-kpi\"><span class=\"xv-num\">{}</span></div>",
                                esc(&fmt_glance(y))
                            )
                        })
                        .unwrap_or_else(|| "<div class=\"xv-keys\">no samples</div>".into());
                    let text = last
                        .map(|(x, y)| format!("{} at step {}: {}", esc(&m), step_text(x), num(y)))
                        .unwrap_or_else(|| format!("{}: no samples", esc(&m)));
                    PanelOutput {
                        glance: format!(
                            "<div class=\"xv-series\" data-run=\"{}\"{attrs} data-drawn=\"{d}\" data-skipped=\"{k}\">{}{kpi}</div>\n",
                            esc(&run),
                            lines_svg(&one.into_iter().collect::<Vec<_>>(), false, 80.0)
                        ),
                        audit_facts: Some(format!("{text} ({} of {}).", esc(&m), esc(&run))),
                        sources: files,
                    }
                }
            }
            "process" => self.process_html(&s("case")),
            other => return Err(err(INTERNAL, format!("'{other}' is not a kind the page draws"))),
        })
    }

    /// ADR 0848 D2 (F-996): the process panel of case `kase`: the steps `process_steps` gives (what `read_view` gives
    /// the Studio), each with the Studio's hooks (`ProcessPanel` of apps/studio-web/src/renderer/canvas/Canvas.tsx); at
    /// rest the phase and a one-word label, the Studio's texts in the step's collapsed audit layer (G22 Layer 1).
    fn process_html(&self, kase: &str) -> PanelOutput {
        let got = self.process_steps(kase);
        let steps = got["steps"].as_array().cloned().unwrap_or_default();
        let total = got["steps_total"].as_u64().unwrap_or(steps.len() as u64);
        let mut out = format!(
            "<ol class=\"cv-process\" data-steps=\"{}\" data-steps-total=\"{total}\">",
            steps.len()
        );
        let mut sources = vec![kase.to_string()];
        let mut runs: Vec<(String, bool, bool)> = Vec::new();
        for st in &steps {
            let text = |k: &str| st[k].as_str().unwrap_or_default().to_string();
            let (step, phase, source) = (text("step"), text("phase"), text("source"));
            let mut attrs = format!(
                " data-step=\"{}\" data-step-kind=\"{}\" data-phase=\"{}\" data-source=\"{}\"",
                js_json(&st["i"]),
                esc(&step),
                esc(&phase),
                esc(&source)
            );
            if let Some(seq) = st.get("seq").filter(|v| !v.is_null()) {
                attrs.push_str(&format!(" data-seq=\"{}\"", esc(&attr_text(seq))));
            }
            if let Some(run) = st.get("run").filter(|v| !v.is_null()) {
                attrs.push_str(&format!(" data-run=\"{}\"", esc(&attr_text(run))));
            }
            if let Some(t) = st.get("t").filter(|v| !v.is_null()) {
                attrs.push_str(&format!(" data-t=\"{}\"", esc(&attr_text(t))));
            }
            let label = match step.as_str() {
                "state" => Some(text("to")),
                "warning" => Some("warning".to_string()),
                "stop" => Some("stopped".to_string()),
                "residuals" => Some("residuals".to_string()),
                _ => None,
            };
            out.push_str(&format!(
                "<li class=\"cv-step\"{attrs}><span class=\"cv-step-phase\">{}</span>",
                esc(&phase)
            ));
            if let Some(l) = label {
                out.push_str(&format!(" <span class=\"xv-step-label\">{}</span>", esc(&l)));
            }
            out.push_str("<details class=\"xv-audit xv-step-audit\"><summary aria-label=\"Step details\">ⓘ</summary>");
            out.push_str(&format!(
                "<p class=\"cv-step-text\">{} {}</p>",
                esc(&phase),
                esc(&text("text"))
            ));
            let client = st["actor"]["client"].as_str();
            if source == "journal" {
                let pid = st["actor"]["instance"]["pid"].as_f64().map(num);
                let (why_text, given, cut) = why(&st["reason"]);
                let mut p = String::from("<p class=\"cv-change\"");
                if let Some(c) = client {
                    p.push_str(&format!(" data-actor=\"{}\"", esc(c)));
                }
                if let Some(x) = &pid {
                    p.push_str(&format!(" data-pid=\"{x}\""));
                }
                p.push_str(&format!(" data-why=\"{}\"", if given { "given" } else { "none" }));
                if cut {
                    p.push_str(" data-reason-cut=\"true\"");
                }
                p.push('>');
                if let Some(c) = client {
                    let pid_text = pid.as_ref().map(|x| format!(" (pid {x})")).unwrap_or_default();
                    p.push_str(&esc(&format!("by {c}{pid_text}; ")));
                }
                p.push_str(&format!(
                    "<span class=\"cv-change-reason\">why: {}</span></p>",
                    esc(&why_text)
                ));
                out.push_str(&p);
            } else {
                let reason = st["reason"].as_str().filter(|r| !r.is_empty());
                if (client.is_some() || reason.is_some()) && step != "state" {
                    out.push_str("<p class=\"cv-change\">");
                    if let Some(c) = client {
                        out.push_str(&esc(&format!("by {c}")));
                    }
                    if let Some(r) = reason {
                        out.push_str(&format!("<span class=\"cv-change-reason\"> : {}</span>", esc(r)));
                    }
                    out.push_str("</p>");
                }
            }
            for f in step_facts(st) {
                out.push_str(&format!("<p class=\"cv-step-fact\">{}</p>", esc(&f)));
            }
            out.push_str("</details></li>");
            if source == "run" {
                let r = text("run");
                let at = match runs.iter().position(|x| x.0 == r) {
                    Some(k) => k,
                    None => {
                        runs.push((r, false, false));
                        runs.len() - 1
                    }
                };
                runs[at].1 |= step == "residuals";
                runs[at].2 |= step == "results";
            }
        }
        out.push_str("</ol>\n");
        if steps.iter().any(|s| s["source"] == "journal") {
            sources.push(rcfd_project::atomic::EDIT_LOG.to_string());
        }
        for (r, residuals, results) in &runs {
            if self.project.root().join(format!("runs/{r}/events.jsonl")).is_file() {
                sources.push(format!("runs/{r}/events.jsonl"));
            }
            if *residuals {
                sources.push(format!("runs/{r}/residuals.jsonl"));
            }
            if *results {
                sources.push(format!("runs/{r}/fields/store.rts"));
            }
        }
        PanelOutput {
            glance: out,
            audit_facts: Some(format!(
                "The process of {}: {} of {total} steps.",
                esc(kase),
                steps.len()
            )),
            sources,
        }
    }
}

/// A value as React writes it into an attribute: a string as it is, anything else as JavaScript's `String`.
fn attr_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => js_string(other),
    }
}

/// JavaScript's `String(v)` of a JSON value: a number by [`num`], `null`, `true`, `false`, a string as it is.
fn js_string(v: &Value) -> String {
    match v {
        Value::Number(x) => x
            .as_u64()
            .map(|u| u.to_string())
            .or_else(|| x.as_i64().map(|i| i.to_string()))
            .unwrap_or_else(|| num(x.as_f64().unwrap_or(f64::NAN))),
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

/// ADR 0848 D2: `stepFacts` of Canvas.tsx: what a step holds beyond its text, as the Studio writes it.
fn step_facts(s: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for c in s["changes"].as_array().into_iter().flatten() {
        let or_null = |k: &str| c.get(k).cloned().unwrap_or(Value::Null);
        out.push(format!(
            "{}: {} to {}",
            attr_text(&c["path"]),
            js_json(&or_null("old")),
            js_json(&or_null("new"))
        ));
    }
    if s["step"] == "state" {
        if let Some(r) = s["reason"].as_str().filter(|r| !r.is_empty()) {
            out.push(r.to_string());
        }
    }
    if let Some(last) = s["last"].as_object() {
        for (k, v) in last {
            out.push(format!("{k} {} at step {}", js_string(&v[1]), js_string(&v[0])));
        }
    }
    if let Some(fields) = s["fields"].as_array() {
        let names: Vec<String> = fields.iter().map(attr_text).collect();
        out.push(format!(
            "fields {} at the last of {} snapshots",
            names.join(", "),
            s.get("snapshots").map(js_string).unwrap_or_else(|| "0".into())
        ));
    }
    out
}

/// ADR 0848 D2b: `whyOf` of activity.ts (ADR 0837 D2): (the words after `why: `, given, cut).
pub fn why(reason: &Value) -> (String, bool, bool) {
    let js_space = |c: char| {
        matches!(
            c,
            '\t' | '\u{b}'
                | '\u{c}'
                | '\u{feff}'
                | '\n'
                | '\r'
                | '\u{2028}'
                | '\u{2029}'
                | ' '
                | '\u{a0}'
                | '\u{1680}'
                | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
        )
    };
    match reason.as_str() {
        Some(r) if !r.trim_matches(js_space).is_empty() => {
            // the Studio's MAX_REASON (activity.ts), ADR 0188 J4's
            let max = crate::journal::MAX_REASON;
            if r.chars().count() <= max {
                (r.to_string(), true, false)
            } else {
                (format!("{}…", r.chars().take(max).collect::<String>()), true, true)
            }
        }
        _ => ("not given".into(), false, false),
    }
}

/// Typed panel output separating the visible glance layer from collapsed audit/provenance facts (G22 Layer 3).
struct PanelOutput {
    glance: String,
    audit_facts: Option<String>,
    sources: Vec<String>,
}

/// One shared compact number formatter for visible glance-layer labels and ticks (G22 Layers 1 & 3).
/// Exact round-trip values stay in `data-*` attributes and collapsed `<details>` blocks.
pub fn fmt_glance(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if (1e-3..1e4).contains(&a) {
        let raw = if a >= 100.0 {
            format!("{v:.1}")
        } else if a >= 10.0 {
            format!("{v:.2}")
        } else if a >= 0.1 {
            format!("{v:.3}")
        } else if a >= 0.01 {
            format!("{v:.4}")
        } else {
            format!("{v:.5}")
        };
        if raw.contains('.') {
            let trimmed = raw.trim_end_matches('0').trim_end_matches('.');
            if trimmed == "-0" {
                "0".into()
            } else {
                trimmed.into()
            }
        } else {
            raw
        }
    } else {
        format!("{v:.2e}")
    }
}

/// The run a panel of case `kase` follows: the newest `created`, then the greatest id (`followedRun` of
/// apps/studio-web/src/renderer/canvas/model.ts).
fn followed_run(runs: &[Value], kase: &str) -> Option<String> {
    let norm = |s: &str| s.replace('\\', "/");
    let want = norm(kase);
    let mut best: Option<(&str, &str)> = None;
    for r in runs {
        if norm(r["case"].as_str().unwrap_or_default()) != want {
            continue;
        }
        let (c, id) = (
            r["created"].as_str().unwrap_or_default(),
            r["id"].as_str().unwrap_or_default(),
        );
        if best.is_none_or(|(bc, bid)| c > bc || (c == bc && id > bid)) {
            best = Some((c, id));
        }
    }
    best.map(|b| b.1.to_string())
}

/// ADR 0823 R3: what the page must not hold (a reference to anything outside it); empty when it holds none.
pub fn page_references(page: &str) -> Vec<String> {
    let mut found = Vec::new();
    let low = page.to_ascii_lowercase();
    for bad in [
        "<script", "<link", "<iframe", "<object", "<embed", "<img", "@import", "http:", "https:", "src=", "href=",
    ] {
        if low.contains(bad) {
            found.push(bad.to_string());
        }
    }
    let mut rest = low.as_str();
    while let Some(at) = rest.find("url(") {
        let after = rest[at + 4..].trim_start_matches(['"', '\'', ' ']);
        if !(after.starts_with('#') || after.starts_with("data:")) {
            found.push(format!("url({}", &after[..after.len().min(20)]));
        }
        rest = &rest[at + 4..];
    }
    found
}

/// G22 Layer 2: universal no-prose, no-machine-strings check on the visible glance layer of an exported HTML page.
///
/// Strips `<head>`, `<style>`, collapsed `<details>...</details>` (the audit/provenance layer) and `<pre>...</pre>`
/// (user-authored case text), then reports any remaining:
/// - visible `<p>` paragraph outside `.cv-change` / `.xv-exception` / `.xv-disclaimer`,
/// - raw machine string (`fnv64:`, `runs/r-`, `{"client":`, `"pid":`, ISO timestamp, or float with >= 6 decimal digits),
/// - multi-clause sentence (`; ` or sentence-ending `.`) in visible text.
pub fn page_quiet_violations(page: &str) -> Vec<String> {
    fn strip_block(s: &str, open: &str, close: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(i) = rest.find(open) {
            out.push_str(&rest[..i]);
            let after = &rest[i + open.len()..];
            if let Some(j) = after.find(close) {
                rest = &after[j + close.len()..];
            } else {
                rest = "";
                break;
            }
        }
        out.push_str(rest);
        out
    }
    let mut glance = strip_block(page, "<head", "</head>");
    glance = strip_block(&glance, "<style", "</style>");
    glance = strip_block(&glance, "<details", "</details>");
    glance = strip_block(&glance, "<pre", "</pre>");

    let mut bad = Vec::new();
    // 1. No visible <p> paragraphs outside exception/disclaimer alerts
    let mut scan = glance.as_str();
    while let Some(i) = scan.find("<p") {
        let after = &scan[i + 2..];
        let is_p = after
            .as_bytes()
            .first()
            .is_some_and(|b| matches!(b, b'>' | b' ' | b'\t' | b'\n' | b'\r'));
        if is_p {
            let tag_end = after.find('>').unwrap_or(after.len());
            let tag = &after[..tag_end];
            let allowed = tag.contains("cv-change")
                || tag.contains("xv-exception")
                || tag.contains("xv-disclaimer")
                || tag.contains("role=\"alert\"");
            if !allowed {
                bad.push(format!("visible <p> paragraph: <p{}>", &tag[..tag.len().min(48)]));
            }
        }
        scan = after;
    }

    // Extract visible text segments between tags
    let mut visible = Vec::new();
    let mut in_tag = false;
    let mut cur = String::new();
    for ch in glance.chars() {
        match ch {
            '<' => {
                let t = cur.trim();
                if !t.is_empty() {
                    visible.push(t.to_string());
                }
                cur.clear();
                in_tag = true;
            }
            '>' => in_tag = false,
            _ if !in_tag => cur.push(ch),
            _ => {}
        }
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        visible.push(tail.to_string());
    }

    for text in &visible {
        for pat in ["fnv64:", "runs/r-", "{\"client\":", "\"pid\":"] {
            if text.contains(pat) {
                bad.push(format!("machine string '{pat}' in visible text: {text}"));
            }
        }
        // ISO timestamp pattern Tdd:dd:dd
        let bytes = text.as_bytes();
        for w in bytes.windows(9) {
            if w[0] == b'T'
                && w[1].is_ascii_digit()
                && w[2].is_ascii_digit()
                && w[3] == b':'
                && w[4].is_ascii_digit()
                && w[5].is_ascii_digit()
                && w[6] == b':'
                && w[7].is_ascii_digit()
                && w[8].is_ascii_digit()
            {
                bad.push(format!("ISO timestamp in visible text: {text}"));
                break;
            }
        }
        // Over-precise float: '.' followed by 6+ ASCII digits
        for (idx, b) in bytes.iter().enumerate() {
            if *b == b'.' && idx + 6 < bytes.len() && bytes[idx + 1..=idx + 6].iter().all(u8::is_ascii_digit) {
                bad.push(format!("over-precise float (>=6 decimals) in visible text: {text}"));
                break;
            }
        }
        // Multi-clause prose or sentence punctuation
        if text.contains("; ") || text.ends_with('.') {
            bad.push(format!("sentence punctuation in visible text: {text}"));
        }
    }
    bad
}

// ---- ADR 0826 (F-978): the process of a case, from its creation to its last result ----

/// ADR 0826 D3: a time `YYYY-MM-DDTHH:MM:SS[.fraction]Z` as (a count of seconds in civil-time order, nanoseconds), or
/// `None`.
fn time_key(t: &str) -> Option<(i64, u32)> {
    let b = t.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || !t.ends_with('Z')
    {
        return None;
    }
    let n = |r: std::ops::Range<usize>| t.get(r).and_then(|x| x.parse::<i64>().ok());
    let (y, mo, d, h, mi, se) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    let secs = ((((y * 12 + mo) * 31 + d) * 24 + h) * 60 + mi) * 60 + se;
    let rest = &t[19..t.len() - 1];
    let ns = match rest.strip_prefix('.') {
        None if rest.is_empty() => 0,
        Some(f) if !f.is_empty() && f.len() <= 9 && f.bytes().all(|c| c.is_ascii_digit()) => {
            f.parse::<u32>().ok()? * 10u32.pow(9 - f.len() as u32)
        }
        _ => return None,
    };
    Some((secs, ns))
}

/// One step of a sequence before the merge: its time key and its JSON.
struct Step {
    key: (i64, u32),
    v: Value,
}

/// A sequence's steps with their keys: a step whose `t` does not parse takes the key before it (zero at the start).
fn keyed(steps: Vec<Value>) -> Vec<Step> {
    let mut last = (0, 0);
    steps
        .into_iter()
        .map(|v| {
            if let Some(k) = v["t"].as_str().and_then(time_key) {
                last = k;
            }
            Step { key: last, v }
        })
        .collect()
}

fn norm_path(p: &str) -> String {
    p.replace('\\', "/")
}

impl Workspace {
    /// ADR 0826 D4: `{version: 1, panels}` of the panels that are valid alone, or null.
    fn opens(&self, panels: Vec<Value>) -> Value {
        let kept: Vec<Value> = panels
            .into_iter()
            .filter(|p| self.view_errors(&json!({"version": VERSION, "panels": [p]})).is_empty())
            .collect();
        if kept.is_empty() {
            Value::Null
        } else {
            json!({"version": VERSION, "panels": kept})
        }
    }

    /// ADR 0826 D2: the run ids of case `kase`: its `run_submitted` lines and the run records that name it.
    fn case_runs(&self, kase: &str, lines: &[Value]) -> Vec<String> {
        let mut runs: Vec<String> = lines
            .iter()
            .filter(|l| l["kind"] == "run_submitted" && l["case"].as_str().map(norm_path).as_deref() == Some(kase))
            .filter_map(|l| l["run"].as_str().map(str::to_string))
            .collect();
        for id in self.project.run_ids().unwrap_or_default() {
            if let Ok(r) = self.project.read_run(&id) {
                if norm_path(&r.case) == kase {
                    runs.push(id);
                }
            }
        }
        runs.sort();
        runs.dedup();
        runs
    }

    /// ADR 0826 D2: the step of a journal line that concerns the case.
    fn journal_step(&self, kase: &str, line: &Value) -> Value {
        let kind = line["kind"].as_str().unwrap_or_default();
        let run = line["run"].as_str().unwrap_or_default();
        let mesh = line["changes"].as_array().is_some_and(|c| {
            c.iter()
                .any(|x| x["path"].as_str().is_some_and(|p| p.starts_with("mesh.")))
        });
        let (step, phase, panels) = match kind {
            "case_created" => ("created", "creation", vec![json!({"kind": "case", "case": kase})]),
            "edit" if mesh => ("mesh", "mesh", vec![json!({"kind": "mesh", "case": kase})]),
            "edit" => ("setup", "set-up", vec![json!({"kind": "case", "case": kase})]),
            "run_submitted" | "run_control" => ("run", "run", vec![json!({"kind": "run", "run": run})]),
            _ => ("other", "other", vec![json!({"kind": "case", "case": kase})]),
        };
        let entry = crate::feed::journal_entry(line);
        let mut v = json!({"step": step, "phase": phase, "source": "journal", "kind": kind,
            "t": line["t"], "text": entry.text});
        for k in ["seq", "run", "who", "actor", "reason", "changes"] {
            // ADR 0837 D1: the reason as the feed reads it (a string, or none)
            let x = if k == "reason" {
                entry.reason.clone().map(Value::from)
            } else {
                line.get(k).cloned()
            };
            if let Some(x) = x {
                v[k] = x;
            }
        }
        v["opens"] = self.opens(panels);
        v
    }

    /// ADR 0826 D2: the steps of run `run`'s records: its state, warning and stop events in file order, then its
    /// residuals and its results.
    fn run_steps(&self, run: &str) -> Vec<Value> {
        let Ok(dir) = self.project.run_dir(run) else {
            return Vec::new();
        };
        if !dir.join("run.json").is_file() {
            return Vec::new();
        }
        let (mut pos, mut skipped) = (0, 0);
        let events = crate::journal::read_lines(&dir.join("events.jsonl"), &mut pos, &mut skipped);
        let mut out = Vec::new();
        let mut last_t = Value::Null;
        for ev in &events {
            let kind = ev["kind"].as_str().or_else(|| ev["event"].as_str()).unwrap_or_default();
            let text = |x: &str| ev[x].as_str().unwrap_or_default().to_string();
            let mut v = match kind {
                "state" => {
                    let from = ev["from"].as_str().unwrap_or("none");
                    let to = ev["to"].as_str().or_else(|| ev["state"].as_str()).unwrap_or_default();
                    json!({"step": "state", "from": ev["from"], "to": to,
                        "text": format!("run {run}: {from} to {to}")})
                }
                "warning" => json!({"step": "warning", "message": text("message"),
                    "text": format!("run {run}: warning: {}", text("message"))}),
                "stop" => json!({"step": "stop", "text": format!("run {run}: stopped: {}", text("reason"))}),
                _ => continue,
            };
            v["phase"] = json!("run");
            v["source"] = json!("run");
            v["kind"] = json!(kind);
            v["run"] = json!(run);
            v["t"] = ev["t"].clone();
            last_t = ev["t"].clone();
            if let Some(r) = ev["reason"].as_str() {
                v["reason"] = json!(r);
            }
            v["opens"] = self.opens(vec![json!({"kind": "table", "runs": [run]})]);
            out.push(v);
        }
        let bytes = std::fs::read(dir.join("residuals.jsonl")).unwrap_or_default();
        let (series, lines, _) = crate::residual_series(&bytes, 0, None);
        let shown: Vec<(&String, &Vec<[f64; 2]>)> = series
            .iter()
            .filter(|(k, s)| (k.starts_with("residuals.") || k.starts_with("monitors.")) && !s.is_empty())
            .collect();
        if !shown.is_empty() {
            let last: Map<String, Value> = shown
                .iter()
                .map(|(k, s)| ((*k).clone(), json!(s[s.len() - 1])))
                .collect();
            let mut panels = vec![json!({"kind": "plot", "run": run})];
            panels.extend(
                shown
                    .iter()
                    .filter_map(|(k, _)| k.strip_prefix("monitors."))
                    .take(MAX_PANELS - 1)
                    .map(|m| json!({"kind": "monitor", "run": run, "monitor": m})),
            );
            out.push(
                json!({"step": "residuals", "phase": "run", "source": "run", "kind": "residuals", "run": run,
                "t": last_t, "samples": lines, "last": last,
                "text": format!("run {run}: {lines} samples of residuals and monitors"), "opens": self.opens(panels)}),
            );
        }
        if let Ok(mut r) = rcfd_tsstore::Reader::open(&dir.join("fields")) {
            let n = r.snapshots().len();
            if n > 0 {
                let fields: Vec<String> = r
                    .fields(n - 1)
                    .map(|f| f.into_iter().map(|x| x.name).collect())
                    .unwrap_or_default();
                let panels = fields
                    .iter()
                    .take(MAX_PANELS)
                    .map(|f| json!({"kind": "field", "run": run, "field": f}))
                    .collect();
                out.push(
                    json!({"step": "results", "phase": "results", "source": "run", "kind": "results",
                    "run": run, "t": last_t, "snapshots": n, "fields": fields,
                    "text": format!("run {run}: {n} snapshots of {}", fields.join(", ")), "opens": self.opens(panels)}),
                );
            }
        }
        out
    }

    /// ADR 0826 D2, D3: the ordered steps of case `case` (project-relative): `{case, steps, steps_total}`.
    pub fn process_steps(&self, case: &str) -> Value {
        let kase = norm_path(case);
        let lines = crate::journal::Reader::at_start(self.project.root()).read();
        let runs = self.case_runs(&kase, &lines);
        let is_case = |v: &Value| v.as_str().map(norm_path).as_deref() == Some(kase.as_str());
        let concerns = |l: &Value| {
            is_case(&l["path"])
                || (l["kind"] == "run_submitted" && is_case(&l["case"]))
                || l["run"].as_str().is_some_and(|r| runs.iter().any(|x| x == r))
        };
        let journal: Vec<Value> = lines
            .iter()
            .filter(|l| concerns(l))
            .map(|l| self.journal_step(&kase, l))
            .collect();
        // the sequences: the journal first, then the runs by id (the order of ties)
        let mut seqs: Vec<std::collections::VecDeque<Step>> = vec![keyed(journal).into()];
        seqs.extend(runs.iter().map(|r| keyed(self.run_steps(r)).into()));
        let mut steps = Vec::new();
        while let Some((_, i)) = seqs
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.front().map(|x| (x.key, i)))
            .min()
        {
            steps.push(seqs[i].pop_front().expect("has a front").v);
        }
        let total = steps.len();
        steps.truncate(MAX_STEPS);
        for (i, s) in steps.iter_mut().enumerate() {
            s["i"] = json!(i);
        }
        json!({"case": kase, "steps": steps, "steps_total": total})
    }
}

#[cfg(test)]
#[path = "view_f993.rs"]
mod f993_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A copy of example-projects/quick-start in a fresh temporary folder, with one mesh entry under meshes/.
    fn quick_start() -> (PathBuf, Workspace) {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = std::env::temp_dir().join(format!("rcfd-f976-unit-{}-{}", std::process::id(), rand_tag()));
        copy_dir(&repo.join("example-projects/quick-start"), &dir);
        std::fs::write(dir.join("meshes/box.msh"), "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n").unwrap();
        let ws = Workspace::open(&dir).unwrap();
        (dir, ws)
    }

    fn rand_tag() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            let t = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy_dir(&e.path(), &t);
            } else {
                std::fs::copy(e.path(), t).unwrap();
            }
        }
    }

    const RUN: &str = "r-20261028T152641-3900";
    const OTHER: &str = "r-20261028T152641-5cc1";

    /// The valid specification of V2: one panel of each kind and a layout.
    fn valid() -> Value {
        json!({"version": 1, "title": "Cavity", "layout": {"columns": 2}, "panels": [
            {"kind": "case", "case": "cases/cavity-re100.toml"},
            {"kind": "run", "run": RUN},
            {"kind": "field", "run": RUN, "field": "p"},
            {"kind": "mesh", "mesh": "meshes/box.msh"},
            {"kind": "plot", "run": RUN},
            {"kind": "monitor", "run": RUN, "monitor": "nu_hot"},
            {"kind": "table", "runs": [RUN, OTHER]}
        ]})
    }

    /// ADR 0805 V2: the valid specification of the seven kinds is accepted.
    #[test]
    fn v2_a_view_of_the_seven_kinds_is_valid() {
        let (dir, ws) = quick_start();
        let errors = ws.view_errors(&valid());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(errors, vec![], "the valid view is refused");
    }

    /// ADR 0805 V1: the 16 invalid specifications, each refused at its key.
    #[test]
    fn v1_invalid_views_are_refused_at_their_key() {
        let (dir, ws) = quick_start();
        let with = |f: &dyn Fn(&mut Value)| {
            let mut v = valid();
            f(&mut v);
            v
        };
        let cases: Vec<(&str, Value, &str, &str)> = vec![
            (
                "version 2",
                with(&|v| v["version"] = json!(2)),
                "version",
                "not a version",
            ),
            (
                "version missing",
                with(&|v| {
                    v.as_object_mut().unwrap().remove("version");
                }),
                "version",
                "required",
            ),
            (
                "panels missing",
                with(&|v| {
                    v.as_object_mut().unwrap().remove("panels");
                }),
                "panels",
                "required",
            ),
            (
                "panels empty",
                with(&|v| v["panels"] = json!([])),
                "panels",
                "holds 0 panels",
            ),
            (
                "9 panels",
                with(&|v| v["panels"] = json!(vec![json!({"kind": "plot", "run": RUN}); 9])),
                "panels",
                "holds 9 panels",
            ),
            (
                "columns 5",
                with(&|v| v["layout"]["columns"] = json!(5)),
                "layout.columns",
                "not an integer 1 to 4",
            ),
            (
                "key colour",
                with(&|v| v["panels"][1]["colour"] = json!("red")),
                "panels[1].colour",
                "not a key",
            ),
            (
                "kind chart",
                with(&|v| v["panels"][0] = json!({"kind": "chart"})),
                "panels[0].kind",
                "not a kind",
            ),
            (
                "no such run",
                with(&|v| v["panels"][1]["run"] = json!("r-20991231T000000-0000")),
                "panels[1].run",
                "no such run",
            ),
            (
                "case outside cases/",
                with(&|v| v["panels"][0]["case"] = json!("notes/README.md")),
                "panels[0].case",
                "under cases/",
            ),
            (
                "no such case",
                with(&|v| v["panels"][0]["case"] = json!("cases/nope.toml")),
                "panels[0].case",
                "no such case",
            ),
            (
                "mesh not listed",
                with(&|v| v["panels"][3]["mesh"] = json!("meshes/none.msh")),
                "panels[3].mesh",
                "not a mesh",
            ),
            (
                "field not stored",
                with(&|v| v["panels"][2]["field"] = json!("vorticity")),
                "panels[2].field",
                "not stored",
            ),
            (
                "snapshot past the last",
                with(&|v| v["panels"][2]["snapshot"] = json!(100000)),
                "panels[2].snapshot",
                "not a snapshot index",
            ),
            (
                "monitor not a series",
                with(&|v| v["panels"][5]["monitor"] = json!("drag")),
                "panels[5].monitor",
                "not a monitor",
            ),
            (
                "table repeats a run",
                with(&|v| v["panels"][6]["runs"] = json!([RUN, RUN])),
                "panels[6].runs[1]",
                "named twice",
            ),
        ];
        let mut failed = Vec::new();
        for (what, v, key, word) in &cases {
            let errors = ws.view_errors(v);
            let ok = errors.len() == 1 && errors[0].key == *key && errors[0].reason.contains(word);
            eprintln!(
                "V1 {what}: {errors:?} -> {}",
                if ok { "refused at its key" } else { "WRONG" }
            );
            if !ok {
                failed.push(*what);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(cases.len(), 16);
        assert!(failed.is_empty(), "not refused at the registered key: {failed:?}");
    }

    const RE100: &str = "cases/cavity-re100.toml";

    /// ADR 0807 V3's view: F-976's seven kinds, then the three forms of F-979 (D1): 8 panels.
    fn live() -> Value {
        let mut v = valid();
        let p = v["panels"].as_array_mut().unwrap();
        p.remove(6);
        p.remove(4);
        p.remove(1);
        p.push(json!({"kind": "mesh", "case": RE100}));
        p.push(json!({"kind": "setting", "case": RE100, "setting": "physics.nu"}));
        p.push(json!({"kind": "monitor", "case": RE100, "monitor": "lid_drag"}));
        p.push(json!({"kind": "table", "runs": [RUN, OTHER]}));
        v
    }

    /// ADR 0807 V3: the three new forms are accepted beside the kinds of F-976.
    #[test]
    fn v3_f979_the_live_forms_are_valid() {
        let (dir, ws) = quick_start();
        let v = live();
        let kinds: Vec<&str> = v["panels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["kind"].as_str().unwrap())
            .collect();
        let errors = ws.view_errors(&v);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            kinds,
            ["case", "field", "mesh", "monitor", "mesh", "setting", "monitor", "table"]
        );
        assert_eq!(errors, vec![], "the live forms are refused");
    }

    /// ADR 0807 V4: the 8 invalid views of the new forms, each refused at its key.
    #[test]
    fn v4_f979_invalid_live_forms_are_refused_at_their_key() {
        let (dir, ws) = quick_start();
        let one = |p: Value| json!({"version": 1, "panels": [p]});
        let cases: Vec<(&str, Value, &str, &str)> = vec![
            (
                "mesh and case",
                one(json!({"kind": "mesh", "mesh": "meshes/box.msh", "case": RE100})),
                "panels[0].case",
                "not both",
            ),
            (
                "mesh of a case outside cases/",
                one(json!({"kind": "mesh", "case": "notes/README.md"})),
                "panels[0].case",
                "under cases/",
            ),
            (
                "setting missing",
                one(json!({"kind": "setting", "case": RE100})),
                "panels[0].setting",
                "required",
            ),
            (
                "not a setting",
                one(json!({"kind": "setting", "case": RE100, "setting": "physics.nope"})),
                "panels[0].setting",
                "not a setting",
            ),
            (
                "setting with run",
                one(json!({"kind": "setting", "case": RE100, "setting": "physics.nu", "run": RUN})),
                "panels[0].run",
                "not a key",
            ),
            (
                "monitor with run and case",
                one(json!({"kind": "monitor", "run": RUN, "case": RE100, "monitor": "nu_hot"})),
                "panels[0].case",
                "not both",
            ),
            (
                "monitor not a report",
                one(json!({"kind": "monitor", "case": RE100, "monitor": "drag"})),
                "panels[0].monitor",
                "not a report",
            ),
            (
                "setting of no such case",
                one(json!({"kind": "setting", "case": "cases/nope.toml", "setting": "physics.nu"})),
                "panels[0].case",
                "no such case",
            ),
        ];
        let mut failed = Vec::new();
        for (what, v, key, word) in &cases {
            let errors = ws.view_errors(v);
            let ok = errors.len() == 1 && errors[0].key == *key && errors[0].reason.contains(word);
            eprintln!(
                "V4 {what}: {errors:?} -> {}",
                if ok { "refused at its key" } else { "WRONG" }
            );
            if !ok {
                failed.push(*what);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(cases.len(), 8);
        assert!(failed.is_empty(), "not refused at the registered key: {failed:?}");
    }

    // ---- F-977 (ADR 0817): the category of a case and the layout of a run ----

    const D5CB: &str = "r-20261028T152128-d5cb";
    const FAN: &str = "r-20261030T223519-0489";
    const F8C2: &str = "r-20261028T152641-f8c2";
    const STRUCT: &str = "r-20261126T000000-5701";

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// ADR 0817 (Checks): the still pool, `pool_text("", "")` of `crates/rcfd-api/tests/vof_tree.rs` with `end_time` 0.05
    /// and an `[output]` block.
    const STILL_POOL: &str = r#"
[mesh]
generator = "box_2d"
nx = 10
ny = 20
lx = 0.5
ly = 1.0
[physics]
gravity = [0.0, -9.81, 0.0]
[multiphase]
enabled = true
density_1 = 1000.0
density_2 = 1.0
viscosity_1 = 1.0e-3
viscosity_2 = 1.8e-5

[multiphase.initial]
shape = "half_space"
normal = [0.0, 1.0, 0.0]
point = [0.0, 0.5, 0.0]
[solver]
algorithm = "piso"
convection = "upwind"
n_correctors = 3
dt = 1.0e-3
end_time = 0.05

[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[output]
store_interval = 10
store_fields = ["alpha", "ux", "uy", "p"]
"#;

    /// The f977 project of ADR 0817: quick-start with the cylinder's case and run and the fan's case and run.
    fn f977_project() -> (PathBuf, Workspace) {
        let repo = repo();
        let dir = std::env::temp_dir().join(format!("rcfd-f977-unit-{}-{}", std::process::id(), rand_tag()));
        copy_dir(&repo.join("example-projects/quick-start"), &dir);
        for (p, case, run) in [
            ("wind-tunnel", "cylinder-re100.toml", D5CB),
            ("axial-fan", "fan01-passage-upwind.toml", FAN),
        ] {
            let from = repo.join("example-projects").join(p);
            std::fs::copy(from.join("cases").join(case), dir.join("cases").join(case)).unwrap();
            copy_dir(&from.join("runs").join(run), &dir.join("runs").join(run));
        }
        let ws = Workspace::open(&dir).unwrap();
        (dir, ws)
    }

    fn cat_of_file(f: &Path, sandbox: Option<&Path>) -> Category {
        let text = std::fs::read_to_string(f).unwrap();
        category_of_text(&text, f.parent().unwrap(), sandbox).1
    }

    /// ADR 0817 R1: the category of the 14 example cases, the cantilever and the still pool.
    #[test]
    fn r1_f977_the_example_cases_take_their_category() {
        let ex = repo().join("example-projects");
        let int = "internal_flow_and_turbomachinery";
        let ext = "external_aerodynamics";
        let want: Vec<(&str, &str, &str)> = vec![
            ("axial-fan", "fan01-passage-upwind.toml", int),
            ("quick-start", "cavity-re100.toml", int),
            ("quick-start", "cavity-re400.toml", int),
            ("quick-start", "heated-cavity-ra1e3.toml", "heat_transfer"),
            ("quick-start", "heated-cavity-ra1e4.toml", "heat_transfer"),
            ("wind-tunnel", "cylinder-re100.toml", ext),
            ("wind-tunnel", "cylinder-re200.toml", ext),
            ("wind-tunnel", "naca0012-aoa2-rotated.toml", ext),
            ("wind-tunnel", "naca0012-aoa2.toml", ext),
            ("wind-tunnel", "naca0012-aoa4-rotated.toml", ext),
            ("wind-tunnel", "naca0012-aoa4.toml", ext),
            ("wind-tunnel", "step-re400.toml", int),
            ("wind-tunnel", "step-re800.toml", int),
        ];
        let mut failed = Vec::new();
        for (p, f, id) in &want {
            let c = cat_of_file(&ex.join(p).join("cases").join(f), Some(&ex.join(p)));
            eprintln!("R1 {p}/{f}: {} ({})", c.id, c.rule);
            if c.id != *id {
                failed.push(format!("{p}/{f}: {} for {id}", c.id));
            }
        }
        let n_example: usize = ["axial-fan", "quick-start", "wind-tunnel"]
            .iter()
            .map(|p| std::fs::read_dir(ex.join(p).join("cases")).unwrap().count())
            .sum();
        let cant = cat_of_file(
            &repo().join("crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml"),
            None,
        );
        eprintln!("R1 cantilever_hex8: {} ({})", cant.id, cant.rule);
        if cant.id != "structural" {
            failed.push(format!("cantilever: {}", cant.id));
        }
        let pool = category_of_text(STILL_POOL, &std::env::temp_dir(), None).1;
        eprintln!("R1 still pool: {} ({})", pool.id, pool.rule);
        if pool.id != "multiphase" {
            failed.push(format!("still pool: {}", pool.id));
        }
        assert_eq!(
            n_example, 13,
            "the example case files are not the 13 of ADR 0817 amendment 1"
        );
        assert!(failed.is_empty(), "R1: {failed:?}");
    }

    /// ADR 0817 R2: the order of the rule and its texts, on 5 texts.
    #[test]
    fn r2_f977_the_order_and_the_texts_of_the_rule() {
        let ex = repo().join("example-projects");
        let cyl = std::fs::read_to_string(ex.join("wind-tunnel/cases/cylinder-re100.toml")).unwrap();
        let cav = std::fs::read_to_string(ex.join("quick-start/cases/cavity-re100.toml")).unwrap();
        let free = "velocity = \"freestream\"";
        let i = cyl.find("[boundaries.farfield]").unwrap();
        let j = i + cyl[i..].find(free).unwrap();
        let fixed_far = format!("{}velocity = \"fixed\"{}", &cyl[..j], &cyl[j + free.len()..]);
        let int = "internal_flow_and_turbomachinery";
        let cases: Vec<(&str, String, &str, &str)> = vec![
            (
                "cylinder with energy",
                format!("{cyl}\n[energy]\nenabled = true\n"),
                "heat_transfer",
                "energy.enabled = true",
            ),
            (
                "cavity with mrf",
                format!("{cav}\n[sources.spin]\ntype = \"mrf\"\n"),
                int,
                "sources.spin.type = mrf",
            ),
            (
                "no boundaries",
                "[mesh]\ngenerator = \"cavity_2d\"\n".into(),
                "general",
                "no boundaries are named",
            ),
            (
                "not a case",
                "not a case = [".into(),
                "general",
                "the case of the run does not read",
            ),
            (
                "far-field pressure",
                fixed_far,
                "external_aerodynamics",
                "boundaries.farfield.pressure = freestream",
            ),
        ];
        let mut failed = Vec::new();
        for (what, text, id, rule) in &cases {
            let c = category_of_text(text, &ex.join("wind-tunnel/cases"), Some(&ex.join("wind-tunnel"))).1;
            let ok = c.id == *id && c.rule.starts_with(rule);
            eprintln!(
                "R2 {what}: {} ({}) -> {}",
                c.id,
                c.rule,
                if ok { "as registered" } else { "WRONG" }
            );
            if !ok {
                failed.push(*what);
            }
        }
        assert_eq!(cases.len(), 5);
        assert!(failed.is_empty(), "R2: {failed:?}");
    }

    fn field(run: &str, f: &str) -> Value {
        json!({"kind": "field", "title": f, "run": run, "field": f})
    }
    fn monitor(run: &str, m: &str) -> Value {
        json!({"kind": "monitor", "title": m, "run": run, "monitor": m})
    }
    fn plot(run: &str) -> Value {
        json!({"kind": "plot", "title": "Residuals", "run": run})
    }
    fn table(run: &str) -> Value {
        json!({"kind": "table", "title": "Run", "runs": [run]})
    }
    fn mesh(case: &str) -> Value {
        json!({"kind": "mesh", "title": "Mesh", "case": case})
    }
    fn case_panel(case: &str) -> Value {
        json!({"kind": "case", "title": "Case", "case": case})
    }

    fn short(v: &Value) -> Vec<String> {
        v["panels"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| {
                let what = p
                    .get("field")
                    .or(p.get("monitor"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                format!("{}{{{what}}}", p["kind"].as_str().unwrap_or("?"))
            })
            .collect()
    }

    /// The layout of `run` in `ws` against the registered panels and title, with no error of the view.
    fn check_layout(ws: &Workspace, what: &str, run: &str, title: &str, panels: Vec<Value>) -> bool {
        let (v, c) = ws.layout_of_run(run, None, None).unwrap();
        let errors = ws.view_errors(&v);
        let want = json!({"version": 1, "title": title, "layout": {"columns": 2}, "panels": panels});
        let ok = v == want && errors.is_empty();
        eprintln!(
            "{what} {run}: {} ({}), {:?}, errors {errors:?} -> {}",
            c["category"],
            c["rule"],
            short(&v),
            if ok { "as registered" } else { "WRONG" }
        );
        if !ok {
            eprintln!("  got  {v}\n  want {want}");
        }
        ok
    }

    /// ADR 0817 L1: the layouts of the four committed example runs.
    #[test]
    fn l1_f977_the_layouts_of_the_example_runs() {
        let (dir, ws) = f977_project();
        let fan = "cases/fan01-passage-upwind.toml";
        let cav = "cases/cavity-re100.toml";
        let rows = [
            (
                "L1 external",
                D5CB,
                format!("External aerodynamics: cases/cylinder-re100.toml ({D5CB})"),
                vec![
                    field(D5CB, "ux"),
                    field(D5CB, "p"),
                    monitor(D5CB, "cd"),
                    monitor(D5CB, "cl"),
                    plot(D5CB),
                    table(D5CB),
                ],
            ),
            (
                "L1 turbomachinery",
                FAN,
                format!("Internal flow and turbomachinery: {fan} ({FAN})"),
                vec![
                    mesh(fan),
                    field(FAN, "ux"),
                    field(FAN, "p"),
                    monitor(FAN, "m_in"),
                    monitor(FAN, "m_out"),
                    monitor(FAN, "p_in"),
                    plot(FAN),
                ],
            ),
            (
                "L1 internal",
                F8C2,
                format!("Internal flow and turbomachinery: {cav} ({F8C2})"),
                vec![
                    mesh(cav),
                    field(F8C2, "ux"),
                    field(F8C2, "p"),
                    monitor(F8C2, "lid_drag"),
                    plot(F8C2),
                ],
            ),
            (
                "L1 heat",
                RUN,
                format!("Heat transfer: cases/heated-cavity-ra1e4.toml ({RUN})"),
                vec![
                    field(RUN, "T"),
                    field(RUN, "ux"),
                    monitor(RUN, "q_hot"),
                    monitor(RUN, "nu_hot"),
                    plot(RUN),
                    table(RUN),
                ],
            ),
        ];
        let mut failed = Vec::new();
        for (what, run, title, panels) in rows {
            if !check_layout(&ws, what, run, &title, panels) {
                failed.push(what);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(failed.is_empty(), "L1: {failed:?}");
    }

    /// ADR 0817 L2: the negative controls: a run without the record a panel needs, structural and general.
    #[test]
    fn l2_f977_a_missing_record_leaves_its_panel_out() {
        let (dir, ws) = f977_project();
        let runs = dir.join("runs");
        let no_fields = "r-20261126T000000-a001";
        let no_res = "r-20261126T000000-a002";
        let general = "r-20261126T000000-a003";
        copy_dir(&runs.join(RUN), &runs.join(no_fields));
        std::fs::remove_dir_all(runs.join(no_fields).join("fields")).unwrap();
        copy_dir(&runs.join(RUN), &runs.join(no_res));
        std::fs::remove_file(runs.join(no_res).join("residuals.jsonl")).unwrap();
        copy_dir(&runs.join(F8C2), &runs.join(general));
        std::fs::write(
            runs.join(general).join("case.snapshot"),
            "[mesh]\ngenerator = \"cavity_2d\"\n",
        )
        .unwrap();
        let cant = repo().join("crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml");
        std::fs::copy(&cant, dir.join("cases/cantilever.toml")).unwrap();
        std::fs::create_dir_all(runs.join(STRUCT)).unwrap();
        std::fs::copy(&cant, runs.join(STRUCT).join("case.snapshot")).unwrap();
        let record = json!({"id": STRUCT, "case": "cases/cantilever.toml", "created": "2026-11-26T00:00:00Z"});
        std::fs::write(runs.join(STRUCT).join("run.json"), record.to_string()).unwrap();
        let heat = "cases/heated-cavity-ra1e4.toml";
        let cav = "cases/cavity-re100.toml";
        let mut failed = Vec::new();
        let mut row = |what: &'static str, run: &str, title: String, panels: Vec<Value>| {
            if !check_layout(&ws, what, run, &title, panels) {
                failed.push(what);
            }
        };
        row(
            "L2a no fields",
            no_fields,
            format!("Heat transfer: {heat} ({no_fields})"),
            vec![
                monitor(no_fields, "q_hot"),
                monitor(no_fields, "nu_hot"),
                plot(no_fields),
                table(no_fields),
            ],
        );
        row(
            "L2b no residuals",
            no_res,
            format!("Heat transfer: {heat} ({no_res})"),
            vec![field(no_res, "T"), field(no_res, "ux"), table(no_res)],
        );
        row(
            "L2d structural",
            STRUCT,
            format!("Structural: cases/cantilever.toml ({STRUCT})"),
            vec![case_panel("cases/cantilever.toml"), table(STRUCT)],
        );
        row(
            "L2e general",
            general,
            format!("General: {cav} ({general})"),
            vec![case_panel(cav), plot(general), table(general)],
        );
        std::fs::remove_file(dir.join(cav)).unwrap();
        row(
            "L2c no case file",
            F8C2,
            format!("Internal flow and turbomachinery: {cav} ({F8C2})"),
            vec![
                field(F8C2, "ux"),
                field(F8C2, "p"),
                monitor(F8C2, "lid_drag"),
                plot(F8C2),
            ],
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(failed.is_empty(), "L2: {failed:?}");
    }

    /// ADR 0817 V5: the view of a run is valid, with or without a title and a layout.
    /// ADR 0840 L1: a run folder made by the solid driver (its case, snapshot, store and the residual line of its stream)
    /// takes the structural layout with the stored fields and the report's values.
    #[test]
    fn l1_f990_a_solid_run_takes_the_structural_layout_with_its_fields_and_report() {
        let (dir, ws) = f977_project();
        let id = "r-20261127T000000-f990";
        let cant = repo().join("crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml");
        std::fs::copy(&cant, dir.join("cases/cantilever-hex8.toml")).unwrap();
        let run_dir = dir.join("runs").join(id);
        std::fs::create_dir_all(&run_dir).unwrap();
        std::fs::copy(&cant, run_dir.join("case.snapshot")).unwrap();
        let record = json!({"id": id, "case": "cases/cantilever-hex8.toml", "created": "2026-11-27T00:00:00Z"});
        std::fs::write(run_dir.join("run.json"), record.to_string()).unwrap();
        let text = std::fs::read_to_string(&cant).unwrap();
        let setup = rcfd_api::solid_case::SolidCase::parse_toml_in(&text, &dir.join("cases"))
            .unwrap()
            .build()
            .unwrap();
        let mut r = rcfd_api::solid_case::run(setup).unwrap();
        crate::solid_run::write_outputs(&mut r, &run_dir.join("output")).unwrap();
        crate::solid_run::store_fields(&r, &run_dir.join("fields")).unwrap();
        let mut monitors = Map::new();
        for (name, group, key) in crate::solid_run::MONITORS {
            monitors.insert(name.into(), r.report[group][key].clone());
        }
        let line = json!({"step": 1, "time": 0.0, "residuals": {"u": null, "p": null, "continuity": null},
            "monitors": monitors});
        std::fs::write(
            run_dir.join("residuals.jsonl"),
            format!(
                "{line}
"
            ),
        )
        .unwrap();
        let (_, c) = ws.layout_of_run(id, None, None).unwrap();
        assert_eq!(c["category"], "structural", "L1 category");
        let ok = check_layout(
            &ws,
            "L1 (F-990) structural",
            id,
            &format!("Structural: cases/cantilever-hex8.toml ({id})"),
            vec![
                case_panel("cases/cantilever-hex8.toml"),
                field(id, "u_magnitude"),
                field(id, "von_mises"),
                monitor(id, "displacement_max_magnitude"),
                monitor(id, "von_mises_max"),
                table(id),
            ],
        );
        let _ = std::fs::remove_dir_all(dir);
        assert!(ok, "L1 (F-990)");
    }

    #[test]
    fn v5_f977_the_view_of_a_run_is_valid() {
        let (dir, ws) = quick_start();
        let a = ws.view_errors(&json!({"version": 1, "run": RUN}));
        let b = ws.view_errors(&json!({"version": 1, "run": RUN, "title": "x", "layout": {"columns": 3}}));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(a, vec![], "the view of a run is refused");
        assert_eq!(b, vec![], "the view of a run with a title and a layout is refused");
    }

    /// ADR 0817 V6: 4 invalid views of a run, each refused at its key.
    #[test]
    fn v6_f977_invalid_views_of_a_run_are_refused_at_their_key() {
        let (dir, ws) = quick_start();
        let cases: Vec<(&str, Value, &str, &str)> = vec![
            (
                "run and panels",
                json!({"version": 1, "run": RUN, "panels": [{"kind": "plot", "run": RUN}]}),
                "panels",
                "not both",
            ),
            ("run 42", json!({"version": 1, "run": 42}), "run", "required"),
            (
                "no such run",
                json!({"version": 1, "run": "r-20991231T000000-0000"}),
                "run",
                "no such run",
            ),
            (
                "key colour",
                json!({"version": 1, "run": RUN, "colour": "red"}),
                "colour",
                "not a key",
            ),
        ];
        let mut failed = Vec::new();
        for (what, v, key, word) in &cases {
            let errors = ws.view_errors(v);
            let ok = errors.len() == 1 && errors[0].key == *key && errors[0].reason.contains(word);
            eprintln!(
                "V6 {what}: {errors:?} -> {}",
                if ok { "refused at its key" } else { "WRONG" }
            );
            if !ok {
                failed.push(*what);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(cases.len(), 4);
        assert!(failed.is_empty(), "not refused at the registered key: {failed:?}");
    }

    /// ADR 0823 R3 (unit): the page of X1 (ADR 0805 V2's view) refers to nothing outside it, carries the CSP and the
    /// Studio's stylesheets.
    #[test]
    fn r3_f980_the_page_of_x1_is_self_contained() {
        let (dir, ws) = quick_start();
        let r = ws.export_view(&json!({"view": valid()})).unwrap();
        let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
        let refs = page_references(&page);
        eprintln!("R3 unit: {} bytes, references {refs:?}", page.len());
        let _ = std::fs::remove_dir_all(&dir);
        assert!(refs.is_empty(), "{refs:?}");
        assert!(page.contains(&format!(
            "<meta http-equiv=\"Content-Security-Policy\" content=\"{EXPORT_CSP}\">"
        )));
        for (name, css) in EXPORT_STYLES {
            assert!(page.contains(css), "{name} is not in the page");
        }
        // the control: a page with a reference is found out
        assert_eq!(page_references("<link rel=\"stylesheet\" href=\"https://x\">").len(), 3);
    }

    /// ADR 0823 amendment 4 U1: `num` writes 20 numbers as `String(x)` does in Node v22.19.0 (the Studio's runtime),
    /// whose texts were printed once after the amendment's commit and before this code.
    #[test]
    fn u1_f980_num_writes_a_number_as_the_studio_does() {
        let want: [(f64, &str); 20] = [
            (278.0, "278"),
            (0.01, "0.01"),
            (-152.87271118164063, "-152.87271118164062"),
            (1078.4739990234375, "1078.4739990234375"),
            (1.0, "1"),
            (0.0, "0"),
            (-0.0, "0"),
            (2400.0, "2400"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (1e-6, "0.000001"),
            (2.5e-6, "0.0000025"),
            (1e21, "1e+21"),
            (1.2345678901234568e20, "123456789012345680000"),
            (123.456, "123.456"),
            (-0.5, "-0.5"),
            (5e-324, "5e-324"),
            (1.7976931348623157e308, "1.7976931348623157e+308"),
            (100.0, "100"),
            (0.1 + 0.2, "0.30000000000000004"),
        ];
        let mut equal = 0;
        for (x, s) in want {
            let got = num(x);
            eprintln!("U1 {x:e}: num {got}, String {s}{}", if got == s { "" } else { " MISS" });
            equal += usize::from(got == s);
        }
        eprintln!("U1: {equal} of 20 equal");
        assert_eq!(equal, 20);
        // js_json: JSON, each f64 by num
        assert_eq!(
            js_json(&json!({"a": [1.0, 2u64, "x"], "b": 0.01})),
            "{\"a\":[1,2,\"x\"],\"b\":0.01}"
        );
    }

    /// G22 Layers 1-3: exported page has zero standing prose or machine strings in the visible glance layer, and the
    /// linter catches each banned class in negative controls.
    #[test]
    fn g22_f980_exported_page_obeys_quiet_invariants() {
        let (dir, ws) = quick_start();
        let r = ws.export_view(&json!({"view": valid()})).unwrap();
        let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let bad = page_quiet_violations(&page);
        assert!(bad.is_empty(), "G22 quiet violations on exported page: {bad:?}");
        // Negative controls: each banned pattern must be caught when visible outside <details>
        assert!(!page_quiet_violations("<main><p>A picture of the view.</p></main>").is_empty());
        assert!(!page_quiet_violations("<main><span>fnv64:c0ec92f5</span></main>").is_empty());
        assert!(!page_quiet_violations("<main><span>-0.22311171889305115</span></main>").is_empty());
        assert!(!page_quiet_violations("<main><span>2026-11-27T11:51:50Z</span></main>").is_empty());
        // Collapsed <details> is the audit layer and is allowed
        assert!(page_quiet_violations(
            "<main><details><summary>Provenance</summary><p>fnv64:abc -0.223111718893.</p></details></main>"
        )
        .is_empty());
    }

    // ---- ADR 0826 (F-978): the process view ----

    /// ADR 0826 V7: a view with a process panel of a case (and a title) is valid.
    #[test]
    fn v7_f978_a_process_panel_is_valid() {
        let (dir, ws) = quick_start();
        let v = json!({"version": 1, "panels": [{"kind": "process", "case": RE100, "title": "Process"}]});
        assert_eq!(ws.view_errors(&v), Vec::<ViewError>::new());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// ADR 0826 V8: four invalid process panels, each refused at its registered key.
    #[test]
    fn v8_f978_invalid_process_panels_are_refused_at_their_key() {
        let (dir, ws) = quick_start();
        let one = |p: Value| json!({"version": 1, "panels": [p]});
        let cases: Vec<(&str, Value, &str, &str)> = vec![
            ("no case", one(json!({"kind": "process"})), "panels[0].case", "required"),
            (
                "no such case",
                one(json!({"kind": "process", "case": "cases/nope.toml"})),
                "panels[0].case",
                "no such case",
            ),
            (
                "a key run",
                one(json!({"kind": "process", "case": RE100, "run": RUN})),
                "panels[0].run",
                "not a key",
            ),
            (
                "outside cases/",
                one(json!({"kind": "process", "case": "notes/README.md"})),
                "panels[0].case",
                "under cases/",
            ),
        ];
        let mut held = 0;
        for (what, v, key, word) in &cases {
            let errors = ws.view_errors(v);
            eprintln!("V8 {what}: {errors:?}");
            let r = ws.show_view(&json!({"view": v})).unwrap_err();
            if errors.first().is_some_and(|x| x.key == *key && x.reason.contains(word)) && r.code == VALIDATION {
                held += 1;
            }
        }
        assert_eq!(held, cases.len(), "V8: refused at the registered key");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The time of a step as the test reads it: (the text before the fraction, the fraction as nanoseconds).
    fn t_key(t: &str) -> (String, u64) {
        let body = t.trim_end_matches('Z');
        let (s, f) = body.split_once('.').unwrap_or((body, ""));
        let ns = format!("{f:0<9}").parse::<u64>().unwrap();
        (s.to_string(), ns)
    }

    /// ADR 0837 R1: a journal step's reason is the feed's: the string of a line, none for a reason that is not a string;
    /// its text is the feed entry's.
    #[test]
    fn r1_f273_a_steps_reason_is_the_feeds() {
        let (dir, ws) = quick_start();
        let lines = [
            json!({"kind": "edit", "t": "2026-11-27T10:00:00.000000000Z", "seq": 1, "path": RE100, "who": "edit_case",
                "actor": {"client": "mcp", "instance": {"pid": 4242, "started": "2026-11-27T09:00:00Z"}},
                "reason": "to reach Re 50 <b>"}),
            json!({"kind": "edit", "t": "2026-11-27T10:00:01.000000000Z", "seq": 2, "path": RE100, "who": "edit_case",
                "actor": {"client": "mcp", "instance": {"pid": 4242, "started": "2026-11-27T09:00:00Z"}},
                "reason": 42}),
        ];
        std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
        let text: String = lines
            .iter()
            .map(|l| {
                format!(
                    "{l}
"
                )
            })
            .collect();
        std::fs::write(dir.join(".rcfd/edits.jsonl"), text).unwrap();
        let got = ws.process_steps(RE100);
        let rows: Vec<&Value> = got["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["source"] == "journal")
            .collect();
        eprintln!(
            "R1: {} journal rows: {:?}",
            rows.len(),
            rows.iter().map(|r| &r["reason"]).collect::<Vec<_>>()
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["reason"], json!("to reach Re 50 <b>"));
        assert!(
            rows[1].get("reason").is_none(),
            "a numeric reason is left out: {}",
            rows[1]
        );
        for (r, l) in rows.iter().zip(&lines) {
            assert_eq!(r["text"], json!(crate::feed::journal_entry(l).text));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ADR 0826 P1: the steps of a case of the quick-start copy after a set-up edit and a mesh refinement, against the
    /// journal and the run records, as the test reads them.
    #[test]
    fn p1_f978_the_steps_of_a_case_against_the_journal_and_the_records() {
        let (dir, ws) = quick_start();
        let call = |name: &str, args: Value| match ws.call(name, &args) {
            Some(Ok(crate::Answer::Value(v))) => v,
            other => panic!("{name}: {:?}", other.map(|r| r.map(|_| ()))),
        };
        let hash = |ws: &Workspace| match ws.call("read_project_file", &json!({"path": RE100})) {
            Some(Ok(crate::Answer::Value(v))) => v["hash"].clone(),
            _ => panic!("read_project_file"),
        };
        call(
            "edit_case",
            json!({"path": RE100, "base_hash": hash(&ws), "set": {"physics.nu": 0.02}, "reason": "P1 set-up"}),
        );
        call(
            "refine_case_mesh",
            json!({"case": RE100, "factor": 2, "base_hash": hash(&ws), "reason": "P1 mesh"}),
        );
        let got = ws.process_steps(RE100);
        let steps = got["steps"].as_array().unwrap().clone();
        eprintln!("P1: {} steps", steps.len());
        for s in &steps {
            eprintln!("  {} {} {} {}", s["i"], s["step"], s["t"], s["text"]);
        }
        // the journal, read here: the lines of the case (rule (a) to (c) of D2)
        let text = std::fs::read_to_string(dir.join(".rcfd/edits.jsonl")).unwrap_or_default();
        let lines: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        let mut runs: Vec<String> = Vec::new();
        for e in std::fs::read_dir(dir.join("runs")).unwrap().flatten() {
            let rec: Value = serde_json::from_slice(&std::fs::read(e.path().join("run.json")).unwrap()).unwrap();
            if rec["case"] == RE100 {
                runs.push(e.file_name().to_string_lossy().into_owned());
            }
        }
        for l in &lines {
            if l["kind"] == "run_submitted" && l["case"] == RE100 {
                runs.push(l["run"].as_str().unwrap().to_string());
            }
        }
        runs.sort();
        runs.dedup();
        let want: Vec<Value> = lines
            .iter()
            .filter(|l| {
                l["path"] == RE100
                    || (l["kind"] == "run_submitted" && l["case"] == RE100)
                    || l["run"].as_str().is_some_and(|r| runs.iter().any(|x| x == r))
            })
            .map(|l| l["seq"].clone())
            .collect();
        let journal: Vec<Value> = steps
            .iter()
            .filter(|s| s["source"] == "journal")
            .map(|s| s["seq"].clone())
            .collect();
        let kinds: Vec<&str> = steps
            .iter()
            .filter(|s| s["source"] == "journal")
            .map(|s| s["step"].as_str().unwrap())
            .collect();
        // per run: its state, warning and stop events in file order, then residuals and results
        let mut runs_hold = !runs.is_empty();
        for r in &runs {
            let ev = std::fs::read_to_string(dir.join("runs").join(r).join("events.jsonl")).unwrap();
            let mut want_r: Vec<String> = ev
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .filter(|v| ["state", "warning", "stop"].contains(&v["kind"].as_str().unwrap_or("")))
                .map(|v| format!("{}:{}", v["kind"].as_str().unwrap(), v["t"].as_str().unwrap()))
                .collect();
            want_r.push("residuals".into());
            want_r.push("results".into());
            let got_r: Vec<String> = steps
                .iter()
                .filter(|s| s["source"] == "run" && s["run"] == json!(r))
                .map(|s| match s["step"].as_str().unwrap() {
                    k @ ("residuals" | "results") => k.to_string(),
                    _ => format!("{}:{}", s["kind"].as_str().unwrap(), s["t"].as_str().unwrap()),
                })
                .collect();
            eprintln!("P1 run {r}: {} steps, records {}", got_r.len(), want_r.len());
            runs_hold &= got_r == want_r;
        }
        let keys: Vec<(String, u64)> = steps.iter().map(|s| t_key(s["t"].as_str().unwrap_or(""))).collect();
        let ordered = keys.windows(2).all(|w| w[0] <= w[1]);
        let opens_valid = steps
            .iter()
            .all(|s| !s["opens"].is_null() && ws.view_errors(&s["opens"]).is_empty());
        eprintln!("P1: journal seq {journal:?} against {want:?}; kinds {kinds:?}; runs {runs:?} hold {runs_hold}; ordered {ordered}; opens valid {opens_valid}");
        assert!(!want.is_empty());
        assert_eq!(journal, want, "P1: the journal's steps, in order, none missing");
        assert_eq!(kinds, vec!["setup", "mesh"], "P1: the two edits");
        assert!(runs_hold, "P1: each run's records");
        assert!(ordered, "P1: times never decrease");
        assert!(opens_valid, "P1: every opens is a valid view");
        assert_eq!(got["steps_total"], json!(steps.len()));
        let _ = std::fs::remove_dir_all(dir);
    }

    // ---- ADR 0848 (F-996): the process panel in an exported page ----

    /// ADR 0848 U1: `why` of 7 reasons, by ADR 0837 D2 (`whyOf`, `MAX_REASON` 500 code points).
    #[test]
    fn u1_f996_why_is_the_studios_whyof() {
        let unit = "abcdefghé"; // 9 code points, 10 bytes
        let of = |n: usize| unit.chars().cycle().take(n).collect::<String>();
        let r500 = of(500);
        let cases: Vec<(&str, Value, (String, bool, bool))> = vec![
            ("none", Value::Null, ("not given".into(), false, false)),
            ("not a string", json!(42), ("not given".into(), false, false)),
            ("blank", json!("   "), ("not given".into(), false, false)),
            ("x", json!("x"), ("x".into(), true, false)),
            ("500", json!(r500), (r500.clone(), true, false)),
            ("501", json!(of(501)), (format!("{r500}…"), true, true)),
            ("600", json!(of(600)), (format!("{r500}…"), true, true)),
        ];
        let mut held = 0;
        for (what, v, want) in &cases {
            let got = why(v);
            let ok = got == *want;
            eprintln!(
                "U1 {what}: {} code points, given {}, cut {}{}",
                got.0.chars().count(),
                got.1,
                got.2,
                if ok { "" } else { " MISS" }
            );
            held += usize::from(ok);
        }
        eprintln!("U1: {held} of {} held", cases.len());
        assert_eq!(held, 7);
    }

    /// ADR 0848 U2: the page of a process panel of a case of the quick-start copy after one edit with a reason.
    #[test]
    fn u2_f996_the_page_draws_the_process_panel() {
        let (dir, ws) = quick_start();
        let hash = match ws.call("read_project_file", &json!({"path": RE100})) {
            Some(Ok(crate::Answer::Value(v))) => v["hash"].clone(),
            _ => panic!("read_project_file"),
        };
        match ws.call(
            "edit_case",
            &json!({"path": RE100, "base_hash": hash, "set": {"physics.nu": 0.02}, "reason": "U2 set-up"}),
        ) {
            Some(Ok(_)) => {}
            other => panic!("edit_case: {:?}", other.map(|r| r.map(|_| ()))),
        }
        let want = ws.process_steps(RE100);
        let r = ws
            .export_view(&json!({"view": {"version": 1, "panels": [{"kind": "process", "case": RE100}]}}))
            .unwrap();
        let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
        let n = want["steps"].as_array().unwrap().len();
        let lists = page.matches("<ol class=\"cv-process\"").count();
        let head = format!(
            "<ol class=\"cv-process\" data-steps=\"{n}\" data-steps-total=\"{}\">",
            want["steps_total"]
        );
        let items = page.matches("<li class=\"cv-step\"").count();
        let journal: Vec<String> = want["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["source"] == "journal")
            .map(|s| s["seq"].to_string())
            .collect();
        let mut seqs = Vec::new();
        let mut rest = page.as_str();
        while let Some(at) = rest.find("data-source=\"journal\" data-seq=\"") {
            let after = &rest[at + "data-source=\"journal\" data-seq=\"".len()..];
            let end = after.find('"').unwrap();
            seqs.push(after[..end].to_string());
            rest = &after[end..];
        }
        let refs = page_references(&page);
        let quiet = page_quiet_violations(&page);
        eprintln!(
            "U2: {} bytes; lists {lists}; head {}; items {items} of {n}; journal seq {seqs:?} against {journal:?}; references {refs:?}; quiet {quiet:?}",
            page.len(),
            page.contains(&head)
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(r["exported"], json!(true));
        assert_eq!(lists, 1);
        assert!(page.contains(&head), "U2: the list's counts");
        assert!(n > 0);
        assert_eq!(items, n);
        assert!(!journal.is_empty());
        assert_eq!(seqs, journal, "U2: the journal steps in order");
        assert!(refs.is_empty(), "{refs:?}");
        assert!(quiet.is_empty(), "{quiet:?}");
    }

    /// ADR 0854: a copy of example-projects/axial-fan with `meshes/hex.msh` (a Gmsh hex mesh of rcfd-io's tests) and
    /// `meshes/box.msh` (no cells), the test project of the registration.
    fn f984_project() -> (PathBuf, Workspace) {
        let dir = std::env::temp_dir().join(format!("rcfd-f984-unit-{}-{}", std::process::id(), rand_tag()));
        copy_dir(&repo().join("example-projects/axial-fan"), &dir);
        std::fs::copy(
            repo().join("crates/rcfd-io/tests/data/hex_v2.2_ascii.msh"),
            dir.join("meshes/hex.msh"),
        )
        .unwrap();
        std::fs::write(dir.join("meshes/box.msh"), "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n").unwrap();
        let ws = Workspace::open(&dir).unwrap();
        (dir, ws)
    }

    /// ADR 0854: the picture view P of the registration.
    fn picture_view() -> Value {
        json!({"version": 1, "layout": {"columns": 2}, "panels": [
            {"kind": "picture", "run": FAN, "field": "p", "picture": "iso", "level": 0},
            {"kind": "picture", "run": FAN, "field": "p", "picture": "slice", "axis": "z", "at": 0.2},
            {"kind": "picture", "run": FAN, "field": "p", "picture": "cut_surface", "axis": "z", "at": 0.2, "keep": "below", "vectors": true},
            {"kind": "picture", "run": FAN, "field": "p", "picture": "streamlines", "seeds": 10},
            {"kind": "mesh_picture", "mesh": "meshes/hex.msh"}
        ]})
    }

    /// ADR 0854 V9: P, and P's panels with F-976's kinds, are accepted.
    #[test]
    fn v9_f984_the_picture_kinds_are_valid() {
        let (dir, ws) = f984_project();
        let p = ws.view_errors(&picture_view());
        let mut mixed = picture_view();
        let panels = mixed["panels"].as_array_mut().unwrap();
        panels.push(json!({"kind": "field", "run": FAN, "field": "p"}));
        panels.push(json!({"kind": "plot", "run": FAN}));
        panels.push(json!({"kind": "case", "case": "cases/fan01-passage-upwind.toml"}));
        let m = ws.view_errors(&mixed);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(p, vec![], "P is refused");
        assert_eq!(m, vec![], "P with F-976's kinds is refused");
    }

    /// The middle of the finite range of `field` in the last snapshot of `run`'s store (a level inside the range).
    fn mid_level(ws: &Workspace, run: &str, field: &str) -> f64 {
        let mut r = rcfd_tsstore::Reader::open(&ws.project.root().join(format!("runs/{run}/fields"))).unwrap();
        let i = r.snapshots().len() - 1;
        let v = r.read_field(i, field).unwrap();
        let (lo, hi) = v
            .iter()
            .filter(|x| x.is_finite())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        0.5 * (lo + hi)
    }

    /// ADR 0854 V10: the 18 invalid views, each one panel, each refused with one error at its key.
    #[test]
    fn v10_f984_invalid_picture_panels_are_refused_at_their_key() {
        let (dir, ws) = f984_project();
        let (qdir, qs) = quick_start();
        let q_level = mid_level(&qs, RUN, "p");
        let pic = |extra: Value| {
            let mut p = json!({"kind": "picture", "run": FAN, "field": "p"});
            for (k, v) in extra.as_object().unwrap() {
                p[k] = v.clone();
            }
            p
        };
        let two_d = |extra: Value| {
            let mut p = json!({"kind": "picture", "run": RUN, "field": "p"});
            for (k, v) in extra.as_object().unwrap() {
                p[k] = v.clone();
            }
            p
        };
        // (panel, on the 2D quick-start, the registered key, a word of the reason)
        let cases: Vec<(Value, bool, &str, &str)> = vec![
            (pic(json!({})), false, "picture", "required"),
            (pic(json!({"picture": "volume"})), false, "picture", "not a picture"),
            (pic(json!({"picture": "iso"})), false, "level", "required"),
            (pic(json!({"picture": "iso", "level": 500})), false, "level", "range"),
            (
                pic(json!({"picture": "iso", "level": 0, "field": "nope"})),
                false,
                "field",
                "not stored",
            ),
            (
                two_d(json!({"picture": "iso", "level": q_level})),
                true,
                "picture",
                "2D",
            ),
            (pic(json!({"picture": "slice", "at": 0.2})), false, "axis", "required"),
            (
                pic(json!({"picture": "slice", "axis": "w", "at": 0.2})),
                false,
                "axis",
                "not an axis",
            ),
            (
                pic(json!({"picture": "slice", "axis": "z", "at": 0.4})),
                false,
                "at",
                "not inside",
            ),
            (
                pic(json!({"picture": "cut_surface", "axis": "z"})),
                false,
                "at",
                "together",
            ),
            (pic(json!({"picture": "cut_surface"})), false, "picture", "names a cut"),
            (
                pic(json!({"picture": "cut_surface", "axis": "z", "at": 0.2, "keep": "left"})),
                false,
                "keep",
                "not a side",
            ),
            (
                two_d(json!({"picture": "cut_surface", "axis": "z", "at": 0.01})),
                true,
                "axis",
                "2D",
            ),
            (
                pic(json!({"picture": "streamlines", "seeds": 0})),
                false,
                "seeds",
                "not an integer",
            ),
            (
                pic(json!({"picture": "iso", "level": 0, "axis": "z"})),
                false,
                "axis",
                "not a key",
            ),
            (
                pic(json!({"picture": "iso", "level": 0, "snapshot": 99})),
                false,
                "snapshot",
                "not a snapshot",
            ),
            (
                json!({"kind": "mesh_picture", "mesh": "meshes/box.msh"}),
                false,
                "mesh",
                "does not read as a mesh",
            ),
            (
                json!({"kind": "mesh_picture", "mesh": "meshes/none.msh"}),
                false,
                "mesh",
                "not a mesh of meshes/",
            ),
        ];
        let mut failed = Vec::new();
        for (n, (panel, q, key, word)) in cases.iter().enumerate() {
            let w = if *q { &qs } else { &ws };
            let errors = w.view_errors(&json!({"version": 1, "panels": [panel]}));
            let want = format!("panels[0].{key}");
            let ok = errors.len() == 1 && errors[0].key == want && errors[0].reason.contains(word);
            if !ok {
                failed.push(format!("row {}: {panel}: {errors:?}", n + 1));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&qdir);
        assert_eq!(cases.len(), 18);
        assert!(
            failed.is_empty(),
            "{} of 18 not refused as registered:\n{}",
            failed.len(),
            failed.join("\n")
        );
    }

    /// ADR 0859: the follow view F of the registration (two panels of RE100, two of the fixed run).
    fn follow() -> Value {
        json!({"version": 1, "layout": {"columns": 2}, "panels": [
            {"kind": "field", "case": RE100, "field": "p"},
            {"kind": "plot", "case": RE100},
            {"kind": "field", "run": "r-20261028T152641-f8c2", "field": "p"},
            {"kind": "plot", "run": "r-20261028T152641-f8c2"}
        ]})
    }

    /// ADR 0859 V11: F, and F's two forms with F-976's seven kinds in one view of 8 panels or fewer, are accepted.
    #[test]
    fn v11_f986_the_follow_forms_are_valid() {
        let (dir, ws) = quick_start();
        let f = follow();
        let mut with_kinds = valid();
        with_kinds["panels"]
            .as_array_mut()
            .unwrap()
            .push(f["panels"][0].clone());
        let mut with_both = valid();
        with_both["panels"].as_array_mut().unwrap().truncate(6);
        with_both["panels"].as_array_mut().unwrap().push(f["panels"][0].clone());
        with_both["panels"].as_array_mut().unwrap().push(f["panels"][1].clone());
        let errors_f = ws.view_errors(&f);
        let errors_kinds = ws.view_errors(&with_kinds);
        let errors_both = ws.view_errors(&with_both);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(errors_f, vec![], "F is refused");
        assert_eq!(
            errors_kinds,
            vec![],
            "the field of a case with the seven kinds is refused"
        );
        assert_eq!(errors_both, vec![], "the two forms with six kinds are refused");
    }

    /// ADR 0859 V12: 9 invalid views of one panel, each refused at its key.
    #[test]
    fn v12_f986_invalid_follow_forms_are_refused_at_their_key() {
        let (dir, ws) = quick_start();
        let cases: Vec<(Value, &str, &str)> = vec![
            (
                json!({"kind": "field", "case": RE100, "run": RUN, "field": "p"}),
                "case",
                "not both",
            ),
            (
                json!({"kind": "field", "case": RE100, "field": "p", "snapshot": 0}),
                "snapshot",
                "latest snapshot",
            ),
            (json!({"kind": "field", "case": RE100}), "field", "required"),
            (
                json!({"kind": "field", "case": RE100, "field": "vorticity"}),
                "field",
                "not a field the case stores",
            ),
            (json!({"kind": "field", "case": RE100, "field": 7}), "field", "required"),
            (
                json!({"kind": "field", "case": "notes/README.md", "field": "p"}),
                "case",
                "under cases/",
            ),
            (json!({"kind": "plot", "case": RE100, "run": RUN}), "case", "not both"),
            (
                json!({"kind": "plot", "case": "cases/nope.toml"}),
                "case",
                "no such case",
            ),
            (
                json!({"kind": "plot", "case": RE100, "field": "p"}),
                "field",
                "not a key",
            ),
        ];
        let mut failed = Vec::new();
        for (n, (panel, key, word)) in cases.iter().enumerate() {
            let errors = ws.view_errors(&json!({"version": 1, "panels": [panel]}));
            let want = format!("panels[0].{key}");
            let ok = errors.len() == 1 && errors[0].key == want && errors[0].reason.contains(word);
            eprintln!(
                "V12 row {}: {panel}: {errors:?} -> {}",
                n + 1,
                if ok { "refused at its key" } else { "WRONG" }
            );
            if !ok {
                failed.push(format!("row {}: {panel}: {errors:?}", n + 1));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(cases.len(), 9);
        assert!(
            failed.is_empty(),
            "{} of 9 not refused as registered:\n{}",
            failed.len(),
            failed.join("\n")
        );
    }
}
