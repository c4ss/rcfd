//! The change feed of a project folder (ADR 0173 R3 and D3 (a), registered for F-273 by ADR 0188 J6): one ordered list of
//! what changed, merged from the project journal (`.rcfd/edits.jsonl`, [`crate::journal`]), the runs' event files and the
//! watcher's changes. The files stay the truth; a reader polls them.
//!
//! One [`Feed::poll`]:
//!
//! 1. the watcher's poll (`rcfd_project::Watcher`; `.rcfd/` is not watched);
//! 2. the journal's new lines, each an entry with its actor, command, changes and reason;
//! 3. the new lines of each changed `runs/<id>/events.jsonl`: `state`, `warning` and `stop` events enter, other kinds
//!    (`solver`, `launched`, ...) and progress do not;
//! 4. every other changed path outside `runs/`: explained when a journal entry names it with the hash the file has now
//!    (kept [`CLAIM_KEEP`]); otherwise an `external` entry with its path only, once it is still unexplained
//!    [`EXTERNAL_WAIT`] after its modification time (after it was first seen, for a removed file). The wait covers a
//!    write whose journal line comes after the watcher saw the file.
//!
//! Stored snapshots are progress and no entries: the runs whose field store changed are kept apart ([`Feed::take_grown`],
//! F-1422, ADR 1543 D5), so a reader that shows a run's fields reads them again.
//!
//! Entries are numbered from 1 in the order the reader finds them (journal lines in file order, run events by run and
//! file order, external paths in path order); the last [`KEEP`] are kept. The feed writes nothing.

use crate::journal::{read_lines, Actor, Reader};
use crate::queries::state_name;
use rcfd_project::records::{hash_bytes, EventKind, RunEvent};
use rcfd_project::{ProjectError, Watcher};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

/// How long a changed path may stay unexplained before it is reported as `external` (ADR 0188 J6).
pub const EXTERNAL_WAIT: Duration = Duration::from_millis(500);
/// How long a journal entry can explain a change the watcher has not seen yet.
pub const CLAIM_KEEP: Duration = Duration::from_secs(60);
/// Entries a feed keeps.
pub const KEEP: usize = 1000;
/// The claim of a journal line that removed a file from its path (a case moved to the trash, ADR 0736; the temporary file of
/// a design tool's write, ADR 0794).
const ABSENT: &str = "absent";

/// Where an entry comes from.
pub const JOURNAL: &str = "journal";
/// A run's events.
pub const RUN: &str = "run";
/// A change the journal does not explain.
pub const EXTERNAL: &str = "external";

/// One entry of the feed.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// Its number in this feed, from 1.
    pub n: u64,
    /// [`JOURNAL`], [`RUN`] or [`EXTERNAL`].
    pub source: String,
    /// The journal line's `kind` (`edit`, `case_created`, `mesh_imported`, `run_submitted`, `run_control`,
    /// `design_recorded`, `design_created`, `stale_lock_broken`, ...), `run_state`, `run_warning`, `run_stop`, or `external`.
    pub kind: String,
    /// Time written (RFC 3339), when the line has one.
    pub t: Option<String>,
    /// The journal line's `seq` (lines written before ADR 0188 have none).
    pub seq: Option<u64>,
    /// The project-relative file it is about.
    pub path: Option<String>,
    /// The run it is about.
    pub run: Option<String>,
    /// The command.
    pub who: Option<String>,
    /// The client and process that made it (the journal's `actor`).
    pub actor: Option<Value>,
    /// Why, as the caller said.
    pub reason: Option<String>,
    /// The changed settings (`[{path, old, new}]`).
    pub changes: Option<Value>,
    /// The line's other fields (hashes, files, counts, the run's case, ...).
    pub other: Map<String, Value>,
    /// One line for people: who changed what and why.
    pub text: String,
}

impl Change {
    /// The entry as one JSON object (absent fields left out).
    pub fn to_json(&self) -> Value {
        let mut m = self.other.clone();
        m.insert("n".into(), json!(self.n));
        m.insert("source".into(), json!(self.source));
        m.insert("kind".into(), json!(self.kind));
        let mut opt = |k: &str, v: Option<Value>| {
            if let Some(v) = v {
                m.insert(k.into(), v);
            }
        };
        opt("t", self.t.clone().map(Value::from));
        opt("seq", self.seq.map(Value::from));
        opt("path", self.path.clone().map(Value::from));
        opt("run", self.run.clone().map(Value::from));
        opt("who", self.who.clone().map(Value::from));
        opt("actor", self.actor.clone());
        opt("reason", self.reason.clone().map(Value::from));
        opt("changes", self.changes.clone());
        m.insert("text".into(), json!(self.text));
        Value::Object(m)
    }

