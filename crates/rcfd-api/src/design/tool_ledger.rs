//! The argument `design_ledger` of `design.run_study`, `design.evaluate` and `design.record` (F-1302, ADR 1376): the study's
//! evaluations also go to a design ledger, by the sink of [`super::study_ledger`].
//!
//! `{file, param_units, metric_units, recorded: {evaluator, evaluator_version, fidelity}}`. [`ToolLedger::check`] refuses
//! what does not fit before anything is evaluated or written; [`ToolLedger::attach`] appends what the ledger lacks and
//! attaches the sink. Records that rcfd evaluated are entries of [`EVALUATOR`], those given to `design.record` of the
//! evaluator that the caller names.

use super::ledger::{Contents, Fidelity, Ledger};
use super::store::{Record, Store};
use super::study::{Study, StudyDef};
use super::study_ledger::{pair_of, reconcile_where, LedgerSink};
use super::tools::{bad, object_at, same_folder};
use crate::service::{code, Rpc, RpcError, Service};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// Evaluator id of the records that rcfd evaluated; the version is the study's signature.
pub const EVALUATOR: &str = "rcfd.case";

/// `source` of a record given to `design.record`.
const RECORDED: &str = "recorded";

/// Who evaluated a record.
#[derive(Debug, Clone)]
struct Identity {
    evaluator: String,
    version: String,
    fidelity: Fidelity,
}

/// The argument, read.
#[derive(Debug)]
pub(super) struct ToolLedger {
    ledger: Ledger,
    param_units: BTreeMap<String, String>,
    metric_units: BTreeMap<String, String>,
    /// Of the records that rcfd evaluated.
    own: Identity,
    /// Of the records given to `design.record`, when the caller names it.
    recorded: Option<Identity>,
}

fn text(o: &Map<String, Value>, key: &str, at: &str) -> Rpc<String> {
    match o.get(key).and_then(Value::as_str) {
        Some(s) if !s.is_empty() => Ok(s.to_string()),
        _ => Err(bad(format!("{at}.{key}: expected a text that is not empty"))),
    }
}

fn units(o: &Map<String, Value>, key: &str) -> Rpc<BTreeMap<String, String>> {
    let at = format!("design_ledger.{key}");
    let u = o
        .get(key)
        .and_then(Value::as_object)
        .ok_or_else(|| bad(format!("{at}: expected an object {{name: unit}}")))?;
    u.keys().map(|k| Ok((k.clone(), text(u, k, &at)?))).collect()
}

fn unit_there(units: &BTreeMap<String, String>, key: &str, what: &str, name: &str) -> Rpc<()> {
    if units.contains_key(name) {
        return Ok(());
    }
    Err(bad(format!(
        "design_ledger.{key}: no unit for the {what} '{name}' (use \"1\" for dimensionless)"
    )))
}

fn is_recorded(r: &Record) -> bool {
    r.source == RECORDED
}

impl ToolLedger {
    /// The argument `design_ledger` of `p` for a study with `signature`; `None` without it.
    pub(super) fn parse(svc: &Service, p: &Value, signature: &str) -> Rpc<Option<ToolLedger>> {
        let arg = match p.get("design_ledger") {
            None | Some(Value::Null) => return Ok(None),
            arg => arg,
        };
        let o = object_at(
            arg,
            "design_ledger",
            &["file", "param_units", "metric_units", "recorded"],
        )?;
        let recorded = match o.get("recorded") {
            None | Some(Value::Null) => None,
            r => {
                let at = "design_ledger.recorded";
                let r = object_at(r, at, &["evaluator", "evaluator_version", "fidelity"])?;
                let evaluator = text(r, "evaluator", at)?;
                if evaluator == EVALUATOR {
                    return Err(bad(format!(
                        "{at}.evaluator: '{EVALUATOR}' is the evaluator of the records that rcfd evaluated; name the other one"
                    )));
                }
                let fidelity = text(r, "fidelity", at)?;
                Some(Identity {
                    evaluator,
                    version: text(r, "evaluator_version", at)?,
                    fidelity: Fidelity::parse(&fidelity).ok_or_else(|| {
                        bad(format!(
                            "{at}.fidelity: '{fidelity}' is not analytic, reduced_order or cfd"
                        ))
                    })?,
                })
            }
        };
        Ok(Some(ToolLedger {
            ledger: Ledger::new(&svc.sandbox_path(&text(o, "file", "design_ledger")?)?),
            param_units: units(o, "param_units")?,
            metric_units: units(o, "metric_units")?,
            own: Identity {
                evaluator: EVALUATOR.into(),
                version: signature.into(),
                fidelity: Fidelity::Cfd,
            },
            recorded,
        }))
    }

