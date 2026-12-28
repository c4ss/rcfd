//! What the person changed in a project file and this server's client has not read (F-1458, ADR 1596 amendment 3, E2 to
//! E4). A client's write that would replace such a change is a request to the person ([`crate::person`]).
//!
//! A server has one client, so what the client knows is kept in memory for as long as the server runs: the text that
//! `read_project_file` gave in full, or that the client wrote itself. A hash is not a text. A server that knows no text of
//! a file goes by the whole journal: what the person changed there and no client has set since.

use crate::journal::{change, document_changes, Reader, STUDIO};
use crate::person::{pass, standing, used_by, Request, Standing};
use crate::save::{saved_changes, SAVE_CASE};
use crate::{project_error, revisions, RpcError, Workspace};
use rcfd_api::feature_toggle::document;
use rcfd_project::atomic;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The person's changes of one file that the client has not read.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Unread {
    /// Anything in the file may be the person's.
    all: bool,
    /// The settings the person changed.
    paths: BTreeSet<String>,
}

impl Unread {
    fn whole() -> Unread {
        Unread {
            all: true,
            ..Default::default()
        }
    }

    fn add(&mut self, more: Unread) {
        self.all |= more.all;
        self.paths.extend(more.paths);
    }

    fn is_empty(&self) -> bool {
        !self.all && self.paths.is_empty()
    }

    /// Whether replacing the setting `path` replaces a change of the person in a file with the settings `doc`.
    fn holds(&self, path: &str, doc: Option<&Value>) -> bool {
        self.paths.iter().any(|p| within(p, path) || within(path, p)) || self.all && doc.is_none_or(|d| there(d, path))
    }
}

/// `a` is `b` or a setting under it.
fn within(a: &str, b: &str) -> bool {
    a.strip_prefix(b).is_some_and(|r| r.is_empty() || r.starts_with('.'))
}

/// The document `doc` has something at the dotted `path`.
fn there(doc: &Value, path: &str) -> bool {
    let mut at = doc;
    for k in path.split('.') {
        match at.get(k) {
            Some(v) => at = v,
            // a list or a value where the path goes on is replaced as well
            None => return !at.is_object(),
        }
    }
    true
}

/// What the client knows of one file.
#[derive(Debug, Default)]
struct File {
    /// A text it knows, its hash, and what of it is still unread.
    seen: Option<(String, Vec<u8>, Unread)>,
    /// The pages it has read of the text with this hash.
    pages: Option<(String, Vec<(usize, usize)>)>,
    /// A hash that it had before any answer of the server told it.
    had: Option<String>,
    /// A hash it was given without the text.
    told: Option<String>,
}

/// What the client knows of the project's files.
#[derive(Debug, Default)]
pub(crate) struct Known(BTreeMap<String, File>);

/// What lets one write through.
#[derive(Debug, Default)]
pub(crate) struct Overwrite {
    /// The request whose release was used.
    pub(crate) request: Option<Request>,
    left: Unread,
}

/// Names differing only in case are one file on Windows.
fn key(rel: &str) -> String {
    if cfg!(windows) {
        rel.to_lowercase()
    } else {
        rel.to_string()
    }
}

/// A value for the person's eyes: at most 60 characters.
fn brief(v: &Value) -> String {
    let text = v.to_string();
    match text.char_indices().nth(60) {
        Some((at, _)) => format!("{}...", &text[..at]),
        None => text,
    }
}

/// The document of the TOML or JSON file `rel` with the text `bytes`.
fn doc_of(rel: &str, bytes: &[u8]) -> Option<Value> {
    let text = std::str::from_utf8(bytes).ok()?;
    let ext = Path::new(rel).extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "toml" => document(text, false),
        "json" => document(text, true),
        _ => None,
    }
}

/// The settings that differ between two texts of the file `rel` (`[{path, old, new}]`): as a case reads them, else as the
/// documents hold them; `None` when a text is neither.
fn differences(root: &Path, rel: &str, a: &[u8], b: &[u8]) -> Option<Vec<Value>> {
    let ext = Path::new(rel).extension().and_then(|e| e.to_str()).unwrap_or_default();
    if !["toml", "json"].contains(&ext.to_ascii_lowercase().as_str()) {
        return None;
    }
    saved_changes(root, &root.join(rel), a, b).or_else(|| Some(document_changes(&doc_of(rel, a)?, &doc_of(rel, b)?)))
}

