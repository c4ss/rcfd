//! Which run a study's evaluation or a map's point came from (F-1479, ADR 1610): [`FILE`] has one line for each, written when
//! it is evaluated, and [`Workspace::say_runs`] puts the runs behind the values of a design tool's answer, and what became of
//! them (`value_state`), into the answer.
//!
//! The link stands beside the study's files and not in them, because those are compared line by line with what the study alone
//! gives. A line counts only for the very values that it was written with. So an evaluation of before, one given by the
//! caller, one changed by hand and one whose line is lost have no run, and nothing is known about them. Writing a line is best
//! effort, as the journal is.

use crate::design::in_project;
use crate::value_state::{KEYS, LIMIT, WHOLE};
use crate::{text_len, Workspace};
use rcfd_api::design::ledger::{Entry, Fidelity, Ledger, Quantity};
use rcfd_api::design::opmap::{MapPoint, PointResult};
use rcfd_api::design::store::CondResult;
use rcfd_api::design::study::StudyDef;
use rcfd_api::service::Service;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Project-relative path of the links.
pub const FILE: &str = ".rcfd/evaluation_runs.jsonl";
/// The member of an answer: one row for each evaluation at a condition whose values it has.
const ROWS: &str = "value_runs";
/// The design methods that only read and whose answers carry values of runs (D3).
pub(crate) const READ: [&str; 5] = [
    "design.get_metrics",
    "design.compare",
    "design.list_study",
    "design.ledger_query",
    "design.ledger_rerun_check",
];

fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

fn numbers<'a>(of: impl Iterator<Item = (&'a String, f64)>) -> Value {
    Value::Object(of.map(|(k, v)| (k.clone(), num(v))).collect())
}

/// What an evaluation found, as one text.
fn found(status: &Value, iterations: &Value, metrics: &Value) -> String {
    hash_bytes(json!([status, iterations, metrics]).to_string().as_bytes())
}

/// Writes the links of one study, or of one map, in the folder `of`.
pub(crate) struct Links {
    file: PathBuf,
    /// Project-relative; `None` outside the project, where nothing is written.
    of: Option<String>,
    signature: String,
}

impl Links {
    pub(crate) fn new(root: &Path, of: Option<String>, signature: &str) -> Links {
        Links {
            file: root.join(FILE),
            of,
            signature: signature.to_string(),
        }
    }

    fn write(&self, more: Value) {
        let Some(of) = &self.of else { return };
        let mut line = more;
        line["of"] = json!(of);
        let text = format!("{line}\n");
        // one write of a whole line, so that two servers do not mix theirs
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .and_then(|mut f| f.write_all(text.as_bytes()));
    }

    /// The result `r` of candidate `x` came from `run`.
    pub(crate) fn evaluation(&self, def: &StudyDef, x: &[f64], r: &CondResult, run: Option<String>) {
        let params = numbers(def.params.iter().map(|p| &p.name).zip(x.iter().copied()));
        let r = r.to_json();
        self.write(
            json!({"signature": self.signature, "params": params, "condition": r["label"],
            "found": found(&r["status"], &r["iterations"], &r["metrics"]), "run": run}),
        );
    }

    /// The result `r` of a map's point came from `run`.
    pub(crate) fn point(&self, p: &MapPoint, r: &PointResult<String>, run: Option<String>) {
        let set: Map<String, Value> = p.set.iter().cloned().collect();
        let metrics = numbers(r.metrics.iter().map(|(k, v)| (k, *v)));
        self.write(json!({"signature": "", "params": set, "condition": null,
            "found": found(&json!(r.status.name()), &json!(r.iterations), &metrics), "run": run}));
    }

    /// A map begins in the folder: its earlier points are gone.
    pub(crate) fn map_begins(&self) {
        self.write(json!({"begins": true}));
    }
}

/// Where an evaluation is looked for.
enum Place<'a> {
    /// The folder of its study or map.
    Folder(&'a str),
    /// The signature of its study (a ledger entry has no folder).
    Signature(&'a str),
}

fn key(place: &Place<'_>, params: &Value, condition: &Value, found: &Value) -> String {
    let place = match place {
        Place::Folder(f) => json!(["folder", f]),
        Place::Signature(s) => json!(["signature", s]),
    };
    json!([place, params, condition, found]).to_string()
}

/// The links as they stand: the newest line of each evaluation.
fn links(root: &Path) -> HashMap<String, Option<String>> {
    let text = std::fs::read(root.join(FILE)).unwrap_or_default();
    let mut all = HashMap::new();
    // by folder, the keys of its lines
    let mut of: HashMap<String, Vec<String>> = HashMap::new();
    for line in String::from_utf8_lossy(&text).lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let folder = v["of"].as_str().unwrap_or_default();
        if v["begins"] == true {
            for k in of.remove(folder).unwrap_or_default() {
                all.remove(&k);
            }
            continue;
        }
        let signature = v["signature"].as_str().unwrap_or_default();
        for place in [Place::Folder(folder), Place::Signature(signature)] {
            let k = key(&place, &v["params"], &v["condition"], &v["found"]);
            all.insert(k.clone(), v["run"].as_str().map(String::from));
            of.entry(folder.to_string()).or_default().push(k);
        }
    }
    all
}