    /// The actor, when the entry has one of the journal's form.
    pub fn actor(&self) -> Option<Actor> {
        self.actor.as_ref().and_then(Actor::from_json)
    }
}

/// What one [`Feed::poll`] found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Polled {
    /// Paths the watcher found changed in this poll (project-relative, sorted), as `Watcher::changes_since` gives them.
    pub paths: Vec<String>,
    /// The new entries, in order.
    pub changes: Vec<Change>,
}

/// A change of a file named by a journal entry, waiting for the watcher.
#[derive(Debug, Clone)]
struct Claim {
    hash: String,
    at: Instant,
}

/// The change feed of one project folder.
#[derive(Debug)]
pub struct Feed {
    root: PathBuf,
    watcher: Watcher,
    journal: Reader,
    events: BTreeMap<String, u64>,
    cases: BTreeMap<String, Option<String>>,
    run_skipped: u64,
    claims: BTreeMap<String, Vec<Claim>>,
    pending: BTreeMap<String, Instant>,
    kept: VecDeque<Change>,
    next: u64,
    grown: BTreeSet<String>,
    /// The newest reading that was told of (F-1597, ADR 1682 D4).
    reading: Option<u64>,
}

/// The run id of `runs/<id>/<file>`.
fn run_of<'a>(path: &'a str, file: &str) -> Option<&'a str> {
    let (id, rest) = path.strip_prefix("runs/")?.split_once('/')?;
    (rest == file).then_some(id)
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(String::from)
}

/// A value for a one-line text: compact JSON, at most 60 characters.
fn short(v: &Value) -> String {
    let t = v.to_string();
    if t.chars().count() > 60 {
        format!("{}...", t.chars().take(57).collect::<String>())
    } else {
        t
    }
}