/// The settings of a list of changes. A table whose settings the list names as well is left out: an entry beside another
/// one does not replace it.
fn paths_of(changes: &[Value]) -> BTreeSet<String> {
    let all: BTreeSet<&str> = changes.iter().filter_map(|c| c["path"].as_str()).collect();
    let table = |p: &str| all.iter().any(|q| *q != p && within(q, p));
    all.iter().filter(|p| !table(p)).map(|p| p.to_string()).collect()
}

fn changed(root: &Path, rel: &str, a: Option<&[u8]>, b: Option<&[u8]>) -> Unread {
    match a.zip(b).and_then(|(a, b)| differences(root, rel, a, b)) {
        Some(c) => Unread {
            all: false,
            paths: paths_of(&c),
        },
        None => Unread::whole(),
    }
}

/// The line is the person's: written by the Studio or the command line. The Studio's save without an actor is too.
fn persons(line: &Value) -> bool {
    match line["actor"]["client"].as_str() {
        Some(c) => c == STUDIO || c == "cli",
        None => line["who"] == SAVE_CASE,
    }
}

/// The journal's lines that wrote the file `rel`, oldest first. A line from before ADR 0188 has no number and says nothing.
fn writes(root: &Path, rel: &str) -> Vec<Value> {
    let k = key(rel);
    let wrote = |l: &Value| {
        matches!(l["kind"].as_str(), Some("edit" | "case_created" | "design_created"))
            && l["seq"].is_u64()
            && l["path"].as_str().is_some_and(|p| key(p) == k)
            && after(l).is_some()
    };
    let mut v = Reader::at_start(root).read();
    v.retain(wrote);
    v
}

/// The hash a line left the file with.
fn after(line: &Value) -> Option<&str> {
    line["new_hash"].as_str().or(line["hash"].as_str())
}

/// What a client that knows no text of the file `rel` (now `bytes`) has not read of the person's, by the journal `lines`.
fn by_journal(root: &Path, rel: &str, bytes: &[u8], lines: &[Value]) -> Unread {
    let text = |h: &str| revisions::text(root, h).map(String::into_bytes);
    let mut u = Unread::default();
    let mut prev: Option<&str> = None;
    for l in lines {
        match l["old_hash"].as_str() {
            None => u = Unread::default(),
            Some(old) => {
                if let Some(p) = prev.filter(|p| *p != old) {
                    u.add(changed(root, rel, text(p).as_deref(), text(old).as_deref()));
                }
            }
        }
        let list = l["changes"].as_array().filter(|_| l.get("changes_total").is_none());
        match (persons(l), list) {
            (true, Some(c)) if !l["old_hash"].is_null() => u.paths.extend(paths_of(c)),
            (true, _) => u.all = true,
            (false, Some(c)) => {
                for p in paths_of(c) {
                    u.paths.retain(|q| !within(q, &p));
                }
            }
            // a step is added and the rest stays
            (false, None) if l["who"] == "define_region" => {}
            // a client replaced the whole text, which it was asked for
            (false, None) => u = Unread::default(),
        }
        prev = after(l);
    }
    if let Some(p) = prev.filter(|p| *p != hash_bytes(bytes)) {
        u.add(changed(root, rel, text(p).as_deref(), Some(bytes)));
    }
    u
}

/// Every step from the text `from` to the text `to` is a client's own line.
fn only_clients(lines: &[Value], from: &str, to: &str) -> bool {
    let Some(at) = lines.iter().rposition(|l| after(l) == Some(from)) else {
        return false;
    };
    let mut now = from;
    for l in &lines[at + 1..] {
        if persons(l) || l["old_hash"].as_str().is_some_and(|o| o != now) {
            return false;
        }
        now = after(l).unwrap_or_default();
    }
    now == to
}

