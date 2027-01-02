//! Declarative setup-validation rules (F-240, ADR 0031 D6).
//!
//! The rules are data (`rules/setup_rules.json`, format `rcfd-setup-rules` version 1), not code. Each
//! rule is a condition over the resolved settings JSON (`case.tree.to_json()`, so defaults are
//! visible) and, when a mesh is available, a `mesh` context taken from the serialised quality report.
//! A rule that fires yields a categorised diagnostic (error, warning or info) with a located path,
//! before anything is solved. Evaluation is pure and deterministic.
//!
//! Grammar (see ADR 0031): a condition is `{"all": [..]}`, `{"any": [..]}`, `{"not": c}`,
//! `{"path": P, "op": OP, "value": V}` or `{"count": P, "op": OP, "value": N}` with an optional
//! `"where": c` that filters the counted items (`@` is bound to each item). `P` may start with `@`
//! (the item bound by the rule's `each`) or `$mesh.` (the mesh context); `V` may be `{"path": P2}`.
//! Operators: eq ne gt ge lt le in not_in vec_zero vec_nonzero is_empty non_empty name_in. A path the settings lack
//! makes the condition false, but an absent `...enabled` equals `false` (ADR 1312 D4).
//!
//! A rule's `path` and `message` are strings or `{"first_of": [{"when": c, ..}, ..]}`: the first entry whose condition holds
//! (or that has none) gives the value. A message's last entry has no condition (ADR 0196 C).

use crate::case::Case;
use crate::sim::{get_b, get_f, get_s, get_v};
use serde::Serialize;
use serde_json::{json, Value};

/// The built-in rule set.
pub const BUILTIN_RULES: &str = include_str!("../rules/setup_rules.json");

/// Severity of a diagnostic, in sort order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The case cannot run as set up.
    Error,
    /// The case runs but is probably not what was meant.
    Warning,
    /// Worth knowing.
    Info,
}

impl Severity {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "error" => Some(Severity::Error),
            "warning" => Some(Severity::Warning),
            "info" => Some(Severity::Info),
            _ => None,
        }
    }
    /// Lower-case name.
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

const CATEGORIES: &[&str] = &["mesh", "boundaries", "materials", "models", "solver", "output", "setup"];
const OPS: &[&str] = &[
    "eq",
    "ne",
    "gt",
    "ge",
    "lt",
    "le",
    "in",
    "not_in",
    "vec_zero",
    "vec_nonzero",
    "is_empty",
    "non_empty",
    "name_in",
];

/// One rule diagnostic.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleDiagnostic {
    /// Rule id (`SVnnn`).
    pub id: String,
    /// Severity.
    pub severity: Severity,
    /// Category (mesh, boundaries, materials, models, solver, output, setup).
    pub category: String,
    /// Located settings path.
    pub path: String,
    /// What is wrong.
    pub message: String,
    /// Suggested change (`{"path", "value"}`), never applied.
    pub fix: Option<Value>,
}

impl RuleDiagnostic {
    /// JSON object with the keys `id severity category path message` (and `fix` when the rule has one).
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "id": self.id, "severity": self.severity.name(), "category": self.category,
            "path": self.path, "message": self.message,
        });
        if let Some(f) = &self.fix {
            v["fix"] = f.clone();
        }
        v
    }

    /// The diagnostic that [`RuleDiagnostic::to_json`] wrote; `None` for another object.
    pub fn from_json(v: &Value) -> Option<Self> {
        let text = |k: &str| v[k].as_str().map(String::from);
        Some(RuleDiagnostic {
            id: text("id")?,
            severity: Severity::parse(v["severity"].as_str()?)?,
            category: text("category")?,
            path: text("path")?,
            message: text("message")?,
            fix: v.get("fix").cloned(),
        })
    }
}

impl std::fmt::Display for RuleDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} [{}/{}] {}: {}",
            self.id,
            self.severity.name(),
            self.category,
            self.path,
            self.message
        )
    }
}

#[derive(Debug, Clone)]
struct Rule {
    id: String,
    severity: Severity,
    category: String,
    each: Option<String>,
    when: Value,
    path: Value,
    /// A string, or `{"first_of": [{"when"?, "message"}, ..]}` (ADR 0196 C).
    message: Value,
    fix: Option<Value>,
}

/// A validated rule set.
#[derive(Debug, Clone)]
pub struct RuleSet {
    rules: Vec<Rule>,
}

fn check_keys(v: &Value, allowed: &[&str], what: &str) -> Result<(), String> {
    let Some(o) = v.as_object() else {
        return Err(format!("{what}: expected an object"));
    };
    for k in o.keys() {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("{what}: unknown key '{k}'"));
        }
    }
    Ok(())
}

fn check_cond(c: &Value, what: &str) -> Result<(), String> {
    let Some(o) = c.as_object() else {
        return Err(format!("{what}: a condition must be an object"));
    };
    if let Some(l) = o.get("all").or_else(|| o.get("any")) {
        check_keys(c, &["all", "any"], what)?;
        if o.len() != 1 {
            return Err(format!("{what}: 'all' and 'any' stand alone"));
        }
        let Some(a) = l.as_array() else {
            return Err(format!("{what}: 'all'/'any' need a list"));
        };
        for (i, x) in a.iter().enumerate() {
            check_cond(x, &format!("{what}[{i}]"))?;
        }
        return Ok(());
    }
    if let Some(n) = o.get("not") {
        check_keys(c, &["not"], what)?;
        return check_cond(n, &format!("{what}.not"));
    }
    let key = if o.contains_key("count") { "count" } else { "path" };
    check_keys(c, &[key, "op", "value", "where"], what)?;
    if !o.get(key).is_some_and(Value::is_string) {
        return Err(format!("{what}: needs a string '{key}' (or all/any/not)"));
    }
    let Some(op) = o.get("op").and_then(Value::as_str) else {
        return Err(format!("{what}: needs an 'op'"));
    };
    if !OPS.contains(&op) {
        return Err(format!("{what}: unknown operator '{op}'"));
    }
    let needs_value = !matches!(op, "vec_zero" | "vec_nonzero" | "is_empty" | "non_empty");
    if needs_value != o.contains_key("value") {
        return Err(format!(
            "{what}: operator '{op}' {} a 'value'",
            if needs_value { "needs" } else { "takes no" }
        ));
    }
    if key == "count" && !matches!(op, "eq" | "ne" | "gt" | "ge" | "lt" | "le") {
        return Err(format!("{what}: 'count' takes a numeric comparison"));
    }
    if matches!(op, "in" | "not_in") && !o.get("value").is_some_and(Value::is_array) {
        return Err(format!("{what}: '{op}' needs a list"));
    }
    if let Some(w) = o.get("where") {
        if key != "count" {
            return Err(format!("{what}: 'where' belongs to 'count'"));
        }
        check_cond(w, &format!("{what}.where"))?;
    }
    Ok(())
}