/// The one-line text of a journal line.
fn journal_text(kind: &str, line: &Value, actor: Option<&Actor>) -> String {
    let who = s(line, "who").unwrap_or_else(|| kind.to_string());
    let by = actor.map(|a| format!(" by {}", a.label())).unwrap_or_default();
    let path = s(line, "path").unwrap_or_default();
    let run = s(line, "run").unwrap_or_default();
    let what = match kind {
        "edit" => {
            let list = line["changes"].as_array().cloned().unwrap_or_default();
            let mut t = path.clone();
            if !list.is_empty() {
                let parts: Vec<String> = list
                    .iter()
                    .take(3)
                    .map(|c| {
                        format!(
                            "{} {} -> {}",
                            c["path"].as_str().unwrap_or("?"),
                            short(&c["old"]),
                            short(&c["new"])
                        )
                    })
                    .collect();
                t = format!("{t} {}", parts.join(", "));
                let total = line["changes_total"].as_u64().unwrap_or(list.len() as u64);
                if total > 3 {
                    t.push_str(&format!(" (and {} more)", total - 3));
                }
            }
            t
        }
        "case_created" => match s(line, "from") {
            Some(f) => format!("created {path} ({f})"),
            None => format!("created {path}"),
        },
        "mesh_imported" => format!(
            "imported {path} ({}, {} cells) from {}",
            s(line, "format").unwrap_or_default(),
            line["cells"],
            s(line, "source").unwrap_or_default()
        ),
        "run_submitted" => {
            let tags: Vec<String> = ["study", "variant", "condition"]
                .iter()
                .filter_map(|k| s(line, k))
                .collect();
            let tags = match tags.is_empty() {
                true => String::new(),
                false => format!(" ({})", tags.join(" ")),
            };
            format!("run {run} of {} queued{tags}", s(line, "case").unwrap_or_default())
        }
        // ADR 0794 D7: a stored evaluation of a study, or a point of an operating map
        "design_recorded" => {
            let what = match (line["index"].as_u64(), line["point"].as_u64()) {
                (Some(i), _) => format!(
                    "{} record {i} ({})",
                    s(line, "study").unwrap_or_default(),
                    s(line, "variant").unwrap_or_default()
                ),
                (None, Some(p)) => format!("{path} point {p} ({})", s(line, "label").unwrap_or_default()),
                (None, None) => path.clone(),
            };
            let end = if line["ok"] == true { "ok" } else { "not usable" };
            format!("recorded {what}: {end}")
        }
        "design_created" => format!("wrote {path}"),
        "run_control" => format!("{} run {run}", s(line, "requested").unwrap_or_default()),
        "stale_lock_broken" => format!("removed a stale edit lock of {path} ({} s old)", line["age_s"]),
        // ADR 0736: the project trash
        "trashed" | "restored" => {
            let what = match (s(line, "item").as_deref(), line["parts"].as_array()) {
                (Some("results"), Some(parts)) => {
                    let names: Vec<String> = parts
                        .iter()
                        .filter_map(Value::as_str)
                        .map(|p| format!("{path}/{p}"))
                        .collect();
                    names.join(" and ")
                }
                _ => path.clone(),
            };
            let token = s(line, "token").unwrap_or_default();
            if kind == "trashed" {
                format!("moved {what} to the trash ({token})")
            } else {
                format!("restored {what} from the trash ({token})")
            }
        }
        "trash_emptied" => format!(
            "removed {} trash item(s) for good ({} bytes)",
            line["count"].as_u64().unwrap_or(0),
            line["bytes"].as_u64().unwrap_or(0)
        ),
        // F-1458 (ADR 1596 E6): a question to the person, with the command that answers it
        "person_asked" | "person_released" | "person_refused" | "person_release_used" => {
            let n = line["request"].as_u64().unwrap_or(0);
            let sentence = s(line, "sentence").unwrap_or_default();
            match kind {
                "person_asked" => {
                    format!("asks you, request {n}: {sentence} (rcfd project release <folder> {n}, or refuse)")
                }
                "person_released" => format!("released request {n}: {sentence}"),
                "person_refused" => format!("refused request {n}: {sentence}"),
                _ => format!("used the release of request {n}: {sentence}"),
            }
        }
        _ if !path.is_empty() => path.clone(),
        _ => run.clone(),
    };
    let why = s(line, "reason").map(|r| format!("; why: {r}")).unwrap_or_default();
    format!("{who}{by}: {what}{why}")
}

/// The entry of one journal line, not yet numbered (`n` 0): what [`Feed::poll`] reports for the line, and what
/// `read_feed {from_seq}` replays (ADR 0195 P7).
pub fn journal_entry(line: &Value) -> Change {
    let kind = s(line, "kind").unwrap_or_default();
    let actor = line.get("actor").and_then(Actor::from_json);
    let text = journal_text(&kind, line, actor.as_ref());
    let mut other = line.as_object().cloned().unwrap_or_default();
    for k in ["kind", "t", "seq", "path", "run", "who", "actor", "reason", "changes"] {
        other.remove(k);
    }
    Change {
        n: 0,
        source: JOURNAL.into(),
        kind,
        t: s(line, "t"),
        seq: line.get("seq").and_then(Value::as_u64),
        path: s(line, "path"),
        run: s(line, "run"),
        who: s(line, "who"),
        actor: line.get("actor").cloned(),
        reason: s(line, "reason"),
        changes: line.get("changes").cloned(),
        other,
        text,
    }
}

impl Feed {
    /// The feed of the project at `root` (canonical), from now: what the journal and the runs hold already is not
    /// reported.
    pub fn open(root: &Path) -> Result<Feed, ProjectError> {
        let watcher = Watcher::new(root)?;
        let mut events = BTreeMap::new();
        for e in std::fs::read_dir(root.join("runs")).into_iter().flatten().flatten() {
            let id = e.file_name().to_string_lossy().into_owned();
            if let Ok(m) = std::fs::metadata(e.path().join("events.jsonl")) {
                events.insert(id, m.len());
            }
        }
        Ok(Feed {
            root: root.to_path_buf(),
            watcher,
            journal: Reader::at_end(root),
            events,
            cases: BTreeMap::new(),
            run_skipped: 0,
            claims: BTreeMap::new(),
            pending: BTreeMap::new(),
            kept: VecDeque::new(),
            next: 1,
            grown: BTreeSet::new(),
            reading: None,
        })
    }

