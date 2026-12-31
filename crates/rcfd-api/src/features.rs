//! The feature registry (F-1108, ADR 0947; ADR 0942 A5).
//!
//! The registry is data (`rules/feature_registry.json`, format `rcfd-feature-registry` version 1), in the form of the setup
//! rules of F-240 (`rules/setup_rules.json`). It lists every feature of the flow and the solid case: its switch (an existing
//! key, and the value or absence that means off, equal to the schema default), the keys that name the regions it attaches
//! to and the region kinds they take, its requirements and conflicts as F-240 conditions with the existing check that
//! enforces each, and its validation status with roadmap ids. It also lists the tables that are not features.
//!
//! The registry refuses nothing: the code's checks stay the authority. This module parses it strictly and offers pure checks
//! of it against the schemas ([`FeatureRegistry::schema_problems`], [`FeatureRegistry::coverage_problems`],
//! [`FeatureRegistry::reference_problems`]) and an evaluation of the requirements and conflicts by the F-240 engine
//! ([`FeatureRegistry::violations`]). Nothing in a case or a run reads it.

use crate::rules::RuleSet;
use rcfd_core::settings::{Kind, Schema};
use serde_json::{json, Value};
use std::path::Path;

/// The built-in registry.
pub const BUILTIN_REGISTRY: &str = include_str!("../rules/feature_registry.json");

/// The case kinds of a feature.
pub const CASE_KINDS: &[&str] = &["flow", "solid", "setup"];

/// The region kinds an attachment may take.
pub const REGION_KINDS: &[&str] = &[
    "cell_zone",
    "patch",
    "face_zone",
    "node_set",
    "element_set",
    "surface_set",
];

/// The top-level keys of the registry file (`conditions_f1110`: group 2, ADR 0963 D3).
const TOP_LEVEL_KEYS: &[&str] = &[
    "format",
    "version",
    "comment",
    "features",
    "not_features",
    "conditions",
    "conditions_f1110",
    "conditions_f1112",
    "conditions_f1113",
    "conditions_f1111",
    "conditions_f1111_overset",
    "conditions_f1140",
    "conditions_f1257",
    "conditions_f1289",
    "conditions_f1293",
    "conditions_f1049",
    "widened_f1413",
    "conditions_f1413",
    "narrowed_f1504",
    "conditions_f1504",
    "narrowed_f1503",
    "conditions_f1509",
    "narrowed_f1585",
];

/// The validation statuses (the roadmap's).
pub const STATUSES: &[&str] = &["done", "partial", "todo"];

/// What means off.
#[derive(Debug, Clone, PartialEq)]
pub enum Off {
    /// The (optional) table is not in the case.
    Absent,
    /// The named collection or list has no entry.
    Empty,
    /// The key holds this value.
    Value(Value),
}

/// The key that turns a feature on.
#[derive(Debug, Clone, PartialEq)]
pub struct Switch {
    /// Dotted path of the key or table.
    pub path: String,
    /// What means off.
    pub off: Off,
    /// The value that turns it on, for an enumeration whose other values are other features.
    pub on: Option<Value>,
    /// For a collection: the key of an entry and the value it must hold.
    pub variant: Option<(String, Value)>,
}

/// A key that names the region a feature attaches to (`{name}`: the entry's name is the region).
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    /// Dotted path of the key.
    pub path: String,
    /// The region kinds it takes.
    pub kinds: Vec<String>,
}

/// A requirement or a conflict: an F-240 condition and the existing check that enforces it.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    /// The id of a condition of the top-level `conditions` list (ADR 0956 D3); none for one written inside a feature.
    pub id: Option<String>,
    /// The condition (F-240 grammar).
    pub when: Value,
    /// A rule id of `setup_rules.json` or `<file under crates/rcfd-api/src>::<fn>`.
    pub enforced_by: String,
}

/// One feature.
#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    /// Unique name.
    pub name: String,
    /// `flow`, `solid` or `setup`.
    pub case: String,
    /// The roadmap item that completes its rules, if any.
    pub group: Option<String>,
    /// Its switch.
    pub switch: Switch,
    /// Its attachments (none when empty).
    pub attachments: Vec<Attachment>,
    /// The tables that hold its settings.
    pub settings: Vec<String>,
    /// The functions that check its settings today.
    pub checked_by: Vec<String>,
    /// Conditions that must hold while it is on.
    pub requires: Vec<Condition>,
    /// Conditions that must not hold while it is on.
    pub conflicts: Vec<Condition>,
    /// Roadmap status when written.
    pub status: String,
    /// Roadmap items of its validation.
    pub items: Vec<String>,
}

/// A table that is not a feature.
#[derive(Debug, Clone, PartialEq)]
pub struct NotFeature {
    /// Dotted path of the table.
    pub path: String,
    /// `flow` or `solid`.
    pub case: String,
    /// Why it is not a feature.
    pub reason: String,
}

/// A requirement that does not hold, or a conflict that holds, for a feature that is on.
#[derive(Debug, Clone, PartialEq)]
pub struct Violation {
    /// The feature.
    pub feature: String,
    /// `requires` or `conflicts`.
    pub kind: &'static str,
    /// The check that enforces it.
    pub enforced_by: String,
}

/// The parsed registry.
#[derive(Debug, Clone)]
pub struct FeatureRegistry {
    /// The features, in file order.
    pub features: Vec<Feature>,
    /// The tables that are not features.
    pub not_features: Vec<NotFeature>,
}