impl RuleSet {
    /// Parse and strictly validate a rule file. Unknown keys, operators, severities and categories
    /// are errors.
    pub fn parse(text: &str) -> Result<RuleSet, String> {
        let doc: Value = serde_json::from_str(text).map_err(|e| format!("rules file: {e}"))?;
        check_keys(&doc, &["format", "version", "rules", "comment"], "rules file")?;
        if doc["format"] != "rcfd-setup-rules" {
            return Err("rules file: format must be \"rcfd-setup-rules\"".into());
        }
        if doc["version"] != 1 {
            return Err("rules file: unsupported version (expected 1)".into());
        }
        let list = doc["rules"].as_array().ok_or("rules file: 'rules' must be a list")?;
        let mut rules = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (i, r) in list.iter().enumerate() {
            let what = format!("rules[{i}]");
            check_keys(
                r,
                &[
                    "id", "name", "severity", "category", "each", "when", "path", "message", "fix",
                ],
                &what,
            )?;
            let s = |k: &str| {
                r.get(k)
                    .and_then(Value::as_str)
                    .map(String::from)
                    .ok_or(format!("{what}: needs a string '{k}'"))
            };
            let id = s("id")?;
            if !seen.insert(id.clone()) {
                return Err(format!("{what}: duplicate id {id}"));
            }
            s("name")?;
            let sev = s("severity")?;
            let severity = Severity::parse(&sev).ok_or(format!("{what} ({id}): unknown severity '{sev}'"))?;
            let category = s("category")?;
            if !CATEGORIES.contains(&category.as_str()) {
                return Err(format!("{what} ({id}): unknown category '{category}'"));
            }
            let each = match r.get("each") {
                None => None,
                Some(e) => {
                    check_keys(e, &["over"], &format!("{what}.each"))?;
                    Some(
                        e["over"]
                            .as_str()
                            .ok_or(format!("{what}.each: needs a string 'over'"))?
                            .to_string(),
                    )
                }
            };
            let when = r.get("when").ok_or(format!("{what}: needs 'when'"))?.clone();
            check_cond(&when, &format!("{what} ({id}).when"))?;
            let path = r.get("path").ok_or(format!("{what}: needs 'path'"))?.clone();
            match &path {
                Value::String(_) => {}
                Value::Object(_) => {
                    check_keys(&path, &["first_of"], &format!("{what}.path"))?;
                    let l = path["first_of"]
                        .as_array()
                        .ok_or(format!("{what}.path: 'first_of' needs a list"))?;
                    for c in l {
                        check_keys(c, &["when", "path"], &format!("{what}.path.first_of"))?;
                        if !c["path"].is_string() {
                            return Err(format!("{what}.path.first_of: needs a string 'path'"));
                        }
                        if let Some(w) = c.get("when") {
                            check_cond(w, &format!("{what}.path.first_of.when"))?;
                        }
                    }
                }
                _ => return Err(format!("{what}: 'path' must be a string or {{\"first_of\": [..]}}")),
            }
            let message = r.get("message").cloned().unwrap_or(Value::Null);
            match &message {
                Value::String(_) => {}
                Value::Object(_) => {
                    // ADR 0196 C: a message chosen by condition, read like the path's first_of; the last entry has no
                    // condition, so a rule that fires always has a message
                    check_keys(&message, &["first_of"], &format!("{what}.message"))?;
                    let l = message["first_of"]
                        .as_array()
                        .filter(|l| !l.is_empty())
                        .ok_or(format!("{what}.message: 'first_of' needs a non-empty list"))?;
                    for (k, c) in l.iter().enumerate() {
                        let at = format!("{what}.message.first_of[{k}]");
                        check_keys(c, &["when", "message"], &at)?;
                        if !c["message"].is_string() {
                            return Err(format!("{at}: needs a string 'message'"));
                        }
                        if let Some(w) = c.get("when") {
                            if k + 1 == l.len() {
                                return Err(format!("{at}: the last entry takes no 'when'"));
                            }
                            check_cond(w, &format!("{at}.when"))?;
                        }
                    }
                }
                _ => return Err(format!("{what}: needs a string 'message' or {{\"first_of\": [..]}}")),
            }
            let fix = match r.get("fix") {
                None => None,
                Some(f) => {
                    check_keys(f, &["path", "value"], &format!("{what}.fix"))?;
                    Some(f.clone())
                }
            };
            rules.push(Rule {
                id,
                severity,
                category,
                each,
                when,
                path,
                message,
                fix,
            });
        }
        Ok(RuleSet { rules })
    }

    /// The built-in rules (`rules/setup_rules.json`).
    pub fn builtin() -> RuleSet {
        RuleSet::parse(BUILTIN_RULES).expect("built-in setup rules are valid")
    }

    /// Rule ids in file order.
    pub fn ids(&self) -> Vec<&str> {
        self.rules.iter().map(|r| r.id.as_str()).collect()
    }

    /// Number of rules.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// True when there are no rules.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Evaluate every rule against `settings` (and `mesh` when given). Diagnostics are sorted by
    /// (severity, id, path).
    pub fn evaluate(&self, settings: &Value, mesh: Option<&Value>) -> Vec<RuleDiagnostic> {
        let mut out = Vec::new();
        for r in &self.rules {
            let uses_mesh = r.when.to_string().contains("$mesh.");
            if uses_mesh && mesh.is_none() {
                continue;
            }
            let ctx = Ctx {
                settings,
                mesh,
                item: None,
            };
            match &r.each {
                None => r.fire(&ctx, "", &mut out),
                Some(over) => {
                    let Some(coll) = lookup(&ctx, over) else { continue };
                    let items: Vec<(String, Value)> = match coll {
                        Value::Object(o) => {
                            let mut v: Vec<_> = o.iter().map(|(k, x)| (k.clone(), x.clone())).collect();
                            v.sort_by(|a, b| a.0.cmp(&b.0));
                            v
                        }
                        Value::Array(a) => a.iter().enumerate().map(|(i, x)| (i.to_string(), x.clone())).collect(),
                        _ => continue,
                    };
                    for (name, val) in items {
                        let c = Ctx {
                            settings,
                            mesh,
                            item: Some(&val),
                        };
                        r.fire(&c, &name, &mut out);
                    }
                }
            }
        }
        out.sort_by(|a, b| (a.severity, &a.id, &a.path).cmp(&(b.severity, &b.id, &b.path)));
        out
    }
}