    /// The number of the latest entry (0 before the first).
    pub fn cursor(&self) -> u64 {
        self.next - 1
    }

    /// Lines of the journal and of the runs' event files skipped because they are not JSON objects.
    pub fn skipped_lines(&self) -> u64 {
        self.journal.skipped() + self.run_skipped
    }

    /// The kept entries numbered after `since`, oldest first, and how many entries after `since` are no longer kept.
    pub fn since(&self, since: u64) -> (Vec<Change>, u64) {
        let first = self.kept.front().map_or(self.next, |c| c.n);
        let dropped = first.saturating_sub(since + 1);
        (self.kept.iter().filter(|c| c.n > since).cloned().collect(), dropped)
    }

    /// The runs whose field store changed since the last call.
    pub fn take_grown(&mut self) -> Vec<String> {
        std::mem::take(&mut self.grown).into_iter().collect()
    }

    /// The number of the newest reading when it is another than at the last call.
    pub fn take_reading(&mut self) -> Option<u64> {
        let n = crate::windows::readings::newest(&self.root)?;
        (self.reading.replace(n) != Some(n)).then_some(n)
    }

    fn claim(&mut self, path: &str, hash: Option<String>, at: Instant) {
        if let Some(hash) = hash {
            self.claims
                .entry(path.to_string())
                .or_default()
                .push(Claim { hash, at });
        }
    }

    /// The files a journal line says it wrote, with their hashes.
    fn claims_of(line: &Value) -> Vec<(String, Option<String>)> {
        let mut out = Vec::new();
        let kind = line["kind"].as_str().unwrap_or_default();
        if let Some(p) = s(line, "path") {
            let h = match kind {
                "edit" => s(line, "new_hash"),
                "case_created" | "design_recorded" | "design_created" => s(line, "hash"),
                // ADR 0736: a trashed case is gone from its path, a restored one is back with its hash
                "trashed" if s(line, "item").as_deref() == Some("case") => Some(ABSENT.to_string()),
                "restored" if s(line, "item").as_deref() == Some("case") => s(line, "hash"),
                _ => None,
            };
            out.push((p, h));
        }
        for key in ["data_files", "files"] {
            for f in line[key].as_array().into_iter().flatten() {
                if let Some(p) = s(f, "path") {
                    out.push((p, s(f, "hash")));
                }
            }
        }
        // ADR 0794 D7: the design tools write a file through `<name>.tmp`, which a scan can have seen
        if matches!(kind, "design_recorded" | "design_created") {
            let tmp: Vec<String> = out
                .iter()
                .filter_map(|(p, _)| Path::new(p).with_extension("tmp").to_str().map(String::from))
                .collect();
            out.extend(tmp.into_iter().map(|p| (p, Some(ABSENT.to_string()))));
        }
        out
    }

    fn run_case(&mut self, id: &str) -> Option<String> {
        let root = &self.root;
        self.cases
            .entry(id.to_string())
            .or_insert_with(|| {
                rcfd_project::atomic::read_json::<Value>(&root.join("runs").join(id).join("run.json"))
                    .ok()
                    .and_then(|v| s(&v, "case"))
            })
            .clone()
    }

    fn run_entries(&mut self, id: &str, out: &mut Vec<Change>) {
        let path = self.root.join("runs").join(id).join("events.jsonl");
        let mut pos = self.events.get(id).copied().unwrap_or(0);
        let lines = read_lines(&path, &mut pos, &mut self.run_skipped);
        self.events.insert(id.to_string(), pos);
        for v in lines {
            let Ok(ev) = serde_json::from_value::<RunEvent>(v.clone()) else {
                self.run_skipped += 1;
                continue;
            };
            let case = self.run_case(id);
            let mut other = Map::new();
            if let Some(c) = &case {
                other.insert("case".into(), json!(c));
            }
            let at = case.map(|c| format!(" ({c})")).unwrap_or_default();
            let (kind, text, reason) = match ev.kind {
                EventKind::State { from, to, reason } => {
                    other.insert("from".into(), json!(from.map(state_name)));
                    other.insert("to".into(), json!(state_name(to)));
                    let from = from.map_or("new".to_string(), state_name);
                    (
                        "run_state",
                        format!("run {id}{at}: {from} -> {}", state_name(to)),
                        reason,
                    )
                }
                EventKind::Warning { message } => {
                    other.insert("message".into(), json!(message));
                    ("run_warning", format!("run {id}{at}: warning: {message}"), None)
                }
                EventKind::Stop { reason } => ("run_stop", format!("run {id}{at}: stopped: {reason}"), Some(reason)),
                EventKind::Other { .. } => continue,
            };
            let text = match &reason {
                Some(r) if kind == "run_state" => format!("{text} ({r})"),
                _ => text,
            };
            out.push(Change {
                n: 0,
                source: RUN.into(),
                kind: kind.into(),
                t: Some(ev.t),
                seq: None,
                path: None,
                run: Some(id.to_string()),
                who: None,
                actor: None,
                reason,
                changes: None,
                other,
                text,
            });
        }
    }