fn check_keys(v: &Value, allowed: &[&str], required: &[&str], what: &str) -> Result<(), String> {
    let Some(o) = v.as_object() else {
        return Err(format!("{what}: expected an object"));
    };
    for k in o.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{what}: unknown key '{k}'"));
        }
    }
    for k in required {
        if !o.contains_key(*k) {
            return Err(format!("{what}: needs '{k}'"));
        }
    }
    Ok(())
}

fn string(v: &Value, key: &str, what: &str) -> Result<String, String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(String::from)
        .ok_or(format!("{what}: needs a string '{key}'"))
}

fn strings(v: &Value, key: &str, what: &str) -> Result<Vec<String>, String> {
    let l = v
        .get(key)
        .and_then(Value::as_array)
        .ok_or(format!("{what}: '{key}' must be a list"))?;
    l.iter()
        .map(|x| {
            x.as_str()
                .map(String::from)
                .ok_or(format!("{what}: '{key}' must hold strings"))
        })
        .collect()
}

/// A rule set holding one rule whose condition is `when` (the F-240 parser checks the grammar).
fn one_rule(when: &Value) -> Result<RuleSet, String> {
    let doc = json!({
        "format": "rcfd-setup-rules", "version": 1,
        "rules": [{"id": "FR", "name": "registry condition", "severity": "info", "category": "setup",
                   "when": when, "path": "registry", "message": "registry condition"}]
    });
    RuleSet::parse(&doc.to_string())
}

fn conditions(v: &Value, key: &str, what: &str) -> Result<Vec<Condition>, String> {
    let l = v
        .get(key)
        .and_then(Value::as_array)
        .ok_or(format!("{what}: '{key}' must be a list"))?;
    let mut out = Vec::new();
    for (i, c) in l.iter().enumerate() {
        let at = format!("{what}.{key}[{i}]");
        check_keys(c, &["when", "enforced_by"], &["when", "enforced_by"], &at)?;
        let enforced_by = string(c, "enforced_by", &at)?;
        if enforced_by.is_empty() {
            return Err(format!("{at}: 'enforced_by' is empty"));
        }
        one_rule(&c["when"]).map_err(|e| format!("{at}.when: {e}"))?;
        out.push(Condition {
            id: None,
            when: c["when"].clone(),
            enforced_by,
        });
    }
    Ok(out)
}

/// Append the entries of the optional top-level list `conditions` (ADR 0956 D3), each `{"id", "feature", "kind", "when",
/// "enforced_by"}`, to the named feature's requirements or conflicts.
fn merge_conditions(doc: &Value, features: &mut [Feature]) -> Result<(), String> {
    let Some(v) = doc.get("conditions") else {
        return Ok(());
    };
    let list = v.as_array().ok_or("registry file: 'conditions' must be a list")?;
    let mut seen = std::collections::BTreeSet::new();
    for (i, c) in list.iter().enumerate() {
        let mut at = format!("conditions[{i}]");
        if let Some(id) = c.get("id").and_then(Value::as_str) {
            at = format!("conditions[{i}] ({id})");
        }
        let keys = ["id", "feature", "kind", "when", "enforced_by"];
        check_keys(c, &keys, &keys, &at)?;
        let id = string(c, "id", &at)?;
        if id.is_empty()
            || !id
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        {
            return Err(format!("{at}: an id is [a-z0-9_]+"));
        }
        if !seen.insert(id.clone()) {
            return Err(format!("{at}: duplicate id {id}"));
        }
        let name = string(c, "feature", &at)?;
        let kind = string(c, "kind", &at)?;
        let enforced_by = string(c, "enforced_by", &at)?;
        if enforced_by.is_empty() {
            return Err(format!("{at}: 'enforced_by' is empty"));
        }
        one_rule(&c["when"]).map_err(|e| format!("{at}.when: {e}"))?;
        let f = features
            .iter_mut()
            .find(|f| f.name == name)
            .ok_or(format!("{at}: no feature named '{name}'"))?;
        let cond = Condition {
            id: Some(id),
            when: c["when"].clone(),
            enforced_by,
        };
        match kind.as_str() {
            "requires" => f.requires.push(cond),
            "conflicts" => f.conflicts.push(cond),
            _ => return Err(format!("{at}: unknown kind '{kind}' (requires or conflicts)")),
        }
    }
    Ok(())
}

fn parse_switch(v: &Value, what: &str) -> Result<Switch, String> {
    let at = format!("{what}.switch");
    check_keys(v, &["path", "off", "on", "variant"], &["path", "off"], &at)?;
    let path = string(v, "path", &at)?;
    let off = match &v["off"] {
        Value::String(s) if s == "absent" => Off::Absent,
        Value::String(s) if s == "empty" => Off::Empty,
        Value::Null | Value::Array(_) | Value::Object(_) => {
            return Err(format!("{at}: 'off' must be \"absent\", \"empty\" or a value"))
        }
        x => Off::Value(x.clone()),
    };
    let variant = match v.get("variant") {
        None => None,
        Some(x) => {
            check_keys(x, &["key", "value"], &["key", "value"], &format!("{at}.variant"))?;
            if off != Off::Empty {
                return Err(format!(
                    "{at}: a variant belongs to a collection that is off when empty"
                ));
            }
            Some((string(x, "key", &format!("{at}.variant"))?, x["value"].clone()))
        }
    };
    let on = v.get("on").cloned();
    if on.is_some() && !matches!(off, Off::Value(_)) {
        return Err(format!("{at}: 'on' belongs to a switch that is off at a value"));
    }
    Ok(Switch { path, off, on, variant })
}