impl Rule {
    fn fire(&self, ctx: &Ctx, name: &str, out: &mut Vec<RuleDiagnostic>) {
        if !eval(&self.when, ctx) {
            return;
        }
        let path = match &self.path {
            Value::String(s) => s.clone(),
            other => other["first_of"]
                .as_array()
                .and_then(|l| {
                    l.iter()
                        .find(|c| c.get("when").is_none_or(|w| eval(w, ctx)))
                        .and_then(|c| c["path"].as_str().map(String::from))
                })
                .unwrap_or_default(),
        };
        let message = match &self.message {
            Value::String(s) => s.as_str(),
            other => other["first_of"]
                .as_array()
                .and_then(|l| {
                    l.iter()
                        .find(|c| c.get("when").is_none_or(|w| eval(w, ctx)))
                        .and_then(|c| c["message"].as_str())
                })
                .unwrap_or_default(),
        };
        let sub = |s: &str| s.replace("{name}", name);
        out.push(RuleDiagnostic {
            id: self.id.clone(),
            severity: self.severity,
            category: self.category.clone(),
            path: sub(&path),
            message: sub(message),
            fix: self.fix.as_ref().map(|f| {
                let mut f = f.clone();
                if let Some(p) = f["path"].as_str() {
                    f["path"] = json!(sub(p));
                }
                f
            }),
        });
    }
}

struct Ctx<'a> {
    settings: &'a Value,
    mesh: Option<&'a Value>,
    item: Option<&'a Value>,
}