impl Workspace {
    fn known(&self) -> std::sync::MutexGuard<'_, Known> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The client was given `hash` of the file `rel` without its text.
    pub(crate) fn told(&self, rel: &str, hash: Option<&str>) {
        if let (true, Some(h)) = (self.is_client(), hash) {
            let mut known = self.known();
            let f = known.0.entry(key(rel)).or_default();
            if f.had.as_deref() != Some(h) {
                f.told = Some(h.into());
            }
        }
    }

    /// The client gave the right `hash` of the file `rel`.
    pub(crate) fn had(&self, rel: &str, hash: &str) {
        if self.is_client() {
            let mut known = self.known();
            let f = known.0.entry(key(rel)).or_default();
            if f.told.as_deref() != Some(hash) {
                f.had = Some(hash.into());
            }
        }
    }

    /// [`Workspace::told`] by the refusal `e` of a write.
    pub(crate) fn told_by(&self, rel: &str, e: RpcError) -> RpcError {
        let hash = e.data.as_ref().and_then(|d| d["current_hash"].as_str());
        self.told(rel, hash);
        e
    }

    /// The client was given the bytes `from..to` of the file `rel`, whose text is `bytes`.
    pub(crate) fn read_page(&self, rel: &str, bytes: &[u8], from: usize, to: usize) {
        if !self.is_client() {
            return;
        }
        let hash = hash_bytes(bytes);
        let mut known = self.known();
        let f = known.0.entry(key(rel)).or_default();
        let mut pages = match f.pages.take() {
            Some((h, p)) if h == hash => p,
            _ => Vec::new(),
        };
        pages.push((from, to));
        pages.sort_unstable();
        let mut end = 0;
        for (a, b) in &pages {
            if *a <= end {
                end = end.max(*b);
            }
        }
        if end >= bytes.len() {
            *f = File {
                seen: Some((hash, bytes.to_vec(), Unread::default())),
                ..Default::default()
            };
        } else {
            f.pages = Some((hash, pages));
        }
    }

    /// The client wrote `bytes` to the file `rel`, let through by `o`.
    pub(crate) fn wrote(&self, rel: &str, bytes: &[u8], o: Overwrite) {
        if self.is_client() {
            let seen = Some((hash_bytes(bytes), bytes.to_vec(), o.left));
            let f = File {
                seen,
                ..Default::default()
            };
            self.known().0.insert(key(rel), f);
        }
    }

    /// The person's changes of the file `rel` (now `bytes`) that the client has not read. `strict`: a file that no client
    /// has written counts as the person's.
    fn unread(&self, rel: &str, bytes: &[u8], strict: bool) -> Unread {
        let root = self.root();
        let now = hash_bytes(bytes);
        let known = self.known();
        let f = known.0.get(&key(rel));
        if let Some((hash, text, left)) = f.and_then(|f| f.seen.as_ref()) {
            let mut u = left.clone();
            if *hash != now && !only_clients(&writes(root, rel), hash, &now) {
                u.add(changed(root, rel, Some(text), Some(bytes)));
            }
            return u;
        }
        let lines = writes(root, rel);
        let by_client = lines.last().is_some_and(|l| !persons(l) && after(l) == Some(&now));
        let told = f.is_some_and(|f| f.told.as_deref() == Some(&now));
        if (told || strict) && !by_client {
            return Unread::whole();
        }
        by_journal(root, rel, bytes, &lines)
    }