impl FeatureRegistry {
    /// Parse and strictly validate a registry text. Unknown keys, a duplicate name, an unknown case or region kind, an off
    /// form outside the three, a requirement without `enforced_by` and a condition the F-240 grammar refuses are errors.
    pub fn parse(text: &str) -> Result<FeatureRegistry, String> {
        let doc: Value = serde_json::from_str(text).map_err(|e| format!("registry file: {e}"))?;
        check_keys(
            &doc,
            TOP_LEVEL_KEYS,
            &["format", "version", "features", "not_features"],
            "registry file",
        )?;
        if doc["format"] != "rcfd-feature-registry" {
            return Err("registry file: format must be \"rcfd-feature-registry\"".into());
        }
        if doc["version"] != 1 {
            return Err("registry file: unsupported version (expected 1)".into());
        }
        let list = doc["features"]
            .as_array()
            .ok_or("registry file: 'features' must be a list")?;
        let mut features = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (i, f) in list.iter().enumerate() {
            let mut what = format!("features[{i}]");
            if let Some(n) = f.get("name").and_then(Value::as_str) {
                what = format!("features[{i}] ({n})");
            }
            check_keys(
                f,
                &[
                    "name",
                    "case",
                    "group",
                    "switch",
                    "attachments",
                    "settings",
                    "checked_by",
                    "requires",
                    "conflicts",
                    "validation",
                ],
                &[
                    "name",
                    "case",
                    "switch",
                    "attachments",
                    "settings",
                    "checked_by",
                    "requires",
                    "conflicts",
                    "validation",
                ],
                &what,
            )?;
            let name = string(f, "name", &what)?;
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                return Err(format!("{what}: a name is [a-z0-9_]+"));
            }
            if !seen.insert(name.clone()) {
                return Err(format!("{what}: duplicate name {name}"));
            }
            let case = string(f, "case", &what)?;
            if !CASE_KINDS.contains(&case.as_str()) {
                return Err(format!("{what}: unknown case kind '{case}'"));
            }
            let group = match f.get("group") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.clone()),
                Some(_) => return Err(format!("{what}: 'group' must be a string or null")),
            };
            let switch = parse_switch(&f["switch"], &what)?;
            let al = f["attachments"]
                .as_array()
                .ok_or(format!("{what}: 'attachments' must be a list"))?;
            let mut attachments = Vec::new();
            for (k, a) in al.iter().enumerate() {
                let at = format!("{what}.attachments[{k}]");
                check_keys(a, &["path", "kinds"], &["path", "kinds"], &at)?;
                let kinds = strings(a, "kinds", &at)?;
                if kinds.is_empty() {
                    return Err(format!("{at}: 'kinds' is empty"));
                }
                for kd in &kinds {
                    if !REGION_KINDS.contains(&kd.as_str()) {
                        return Err(format!("{at}: unknown region kind '{kd}'"));
                    }
                }
                attachments.push(Attachment {
                    path: string(a, "path", &at)?,
                    kinds,
                });
            }
            let v = &f["validation"];
            let at = format!("{what}.validation");
            check_keys(v, &["status", "items"], &["status", "items"], &at)?;
            let status = string(v, "status", &at)?;
            if !STATUSES.contains(&status.as_str()) {
                return Err(format!("{at}: unknown status '{status}'"));
            }
            features.push(Feature {
                name,
                case,
                group,
                switch,
                attachments,
                settings: strings(f, "settings", &what)?,
                checked_by: strings(f, "checked_by", &what)?,
                requires: conditions(f, "requires", &what)?,
                conflicts: conditions(f, "conflicts", &what)?,
                status,
                items: strings(v, "items", &at)?,
            });
        }
        let list = doc["not_features"]
            .as_array()
            .ok_or("registry file: 'not_features' must be a list")?;
        let mut not_features = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (i, n) in list.iter().enumerate() {
            let what = format!("not_features[{i}]");
            check_keys(n, &["path", "case", "reason"], &["path", "case", "reason"], &what)?;
            let nf = NotFeature {
                path: string(n, "path", &what)?,
                case: string(n, "case", &what)?,
                reason: string(n, "reason", &what)?,
            };
            if !CASE_KINDS.contains(&nf.case.as_str()) {
                return Err(format!("{what}: unknown case kind '{}'", nf.case));
            }
            if !seen.insert((nf.case.clone(), nf.path.clone())) {
                return Err(format!("{what}: duplicate {} table {}", nf.case, nf.path));
            }
            not_features.push(nf);
        }
        merge_conditions(&doc, &mut features)?;
        merge_group_conditions(&doc, "conditions_f1110", "F-1110", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1112", "F-1112", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1113", "F-1113", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1111", "F-1111", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1111_overset", "F-312", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1140", "F-1110", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1257", "F-1111", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1289", "F-1111", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1293", "F-1111", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1049", "F-1111", &mut features)?;
        widen_requirements(&doc, "widened_f1413", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1413", "F-1110", &mut features)?;
        narrow_conflicts(&doc, "narrowed_f1504", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1504", "F-1111", &mut features)?;
        narrow_conflicts(&doc, "narrowed_f1503", &mut features)?;
        merge_group_conditions(&doc, "conditions_f1509", "F-1111", &mut features)?;
        narrow_conflicts(&doc, "narrowed_f1585", &mut features)?;
        Ok(FeatureRegistry { features, not_features })
    }

    /// The built-in registry (`rules/feature_registry.json`).
    pub fn builtin() -> FeatureRegistry {
        FeatureRegistry::parse(BUILTIN_REGISTRY).expect("built-in feature registry is valid")
    }

    /// The feature of this name.
    pub fn feature(&self, name: &str) -> Option<&Feature> {
        self.features.iter().find(|f| f.name == name)
    }

    /// Every path of the registry that is not in the schema of its case kind, every off value that differs from the schema
    /// default (ADR 0947 D3), every `on` or variant value that is not an allowed value, and every not-feature that does not
    /// name a table. Empty when the registry matches the schemas.
    pub fn schema_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for f in &self.features {
            let Some(roots) = roots(&f.case) else {
                out.push(format!("{}: no {} schema yet", f.name, f.case));
                continue;
            };
            let at = |p: &str| format!("{} ({}): {p}", f.name, f.case);
            let sw = &f.switch;
            match resolve(&roots, &sw.path) {
                None => out.push(format!("{}: switch path not in the schema", at(&sw.path))),
                Some((node, ext_top)) => {
                    let ok = match &sw.off {
                        Off::Absent => node.optional || ext_top,
                        Off::Empty => matches!(node.kind, Kind::Named(_) | Kind::List(_)),
                        Off::Value(v) => json_eq(v, &node.default_value()),
                    };
                    if !ok {
                        out.push(format!(
                            "{}: off value {} differs from the schema default {}",
                            at(&sw.path),
                            off_text(&sw.off),
                            if ext_top {
                                "absent".to_string()
                            } else {
                                node.default_value().to_string()
                            }
                        ));
                    }
                    if let Some(on) = &sw.on {
                        if !allowed(node, on) {
                            out.push(format!("{}: on value {on} is not an allowed value", at(&sw.path)));
                        }
                    }
                    if let Some((key, value)) = &sw.variant {
                        let p = format!("{}.{{name}}.{key}", sw.path);
                        match resolve(&roots, &p) {
                            None => out.push(format!("{}: variant path not in the schema", at(&p))),
                            Some((n, _)) if !allowed(n, value) => {
                                out.push(format!("{}: variant value {value} is not an allowed value", at(&p)))
                            }
                            _ => {}
                        }
                    }
                }
            }
            for a in &f.attachments {
                if resolve(&roots, &a.path).is_none() {
                    out.push(format!("{}: attachment path not in the schema", at(&a.path)));
                }
            }
            for s in &f.settings {
                if !is_table(&roots, s) {
                    out.push(format!("{}: settings table not in the schema", at(s)));
                }
            }
            for c in f.requires.iter().chain(&f.conflicts) {
                let mut paths = Vec::new();
                condition_paths(&c.when, None, &mut paths);
                for p in paths {
                    if p.starts_with('@') {
                        out.push(format!("{}: '@' outside a count", at(&p)));
                    } else if resolve(&roots, &p).is_none() {
                        out.push(format!("{}: condition path not in the schema", at(&p)));
                    }
                }
            }
        }
        for n in &self.not_features {
            match roots(&n.case) {
                None => out.push(format!("not-feature {}: no {} schema yet", n.path, n.case)),
                Some(r) if !is_table(&r, &n.path) => out.push(format!(
                    "not-feature {} ({}): not a table of the schema",
                    n.path, n.case
                )),
                _ => {}
            }
        }
        out
    }

    /// Every table of the flow and the solid schema (ADR 0947 D4) that is neither covered by a feature nor listed as not a
    /// feature. Empty when every table is accounted for.
    pub fn coverage_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for case in ["flow", "solid"] {
            for t in schema_tables(case) {
                if !self.covers(case, &t) {
                    out.push(format!(
                        "{case} table {t} is neither a feature nor listed as not a feature"
                    ));
                }
            }
        }
        out
    }

    fn covers(&self, case: &str, t: &str) -> bool {
        let under = |p: &str, t: &str| p == t || p.starts_with(&format!("{t}."));
        let by_feature = self.features.iter().filter(|f| f.case == case).any(|f| {
            under(&f.switch.path, t)
                || f.attachments.iter().any(|a| under(&a.path, t))
                || f.settings.iter().any(|s| under(t, s))
        });
        by_feature || self.not_features.iter().any(|n| n.case == case && under(t, &n.path))
    }

    /// Every `enforced_by` rule id that is not a rule of `setup_rules.json`, and every function reference (`enforced_by`,
    /// `checked_by`) whose file under `<repo_root>/crates/rcfd-api/src` does not exist or holds no `fn <name>(`.
    pub fn reference_problems(&self, repo_root: &Path) -> Vec<String> {
        let rules = RuleSet::builtin();
        let ids = rules.ids();
        let mut out = Vec::new();
        for f in &self.features {
            let refs = f
                .requires
                .iter()
                .chain(&f.conflicts)
                .map(|c| &c.enforced_by)
                .chain(&f.checked_by);
            for r in refs {
                if let Some((file, name)) = r.split_once("::") {
                    let p = repo_root.join("crates/rcfd-api/src").join(file);
                    match std::fs::read_to_string(&p) {
                        Ok(text) if text.contains(&format!("fn {name}(")) => {}
                        Ok(_) => out.push(format!("{}: {r}: no fn {name} in {file}", f.name)),
                        Err(e) => out.push(format!("{}: {r}: {file}: {e}", f.name)),
                    }
                } else if !ids.contains(&r.as_str()) {
                    out.push(format!("{}: {r}: not a rule of setup_rules.json", f.name));
                }
            }
        }
        out
    }

    /// Whether the feature is on in the resolved settings (`case.tree.to_json()` for a flow case).
    pub fn is_on(feature: &Feature, settings: &Value) -> bool {
        let v = walk(settings, &feature.switch.path);
        match (&feature.switch.off, v) {
            (_, None) => false,
            (Off::Absent, Some(_)) => true,
            (Off::Empty, Some(x)) => match (&feature.switch.variant, x) {
                (None, Value::Object(o)) => !o.is_empty(),
                (None, Value::Array(a)) => !a.is_empty(),
                (Some((key, value)), Value::Object(o)) => {
                    o.values().any(|e| e.get(key).is_some_and(|k| json_eq(k, value)))
                }
                _ => false,
            },
            (Off::Value(off), Some(x)) => match &feature.switch.on {
                Some(on) => json_eq(x, on),
                None => !json_eq(x, off),
            },
        }
    }

    /// The requirements that do not hold and the conflicts that hold, for the features that are on, evaluated by the F-240
    /// engine. A condition that needs the mesh context is not evaluated without one.
    pub fn violations(&self, settings: &Value, mesh: Option<&Value>) -> Vec<Violation> {
        let mut out = Vec::new();
        for f in self.features.iter().filter(|f| Self::is_on(f, settings)) {
            for (kind, list, fires_when) in [("requires", &f.requires, false), ("conflicts", &f.conflicts, true)] {
                for c in list {
                    if eval(&c.when, settings, mesh) == Some(fires_when) {
                        out.push(Violation {
                            feature: f.name.clone(),
                            kind,
                            enforced_by: c.enforced_by.clone(),
                        });
                    }
                }
            }
        }
        out
    }
}