fn walk<'a>(mut v: &'a Value, rest: &str) -> Option<&'a Value> {
    if rest.is_empty() {
        return Some(v);
    }
    for seg in rest.split('.') {
        v = match v {
            Value::Object(o) => o.get(seg)?,
            Value::Array(a) => a.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(v)
}

fn lookup<'a>(ctx: &Ctx<'a>, path: &str) -> Option<&'a Value> {
    if path == "@" {
        return ctx.item;
    }
    if let Some(r) = path.strip_prefix("@.") {
        return walk(ctx.item?, r);
    }
    if let Some(r) = path.strip_prefix("$mesh.") {
        return walk(ctx.mesh?, r);
    }
    walk(ctx.settings, path)
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn equal(a: &Value, b: &Value) -> bool {
    match (num(a), num(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

fn compare(a: &Value, op: &str, b: &Value) -> bool {
    let (Some(x), Some(y)) = (num(a), num(b)) else {
        return false;
    };
    match op {
        "gt" => x > y,
        "ge" => x >= y,
        "lt" => x < y,
        "le" => x <= y,
        _ => false,
    }
}

fn eval(c: &Value, ctx: &Ctx) -> bool {
    if let Some(l) = c.get("all").and_then(Value::as_array) {
        return l.iter().all(|x| eval(x, ctx));
    }
    if let Some(l) = c.get("any").and_then(Value::as_array) {
        return l.iter().any(|x| eval(x, ctx));
    }
    if let Some(n) = c.get("not") {
        return !eval(n, ctx);
    }
    let op = c["op"].as_str().unwrap_or("");
    let operand = |c: &Value| -> Option<Value> {
        let v = c.get("value")?;
        match v.get("path").and_then(Value::as_str) {
            Some(p) if v.as_object().is_some_and(|o| o.len() == 1) => lookup(ctx, p).cloned(),
            _ => Some(v.clone()),
        }
    };
    if let Some(p) = c.get("count").and_then(Value::as_str) {
        let Some(coll) = lookup(ctx, p) else {
            return compare_count(0.0, op, &operand(c));
        };
        let items: Vec<&Value> = match coll {
            Value::Object(o) => o.values().collect(),
            Value::Array(a) => a.iter().collect(),
            _ => Vec::new(),
        };
        let n = items
            .into_iter()
            .filter(|it| {
                c.get("where").is_none_or(|w| {
                    eval(
                        w,
                        &Ctx {
                            settings: ctx.settings,
                            mesh: ctx.mesh,
                            item: Some(it),
                        },
                    )
                })
            })
            .count();
        return compare_count(n as f64, op, &operand(c));
    }
    let Some(p) = c.get("path").and_then(Value::as_str) else {
        return false;
    };
    let Some(v) = lookup(ctx, p) else {
        // an optional group that is not in the case is off (ADR 1312 D4); a text that an entry of a list leaves at its default
        // may not be written in it and is empty (ADR 1671 addendum 3)
        let off = op == "eq" && p.ends_with(".enabled") && c.get("value") == Some(&Value::Bool(false));
        return off || op == "is_empty" && p.starts_with("@.");
    };
    match op {
        "eq" => operand(c).is_some_and(|b| equal(v, &b)),
        "ne" => operand(c).is_some_and(|b| !equal(v, &b)),
        "gt" | "ge" | "lt" | "le" => operand(c).is_some_and(|b| compare(v, op, &b)),
        "in" => c["value"].as_array().is_some_and(|l| l.iter().any(|x| equal(v, x))),
        "not_in" => c["value"].as_array().is_some_and(|l| !l.iter().any(|x| equal(v, x))),
        "vec_zero" => v.as_array().is_some_and(|a| a.iter().all(|x| num(x) == Some(0.0))),
        "vec_nonzero" => v
            .as_array()
            .is_some_and(|a| a.iter().any(|x| num(x).is_some_and(|y| y != 0.0))),
        "is_empty" => match v {
            Value::String(s) => s.is_empty(),
            Value::Array(a) => a.is_empty(),
            Value::Object(o) => o.is_empty(),
            Value::Null => true,
            _ => false,
        },
        "non_empty" => match v {
            Value::String(s) => !s.is_empty(),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
            _ => false,
        },
        "name_in" => {
            let (Some(name), Some(coll)) = (v.as_str(), c["value"].as_str().and_then(|p| lookup(ctx, p))) else {
                return false;
            };
            coll.as_object().is_some_and(|o| o.contains_key(name))
        }
        _ => false,
    }
}

fn compare_count(n: f64, op: &str, b: &Option<Value>) -> bool {
    let Some(b) = b else { return false };
    let a = json!(n);
    match op {
        "eq" => equal(&a, b),
        "ne" => !equal(&a, b),
        _ => compare(&a, op, b),
    }
}

/// Evaluate the built-in rules for `case`, with the mesh context when `mesh` is given (a serialised
/// quality report).
pub fn check_case(case: &Case, mesh: Option<&Value>) -> Vec<RuleDiagnostic> {
    let mut out = RuleSet::builtin().evaluate(&case.tree.to_json(), mesh);
    // ADR 0155 D6: MT101, emitted by code (not a data rule), only while the case rotates its mesh
    let mut mt = crate::mesh_transform::world_coordinate_warnings(case);
    mt.extend(crate::sim::lagged_sector_motion(case).map(|m| lagged_partner_rule(&m)));
    let broken = crate::sim::sector_not_annulus(case);
    mt.extend(broken.into_iter().map(sector_not_annulus_rule));
    mt.extend(crate::level::diagnostics(case));
    mt.extend(crate::sim::late_stop(case).map(late_stop_rule));
    mt.extend(crate::turbulence_range::unlimited_scheme(case).map(|s| unlimited_turbulence_rule(s, case)));
    mt.extend(
        crate::sponge_opts::turning_matched(case)
            .into_iter()
            .chain(crate::sponge_opts::turning_matched_walls(case))
            .map(turning_sponge_rule),
    );
    mt.extend(crate::bc_cat::strong_vents(case).into_iter().map(strong_vent_rule));
    mt.extend(unrelaxed_simple_rule(case));
    mt.extend(crate::vd::heat_without_end(case).map(heat_without_end_rule));
    mt.extend(crate::loose_tolerance::loose_for_any(case).map(loose_tolerance_rule));
    if !mt.is_empty() {
        out.extend(mt);
        out.sort_by(|a, b| (a.severity, &a.id, &a.path).cmp(&(b.severity, &b.id, &b.path)));
    }
    out
}

/// SV303 (F-1253, ADR 1318 D3), emitted by code from the case alone: the implicit coupling of the solved motion `motion` on a
/// sector pair whose periodic partner is lagged.
fn lagged_partner_rule(motion: &str) -> RuleDiagnostic {
    let path = crate::turb::PERIODIC_PARTNER_KEY;
    RuleDiagnostic {
        id: "SV303".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: path.into(),
        message: format!(
            "the motion '{motion}' has an implicit coupling on a sector pair, but {path} is \"lagged\": the periodic partner is \
             one iterate behind, which makes the speed of a light rotor less accurate than on the full annulus (its decay \
             was wrong by 4.85e-2 where 2.15e-2 is allowed, ADR 1283); set {path} = \"implicit\""
        ),
        fix: Some(json!({"path": path, "value": "implicit"})),
    }
}

/// SV304 (F-1293, ADR 1357 D6), emitted by code from the case alone: a setting with which `mesh.sliding.sector_as_annulus` does not
/// make the sector the full annulus. A fix only for the diffusivity: a scheme is the user's choice.
fn sector_not_annulus_rule([path, why, keep, size]: [&str; 4]) -> RuleDiagnostic {
    RuleDiagnostic {
        id: "SV304".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: path.into(),
        message: format!(
            "with this value of {path} the sliding sector does not equal the full annulus although \
             mesh.sliding.sector_as_annulus = true: {why} (ADR 1357); set {path} = {keep} to make them \
             equal, or accept the difference, measured on one mesh: {size}"
        ),
        fix: (path == crate::turb::PERIODIC_SEAM_KEY).then(|| json!({"path": path, "value": "pair"})),
    }
}

/// SV307 (F-1327, ADR 1398 amendments 5 and 7), emitted by code from the case alone: the motion at `path` stops the run at a step
/// after the first.
fn late_stop_rule((path, message): (String, String)) -> RuleDiagnostic {
    RuleDiagnostic {
        id: "SV307".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path,
        message,
        fix: None,
    }
}

/// SV309 (F-1340, ADR 1415 D4), emitted by code from the case alone: the turbulence equations take a convection scheme without a
/// limiter. The fix is `upwind` for a mesh from a file, which may have tetrahedra: the limited schemes run away there (ADR 1820).
fn unlimited_turbulence_rule(scheme: String, case: &Case) -> RuleDiagnostic {
    let file = crate::sim::get_s(case, "mesh.source") == "file";
    RuleDiagnostic {
        id: "SV309".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: "turbulence.convection".into(),
        message: format!(
            "turbulence.convection = \"{scheme}\" has no limiter: beside a steep fall, such as that of omega off a wall, a \
             face value can be below zero, the cell falls to the smallest value the model allows, and the quantity can then run \
             away. Omega of k_omega_sst did so with linear_upwind in a sliding annulus and in a steady channel (ADR 1415). Set \
             turbulence.convection = \"tvd_van_leer\", which changed the wall drag of that channel by 1.0 % and 3.5 % on two \
             meshes on which linear_upwind converged, or \"upwind\", the default (1.5 % and 4.3 %); from the one mesh to the \
             other the drag changed by 48 %. On a mesh with tetrahedra take \"upwind\": \"tvd_van_leer\" and the other limited \
             schemes ran away there too (ADR 1820). ADR 1614: \"upwind\" is no guarantee either, with bdf2 omega ran away in a \
             sliding ring with it"
        ),
        fix: Some(json!({"path": "turbulence.convection", "value": if file { "upwind" } else { "tvd_van_leer" }})),
    }
}

/// SV312 (F-1368, ADR 1452 D2), emitted by code from the case alone: a matched sponge layer in front of `patch` turns with the mesh.
fn turning_sponge_rule(patch: String) -> RuleDiagnostic {
    let path = format!("boundaries.{patch}.sponge_form");
    RuleDiagnostic {
        id: "SV312".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: path.clone(),
        message: format!(
            "{path} = \"matched\" on a mesh that turns (dynamic_mesh.rotation_angle_expression): the matched layer keeps the \
             normal it has at the start, so it is no longer matched once the mesh has turned; how much it then reflects, and \
             whether it stays stable, was not measured (ADR 0344); set {path} = \"plain\", which has no direction"
        ),
        fix: Some(json!({"path": path, "value": "plain"})),
    }
}

/// SV322 (F-1644, ADR 1725 D5), emitted by code from the case alone: an inner tolerance that is too loose for this number of steps
/// whatever the gas does.
fn loose_tolerance_rule((tolerance, steps): (f64, f64)) -> RuleDiagnostic {
    let enough = 10f64.powf((0.01 / steps).log10().floor());
    RuleDiagnostic {
        id: "SV322".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: "fluid.inner_tolerance".into(),
        message: format!(
            "fluid.inner_tolerance = {tolerance:e} can leave this part of the temperature and of the speed of sound undone in each of \
             the {steps:.0} steps to solver.end_time, together more than 1 % of either, so the values in time can be wrong however \
             much the gas changes; set {enough:e} or less, and less still where it changes by a small part of its temperature or the \
             speeds are far below that of sound (default 1e-8, ADR 1725)"
        ),
        fix: Some(json!({"path": "fluid.inner_tolerance", "value": enough})),
    }
}

/// SV318 (F-1477, ADR 1609), emitted by code from the case alone: a vent of high loss under steady `simplec`. No fix: the step
/// depends on the flow.
fn strong_vent_rule((patch, k, limit): (String, f64, f64)) -> RuleDiagnostic {
    RuleDiagnostic {
        id: "SV318".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: format!("boundaries.{patch}.loss_coefficient"),
        message: format!(
            "the vent '{patch}' has a loss coefficient K = {k}, and with algorithm = \"simplec\" a vent above K = {limit:.3} \
             (3 / alpha_u) can drive neighbouring rows of cells apart until the run is not finite, also with \
             solver.simplec_boundary_compensation = true (ADR 1609). Set solver.pseudo_mode = \"physical\" with solver.pseudo_dt \
             of at most {:.2} h / U, with the cell length h along the flow and the speed U at the vent",
            3.0 / (k - limit)
        ),
        fix: None,
    }
}

/// SV340 (F-1831, ADR 1887 D7), emitted by code from the case alone: a steady gas that is heated at `path` and can give the heat
/// to nothing. No fix: what the heat leaves through is the physics of the case.
fn heat_without_end_rule(path: String) -> RuleDiagnostic {
    RuleDiagnostic {
        id: "SV340".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        message: format!(
            "{path} heats the gas of a steady run, but no boundary has a given temperature and none is open: the temperature rises \
             for as long as the run goes on and never settles. Give a wall a temperature (temperature = \"fixed\")"
        ),
        path,
        fix: None,
    }
}

/// Smallest `solver.alpha_u` at which `simple` with `alpha_p` = 1 is known to run away (ADR 1672); below it nothing was measured.
const UNRELAXED_FROM: f64 = 0.9;

/// SV319 (F-1590, ADR 1672), emitted by code from the case alone: steady `simple` with the pressure relaxation of `simplec`. No fix:
/// the pair to try is two keys.
fn unrelaxed_simple_rule(case: &Case) -> Option<RuleDiagnostic> {
    const KEY: &str = "solver.alpha_p";
    let alpha_u = get_f(case, "solver.alpha_u");
    let known = get_s(case, "solver.algorithm") == "simple"
        && get_f(case, KEY) >= 1.0
        && alpha_u >= UNRELAXED_FROM
        && !get_b(case, "solver.frozen_flow")
        && get_s(case, "solver.pseudo_mode") == "off"
        && !crate::vd::enabled(case);
    (known && !start_is_the_flow(case)).then(|| RuleDiagnostic {
        id: "SV319".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "algorithm = \"simple\" with {KEY} = 1 (the default, which suits simplec) and solver.alpha_u = {alpha_u}: every flow \
             on record that had to develop with it ran away, most within 15 iterations (ADR 1672). Try solver.alpha_u = 0.7 with \
             {KEY} = 0.3, or algorithm = \"simplec\""
        ),
        fix: None,
    })
}

/// Whether the patches only repeat the start velocity and nothing listed here drives the flow: then there is nothing to solve.
fn start_is_the_flow(case: &Case) -> bool {
    let start = get_v(case, "initial.velocity", [0.0; 3]);
    let plain = |at: &str| {
        let axes = ["x", "y", "z"].iter();
        axes.map(|c| get_s(case, &format!("{at}.velocity_expression_{c}")))
            .all(|e| e.trim().is_empty())
    };
    let none = |table: &str| case.tree.names(table).unwrap_or_default().is_empty();
    let undriven = none("sources")
        && none("zone_sources")
        && get_v(case, "physics.body_force", [0.0; 3]) == [0.0; 3]
        && get_f(case, "solver.bulk_velocity") == 0.0
        && !(get_b(case, "energy.enabled") && get_b(case, "energy.buoyancy"))
        && !(get_b(case, "particles.enabled") && get_b(case, "particles.two_way"));
    let patches = case.tree.names("boundaries").unwrap_or_default();
    undriven
        && plain("initial")
        && patches.iter().map(|n| format!("boundaries.{n}")).all(|b| {
            get_s(case, &format!("{b}.bc_kind")) == "none"
                && plain(&b)
                && match get_s(case, &format!("{b}.velocity")).as_str() {
                    "fixed" => get_v(case, &format!("{b}.velocity_value"), [0.0; 3]) == start,
                    "zero_gradient" => get_f(case, &format!("{b}.pressure_value")) == 0.0,
                    "symmetry" => start == [0.0; 3],
                    _ => false,
                }
        })
}

/// Level of the computed setup rule SV301 (ADR 0156 D7): a pre-run pressure-lag estimate at or above it warns. It lies between
/// the largest step-1 estimate of a clean run (1.166) and the smallest of a spoky or diverged one (2.418) in ADR 0154's DG1.
pub const SV301_LEVEL: f64 = 1.3;

/// The computed setup rule SV301 (ADR 0156 D7) for the pre-run pressure-lag estimate of a transient case
/// ([`crate::sim::Simulation::pressure_lag_preflight`]): a warning at `solver.corrector_control` with the fix `adaptive` when the
/// estimate is at least [`SV301_LEVEL`]. Not in `setup_rules.json` because it needs a built simulation.
pub fn lag_preflight_rule(p: &crate::sim::LagPreflight) -> Option<RuleDiagnostic> {
    if p.rho.is_nan() || p.rho < SV301_LEVEL {
        return None;
    }
    let x = p.position;
    Some(RuleDiagnostic {
        id: "SV301".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: "solver.corrector_control".into(),
        message: format!(
            "with solver.n_correctors = {} the pressure-velocity coupling is likely unstable on this mesh at this solver.dt: \
             a lagged pressure error is amplified by {:.2} per step (pressure-lag estimate, ADR 0073; warning level {}), its \
             largest entry in cell {} at ({:.4e}, {:.4e}, {:.4e}), typically a thin wall cell; the run would develop grid-scale \
             pressure oscillations (spokes) there or diverge. Remedy: set solver.corrector_control = \"adaptive\" (the solver \
             then adds pressure correctors until the estimate is at most 0.5)",
            p.n_correctors, p.rho, SV301_LEVEL, p.cell, x[0], x[1], x[2]
        ),
        fix: Some(json!({"path": "solver.corrector_control", "value": "adaptive"})),
    })
}

/// The computed setup rule SV301 found while the run is going (ADR 0172 D1): the estimate `p` made at the step the controller
/// settled on (`dt`, after `step` steps of this launch). Same id, path and fix as [`lag_preflight_rule`].
pub fn lag_watch_rule(p: &crate::sim::LagPreflight, step: usize, dt: f64) -> Option<RuleDiagnostic> {
    if p.rho.is_nan() || p.rho < SV301_LEVEL {
        return None;
    }
    let x = p.position;
    Some(RuleDiagnostic {
        id: "SV301".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: "solver.corrector_control".into(),
        message: format!(
            "with solver.n_correctors = {} the pressure-velocity coupling has become unstable on this mesh at the time step the \
             run has reached (step {} of this launch, dt = {:.4e}): a lagged pressure error is amplified by {:.2} per step \
             (pressure-lag estimate, ADR 0073, on the present state; warning level {}), its largest entry in cell {} at \
             ({:.4e}, {:.4e}, {:.4e}), typically a thin wall cell; the run may develop grid-scale pressure oscillations (spokes) \
             there or diverge. Remedy: set solver.corrector_control = \"adaptive\" (the solver then adds pressure correctors until \
             the estimate is at most 0.5)",
            p.n_correctors, step, dt, p.rho, SV301_LEVEL, p.cell, x[0], x[1], x[2]
        ),
        fix: Some(json!({"path": "solver.corrector_control", "value": "adaptive"})),
    })
}

/// SV301 for a `[mesh.sliding]` case, which refuses `solver.corrector_control = "adaptive"` (F-1276, ADR 1455 E4): the remedy is one
/// more corrector or a smaller step. Every other case keeps the diagnostic as it is.
pub fn sv301_remedy(mut d: RuleDiagnostic, case: &Case, n_correctors: usize) -> RuleDiagnostic {
    if crate::sim::has_mesh_sliding(case) {
        let more = n_correctors + 1;
        d.message.truncate(d.message.find("Remedy:").unwrap_or(d.message.len()));
        d.message += &format!(
            "Remedy: set solver.n_correctors = {more} or a smaller solver.dt (the adaptive corrector count is not available with \
             [mesh.sliding])"
        );
        d.path = "solver.n_correctors".into();
        d.fix = Some(json!({"path": "solver.n_correctors", "value": more}));
    }
    d
}

/// Level of the computed setup rule SV302 (ADR 0172 D3): a wall-cell `aspect ratio x tan(non-orthogonality)` at or above it
/// warns when `linear_upwind` is unlimited. It lies between ADR 0171's values for M1w15 (about 1 600, clean at 6 degrees) and
/// M1w05 (about 6 900, diverged at 6 degrees); a judgement, not a fit.
pub const SV302_LEVEL: f64 = 3000.0;

/// The wall cell of largest `aspect ratio x tan(non-orthogonality)` of a mesh (ADR 0172 D3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallRisk {
    /// `aspect * tan(non_orth)`.
    pub metric: f64,
    /// The cell.
    pub cell: usize,
    /// Its centre.
    pub position: [f64; 3],
    /// Its aspect ratio (longest over shortest edge, `rcfd_mesh::quality`).
    pub aspect: f64,
    /// Its largest face non-orthogonality, degrees (clamped to 89.9).
    pub non_orth_deg: f64,
}

/// True when the patch `p` is a wall for the case (ADR 0172 D3, amendment 1): the turbulence role `Wall` of its boundary entry
/// (defaults included: a fixed zero velocity), the definition the wall treatments use, on a patch that is not an empty,
/// symmetry or cyclic one.
pub fn is_wall_patch(case: &Case, p: &rcfd_mesh::mesh::Patch) -> bool {
    use rcfd_mesh::mesh::PatchKind;
    !matches!(p.kind, PatchKind::Empty | PatchKind::Symmetry | PatchKind::Cyclic)
        && crate::turb::role(case, &p.name) == crate::turb::Role::Wall
}

/// The wall cell with the largest `aspect x tan(non-orthogonality)` (ADR 0172 D3), `None` without a wall cell. The aspect
/// ratio of a cell and the non-orthogonality of its faces are `rcfd_mesh::quality::compute_metrics`'s; the angle is the largest
/// over all faces of the cell, clamped to 89.9 degrees.
pub fn wall_cell_risk(case: &Case, mesh: &rcfd_mesh::mesh::Mesh) -> Option<WallRisk> {
    let flags: Vec<bool> = mesh.patches().iter().map(|p| is_wall_patch(case, p)).collect();
    if !flags.iter().any(|&w| w) {
        return None;
    }
    let m = rcfd_mesh::quality::compute_metrics(mesh);
    let cc = mesh.cell_centres();
    let mut seen = vec![false; mesh.n_cells()];
    let mut best: Option<WallRisk> = None;
    for (p, _) in mesh.patches().iter().zip(&flags).filter(|(_, w)| **w) {
        for f in p.faces() {
            let c = mesh.owner()[f];
            if std::mem::replace(&mut seen[c], true) {
                continue;
            }
            let theta = mesh
                .cell_faces(c)
                .iter()
                .map(|&g| m.non_orthogonality[g])
                .fold(0.0_f64, f64::max)
                .min(89.9);
            let metric = m.aspect_ratio[c] * theta.to_radians().tan();
            let metric = if metric.is_nan() { 0.0 } else { metric };
            if best.is_none_or(|b| metric > b.metric) {
                best = Some(WallRisk {
                    metric,
                    cell: c,
                    position: cc[c],
                    aspect: m.aspect_ratio[c],
                    non_orth_deg: theta,
                });
            }
        }
    }
    best
}

/// The computed setup rule SV302 (ADR 0172 D3): a risk notice for unlimited `linear_upwind` on thin, strongly skewed wall cells.
/// A warning, no fix (the limiter costs accuracy), and honest about false positives.
pub fn linear_upwind_wall_rule(r: &WallRisk) -> Option<RuleDiagnostic> {
    if r.metric.is_nan() || r.metric < SV302_LEVEL {
        return None;
    }
    let x = r.position;
    Some(RuleDiagnostic {
        id: "SV302".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: "solver.linear_upwind_limiter".into(),
        message: format!(
            "solver.convection = \"linear_upwind\" is unlimited (solver.linear_upwind_limiter = \"none\") and the mesh has thin, \
             strongly skewed wall cells: aspect ratio x tan(non-orthogonality) reaches {:.0} (notice level {}) in cell {} at \
             ({:.4e}, {:.4e}, {:.4e}), aspect ratio {:.0}, non-orthogonality {:.1} degrees. This is a risk, not a prediction: in \
             ADR 0171's NACA 0012 runs (wall y+ about 2 to 5, metric 6900 to 21000) the unlimited extrapolation on such cells at \
             the trailing edge made the steady solver diverge within 30 iterations once the flow was off-axis (6 degrees), \
             while the same mesh at 0 degrees, with the same metric, converged, and a mesh with metric 1600 converged at 6 degrees; \
             lowering the relaxation factors did not help. If the run diverges at a wall cell, set \
             solver.linear_upwind_limiter = \"barth_jespersen\" (it limits the extrapolation in the convection term; cost in ADR \
             0171: about +3 % in cd_eff at 0 degrees, all in the pressure drag). The default is unchanged",
            r.metric, SV302_LEVEL, r.cell, x[0], x[1], x[2], r.aspect, r.non_orth_deg
        ),
        fix: None,
    })
}

/// Level of the computed setup rule SV305 (ADR 1385): the share of the velocity beside a symmetry-type plane that the averaged
/// component diagonal may take away.
pub const SV305_LEVEL: f64 = 0.01;

/// The computed setup rule SV305 (F-1223, ADR 1385): the averaged component diagonal slows the flow along symmetry-type planes.
/// The fix `corrected` is given only where the case accepts it.
pub fn symmetry_sink_rule(s: &crate::sim::SymmetrySink) -> Option<RuleDiagnostic> {
    const KEY: &str = "solver.component_diagonal";
    if s.da.is_nan() || s.da < SV305_LEVEL {
        return None;
    }
    let names: Vec<String> = s
        .patches
        .iter()
        .filter(|p| p.2 >= SV305_LEVEL)
        .map(|(name, kind, _)| format!("'{name}' ({kind})"))
        .collect();
    let size = if s.da >= 0.5 {
        "more than half".to_string()
    } else {
        format!("about {:.0} %", 100.0 * s.da)
    };
    let remedy = match s.refused_by {
        None => format!("Set {KEY} = \"corrected\", which removes it"),
        Some(by) => format!(
            "This case cannot use the remedy as it is: {KEY} = \"corrected\" is refused with {by}. Either give up {by} and set \
             the corrected diagonal, or keep {by} and take the velocity beside these patches, and the pressure drop and the \
             forces that follow from it, as no more accurate than the size above"
        ),
    };
    Some(RuleDiagnostic {
        id: "SV305".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "the flow along {} is slowed as by a partial wall: these conditions fix one velocity component only, and {KEY} = \
             \"averaged\" then brakes the others too, here {size} of the velocity in the cells beside them (an \
             estimate; warning level {} %, ADR 1385). Smaller time steps and finer cells do not remove it. {remedy}",
            names.join(", "),
            100.0 * SV305_LEVEL
        ),
        fix: s.refused_by.is_none().then(|| json!({"path": KEY, "value": "corrected"})),
    })
}