    /// The write of `tool` that turns the file `rel` from `old` into `new` (`None`: it replaces the whole file, or what it
    /// writes is not known yet; `settings`: the settings it changes, when the caller knows them): let through, or a request
    /// to the person. `what` is bound beside the two texts.
    fn overwrite(
        &self,
        tool: &str,
        rel: &str,
        old: &[u8],
        (settings, strict): (impl FnOnce() -> Option<Vec<Value>>, bool),
        what: Value,
        reason: Option<String>,
    ) -> Result<Overwrite, RpcError> {
        if !self.is_client() {
            return Ok(Overwrite::default());
        }
        let root = self.root();
        let unread = self.unread(rel, old, strict);
        let (doc, settings) = match unread.is_empty() {
            true => (None, None),
            false => (doc_of(rel, old), settings()),
        };
        // what is replaced, for the sentence; `None`: nothing of the person's
        let replaced: Option<Vec<String>> = match &settings {
            None => (!unread.is_empty()).then(|| unread.paths.iter().cloned().collect()),
            Some(list) => {
                let paths = paths_of(list);
                let hit = |c: &&Value| {
                    let path = c["path"].as_str().unwrap_or_default();
                    paths.contains(path) && unread.holds(path, doc.as_ref())
                };
                let say = |c: &Value| {
                    let path = c["path"].as_str().unwrap_or_default();
                    format!("{path} from {} to {}", brief(&c["old"]), brief(&c["new"]))
                };
                let v: Vec<String> = list.iter().filter(hit).map(say).collect();
                (!v.is_empty()).then_some(v)
            }
        };
        let binds = hash_bytes(
            json!({"kind": "overwrite", "tool": tool, "path": rel, "old": hash_bytes(old), "what": what})
                .to_string()
                .as_bytes(),
        );
        let origin = self.origin(tool, reason);
        let Some(replaced) = replaced else {
            if root.join(crate::person::REQUESTS).is_dir() {
                // the client has read the file since it asked: the question is answered
                let _held = crate::person::lock(root)?;
                if let Standing::Waits(r) = standing(root, &binds) {
                    if r.state == "open" {
                        crate::person::consume(root, r)?;
                    }
                }
            }
            return Ok(Overwrite {
                request: None,
                left: unread,
            });
        };
        // a writer that holds the file is answered as before (1201)
        drop(atomic::lock_edit(root, rel, tool).map_err(project_error)?);
        let what = match (replaced.len(), &settings) {
            (0, _) => "the whole text".to_string(),
            (n, _) => {
                let more = if n > 5 {
                    format!(" and {} more", n - 5)
                } else {
                    String::new()
                };
                format!("{}{more}", replaced[..n.min(5)].join(", "))
            }
        };
        let sentence = format!("{tool} would replace what you changed in {rel} and this client has not read: {what}");
        let r = pass(root, &origin, "overwrite", &binds, sentence, Value::Null)?;
        let mut left = unread;
        match &settings {
            None => left = Unread::default(),
            Some(list) => {
                for p in paths_of(list) {
                    left.paths.retain(|q| !within(q, &p));
                }
            }
        }
        Ok(Overwrite { request: Some(r), left })
    }

    /// `tool` changes single settings of the file `rel`: its text `old` becomes `new`.
    pub(crate) fn change_settings(
        &self,
        tool: &str,
        rel: &str,
        old: &[u8],
        new: &[u8],
        reason: Option<String>,
    ) -> Result<Overwrite, RpcError> {
        let list = || differences(self.root(), rel, old, new);
        self.overwrite(tool, rel, old, (list, false), json!(hash_bytes(new)), reason)
    }

    /// `tool` replaces the text `old` of the file `rel` by `new`.
    pub(crate) fn replace_text(
        &self,
        tool: &str,
        rel: &str,
        old: &[u8],
        new: &[u8],
        reason: Option<String>,
    ) -> Result<Overwrite, RpcError> {
        self.overwrite(tool, rel, old, (|| None, false), json!(hash_bytes(new)), reason)
    }

    /// `tool` sets the top keys `set` of the JSON file `rel` with the text `old`.
    pub(crate) fn set_keys(
        &self,
        tool: &str,
        rel: &str,
        old: &[u8],
        set: &serde_json::Map<String, Value>,
        reason: Option<String>,
    ) -> Result<Overwrite, RpcError> {
        let list = || {
            let doc = doc_of(rel, old).unwrap_or(Value::Null);
            let old_of = |k: &String| doc.get(k).cloned();
            let differs = set.iter().filter(|(k, v)| old_of(k).unwrap_or(Value::Null) != **v);
            Some(differs.map(|(k, v)| change(k, old_of(k), Some(v.clone()))).collect())
        };
        self.overwrite(tool, rel, old, (list, false), json!(set), reason)
    }