/// One evaluation of an answer: the start of its row and its [`key`].
type Evaluated = (Value, String);

/// The evaluations of a study's record `r`.
fn of_record(folder: &str, r: &Value, out: &mut Vec<Evaluated>) {
    for c in r["conditions"].as_array().into_iter().flatten() {
        let found = json!(found(&c["status"], &c["iterations"], &c["metrics"]));
        out.push((
            json!({"index": r["index"], "condition": c["label"]}),
            key(&Place::Folder(folder), &r["params"], &c["label"], &found),
        ));
    }
}

fn of_point(folder: &str, p: &Value) -> Evaluated {
    let found = json!(found(&p["status"], &p["iterations"], &p["metrics"]));
    let key = key(&Place::Folder(folder), &p["set"], &Value::Null, &found);
    (json!({"point": p["point"]}), key)
}

fn of_entry(i: usize, e: &Entry) -> Evaluated {
    let values = |q: &[Quantity]| numbers(q.iter().map(|q| (&q.name, q.value)));
    let p = &e.provenance;
    let found = json!(found(&p["status"], &p["iterations"], &values(&e.metrics)));
    let place = Place::Signature(&e.evaluator_version);
    (
        json!({"index": i, "condition": p["condition"]}),
        key(&place, &values(&e.params), &p["condition"], &found),
    )
}

impl Workspace {
    /// The evaluations whose values are in the answer `v` of `method`.
    fn evaluated(&self, svc: &Service, method: &str, args: &Value, v: &Value) -> Vec<Evaluated> {
        let folder = |key: &str| {
            let dir = svc.sandbox_path(args[key].as_str()?).ok()?;
            in_project(self.root(), &dir)
        };
        let mut out = Vec::new();
        match method {
            "design.run_map" => {
                let dir = v["json"].as_str().and_then(|f| Path::new(f).parent());
                let of = dir.and_then(|d| in_project(self.root(), d)).unwrap_or_default();
                out.extend(v["points"].as_array().into_iter().flatten().map(|p| of_point(&of, p)));
            }
            "design.get_metrics" if args["map_dir"].is_string() => {
                let of = folder("map_dir").unwrap_or_default();
                out.extend(v["points"].as_array().into_iter().flatten().map(|p| of_point(&of, p)));
            }
            "design.run_study" | "design.list_study" => {
                of_record(&folder("dir").unwrap_or_default(), &v["best"], &mut out);
            }
            "design.evaluate" | "design.get_metrics" => of_record(&folder("dir").unwrap_or_default(), v, &mut out),
            "design.compare" => {
                let of = folder("dir").unwrap_or_default();
                for r in v["records"].as_array().into_iter().flatten() {
                    of_record(&of, r, &mut out);
                }
            }
            "design.ledger_query" | "design.ledger_rerun_check" => {
                let lists = [&v["entries"], &v["best"]["trace"]].into_iter();
                let rows = lists.flat_map(|l| l.as_array().into_iter().flatten());
                let shown: BTreeSet<usize> = rows
                    .chain([&v["best"], v])
                    .filter_map(|r| Some(r["index"].as_u64()? as usize))
                    .collect();
                let file = args["ledger"].as_str().and_then(|f| svc.sandbox_path(f).ok());
                let read = file.and_then(|f| Ledger::new(&f).read().ok());
                let entries = read.map(|c| c.entries).unwrap_or_default();
                let of_a_run = |i: &usize| entries.get(*i).is_some_and(|e| e.fidelity == Fidelity::Cfd);
                out.extend(shown.into_iter().filter(of_a_run).map(|i| of_entry(i, &entries[i])));
            }
            _ => {}
        }
        out
    }

    /// D2: the runs behind the values of the answer `v` of `method` and what became of each; every other member stays as it is.
    pub(crate) fn say_runs(&self, svc: &Service, method: &str, args: &Value, v: &mut Value) {
        let evaluated = self.evaluated(svc, method, args, v);
        if evaluated.is_empty() {
            return;
        }
        let links = links(self.root());
        let mut states: BTreeMap<String, Value> = BTreeMap::new();
        let mut rows = Vec::with_capacity(evaluated.len());
        for (mut row, key) in evaluated {
            let run = links.get(&key).cloned().flatten();
            row["state"] = match &run {
                None => json!("not_known"),
                Some(id) => states
                    .entry(id.clone())
                    .or_insert_with(|| self.state_alone(id)["state"].clone())
                    .clone(),
            };
            row["run"] = json!(run);
            rows.push(row);
        }
        v[ROWS] = json!(rows);
        if states.is_empty() || states.len() > WHOLE {
            return;
        }
        let records = states.keys().map(|id| (id.clone(), self.value_state(id, &[])));
        v[KEYS] = Value::Object(records.collect());
        if text_len(v) > LIMIT {
            v.as_object_mut().map(|o| o.remove(KEYS));
        }
    }
}
