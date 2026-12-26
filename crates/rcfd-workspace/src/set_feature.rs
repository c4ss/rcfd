//! `set_feature` (F-1115, ADR 1360): switch a feature of the registry on or off in a case file and attach it to regions.
//!
//! What is written comes from the registry entry and the schema ([`rcfd_api::feature_toggle`]); how it is written is
//! `edit_case`'s rule ([`crate::write`]): a valid case before and after, the file's own lines, the base hash, one line of
//! the journal and one revision. The journal line of an "on" holds how to take the edit back, so that "off" gives the
//! file's bytes again; without a usable line the registry's off form is written. A region the mesh does not have, or has as
//! another kind, is refused before anything is written.

use crate::journal::{document_changes, put_list, reason_arg, Reader};
use crate::meshes::is_mesh_key;
use crate::unread::put_request;
use crate::{err, project_error as perr, revisions, str_arg, text_len, RpcError, Workspace};
use crate::{PARAMS, TEXT_BUDGET, VALIDATION};
use rcfd_api::case::Diagnostic;
use rcfd_api::feature_toggle as toggle;
use rcfd_api::features::{Feature, FeatureRegistry, Off};
use rcfd_api::solid_case::SolidCase;
use rcfd_api::validate_case as check;
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::Path;

/// The command's name.
const TOOL: &str = "set_feature";

/// The mesh's region names by kind.
type Regions = Vec<(&'static str, Vec<String>)>;

/// One case file as the command reads it.
struct CaseFile<'a> {
    path: &'a Path,
    norm: &'a str,
    root: &'a Path,
    is_json: bool,
    solid: bool,
}

/// A text of the file: its document and its settings with the defaults.
struct Read {
    raw: Value,
    settings: Value,
}

fn invalid(norm: &str, what: &str, diagnostics: Vec<Value>) -> RpcError {
    let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let named: Vec<String> = diagnostics
        .iter()
        .take(10)
        .map(|d| format!("{}: {}", s(&d["path"]), s(&d["message"])))
        .collect();
    RpcError {
        code: VALIDATION,
        message: format!("{norm}: {what}; nothing was written: {}", named.join("; ")),
        data: Some(json!({"diagnostics": diagnostics})),
    }
}

fn located(ds: Vec<Diagnostic>) -> Vec<Value> {
    ds.iter().map(|d| json!(d)).collect()
}

impl CaseFile<'_> {
    fn base(&self) -> &Path {
        self.path.parent().unwrap_or(self.root)
    }

    /// The text as a case, refused as `edit_case` refuses one that is not valid.
    fn read(&self, text: &str) -> Result<Read, Vec<Value>> {
        let resolved = if self.solid {
            SolidCase::parse_toml_in(text, self.base())
                .map_err(located)?
                .tree
                .to_json()
        } else {
            let case = check::read_flow(text, self.is_json, self.base(), Some(self.root)).map_err(located)?;
            let sem = case.semantic_errors();
            if !sem.is_empty() {
                return Err(located(sem));
            }
            case.tree.to_json()
        };
        let raw = toggle::document(text, self.is_json).unwrap_or_default();
        Ok(Read {
            settings: toggle::with_raw(&resolved, &raw),
            raw,
        })
    }
}

/// A feature of the registry by name, for a case of `kind`.
fn feature<'r>(reg: &'r FeatureRegistry, name: &str, kind: &str, norm: &str) -> Result<&'r Feature, RpcError> {
    let of_kind = |k: &str| -> Vec<String> {
        let list = reg.features.iter().filter(|f| f.case == k);
        list.map(|f| f.name.clone()).collect()
    };
    let valid = of_kind(kind);
    let near = check::nearest(name, &valid);
    let message = match reg.feature(name) {
        Some(f) if f.case == kind => return Ok(f),
        Some(f) => format!("'{name}' is a feature of a {} case; {norm} is a {kind} case", f.case),
        None => format!("the registry has no feature '{name}' (nearest: {})", near.join(", ")),
    };
    Err(RpcError {
        code: VALIDATION,
        message: format!("{TOOL}: {message}; nothing was written"),
        data: Some(json!({"diagnostics": [{"path": "feature", "message": message}], "valid": valid, "nearest": near})),
    })
}