    /// A tool of the server's own that replaces the whole file at `path` (F-1458 E4); nothing is asked for a file that is
    /// not there or not the project's. `no_hash`: the tool never asks for the file's hash, so a file that no client has
    /// written counts as the person's.
    pub fn replace_file(&self, tool: &str, path: &Path, no_hash: bool, args: &Value) -> Result<(), RpcError> {
        if !self.is_client() || !path.is_file() {
            return Ok(());
        }
        // both in their full form: a root spelled another way (a short Windows name, a link) is the same folder
        let whole = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let full = whole(path);
        let Some(rel) = rcfd_project::paths::rel_string(&whole(self.root()), &full) else {
            return Ok(());
        };
        let old = atomic::read(&full).map_err(project_error)?;
        let reason = crate::journal::reason_arg(args).unwrap_or(None);
        let origin = self.origin(tool, reason.clone());
        let mut what = args.clone();
        if let Some(o) = what.as_object_mut() {
            o.remove("reason");
        }
        let o = self.overwrite(tool, &rel, &old, (|| None, no_hash), what, reason)?;
        if let Some(r) = o.request {
            used_by(self.root(), r, None, &origin);
        }
        Ok(())
    }
}

/// The number of a used request, in the journal line of what it let through.
pub(crate) fn put_request(line: &mut serde_json::Map<String, Value>, r: Option<&Request>) {
    if let Some(r) = r {
        line.insert("request".into(), json!(r.n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(client: &str, old: Option<&str>, new: &str, paths: &[&str]) -> Value {
        let list: Vec<Value> = paths.iter().map(|p| change(p, None, None)).collect();
        json!({"kind": "edit", "seq": 1, "path": "cases/a.toml", "old_hash": old, "new_hash": new,
            "actor": {"client": client}, "changes": list})
    }

    #[test]
    fn a_setting_is_the_persons_by_its_path() {
        let u = Unread {
            all: false,
            paths: ["mesh.nx".to_string()].into(),
        };
        assert!(u.holds("mesh.nx", None) && u.holds("mesh", None) && !u.holds("mesh.nxy", None));
        let doc = json!({"mesh": {"nx": 4}, "list": [1]});
        let all = Unread::whole();
        assert!(all.holds("mesh.nx", Some(&doc)) && all.holds("list.a", Some(&doc)) && all.holds("x", None));
        assert!(!all.holds("mesh.ny", Some(&doc)) && !all.holds("energy.enabled", Some(&doc)));
    }

    #[test]
    fn a_table_is_its_settings() {
        let list = |p: &[&str]| p.iter().map(|p| change(p, None, None)).collect::<Vec<_>>();
        let got = |p: &[&str]| paths_of(&list(p)).into_iter().collect::<Vec<_>>();
        assert_eq!(
            got(&["sources", "sources.a.type", "sourcesx"]),
            ["sources.a.type", "sourcesx"]
        );
        assert_eq!(got(&["sources"]), ["sources"]);
    }

    #[test]
    fn a_chain_of_clients_is_told_from_the_person() {
        let a = line("mcp", None, "h1", &[]);
        let b = line("mcp", Some("h1"), "h2", &["mesh.nx"]);
        let c = line(STUDIO, Some("h2"), "h3", &["mesh.nx"]);
        let all = [a, b, c];
        assert!(only_clients(&all[..2], "h1", "h2"));
        assert!(!only_clients(&all, "h1", "h3") && !only_clients(&all, "h2", "h3"));
        // an outside change after the last line, and a text the journal does not know
        assert!(!only_clients(&all, "h1", "h9") && !only_clients(&all, "h0", "h2"));
    }

    #[test]
    fn the_journal_says_what_the_person_changed_and_no_client_set_since() {
        let root = std::env::temp_dir();
        let text: &[u8] = b"x";
        let h = hash_bytes(text);
        let one = |last: Value| {
            let first = line(STUDIO, Some("h1"), "h2", &["mesh.nx", "mesh.ny"]);
            by_journal(&root, "cases/a.toml", text, &[first, last])
        };
        let u = one(line("mcp", Some("h2"), &h, &["mesh.nx"]));
        assert_eq!((u.all, u.paths.len(), u.holds("mesh.ny", None)), (false, 1, true));
        // a step that nobody wrote down, whose texts are not kept
        assert!(one(line("mcp", Some("h7"), &h, &["mesh.nx"])).all);
    }
}
