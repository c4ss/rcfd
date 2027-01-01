//! The write rule of a project folder (ADR 0173 D6, ADR 0185 E2): every write of an existing project file is a
//! base-hash compare-and-replace under the file's edit lock (`rcfd_project::atomic::replace_if_hash`), with one
//! `.rcfd/edits.jsonl` line per accepted write naming the command (`who`). A case changed by setting values keeps its
//! comments and layout ([`crate::case_text`]).
//!
//! The commands `edit_case` and `write_note` of the MCP project tools (moved from `rcfd-mcp`, text unchanged). An
//! `edit_case` that sets a `mesh.*` setting also builds and checks the edited mesh before it writes, and returns the
//! check as `mesh` (ADR 0187 M7); without one its result and bytes are as before. Both take an optional `reason`; the
//! journal line of an accepted write names the workspace's actor, the reason and, for `edit_case`, each setting set with
//! its old and new value (ADR 0188 J4, J5). Results are as before. A solid case file goes to `crate::edit_solid` (ADR 1696).

use crate::edit_solid::SolidEdit;
use crate::journal::{change, put_list, reason_arg};
use crate::meshes::{check_object, is_mesh_key};
use crate::unread::{put_request, Overwrite};
use crate::{
    err, project_error as perr, str_arg, text_len, RpcError, Workspace, CONFLICT, PARAMS, REFUSED, TEXT_BUDGET,
    VALIDATION,
};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::case_place::{new_entries, new_entry, place, Blocked};
use rcfd_mesh::quality::check_mesh;
use rcfd_project::atomic;
use rcfd_project::records::{hash_bytes, hash_matches};
use serde_json::{json, Map, Value};

/// The refusal of an edit whose settings `blocked` cannot be written in the file `norm` (ADR 1809 D6).
pub(crate) fn cannot(norm: &str, set: &Map<String, Value>, blocked: &[Blocked]) -> RpcError {
    let keys: Vec<&str> = blocked.iter().map(|b| b.setting.as_str()).collect();
    let others: Vec<&String> = set.keys().filter(|k| !keys.contains(&k.as_str())).collect();
    let reasons: Vec<String> = blocked
        .iter()
        .map(|b| format!("'{}': {}", b.setting, b.reason))
        .collect();
    let end = match others.len() {
        0 => "nothing was written: edit the file by hand".to_string(),
        _ => format!(
            "nothing was written, {others:?} neither, which can be written: send them without the others, or edit the file by hand"
        ),
    };
    RpcError {
        code: VALIDATION,
        message: format!(
            "{norm}: edit_case cannot change {keys:?} in the file's own lines: {}; {end}",
            reasons.join("; ")
        ),
        data: Some(json!({"settings": keys, "values": set, "reasons": reasons, "writable": others})),
    }
}