/// The value of an F-240 condition on the settings, `None` when it needs a mesh context that is not given.
pub fn eval(when: &Value, settings: &Value, mesh: Option<&Value>) -> Option<bool> {
    if mesh.is_none() && when.to_string().contains("$mesh.") {
        return None;
    }
    let rules = one_rule(when).ok()?;
    Some(!rules.evaluate(settings, mesh).is_empty())
}

fn off_text(off: &Off) -> String {
    match off {
        Off::Absent => "absent".into(),
        Off::Empty => "empty".into(),
        Off::Value(v) => v.to_string(),
    }
}

fn json_eq(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

fn allowed(node: &Schema, v: &Value) -> bool {
    match &node.kind {
        Kind::Enum { allowed, .. } => v.as_str().is_some_and(|s| allowed.iter().any(|a| a == s)),
        _ => false,
    }
}

fn walk<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut v = v;
    for seg in path.split('.') {
        v = v.get(seg)?;
    }
    Some(v)
}

/// The schemas of a case kind, each with whether its top-level tables are taken out of the file before the main schema
/// checks it (the solid case's `intermediate_schema` and `nonlinear_schema`, ADR 0947 D3).
fn roots(case: &str) -> Option<Vec<(Schema, bool)>> {
    match case {
        "flow" => Some(vec![(crate::schema::case_schema(), false)]),
        "solid" => Some(vec![
            (crate::solid_case::schema(), false),
            (crate::solid_case::intermediate_schema(), true),
            (crate::solid_case::nonlinear_schema(), true),
        ]),
        _ => None,
    }
}