/// The computed setup rule SV308 (F-1333, ADR 1406): symmetry and slip planes oblique to the axes let fluid through.
pub fn oblique_plane_rule(planes: &[(String, String, rcfd_fv::pressure::ObliqueOpen)]) -> Option<RuleDiagnostic> {
    const KEY: &str = "solver.oblique_symmetry";
    if planes.is_empty() {
        return None;
    }
    let list: Vec<String> = planes
        .iter()
        .map(|(name, kind, o)| {
            let tilt = if o.tilt < 0.01 {
                format!("{:.1e}", o.tilt)
            } else {
                format!("{:.2}", o.tilt)
            };
            format!(
                "'{name}' ({kind}: {} of {} faces, up to {tilt} degrees off an axis)",
                o.open, o.faces
            )
        })
        .collect();
    Some(RuleDiagnostic {
        id: "SV308".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "fluid can leave or enter through {}: the pressure equation closes a symmetry or slip plane only where it lies along an \
             axis, and {KEY} = \"open\" keeps it so. A run can lose flow this way and still converge, or run away (ADR 1403: 1.9 % \
             of the flow of a channel turned by 45 degrees). Set {KEY} = \"closed\", which closes these planes at any angle",
            list.join(", ")
        ),
        fix: Some(json!({"path": KEY, "value": "closed"})),
    })
}