    /// One pass over the project (see the module text): the paths the watcher found changed and the new entries.
    pub fn poll(&mut self) -> Result<Polled, ProjectError> {
        let before = self.watcher.token();
        let token = self.watcher.poll()?;
        let paths = if token != before {
            self.watcher.changes_since(before)
        } else {
            Vec::new()
        };
        let now = Instant::now();
        let mut out = Vec::new();
        // the journal, read after the watcher's scan: a write the scan saw has its line here unless the line is late
        for line in self.journal.read() {
            for (p, h) in Self::claims_of(&line) {
                self.claim(&p, h, now);
            }
            // ADR 0736: a run back from the trash brings its old events, which are not new
            if line["kind"] == "restored" && line["item"] == "run" {
                if let Some(id) = s(&line, "run") {
                    let len =
                        std::fs::metadata(self.root.join("runs").join(&id).join("events.jsonl")).map_or(0, |m| m.len());
                    self.events.insert(id, len);
                }
            }
            out.push(journal_entry(&line));
        }
        let stores = paths.iter().filter_map(|p| run_of(p, "fields/store.rts"));
        self.grown.extend(stores.map(String::from));
        // the runs' events
        let runs: Vec<String> = paths
            .iter()
            .filter_map(|p| run_of(p, "events.jsonl"))
            .map(String::from)
            .collect();
        for id in runs {
            self.run_entries(&id, &mut out);
        }
        // the other changed paths: explained by a journal entry, or external once they have waited
        for p in paths.iter().filter(|p| !p.starts_with("runs/")) {
            self.pending.entry(p.clone()).or_insert(now);
        }
        self.claims.retain(|_, cs| {
            cs.retain(|c| now.duration_since(c.at) < CLAIM_KEEP);
            !cs.is_empty()
        });
        let sys_now = SystemTime::now();
        let pending: Vec<(String, Instant)> = self.pending.iter().map(|(p, t)| (p.clone(), *t)).collect();
        for (p, first) in pending {
            let file = self.root.join(&p);
            let meta = std::fs::metadata(&file).ok().filter(|m| m.is_file());
            if let Some(cs) = self.claims.get_mut(&p) {
                // a removed file is explained by a claim of its absence (ADR 0736)
                let hash = match &meta {
                    Some(_) => std::fs::read(&file).ok().map(|b| hash_bytes(&b)),
                    None if !file.exists() => Some(ABSENT.to_string()),
                    None => None,
                };
                if let Some(i) = cs.iter().position(|c| Some(&c.hash) == hash.as_ref()) {
                    cs.remove(i);
                    self.pending.remove(&p);
                    continue;
                }
            }
            let age = match meta.as_ref().and_then(|m| m.modified().ok()) {
                Some(m) => sys_now.duration_since(m).unwrap_or(Duration::ZERO),
                None => now.duration_since(first),
            };
            if age < EXTERNAL_WAIT {
                continue;
            }
            self.pending.remove(&p);
            let what = if meta.is_some() { "changed" } else { "removed" };
            out.push(Change {
                n: 0,
                source: EXTERNAL.into(),
                kind: EXTERNAL.into(),
                t: None,
                seq: None,
                path: Some(p.clone()),
                run: None,
                who: None,
                actor: None,
                reason: None,
                changes: None,
                other: Map::new(),
                text: format!("{p} {what} outside the workspace"),
            });
        }
        for c in &mut out {
            c.n = self.next;
            self.next += 1;
            self.kept.push_back(c.clone());
        }
        while self.kept.len() > KEEP {
            self.kept.pop_front();
        }
        Ok(Polled { paths, changes: out })
    }
}