fn field<'a>(s: &'a Schema, name: &str) -> Option<&'a Schema> {
    match &s.kind {
        Kind::Object(fields) => fields.iter().find(|f| f.name == name).map(|f| &f.schema),
        _ => None,
    }
}

/// The schema node at a dotted path (a segment inside a named collection matches any name), and whether it is a
/// top-level table of a schema whose tables are taken out of the file.
fn resolve<'a>(roots: &'a [(Schema, bool)], path: &str) -> Option<(&'a Schema, bool)> {
    let segs: Vec<&str> = path.split('.').collect();
    let (root, ext) = roots.iter().find(|(r, _)| field(r, segs[0]).is_some())?;
    let mut s = root;
    for seg in &segs {
        s = match &s.kind {
            Kind::Named(item) => item,
            Kind::Object(_) => field(s, seg)?,
            _ => return None,
        };
        if matches!(s.kind, Kind::Command(_)) {
            return None;
        }
    }
    Some((s, *ext && segs.len() == 1))
}

fn is_table(roots: &[(Schema, bool)], path: &str) -> bool {
    resolve(roots, path).is_some_and(|(s, _)| matches!(s.kind, Kind::Object(_) | Kind::Named(_)))
}

/// The paths a condition reads, `@` paths of a count's `where` resolved under the counted collection; `$mesh.` paths left
/// out.
fn condition_paths(c: &Value, item: Option<&str>, out: &mut Vec<String>) {
    let Some(o) = c.as_object() else { return };
    if let Some(l) = o.get("all").or_else(|| o.get("any")).and_then(Value::as_array) {
        for x in l {
            condition_paths(x, item, out);
        }
        return;
    }
    if let Some(n) = o.get("not") {
        condition_paths(n, item, out);
        return;
    }
    let mut push = |p: &str| {
        if p.starts_with("$mesh.") {
            return;
        }
        match (p.strip_prefix('@'), item) {
            (Some(rest), Some(base)) => out.push(format!("{base}.{{name}}{rest}")),
            _ => out.push(p.to_string()),
        }
    };
    if let Some(p) = o.get("path").and_then(Value::as_str) {
        push(p);
    }
    if let Some(p) = o.get("value").and_then(|v| v.get("path")).and_then(Value::as_str) {
        push(p);
    }
    if let Some(p) = o.get("count").and_then(Value::as_str) {
        push(p);
        if let Some(w) = o.get("where") {
            let base = p.to_string();
            condition_paths(w, Some(&base), out);
        }
    }
}