/// The computed setup rule SV324 (F-1776, ADR 1832): a surface of the mesh file lacks faces that another one has.
pub fn lost_faces_rule(case: &Case, lost: &rcfd_mesh::mesh::LostFaces) -> RuleDiagnostic {
    let (key, group) = (format!("boundaries.{}", lost.group), &lost.group);
    let named = case.tree.names("boundaries").unwrap_or_default().contains(group);
    let file = get_s(case, "mesh.file");
    RuleDiagnostic {
        id: "SV324".into(),
        severity: Severity::Warning,
        category: "mesh".into(),
        path: if named { key.clone() } else { "mesh.file".into() },
        message: format!(
            "{}. A face has one boundary condition{}. Give each face one surface group in the program that made the mesh",
            lost.say(Some(&file)),
            if named { format!(", so {key} acts on these {} faces alone", lost.kept) } else { String::new() }
        ),
        fix: None,
    }
}

/// What the dynamic set-up rules (SV301, SV302, SV305, SV306, SV308, SV313 to SV317) need from a built simulation, taken while the simulation is at hand
/// (ADR 0172 D2); [`crate::runctl::check_only`] builds the simulation, takes this and drops it before it builds its mesh.
#[derive(Debug, Clone)]
pub struct SimFacts {
    /// The pre-run pressure-lag estimate for SV301 at the settled step; it stops early when SV301 is out of the question
    /// (ADR 1408).
    pub lag: Option<crate::sim::LagPreflight>,
    /// The steady solver runs `linear_upwind` without a limiter (SV302 applies).
    pub unlimited_linear_upwind: bool,
    /// The false sink of the averaged component diagonal beside symmetry-type planes (SV305).
    pub symmetry_sink: Option<crate::sim::SymmetrySink>,
    /// The steep faces of a steady `simplec` run with the gradient correction (SV306, ADR 1393).
    pub steep: Option<crate::steep_faces::SteepFaces>,
    /// The false flow of steady `simplec` beside walls that a body force pushes against (SV313, ADR 1539).
    pub wall_push: Option<crate::wall_force::WallPush>,
    /// The slow cells beside an inlet into a porous zone (SV314, ADR 1582).
    pub slow_inlet: Option<crate::porous_inlet::SlowInlet>,
    /// Set-ups that cannot be meant (SV315, SV316, SV317, ADR 1597; SV333, ADR 1871).
    pub slips: Vec<RuleDiagnostic>,
    /// The symmetry and slip planes that the solver leaves open (SV308, ADR 1406).
    pub open_planes: Vec<(String, String, rcfd_fv::pressure::ObliqueOpen)>,
}