    /// Refuse, before anything is evaluated or written, what would leave the ledger wrong (ADR 1376 D2, D3, D5): `store` is
    /// the study's in the folder `dir`, `reports` the metrics that the call will add, `recording` whether it is
    /// `design.record`.
    pub(super) fn check(
        &self,
        def: &StudyDef,
        dir: &Path,
        store: &Store,
        reports: &[String],
        recording: bool,
    ) -> Rpc<()> {
        for p in &def.params {
            unit_there(&self.param_units, "param_units", "parameter", &p.name)?;
        }
        let metric = |what: &str, name: &str| unit_there(&self.metric_units, "metric_units", what, name);
        for o in &def.objectives {
            metric("objective", &o.metric)?;
        }
        for c in &def.constraints {
            metric("constraint", &c.metric)?;
        }
        for r in reports {
            metric("recorded metric", r)?;
        }
        for name in store
            .records()
            .iter()
            .flat_map(|r| &r.conditions)
            .flat_map(|c| c.metrics.keys())
        {
            metric("metric of the study's store", name)?;
        }
        let file = self.ledger.path();
        let own_file = ["evaluations.jsonl", "study.json"].iter().any(|n| {
            file.file_name()
                .is_some_and(|f| f.to_string_lossy().eq_ignore_ascii_case(n))
        });
        if own_file && same_folder(file, &dir.join("study.json")) {
            return Err(bad(format!(
                "design_ledger.file: {} is a file of the study itself",
                file.display()
            )));
        }
        let c = self
            .ledger
            .read()
            .map_err(|e| bad(format!("design_ledger.file: {e}")))?;
        // the one line of a ledger whose first write was cut off is no foreign file
        if c.entries.is_empty() && !c.skipped.is_empty() {
            let torn = c.skipped.len() == 1 && std::fs::read(file).is_ok_and(|b| b.last() != Some(&b'\n'));
            if !torn {
                return Err(bad(format!(
                    "design_ledger.file: {} has no ledger entry; it is another file",
                    file.display()
                )));
            }
        }
        self.check_entries(def, store, &c)?;
        let logged: Vec<(String, String)> = c.entries.iter().filter_map(|e| pair_of(e, &def.name)).collect();
        let lacks = |r: &Record| {
            r.conditions
                .iter()
                .any(|c| !logged.iter().any(|(k, l)| *k == r.key && *l == c.label))
        };
        if self.recorded.is_none() {
            if recording {
                return Err(bad(
                    "design_ledger.recorded: say what computed the recorded metrics: {evaluator, evaluator_version, fidelity}",
                ));
            }
            if let Some(r) = store.records().iter().find(|r| is_recorded(r) && lacks(r)) {
                return Err(bad(format!(
                    "design_ledger.recorded: record {} was given to design_record and is not in the ledger; say what computed it: \
                     {{evaluator, evaluator_version, fidelity}}",
                    r.index
                )));
            }
        }
        Ok(())
    }

    /// The entries that the ledger has under this study's name belong to this study (D5).
    fn check_entries(&self, def: &StudyDef, store: &Store, c: &Contents) -> Rpc<()> {
        for (i, e) in c.entries.iter().enumerate() {
            let Some((key, label)) = pair_of(e, &def.name) else {
                continue;
            };
            let other = |why: &str| {
                Err(bad(format!(
                    "design_ledger.file: entry {i} of {} is of another study named '{}' ({why}); give another file",
                    self.ledger.path().display(),
                    def.name
                )))
            };
            if e.evaluator == EVALUATOR && e.evaluator_version != self.own.version {
                return other("another definition or base case");
            }
            let here = store
                .get(&key)
                .and_then(|r| r.conditions.iter().find(|c| c.label == label));
            if let Some(c) = here {
                let same = c.metrics.len() == e.metrics.len()
                    && e.metrics.iter().all(|q| c.metrics.get(&q.name) == Some(&q.value));
                if !same {
                    return other("its metrics are not those of the study's store");
                }
            }
        }
        Ok(())
    }

    fn sink(&self, id: &Identity) -> LedgerSink<'_> {
        LedgerSink {
            ledger: &self.ledger,
            evaluator: id.evaluator.clone(),
            evaluator_version: id.version.clone(),
            fidelity: id.fidelity,
            param_units: self.param_units.clone(),
            metric_units: self.metric_units.clone(),
        }
    }

    /// Append the entries that the ledger lacks, and attach the sink for what the call adds (D4). Returns how many were
    /// appended.
    pub(super) fn attach<'a>(&'a self, study: &mut Study<'a>, recording: bool) -> Rpc<usize> {
        let failed = |e: String| RpcError::new(code::INTERNAL, e);
        let (mine, other) = match (&self.recorded, recording) {
            (Some(r), true) => (r, Some(&self.own)),
            (r, _) => (&self.own, r.as_ref()),
        };
        let mut n = 0;
        if let Some(id) = other {
            let keep = |r: &Record| is_recorded(r) != recording;
            n += reconcile_where(&study.def, &self.sink(id), &study.store, &keep).map_err(failed)?;
        }
        Ok(n + study.set_ledger_sink(self.sink(mine)).map_err(failed)?)
    }

    /// The key `design_ledger` of the reply (D6).
    pub(super) fn reply(&self, appended: usize) -> Value {
        json!({"file": self.ledger.path().display().to_string(), "entries_appended": appended})
    }
}