/// The tables of a case kind (ADR 0947 D4): the fields of kind Object or Named at depth 1 and 2 of its schemas, outside
/// named items, in schema order.
pub fn schema_tables(case: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (root, _) in roots(case).unwrap_or_default() {
        let Kind::Object(fields) = &root.kind else { continue };
        for f in fields {
            if !matches!(f.schema.kind, Kind::Object(_) | Kind::Named(_)) {
                continue;
            }
            out.push(f.name.clone());
            if let Kind::Object(sub) = &f.schema.kind {
                for g in sub {
                    if matches!(g.schema.kind, Kind::Object(_) | Kind::Named(_)) {
                        out.push(format!("{}.{}", f.name, g.name));
                    }
                }
            }
        }
    }
    out
}

/// The table path a TOML header line opens (`[a."b"]` -> `a.b`), `None` for any other line and for an array of tables.
fn toml_header(line: &str) -> Option<String> {
    let t = line.trim();
    if t.starts_with("[[") {
        return None;
    }
    let inner = t.strip_prefix('[')?;
    let end = inner.find(']')?;
    let parts: Vec<String> = inner[..end]
        .split('.')
        .map(|p| p.trim().trim_matches('"').trim_matches('\'').to_string())
        .collect();
    Some(parts.join("."))
}

/// The key of a `key = value` line, `None` for a blank line, a comment or a header.
pub(crate) fn toml_line_key(line: &str) -> Option<String> {
    let t = line.trim_start();
    if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    let eq = t.find('=')?;
    Some(t[..eq].trim().trim_matches('"').trim_matches('\'').to_string())
}

/// The case text with the feature's switch set (ADR 0956 D4), by the rule of `edit_case` (`case_text::toml_set`): a switch
/// off at a value gets `value` at its key; an `empty` switch takes `{entry: {key: value}}` and sets each key of each entry.
/// TOML only; `None` for another switch form or a key that cannot be placed.
pub fn switch_set(text: &str, feature: &Feature, value: &Value) -> Option<String> {
    let path = &feature.switch.path;
    match &feature.switch.off {
        Off::Value(_) => crate::case_text::toml_set(text, path, value),
        Off::Empty => {
            let mut t = text.to_string();
            for (entry, keys) in value.as_object()? {
                for (k, v) in keys.as_object()? {
                    t = crate::case_text::toml_set(&t, &format!("{path}.{entry}.{k}"), v)?;
                }
            }
            Some(t)
        }
        Off::Absent => None,
    }
}

/// The case text with the feature's switch cleared (ADR 0956 D4): a switch off at a value loses the line of its key, and its
/// table's header (with one blank line before it) when no key line is left in the table; an `empty` switch loses every table
/// under its path, each with one blank line before it. The key then holds its schema default, the off value. TOML only;
/// `None` when there is nothing to clear.
pub fn switch_clear(text: &str, feature: &Feature) -> Option<String> {
    let path = &feature.switch.path;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut keep = vec![true; lines.len()];
    // the table each line belongs to, with the index of its header line
    let mut table: Vec<(String, Option<usize>)> = Vec::with_capacity(lines.len());
    let mut cur: (String, Option<usize>) = (String::new(), None);
    for (i, l) in lines.iter().enumerate() {
        if let Some(h) = toml_header(l) {
            cur = (h, Some(i));
        } else if l.trim_start().starts_with("[[") {
            cur = ("[[".to_string(), Some(i));
        }
        table.push(cur.clone());
    }
    let is_header = |i: usize| table[i].1 == Some(i);
    let drop_blank_before = |keep: &mut [bool], h: usize| {
        if h > 0 && lines[h - 1].trim().is_empty() && keep[h - 1] {
            keep[h - 1] = false;
        }
    };
    match &feature.switch.off {
        Off::Value(_) => {
            let (tab, key) = path.rsplit_once('.')?;
            let i = (0..lines.len())
                .find(|&i| table[i].0 == tab && !is_header(i) && toml_line_key(lines[i]).as_deref() == Some(key))?;
            keep[i] = false;
            let h = table[i].1;
            let left = (0..lines.len())
                .any(|j| j != i && table[j].1 == h && !is_header(j) && toml_line_key(lines[j]).is_some());
            if let (Some(h), false) = (h, left) {
                keep[h] = false;
                drop_blank_before(&mut keep, h);
            }
        }
        Off::Empty => {
            let under = format!("{path}.");
            let mut any = false;
            for i in 0..lines.len() {
                if table[i].0.starts_with(&under) {
                    keep[i] = false;
                    if is_header(i) {
                        drop_blank_before(&mut keep, i);
                    }
                    any = true;
                }
            }
            if !any {
                return None;
            }
        }
        Off::Absent => return None,
    }
    Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect())
}

/// The table each line belongs to, with the index of its header line (an array of tables counts as the table `[[`).
pub(crate) fn line_tables(lines: &[&str]) -> Vec<(String, Option<usize>)> {
    let mut out = Vec::with_capacity(lines.len());
    let mut cur: (String, Option<usize>) = (String::new(), None);
    for (i, l) in lines.iter().enumerate() {
        if let Some(h) = toml_header(l) {
            cur = (h, Some(i));
        } else if l.trim_start().starts_with("[[") {
            cur = ("[[".to_string(), Some(i));
        }
        out.push(cur.clone());
    }
    out
}