impl Workspace {
    /// `set_feature` (ADR 1360).
    pub fn set_feature(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let (path, norm, is_json) = self.case_target(TOOL, str_arg(args, "case"))?;
        let Some(enabled) = args.get("enabled").and_then(Value::as_bool) else {
            return Err(err(PARAMS, "enabled: true or false"));
        };
        let regions = args.get("regions").unwrap_or(&Value::Null);
        let empty = Map::new();
        let params = args.get("params").and_then(Value::as_object).unwrap_or(&empty);
        let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
        if !enabled && !(regions.is_null() && params.is_empty()) {
            return Err(err(
                PARAMS,
                "enabled: false switches the whole feature off; leave regions and params out",
            ));
        }
        let bytes = self.case_bytes(&path, &norm, args.get("base_hash").and_then(Value::as_str))?;
        let text =
            std::str::from_utf8(&bytes).map_err(|e| err(VALIDATION, format!("{norm} is not UTF-8 text ({e})")))?;
        let root = self.project.root();
        let file = CaseFile {
            path: &path,
            norm: &norm,
            root,
            is_json,
            solid: !is_json && rcfd_runner::mesh::solid_case(&bytes, &path),
        };
        let kind = if file.solid { "solid" } else { "flow" };
        let reg = FeatureRegistry::builtin();
        let f = feature(&reg, str_arg(args, "feature"), kind, &norm)?;
        let old = file
            .read(text)
            .map_err(|d| invalid(&norm, "the file is not a valid case before the edit", d))?;
        let by_hand = || {
            err(
                VALIDATION,
                format!("{norm}: {TOOL} cannot place '{}' in the file's own lines (for example a table written inline or a value over several lines); nothing was written: edit the file by hand", f.name),
            )
        };
        let mut restored = false;
        let (new_text, raw) = if enabled {
            let plan = toggle::plan_on(f, &old.settings, &old.raw, regions, params).map_err(|r| {
                invalid(
                    &norm,
                    &format!("'{}' cannot be switched on", f.name),
                    vec![json!({"path": r.path, "message": r.message})],
                )
            })?;
            if !plan.named.is_empty() {
                let known = self.region_names(&file, f, text, &old)?;
                let faults: Vec<Value> = plan
                    .named
                    .iter()
                    .filter_map(|n| check::region_fault(&n.path, &n.name, &n.kinds, &known))
                    .map(|mut d| {
                        d["severity"] = json!("error");
                        d
                    })
                    .collect();
                if !faults.is_empty() {
                    return Err(invalid(&norm, "a region is not one the feature can attach to", faults));
                }
            }
            toggle::apply(text, is_json, &plan).ok_or_else(by_hand)?
        } else if !FeatureRegistry::is_on(f, &old.settings) {
            (text.to_string(), old.raw.clone())
        } else if let Some(t) = self.before_on(&file, f, text) {
            restored = true;
            let doc = toggle::document(&t, is_json).ok_or_else(by_hand)?;
            (t, doc)
        } else {
            toggle::off_form(text, is_json, f, &old.settings).ok_or_else(by_hand)?
        };
        // the check of the written text: refused as edit_case refuses (ADR 1360 D6), and the reply's diagnostics
        let changes = document_changes(&old.raw, &raw);
        let mesh_changed = changes.iter().any(|c| c["path"].as_str().is_some_and(is_mesh_key));
        let report = revisions::check(root, &path, new_text.as_bytes(), &new_text, is_json);
        let bad: Vec<Value> = report
            .diagnostics
            .iter()
            .filter(|d| match d["code"].as_str().unwrap_or_default() {
                "VC100" | "VC101" | "VS100" => true,
                "VC110" => mesh_changed,
                _ => false,
            })
            .cloned()
            .collect();
        if !bad.is_empty() {
            let mut all = bad;
            all.extend(related(f, &report.diagnostics, &[]));
            return Err(invalid(&norm, "the edited case is not valid", all));
        }
        let new = file
            .read(&new_text)
            .map_err(|d| invalid(&norm, "the edited case is not valid", d))?;
        let old_hash = hash_bytes(&bytes);
        let new_hash = hash_bytes(new_text.as_bytes());
        let write = !dry_run && new_text != text;
        if write {
            // F-1458 (ADR 1596 E4)
            let over = self.change_settings(TOOL, &norm, &bytes, new_text.as_bytes(), reason.clone())?;
            let mut extra = self.origin(TOOL, reason).fields();
            put_request(&mut extra, over.request.as_ref());
            extra.insert("feature".into(), json!(f.name));
            extra.insert("enabled".into(), json!(enabled));
            if let Some(u) = toggle::undo_of(text, &new_text).filter(|_| enabled) {
                extra.insert("undo".into(), u);
            }
            put_list(&mut extra, "changes", changes);
            atomic::replace_if_hash_with(root, &norm, Some(&old_hash), new_text.as_bytes(), TOOL, extra)
                .map_err(|e| self.told_by(&norm, perr(e)))?;
            self.wrote(&norm, new_text.as_bytes(), over);
            // F-1034: the written bytes are a revision, and this check is its validation
            if revisions::keep(root, new_text.as_bytes()).is_ok() {
                let _ = revisions::record(root, &norm, &new_hash, &report);
            }
        }
        let form = match (enabled, restored) {
            (true, _) => "minimal",
            (false, true) => "restored",
            (false, false) => "off",
        };
        let attached = attached(f, &new.settings);
        let paths: Vec<&str> = attached.iter().map(|(p, _)| p.as_str()).collect();
        let count = |s: &str| report.diagnostics.iter().filter(|d| d["severity"] == s).count();
        let mut v = json!({
            "case": norm, "feature": f.name, "enabled": enabled, "written": write, "restored": restored, "form": form,
            "old_hash": old_hash, "new_hash": new_hash,
            "state": {
                "on": FeatureRegistry::is_on(f, &new.settings),
                "switch": {"path": f.switch.path, "value": switch_value(f, &new.settings), "off": off_name(&f.switch.off)},
                "regions": attached.iter().map(|(p, r)| json!({"path": p, "region": r})).collect::<Vec<_>>(),
                "settings": settings_of(f, &new.settings, &report.spec),
            },
            "diagnostics": related(f, &report.diagnostics, &paths),
            "counts": {"error": count("error"), "warning": count("warning"), "info": count("info")},
        });
        cut(&mut v);
        Ok(v)
    }