impl SimFacts {
    /// The facts of `sim` now (a continued run's restarted state, a fresh run's initial state).
    pub fn of(sim: &crate::sim::Simulation) -> Self {
        SimFacts {
            lag: sim.pressure_lag_settled(),
            unlimited_linear_upwind: sim.unlimited_linear_upwind(),
            symmetry_sink: sim.symmetry_sink(),
            steep: sim.steep_faces("simplec"),
            wall_push: sim.wall_push(),
            slow_inlet: sim.slow_inlet(),
            slips: sim.setup_slips(),
            open_planes: sim.oblique_open_planes(),
        }
    }
}

/// The dynamic set-up diagnostics, SV301, SV302, SV305, SV306, SV313, SV314 to SV317, SV333 (ADR 1871), then SV308 (ADR 0172 D2, ADR 1385, ADR 1393, ADR 1539, ADR 1582, ADR 1597,
/// ADR 1406), SV320 (ADR 1670) and SV327 (ADR 1807): they need a built simulation or its mesh.
pub fn dynamic_diagnostics(case: &Case, facts: &SimFacts, mesh: &rcfd_mesh::mesh::Mesh) -> Vec<RuleDiagnostic> {
    let mut out = Vec::new();
    if let Some(p) = &facts.lag {
        out.extend(lag_preflight_rule(p).map(|d| sv301_remedy(d, case, p.n_correctors)));
    }
    if facts.unlimited_linear_upwind {
        out.extend(wall_cell_risk(case, mesh).as_ref().and_then(linear_upwind_wall_rule));
    }
    out.extend(facts.symmetry_sink.as_ref().and_then(symmetry_sink_rule));
    out.extend(facts.steep.and_then(|s| s.rule()));
    out.extend(facts.wall_push.as_ref().and_then(|w| w.rule()));
    out.extend(facts.slow_inlet.as_ref().and_then(|w| w.rule()));
    out.extend(facts.slips.iter().cloned());
    out.extend(oblique_plane_rule(&facts.open_planes));
    out.extend(crate::upwind_gradient_opt::rule(case, mesh));
    out.extend(mesh.lost_faces().iter().map(|l| lost_faces_rule(case, l)));
    out.extend(crate::wall_friction_hint::rule(case, mesh));
    out
}