/// The index of the `key = value` line of `key` in table `tab`.
fn key_line(lines: &[&str], tab: &str, key: &str) -> Option<usize> {
    let table = line_tables(lines);
    (0..lines.len())
        .find(|&i| table[i].0 == tab && table[i].1 != Some(i) && toml_line_key(lines[i]).as_deref() == Some(key))
}

/// The case text with the feature's switch restored to the state of `original`, the text before [`switch_set`] (ADR 0960
/// D1). A switch off at a value: the line of its key in `original` replaces the key's line in `text`, byte for byte; when
/// `original` holds no line of the key, [`switch_clear`]. An `empty` switch: every table under its path whose entry
/// `original` does not have is removed, each with one blank line before its header; when `original` has no entry,
/// [`switch_clear`]. TOML only; `None` for an `absent` switch, when `text` holds no line of a key `original` holds, or when
/// nothing is removed.
pub fn switch_restore(text: &str, original: &str, feature: &Feature) -> Option<String> {
    let path = &feature.switch.path;
    let orig: Vec<&str> = original.split_inclusive('\n').collect();
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    match &feature.switch.off {
        Off::Value(_) => {
            let (tab, key) = path.rsplit_once('.')?;
            let Some(o) = key_line(&orig, tab, key) else {
                return switch_clear(text, feature);
            };
            let i = key_line(&lines, tab, key)?;
            lines[i] = orig[o];
            Some(lines.concat())
        }
        Off::Empty => {
            let under = format!("{path}.");
            let entry = |t: &str| {
                t.strip_prefix(&under)
                    .map(|r| r.split('.').next().unwrap_or("").to_string())
            };
            let kept: Vec<String> = line_tables(&orig).iter().filter_map(|(t, _)| entry(t)).collect();
            if kept.is_empty() {
                return switch_clear(text, feature);
            }
            let table = line_tables(&lines);
            let mut keep = vec![true; lines.len()];
            let mut any = false;
            for i in 0..lines.len() {
                if entry(&table[i].0).is_some_and(|e| !kept.contains(&e)) {
                    keep[i] = false;
                    if table[i].1 == Some(i) && i > 0 && lines[i - 1].trim().is_empty() && keep[i - 1] {
                        keep[i - 1] = false;
                    }
                    any = true;
                }
            }
            if !any {
                return None;
            }
            Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect())
        }
        Off::Absent => None,
    }
}

/// Append the entries of the optional top-level list `key` (ADR 0963 D3: `conditions_f1110`, group 2), each `{"id",
/// "feature", "kind", "when", "enforced_by"}`, to the named feature's requirements or conflicts. As [`merge_conditions`],
/// and besides: an id already used by a condition of the registry is a duplicate, and a feature whose `group` is not
/// `group` is refused.
fn merge_group_conditions(doc: &Value, key: &str, group: &str, features: &mut [Feature]) -> Result<(), String> {
    let Some(v) = doc.get(key) else {
        return Ok(());
    };
    let list = v.as_array().ok_or(format!("registry file: '{key}' must be a list"))?;
    let mut seen: std::collections::BTreeSet<String> = features
        .iter()
        .flat_map(|f| f.requires.iter().chain(&f.conflicts))
        .filter_map(|c| c.id.clone())
        .collect();
    for (i, c) in list.iter().enumerate() {
        let mut at = format!("{key}[{i}]");
        if let Some(id) = c.get("id").and_then(Value::as_str) {
            at = format!("{key}[{i}] ({id})");
        }
        let keys = ["id", "feature", "kind", "when", "enforced_by"];
        check_keys(c, &keys, &keys, &at)?;
        let id = string(c, "id", &at)?;
        if id.is_empty()
            || !id
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        {
            return Err(format!("{at}: an id is [a-z0-9_]+"));
        }
        if !seen.insert(id.clone()) {
            return Err(format!("{at}: duplicate id {id}"));
        }
        let name = string(c, "feature", &at)?;
        let kind = string(c, "kind", &at)?;
        let enforced_by = string(c, "enforced_by", &at)?;
        if enforced_by.is_empty() {
            return Err(format!("{at}: 'enforced_by' is empty"));
        }
        one_rule(&c["when"]).map_err(|e| format!("{at}.when: {e}"))?;
        let f = features
            .iter_mut()
            .find(|f| f.name == name)
            .ok_or(format!("{at}: no feature named '{name}'"))?;
        if f.group.as_deref() != Some(group) {
            return Err(format!(
                "{at}: feature '{name}' is of group {}, not {group}",
                f.group.as_deref().unwrap_or("none")
            ));
        }
        let cond = Condition {
            id: Some(id),
            when: c["when"].clone(),
            enforced_by,
        };
        match kind.as_str() {
            "requires" => f.requires.push(cond),
            "conflicts" => f.conflicts.push(cond),
            _ => return Err(format!("{at}: unknown kind '{kind}' (requires or conflicts)")),
        }
    }
    Ok(())
}

/// Widen requirements of the registry (ADR 1531 D4): each entry `{"id", "or"}` of the optional top-level list
/// `key` names a requirement, which then holds where its own condition or `or` holds.
fn widen_requirements(doc: &Value, key: &str, features: &mut [Feature]) -> Result<(), String> {
    let Some(v) = doc.get(key) else {
        return Ok(());
    };
    let list = v.as_array().ok_or(format!("registry file: '{key}' must be a list"))?;
    for (i, c) in list.iter().enumerate() {
        let at = format!("{key}[{i}]");
        let keys = ["id", "or"];
        check_keys(c, &keys, &keys, &at)?;
        let id = string(c, "id", &at)?;
        one_rule(&c["or"]).map_err(|e| format!("{at}.or: {e}"))?;
        let cond = features
            .iter_mut()
            .flat_map(|f| f.requires.iter_mut())
            .find(|r| r.id.as_ref() == Some(&id))
            .ok_or(format!("{at}: no requirement with the id {id}"))?;
        cond.when = json!({"any": [cond.when.clone(), c["or"].clone()]});
    }
    Ok(())
}