impl Workspace {
    /// The case file `rel` that `tool` may write: its path, its normalised name and whether it is JSON.
    pub(crate) fn case_target(&self, tool: &str, rel: &str) -> Result<(std::path::PathBuf, String, bool), RpcError> {
        let path = self.project.resolve(rel).map_err(perr)?;
        let norm = self.rel(&path);
        // names differing only in case are one file on Windows (as the edit lock's key)
        let key = if cfg!(windows) {
            norm.to_lowercase()
        } else {
            norm.clone()
        };
        if key.starts_with("runs/") || key.starts_with(".rcfd/") || key == "rcfd-project.json" {
            return Err(err(
                REFUSED,
                format!("{tool} does not write {norm}: run records, .rcfd/ and the manifest are not case files"),
            ));
        }
        let is_json = match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => false,
            Some("json") => true,
            _ => {
                return Err(err(
                    VALIDATION,
                    format!("{norm}: {tool} edits .toml or .json case files"),
                ))
            }
        };
        Ok((path, norm, is_json))
    }

    /// The bytes of the case file at `path`, refused with 1200 when they are not those of `base`.
    pub(crate) fn case_bytes(
        &self,
        path: &std::path::Path,
        norm: &str,
        base: Option<&str>,
    ) -> Result<Vec<u8>, RpcError> {
        let bytes = atomic::read(path).map_err(perr)?;
        if base.is_some_and(|b| !hash_matches(b, &bytes)) {
            let now = hash_bytes(&bytes);
            self.told(norm, Some(&now));
            return Err(RpcError {
                code: CONFLICT,
                message: format!("{norm}: changed since it was read (now {now}); read it again"),
                data: Some(json!({"current_hash": now})),
            });
        }
        if base.is_some() {
            self.had(norm, &hash_bytes(&bytes));
        }
        Ok(bytes)
    }

    pub(crate) fn edit_case(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let rel = str_arg(args, "path");
        let (path, norm, is_json) = self.case_target("edit_case", rel)?;
        let base = str_arg(args, "base_hash");
        let set = args["set"].as_object().cloned().unwrap_or_default();
        let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
        if set.is_empty() && !dry_run {
            return Err(err(PARAMS, "set: give at least one {setting path: value} (an empty set only with dry_run, which checks the file as it is)"));
        }
        let bytes = self.case_bytes(&path, &norm, Some(base))?;
        let old_hash = hash_bytes(&bytes);
        let text =
            std::str::from_utf8(&bytes).map_err(|e| err(VALIDATION, format!("{norm} is not UTF-8 text ({e})")))?;
        if !is_json && rcfd_runner::mesh::solid_case(&bytes, &path) {
            return self.edit_solid(SolidEdit {
                path: &path,
                norm: &norm,
                text,
                set: &set,
                dry_run,
                reason,
            });
        }
        let root = self.project.root();
        let base_dir = path.parent().unwrap_or(root).to_path_buf();
        let parse = |t: &str| {
            if is_json {
                Case::parse_json_with(t, &base_dir, Some(root))
            } else {
                Case::parse_toml_with(t, &base_dir, Some(root))
            }
        };
        let invalid = |what: String, diags: Vec<Diagnostic>| RpcError {
            code: VALIDATION,
            message: format!(
                "{norm}: {what}: {}",
                diags
                    .iter()
                    .map(|d| format!("{}: {}", d.path, d.message))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
            data: Some(json!({"diagnostics": diags})),
        };
        let orig = parse(text).map_err(|d| invalid("the file is not a valid case before the edit".into(), d))?;
        let mut expected = orig.clone();
        let (mut names, mut refused) = (Vec::new(), Vec::new());
        for (k, v) in &set {
            let done = new_entry(&mut expected, k).and_then(|()| expected.set(k, v.clone()));
            if let Err(e) = done {
                names.push(format!("{k} = {v}"));
                refused.push(Diagnostic {
                    path: k.clone(),
                    line: None,
                    message: e.to_string(),
                });
            }
        }
        if !refused.is_empty() {
            return Err(invalid(format!("{} refused", names.join(", ")), refused));
        }
        let sem = expected.semantic_errors();
        if !sem.is_empty() {
            return Err(invalid("the edited case is not valid".into(), sem));
        }
        // ADR 0187 M7: a mesh setting changed: the edited mesh is confined, built and checked before anything is written
        let mesh_check = if set.keys().any(|k| is_mesh_key(k)) {
            let (mesh, _) = self.build_limited_mesh(&norm, &expected)?;
            let q = check_mesh(&mesh);
            Some((mesh, q))
        } else {
            None
        };
        // F-1603 (ADR 1688): nor does an edit name another file outside the project
        let (had, has) = (orig.tree.to_json(), expected.tree.to_json());
        crate::create::refuse_files(&norm, rcfd_runner::files::brought_in(root, &base_dir, &had, &has))?;
        let with_mesh = |mut v: Value| {
            if let Some((mesh, q)) = &mesh_check {
                let budget = TEXT_BUDGET.saturating_sub(text_len(&v) + 16);
                v["mesh"] = check_object(mesh, q, budget);
            }
            v
        };
        let want = has;
        let (new_text, blocked) = place(text, is_json, &set);
        if !blocked.is_empty() {
            return Err(cannot(&norm, &set, &blocked));
        }
        // ADR 0135 amendment 3 item 3: never rewrite the whole case with every default spelled out
        if !parse(&new_text).is_ok_and(|c| c.tree.to_json() == want) {
            let whole = |k: &String| Blocked {
                setting: k.clone(),
                reason: "the file with all of these settings does not read back as the case they make".into(),
            };
            return Err(cannot(&norm, &set, &set.keys().map(whole).collect::<Vec<_>>()));
        }
        let form = "minimal";
        let new = new_entries(orig.tree.schema(), &had, &want);
        let with_mesh = |mut v: Value| {
            if !new.is_empty() {
                v["new_entries"] = json!(new);
            }
            with_mesh(v)
        };
        let values: Map<String, Value> = set
            .keys()
            .map(|k| (k.clone(), expected.get(k).unwrap_or(Value::Null)))
            .collect();
        let new_hash = hash_bytes(new_text.as_bytes());
        if dry_run {
            return Ok(with_mesh(
                json!({"path": norm, "written": false, "valid": true, "form": form,
                "old_hash": old_hash, "new_hash": new_hash, "values": values}),
            ));
        }
        // F-1458 (ADR 1596 E4): a change of the person that this client has not read is not replaced without the person
        let over = self.change_settings("edit_case", &norm, &bytes, new_text.as_bytes(), reason.clone())?;
        // ADR 0188 J5: each setting set, with the value the case read before and after
        let mut extra = self.origin("edit_case", reason).fields();
        put_request(&mut extra, over.request.as_ref());
        put_list(
            &mut extra,
            "changes",
            set.keys()
                .map(|k| change(k, orig.get(k).ok(), expected.get(k).ok()))
                .collect(),
        );
        let r = atomic::replace_if_hash_with(root, &norm, Some(base), new_text.as_bytes(), "edit_case", extra)
            .map_err(|e| self.told_by(&norm, perr(e)))?;
        self.wrote(&norm, new_text.as_bytes(), over);
        // F-1034 D2: the write stands without its revision (start_run keeps it again)
        let _ = crate::revisions::keep(root, new_text.as_bytes());
        Ok(with_mesh(
            json!({"path": r.rel, "written": true, "valid": true, "form": form, "old_hash": r.old_hash,
            "new_hash": r.new_hash, "values": values}),
        ))
    }

    pub(crate) fn write_note(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let rel = str_arg(args, "path");
        let path = self.project.resolve(rel).map_err(perr)?;
        let norm = self.rel(&path);
        if !norm.starts_with("notes/") || norm.len() <= "notes/".len() {
            return Err(err(REFUSED, format!("write_note writes under notes/ only, not {norm}")));
        }
        if path.is_dir() {
            return Err(err(REFUSED, format!("{norm} is a directory")));
        }
        let base = args.get("base_hash").and_then(Value::as_str);
        let text = str_arg(args, "text").as_bytes();
        // F-1458 (ADR 1596 E4); a stale or missing hash is refused below as before
        let over = match (base, path.is_file()) {
            (Some(b), true) => {
                let old = atomic::read(&path).map_err(perr)?;
                match hash_matches(b, &old) && old != text {
                    true => self.replace_text("write_note", &norm, &old, text, reason.clone())?,
                    false => Overwrite::default(),
                }
            }
            _ => Overwrite::default(),
        };
        let mut extra = self.origin("write_note", reason).fields();
        put_request(&mut extra, over.request.as_ref());
        let r = atomic::replace_if_hash_with(self.project.root(), &norm, base, text, "write_note", extra)
            .map_err(|e| self.told_by(&norm, perr(e)))?;
        self.wrote(&norm, text, over);
        Ok(
            json!({"path": r.rel, "created": r.old_hash.is_none(), "old_hash": r.old_hash,
            "new_hash": r.new_hash}),
        )
    }
}