    /// The region names a feature's attachments are checked against (ADR 1360 D5): the sets of a solid case; the mesh of a
    /// flow case with the feature off, so that what the feature does to the mesh does not hide a name.
    fn region_names(&self, file: &CaseFile, f: &Feature, text: &str, old: &Read) -> Result<Regions, RpcError> {
        if file.solid {
            let sets = SolidCase::parse_toml_in(text, file.base()).and_then(|c| c.set_names());
            let [nodes, elements, surfaces] =
                sets.map_err(|d| invalid(file.norm, "the case's sets cannot be read", located(d)))?;
            return Ok(vec![
                ("node_set", nodes),
                ("element_set", elements),
                ("surface_set", surfaces),
            ]);
        }
        let doc = toggle::without(f, &old.settings, &old.raw).to_string();
        let case = check::read_flow(&doc, true, file.base(), Some(file.root))
            .map_err(|d| invalid(file.norm, "the case without the feature cannot be read", located(d)))?;
        let (m, _) = self.build_case_mesh(file.norm, &case)?;
        Ok(vec![
            ("patch", m.patches().iter().map(|p| p.name.clone()).collect()),
            ("cell_zone", m.cell_zones().iter().map(|z| z.name.clone()).collect()),
            ("face_zone", m.face_zones().iter().map(|z| z.name.clone()).collect()),
        ])
    }