/// [`dynamic_diagnostics`] of a built simulation and its own mesh.
pub fn dynamic_setup_diagnostics(sim: &crate::sim::Simulation) -> Vec<RuleDiagnostic> {
    dynamic_diagnostics(&sim.case, &SimFacts::of(sim), &sim.geom.mesh)
}

/// Every set-up diagnostic of a case about to run (ADR 0172 D2): the static rules ([`check_case`], with the mesh quality `q`)
/// followed by the dynamic ones ([`dynamic_diagnostics`]). The one list that `run.check`, `rcfd run`, `run.headless` and the
/// chain driver show.
pub fn setup_diagnostics(
    case: &Case,
    facts: &SimFacts,
    mesh: &rcfd_mesh::mesh::Mesh,
    q: &rcfd_mesh::quality::QualityReport,
) -> Vec<RuleDiagnostic> {
    let mut out = check_case(case, Some(&mesh_context(q)));
    out.extend(dynamic_diagnostics(case, facts, mesh));
    out
}

/// The mesh context of the rules: the serialised quality report.
pub fn mesh_context(q: &rcfd_mesh::quality::QualityReport) -> Value {
    serde_json::to_value(q).unwrap_or(Value::Null)
}

/// F-1032 (ADR 1007 D6): [`mesh_context`] with one added key `regions` = `{patches, cell_zones, face_zones}`, the mesh's
/// region names in mesh order, for `validate_case`. [`mesh_context`] and its callers are unchanged.
pub fn mesh_context_regions(q: &rcfd_mesh::quality::QualityReport, mesh: &rcfd_mesh::mesh::Mesh) -> Value {
    let mut v = mesh_context(q);
    let names = |z: &[rcfd_mesh::mesh::Zone]| z.iter().map(|x| x.name.clone()).collect::<Vec<_>>();
    let patches: Vec<String> = mesh.patches().iter().map(|p| p.name.clone()).collect();
    if let Some(o) = v.as_object_mut() {
        o.insert(
            "regions".into(),
            json!({"patches": patches, "cell_zones": names(mesh.cell_zones()), "face_zones": names(mesh.face_zones())}),
        );
    }
    v
}

/// Rule diagnostics as a JSON array.
pub fn to_json(diags: &[RuleDiagnostic]) -> Value {
    Value::Array(diags.iter().map(RuleDiagnostic::to_json).collect())
}

/// True when any diagnostic is an error.
pub fn has_errors(diags: &[RuleDiagnostic]) -> bool {
    diags.iter().any(|d| d.severity == Severity::Error)
}

/// The warning-level diagnostics as objects for `warning` status events (`message`, `rule`, `path`).
pub fn warnings_json(diags: &[RuleDiagnostic]) -> Value {
    Value::Array(
        diags
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .map(|d| json!({"message": d.message, "rule": d.id, "path": d.path, "category": d.category}))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// J4b of ADR 1312 (D4): an absent `...enabled` equals `false` and nothing else; another absent key equals nothing.
    #[test]
    fn an_absent_enabled_key_is_off() {
        let holds = |c: Value| {
            let ctx = Ctx {
                settings: &json!({"a": {}}),
                mesh: None,
                item: None,
            };
            eval(&c, &ctx)
        };
        assert!(holds(json!({"path": "a.b.enabled", "op": "eq", "value": false})));
        assert!(!holds(json!({"path": "a.b.enabled", "op": "eq", "value": true})));
        assert!(!holds(json!({"path": "a.b.enabled", "op": "ne", "value": true})));
        assert!(!holds(json!({"path": "a.b.other", "op": "eq", "value": false})));
    }

    /// ADR 1671 addendum 3: `is_empty` holds for a text that an entry of a list does not write, and for no other path.
    #[test]
    fn a_text_not_written_in_an_entry_is_empty() {
        let settings = json!({"list": {"one": {"text": "x"}, "two": {"text": ""}, "three": {}}});
        let ctx = Ctx {
            settings: &settings,
            mesh: None,
            item: None,
        };
        let n = |op: &str, value: i64| {
            let w = json!({"path": "@.text", "op": op});
            eval(&json!({"count": "list", "where": w, "op": "eq", "value": value}), &ctx)
        };
        assert!(n("is_empty", 2));
        assert!(n("non_empty", 1));
        assert!(!eval(&json!({"path": "list.three.text", "op": "is_empty"}), &ctx));
    }
}