/// Narrow conflicts of the registry (ADR 1663): each entry `{"id", "and"}` of the optional top-level list `key` names a
/// conflict, which then holds where its own condition and `and` hold.
fn narrow_conflicts(doc: &Value, key: &str, features: &mut [Feature]) -> Result<(), String> {
    let Some(v) = doc.get(key) else {
        return Ok(());
    };
    let list = v.as_array().ok_or(format!("registry file: '{key}' must be a list"))?;
    for (i, c) in list.iter().enumerate() {
        let at = format!("{key}[{i}]");
        let keys = ["id", "and"];
        check_keys(c, &keys, &keys, &at)?;
        let id = string(c, "id", &at)?;
        one_rule(&c["and"]).map_err(|e| format!("{at}.and: {e}"))?;
        let cond = features
            .iter_mut()
            .flat_map(|f| f.conflicts.iter_mut())
            .find(|r| r.id.as_ref() == Some(&id))
            .ok_or(format!("{at}: no conflict with the id {id}"))?;
        cond.when = json!({"all": [cond.when.clone(), c["and"].clone()]});
    }
    Ok(())
}

/// The mesh context of the registry's mesh conditions (ADR 0963 D4): `{"mrf_non_axisymmetry": w}`, `w` the largest
/// [`rcfd_fv::sources::MrfZone::worst_non_axisymmetry`] over the `sources` entries of type `mrf`, each zone and MRF
/// zone built as [`crate::sources::Sources::from_case`] builds them; an entry whose zone cannot be built is left out, and `w`
/// is 0 without an MRF entry. Nothing in a case or a run calls it.
pub fn mesh_properties(case: &crate::case::Case, geom: &rcfd_fv::FvGeometry) -> Value {
    use crate::sources::gs;
    // F-1413 (ADR 1531 D4): on the compressible solver the slip walls turn with the zone and may have any shape
    let turning = crate::sources::compressible_mrf(case).then(|| crate::comp::turning_patches(case, geom));
    let mut worst = 0.0_f64;
    for n in crate::sources::names(case) {
        let prefix = format!("sources.{n}");
        let p = |f: &str| format!("{prefix}.{f}");
        if gs(case, &p("type")) != "mrf" {
            continue;
        }
        let Ok(zone) = crate::sources::zone_cells(case, &prefix, geom, None) else {
            continue;
        };
        let m = crate::sources::mrf_zone(case, &n);
        let here = match &turning {
            None => m.worst_non_axisymmetry(geom, &zone).0,
            Some(t) => {
                let z = rcfd_fv::rotating_zone::RotatingZone { frame: m, cells: zone };
                z.worst_non_axisymmetry(geom, t).0
            }
        };
        worst = worst.max(here);
    }
    json!({ "mrf_non_axisymmetry": worst })
}

/// The settings a solid condition is evaluated on (ADR 0965 D1'): the file as parsed by TOML, as JSON, with no default
/// filled in, because the solid case's checks read presence by `SolidCase::given` on the raw file. Nothing in a case or a run
/// calls it.
pub fn solid_settings(text: &str) -> Result<Value, String> {
    toml::from_str::<Value>(text).map_err(|e| format!("does not parse: {e}"))
}

/// The case text with an `absent` switch turned on (ADR 0965 D4): each key of the object `value` set under the switch's
/// path by the rule of `edit_case` (`case_text::toml_set`), which appends a missing table at the end of the text. TOML only;
/// `None` for another switch form, an empty object or a key that cannot be placed.
pub fn table_switch_set(text: &str, feature: &Feature, value: &Value) -> Option<String> {
    if feature.switch.off != Off::Absent {
        return None;
    }
    let keys = value.as_object().filter(|o| !o.is_empty())?;
    let mut t = text.to_string();
    for (k, v) in keys {
        t = crate::case_text::toml_set(&t, &format!("{}.{k}", feature.switch.path), v)?;
    }
    Some(t)
}

/// The case text with an `absent` switch restored to `original`, the text before [`table_switch_set`] (ADR 0965 D4): every
/// line of a table at the switch's path or under it is removed, each header with one blank line before it. TOML only; `None`
/// for another switch form, when `original` holds a table at the path or under it, or when nothing is removed.
pub fn table_switch_restore(text: &str, original: &str, feature: &Feature) -> Option<String> {
    if feature.switch.off != Off::Absent {
        return None;
    }
    let path = &feature.switch.path;
    let under = format!("{path}.");
    let at_path = |t: &str| t == path.as_str() || t.starts_with(&under);
    let orig: Vec<&str> = original.split_inclusive('\n').collect();
    if line_tables(&orig).iter().any(|(t, _)| at_path(t)) {
        return None;
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let table = line_tables(&lines);
    let mut keep = vec![true; lines.len()];
    let mut any = false;
    for i in 0..lines.len() {
        if at_path(&table[i].0) {
            keep[i] = false;
            if table[i].1 == Some(i) && i > 0 && lines[i - 1].trim().is_empty() && keep[i - 1] {
                keep[i - 1] = false;
            }
            any = true;
        }
    }
    if !any {
        return None;
    }
    Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect())
}