    /// The text of the file before the feature was switched on, by the journal (ADR 1360 D7): from the file's bytes now,
    /// back through each "on" of this feature whose new hash is the text's hash, until the feature is off. Each step must
    /// give the bytes of the line's old hash. `None` when the lines do not lead there.
    fn before_on(&self, file: &CaseFile, f: &Feature, text: &str) -> Option<String> {
        let root = self.project.root();
        let mut lines: Vec<Value> = Reader::at_start(root)
            .read()
            .into_iter()
            .filter(|l| {
                l["who"] == TOOL && l["path"] == file.norm && l["feature"] == f.name.as_str() && l["enabled"] == true
            })
            .collect();
        let mut now = text.to_string();
        loop {
            let hash = hash_bytes(now.as_bytes());
            let i = lines.iter().rposition(|l| l["new_hash"] == hash.as_str())?;
            let line = lines.remove(i);
            let before = line["old_hash"].as_str()?;
            let whole = |t: &String| hash_bytes(t.as_bytes()) == before;
            now = toggle::undone(&now, &line["undo"])
                .filter(whole)
                .or_else(|| revisions::text(root, before))?;
            if !FeatureRegistry::is_on(f, &file.read(&now).ok()?.settings) {
                return Some(now);
            }
        }
    }
}

/// The regions the feature names now; of a collection only its own entries.
fn attached(f: &Feature, settings: &Value) -> Vec<(String, String)> {
    if !FeatureRegistry::is_on(f, settings) {
        return Vec::new();
    }
    let mut out = check::attached(f, settings);
    out.retain(|(p, _)| own(f, settings, p));
    out
}

/// Whether `path` is a setting of the feature: in its settings tables or its switch, and of a collection with a variant in
/// one of its entries.
fn own(f: &Feature, settings: &Value, path: &str) -> bool {
    let under = |t: &str| path == t || path.starts_with(&format!("{t}."));
    if f.switch.variant.is_some() && under(&f.switch.path) {
        let entries = toggle::entries(f, settings);
        return entries.iter().any(|e| under(&format!("{}.{e}", f.switch.path)));
    }
    under(&f.switch.path) || f.settings.iter().any(|t| under(t)) || f.attachments.iter().any(|a| under(&a.path))
}

fn settings_of(f: &Feature, settings: &Value, spec: &[Value]) -> Vec<Value> {
    let mine = |e: &&Value| e["path"].as_str().is_some_and(|p| own(f, settings, p));
    spec.iter().filter(mine).cloned().collect()
}

/// The switch as the case reads it: its value, `absent` or `present`, or the names of the feature's entries.
fn switch_value(f: &Feature, settings: &Value) -> Value {
    match &f.switch.off {
        Off::Value(_) => toggle::at(settings, &f.switch.path).cloned().unwrap_or_default(),
        Off::Absent => json!(if FeatureRegistry::is_on(f, settings) {
            "present"
        } else {
            "absent"
        }),
        Off::Empty => json!(toggle::entries(f, settings)),
    }
}

fn off_name(off: &Off) -> Value {
    match off {
        Off::Value(v) => v.clone(),
        Off::Absent => json!("absent"),
        Off::Empty => json!("empty"),
    }
}

/// The diagnostics about the feature (ADR 1360 D8): its requirements and conflicts, the conflicts of others with it, and
/// the region faults at `paths`.
fn related(f: &Feature, all: &[Value], paths: &[&str]) -> Vec<Value> {
    all.iter()
        .filter(|d| match d["code"].as_str().unwrap_or_default() {
            "VC240" | "VC250" => {
                d["feature"] == f.name.as_str()
                    || d["with"]
                        .as_array()
                        .is_some_and(|w| w.iter().any(|x| x == f.name.as_str()))
            }
            "VC200" | "VC220" => d["path"].as_str().is_some_and(|p| paths.contains(&p)),
            _ => false,
        })
        .cloned()
        .collect()
}

/// Keep the reply under the text budget: settings are left out from the end first, then diagnostics, each with its total.
fn cut(v: &mut Value) {
    for (at, key) in [("/state/settings", "/state"), ("/diagnostics", "")] {
        let total = v.pointer(at).and_then(Value::as_array).map_or(0, Vec::len);
        while text_len(v) > TEXT_BUDGET - 64 {
            let list = v.pointer_mut(at).and_then(Value::as_array_mut);
            if list.and_then(|l| l.pop()).is_none() {
                break;
            }
        }
        let left = v.pointer(at).and_then(Value::as_array).map_or(0, Vec::len);
        if left < total {
            let name = at.rsplit('/').next().unwrap_or_default();
            if let Some(o) = v.pointer_mut(key).and_then(Value::as_object_mut) {
                o.insert(format!("{name}_total"), json!(total));
            }
        }
    }
}
