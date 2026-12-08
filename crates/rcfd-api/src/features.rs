//! The feature registry (F-1108, ADR 0947; ADR 0942 A5).
//!
//! The registry is data (`rules/feature_registry.json`, format `rcfd-feature-registry` version 1), read by serde into the
//! typed [`FeatureRegistry`]. It lists every feature of the flow and the solid case: its switch (an existing key, and the
//! value or absence that means off, equal to the schema default), the keys that name the regions it attaches to and the
//! region kinds they take, its requirements and conflicts as conditions ([`Cond`]) with the existing check that enforces
//! each, and its validation status with roadmap ids. It also lists the tables that are not features.
//!
//! The registry refuses nothing: the code's checks stay the authority. This module offers pure checks of it against the
//! schemas ([`FeatureRegistry::schema_problems`], [`FeatureRegistry::coverage_problems`],
//! [`FeatureRegistry::reference_problems`]) and an evaluation of the requirements and conflicts
//! ([`FeatureRegistry::violations`]), which `validate_case` reports.
//!
//! The registry stays JSON, not a Rust table: its 329 conditions are quoted verbatim in the VC240 and VC250 messages, so a
//! Rust table would carry each condition twice (as code and as its quoted text).

use rcfd_core::settings::{Kind, Schema};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

/// The built-in registry.
pub const BUILTIN_REGISTRY: &str = include_str!("../rules/feature_registry.json");

/// The registry's format name.
pub const FORMAT: &str = "rcfd-feature-registry";

/// The registry's format version.
pub const VERSION: u32 = 1;

/// The case kind of a feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseKind {
    /// The flow case.
    Flow,
    /// The solid case.
    Solid,
}

impl CaseKind {
    /// The name (`flow`, `solid`).
    pub fn name(self) -> &'static str {
        match self {
            CaseKind::Flow => "flow",
            CaseKind::Solid => "solid",
        }
    }
}

/// The region kinds an attachment may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RegionKind {
    /// A cell zone of the mesh.
    CellZone,
    /// A boundary patch.
    Patch,
    /// A face zone.
    FaceZone,
    /// A solid node set.
    NodeSet,
    /// A solid element set.
    ElementSet,
    /// A solid surface set.
    SurfaceSet,
}

impl RegionKind {
    /// The name.
    pub fn name(self) -> &'static str {
        match self {
            RegionKind::CellZone => "cell_zone",
            RegionKind::Patch => "patch",
            RegionKind::FaceZone => "face_zone",
            RegionKind::NodeSet => "node_set",
            RegionKind::ElementSet => "element_set",
            RegionKind::SurfaceSet => "surface_set",
        }
    }
}

/// The validation status (the roadmap's).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Validated.
    Done,
    /// Partly validated.
    Partial,
    /// Not validated.
    Todo,
}

/// What means off.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "Value")]
pub enum Off {
    /// The (optional) table is not in the case.
    Absent,
    /// The named collection or list has no entry.
    Empty,
    /// The key holds this value.
    Value(Value),
}

impl TryFrom<Value> for Off {
    type Error = String;
    fn try_from(v: Value) -> Result<Self, String> {
        match v {
            Value::String(s) if s == "absent" => Ok(Off::Absent),
            Value::String(s) if s == "empty" => Ok(Off::Empty),
            Value::Null | Value::Array(_) | Value::Object(_) => {
                Err("'off' must be \"absent\", \"empty\" or a value".into())
            }
            x => Ok(Off::Value(x)),
        }
    }
}

impl Off {
    /// `"absent"`, `"empty"` or the value.
    pub fn to_json(&self) -> Value {
        match self {
            Off::Absent => json!("absent"),
            Off::Empty => json!("empty"),
            Off::Value(v) => v.clone(),
        }
    }
}

/// For a collection switch: the key of an entry and the value it must hold.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    /// The entry's key.
    pub key: String,
    /// Its value.
    pub value: Value,
}

/// The key that turns a feature on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    /// Dotted path of the key or table.
    pub path: String,
    /// What means off.
    pub off: Off,
    /// The value that turns it on, for an enumeration whose other values are other features.
    #[serde(default)]
    pub on: Option<Value>,
    /// For a collection: the entry that turns it on.
    #[serde(default)]
    pub variant: Option<Variant>,
}

/// A key that names the region a feature attaches to (`{name}`: the entry's name is the region).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attachment {
    /// Dotted path of the key.
    pub path: String,
    /// The region kinds it takes.
    pub kinds: Vec<RegionKind>,
}

/// A path a condition reads: in the settings, in the item a count binds (`@`), or in the mesh context (`$mesh.`).
#[derive(Debug, Clone, PartialEq)]
pub enum CondPath {
    /// A settings path.
    Settings(String),
    /// The bound item (`@`, empty) or a path under it (`@.<rest>`).
    Item(String),
    /// A path of the mesh context.
    Mesh(String),
}

impl CondPath {
    fn parse(p: &str) -> CondPath {
        if p == "@" {
            CondPath::Item(String::new())
        } else if let Some(r) = p.strip_prefix("@.") {
            CondPath::Item(r.into())
        } else if let Some(r) = p.strip_prefix("$mesh.") {
            CondPath::Mesh(r.into())
        } else {
            CondPath::Settings(p.into())
        }
    }
}

/// A comparison.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cmp {
    /// Equal (numbers as `f64`).
    Eq,
    /// Not equal.
    Ne,
    /// Greater.
    Gt,
    /// Greater or equal.
    Ge,
    /// Less.
    Lt,
    /// Less or equal.
    Le,
}

/// The right side of a comparison: a value or the value at a path.
#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    /// A literal.
    Value(Value),
    /// The value at a path (`{"path": P}`).
    Path(CondPath),
}

/// What a test asks of the value at its path.
#[derive(Debug, Clone, PartialEq)]
pub enum Test {
    /// A comparison.
    Cmp(Cmp, Operand),
    /// Equal to one of the values.
    In(Vec<Value>),
    /// Equal to none of the values.
    NotIn(Vec<Value>),
    /// A list of zeros.
    VecZero,
    /// A list with a non-zero entry.
    VecNonzero,
    /// An empty string, list or table, or null.
    IsEmpty,
    /// A non-empty string, list or table.
    NonEmpty,
    /// A string that names an entry of the table at the path.
    NameIn(CondPath),
}

/// The typed condition grammar of F-240 (ADR 0031): `{"all": [..]}`, `{"any": [..]}`, `{"not": c}`,
/// `{"path": P, "op": OP, "value": V}` and `{"count": P, "op": OP, "value": N, "where": c}`.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// Every one holds.
    All(Vec<Node>),
    /// One holds.
    Any(Vec<Node>),
    /// It does not hold.
    Not(Box<Node>),
    /// The number of entries of the collection at `of` (those `filter` holds for) compares with `value`.
    Count {
        /// The collection.
        of: CondPath,
        /// The comparison.
        cmp: Cmp,
        /// Its right side.
        value: Operand,
        /// The entries counted (`@` bound to each).
        filter: Option<Box<Node>>,
    },
    /// The value at `path` passes `test` (a missing value passes none).
    Test {
        /// The path.
        path: CondPath,
        /// The test.
        test: Test,
    },
}

fn keys_in(o: &serde_json::Map<String, Value>, allowed: &[&str]) -> Result<(), String> {
    match o.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(format!("unknown key '{k}'")),
        None => Ok(()),
    }
}

impl Node {
    fn parse(c: &Value) -> Result<Node, String> {
        let o = c.as_object().ok_or("a condition must be an object")?;
        let list = |l: &Value| -> Result<Vec<Node>, String> {
            l.as_array()
                .ok_or("'all'/'any' need a list")?
                .iter()
                .map(Node::parse)
                .collect()
        };
        if let Some(l) = o.get("all") {
            keys_in(o, &["all"])?;
            return Ok(Node::All(list(l)?));
        }
        if let Some(l) = o.get("any") {
            keys_in(o, &["any"])?;
            return Ok(Node::Any(list(l)?));
        }
        if let Some(n) = o.get("not") {
            keys_in(o, &["not"])?;
            return Ok(Node::Not(Box::new(Node::parse(n)?)));
        }
        let op = o.get("op").and_then(Value::as_str).ok_or("needs an 'op'")?;
        let operand = || -> Result<Operand, String> {
            let v = o.get("value").ok_or(format!("operator '{op}' needs a 'value'"))?;
            Ok(
                match v.as_object().and_then(|p| p.get("path").filter(|_| p.len() == 1)) {
                    Some(Value::String(p)) => Operand::Path(CondPath::parse(p)),
                    _ => Operand::Value(v.clone()),
                },
            )
        };
        let cmp = match op {
            "eq" => Some(Cmp::Eq),
            "ne" => Some(Cmp::Ne),
            "gt" => Some(Cmp::Gt),
            "ge" => Some(Cmp::Ge),
            "lt" => Some(Cmp::Lt),
            "le" => Some(Cmp::Le),
            _ => None,
        };
        if let Some(p) = o.get("count") {
            keys_in(o, &["count", "op", "value", "where"])?;
            return Ok(Node::Count {
                of: CondPath::parse(p.as_str().ok_or("needs a string 'count'")?),
                cmp: cmp.ok_or("'count' takes a numeric comparison")?,
                value: operand()?,
                filter: o.get("where").map(Node::parse).transpose()?.map(Box::new),
            });
        }
        keys_in(o, &["path", "op", "value"])?;
        let path = CondPath::parse(
            o.get("path")
                .and_then(Value::as_str)
                .ok_or("needs a string 'path' (or all/any/not/count)")?,
        );
        let values = || -> Result<Vec<Value>, String> {
            o.get("value")
                .and_then(Value::as_array)
                .cloned()
                .ok_or(format!("'{op}' needs a list"))
        };
        let unary = |t: Test| -> Result<Test, String> {
            match o.contains_key("value") {
                true => Err(format!("operator '{op}' takes no 'value'")),
                false => Ok(t),
            }
        };
        let test = match (op, cmp) {
            (_, Some(c)) => Test::Cmp(c, operand()?),
            ("in", _) => Test::In(values()?),
            ("not_in", _) => Test::NotIn(values()?),
            ("vec_zero", _) => unary(Test::VecZero)?,
            ("vec_nonzero", _) => unary(Test::VecNonzero)?,
            ("is_empty", _) => unary(Test::IsEmpty)?,
            ("non_empty", _) => unary(Test::NonEmpty)?,
            ("name_in", _) => Test::NameIn(CondPath::parse(
                o.get("value")
                    .and_then(Value::as_str)
                    .ok_or("'name_in' needs a string path")?,
            )),
            _ => return Err(format!("unknown operator '{op}'")),
        };
        Ok(Node::Test { path, test })
    }

    fn eval(&self, ctx: &Ctx) -> bool {
        match self {
            Node::All(l) => l.iter().all(|x| x.eval(ctx)),
            Node::Any(l) => l.iter().any(|x| x.eval(ctx)),
            Node::Not(n) => !n.eval(ctx),
            Node::Count { of, cmp, value, filter } => {
                let items: Vec<&Value> = match ctx.lookup(of) {
                    Some(Value::Object(o)) => o.values().collect(),
                    Some(Value::Array(a)) => a.iter().collect(),
                    _ => Vec::new(),
                };
                let n = items
                    .into_iter()
                    .filter(|it| filter.as_ref().is_none_or(|w| w.eval(&Ctx { item: Some(it), ..*ctx })))
                    .count();
                ctx.operand(value).is_some_and(|b| cmp.holds(&json!(n as f64), &b))
            }
            Node::Test { path, test } => {
                let Some(v) = ctx.lookup(path) else { return false };
                match test {
                    Test::Cmp(c, b) => ctx.operand(b).is_some_and(|b| c.holds(v, &b)),
                    Test::In(l) => l.iter().any(|x| equal(v, x)),
                    Test::NotIn(l) => !l.iter().any(|x| equal(v, x)),
                    Test::VecZero => v.as_array().is_some_and(|a| a.iter().all(|x| x.as_f64() == Some(0.0))),
                    Test::VecNonzero => v
                        .as_array()
                        .is_some_and(|a| a.iter().any(|x| x.as_f64().is_some_and(|y| y != 0.0))),
                    Test::IsEmpty => match v {
                        Value::String(s) => s.is_empty(),
                        Value::Array(a) => a.is_empty(),
                        Value::Object(o) => o.is_empty(),
                        Value::Null => true,
                        _ => false,
                    },
                    Test::NonEmpty => match v {
                        Value::String(s) => !s.is_empty(),
                        Value::Array(a) => !a.is_empty(),
                        Value::Object(o) => !o.is_empty(),
                        _ => false,
                    },
                    Test::NameIn(p) => match (v.as_str(), ctx.lookup(p)) {
                        (Some(name), Some(Value::Object(o))) => o.contains_key(name),
                        _ => false,
                    },
                }
            }
        }
    }

    /// Every path read, in order: `@` paths under a count as `<collection>.{name}.<rest>`, mesh paths as `$mesh.<rest>`.
    fn paths(&self, base: Option<&str>, out: &mut Vec<String>) {
        let mut push = |p: &CondPath| {
            out.push(match (p, base) {
                (CondPath::Settings(s), _) => s.clone(),
                (CondPath::Mesh(s), _) => format!("$mesh.{s}"),
                (CondPath::Item(r), Some(b)) if r.is_empty() => format!("{b}.{{name}}"),
                (CondPath::Item(r), Some(b)) => format!("{b}.{{name}}.{r}"),
                (CondPath::Item(r), None) if r.is_empty() => "@".into(),
                (CondPath::Item(r), None) => format!("@.{r}"),
            })
        };
        match self {
            Node::All(l) | Node::Any(l) => l.iter().for_each(|x| x.paths(base, out)),
            Node::Not(n) => n.paths(base, out),
            Node::Count { of, value, filter, .. } => {
                push(of);
                if let Operand::Path(p) = value {
                    push(p);
                }
                if let (Some(w), CondPath::Settings(b)) = (filter, of) {
                    let b = b.clone();
                    w.paths(Some(&b), out);
                }
            }
            Node::Test { path, test } => {
                push(path);
                if let Test::Cmp(_, Operand::Path(p)) = test {
                    push(p);
                }
            }
        }
    }

    fn uses_mesh(&self) -> bool {
        let m = |p: &CondPath| matches!(p, CondPath::Mesh(_));
        let o = |v: &Operand| matches!(v, Operand::Path(CondPath::Mesh(_)));
        match self {
            Node::All(l) | Node::Any(l) => l.iter().any(Node::uses_mesh),
            Node::Not(n) => n.uses_mesh(),
            Node::Count { of, value, filter, .. } => {
                m(of) || o(value) || filter.as_ref().is_some_and(|f| f.uses_mesh())
            }
            Node::Test { path, test } => {
                m(path)
                    || match test {
                        Test::Cmp(_, v) => o(v),
                        Test::NameIn(p) => m(p),
                        _ => false,
                    }
            }
        }
    }
}

impl Cmp {
    fn holds(self, a: &Value, b: &Value) -> bool {
        let num = || Some((a.as_f64()?, b.as_f64()?));
        match self {
            Cmp::Eq => equal(a, b),
            Cmp::Ne => !equal(a, b),
            Cmp::Gt => num().is_some_and(|(x, y)| x > y),
            Cmp::Ge => num().is_some_and(|(x, y)| x >= y),
            Cmp::Lt => num().is_some_and(|(x, y)| x < y),
            Cmp::Le => num().is_some_and(|(x, y)| x <= y),
        }
    }
}

/// Values equal, numbers compared as `f64`.
fn equal(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

#[derive(Clone, Copy)]
struct Ctx<'a> {
    settings: &'a Value,
    mesh: Option<&'a Value>,
    item: Option<&'a Value>,
}

fn walk<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    if path.is_empty() {
        return Some(v);
    }
    path.split('.').try_fold(v, |v, seg| match v {
        Value::Object(o) => o.get(seg),
        Value::Array(a) => a.get(seg.parse::<usize>().ok()?),
        _ => None,
    })
}

impl<'a> Ctx<'a> {
    fn lookup(&self, p: &CondPath) -> Option<&'a Value> {
        match p {
            CondPath::Settings(s) => walk(self.settings, s),
            CondPath::Item(r) => walk(self.item?, r),
            CondPath::Mesh(r) => walk(self.mesh?, r),
        }
    }
    fn operand(&self, o: &Operand) -> Option<Value> {
        match o {
            Operand::Value(v) => Some(v.clone()),
            Operand::Path(p) => self.lookup(p).cloned(),
        }
    }
}

/// A condition of the registry: the typed [`Node`] and the JSON it was read from, which the VC240 and VC250 messages
/// quote (its `Display`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "Value")]
pub struct Cond {
    /// The condition.
    pub node: Node,
    json: Value,
}

impl TryFrom<Value> for Cond {
    type Error = String;
    fn try_from(json: Value) -> Result<Self, String> {
        Ok(Cond {
            node: Node::parse(&json)?,
            json,
        })
    }
}

impl std::fmt::Display for Cond {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.json.fmt(f)
    }
}

impl Cond {
    /// The value of the condition on the settings, `None` when it reads the mesh context and none is given.
    pub fn eval(&self, settings: &Value, mesh: Option<&Value>) -> Option<bool> {
        if mesh.is_none() && self.uses_mesh() {
            return None;
        }
        Some(self.node.eval(&Ctx {
            settings,
            mesh,
            item: None,
        }))
    }

    /// The JSON it was read from.
    pub fn json(&self) -> &Value {
        &self.json
    }

    /// It reads the mesh context.
    pub fn uses_mesh(&self) -> bool {
        self.node.uses_mesh()
    }

    /// The paths it reads, `@` paths of a count's `where` resolved under the counted collection (`<path>.{name}.<rest>`),
    /// mesh paths as `$mesh.<rest>`.
    pub fn paths(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.node.paths(None, &mut out);
        out
    }
}

/// Requires or conflicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CondKind {
    /// Must hold while the feature is on.
    Requires,
    /// Must not hold while the feature is on.
    Conflicts,
}

impl std::fmt::Display for CondKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            CondKind::Requires => "requires",
            CondKind::Conflicts => "conflicts",
        })
    }
}

/// A requirement or a conflict: a condition and the existing check that enforces it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    /// The id of a condition of the top-level lists (ADR 0956 D3); none for one written inside a feature.
    #[serde(default)]
    pub id: Option<String>,
    /// The condition.
    pub when: Cond,
    /// A rule id of [`crate::rules`] or `<file under crates/rcfd-api/src>::<fn>`.
    pub enforced_by: String,
}

/// The validation of a feature.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Validation {
    /// Roadmap status when written.
    pub status: Status,
    /// Roadmap items of its validation.
    pub items: Vec<String>,
}

/// One feature.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feature {
    /// Unique name.
    pub name: String,
    /// Its case kind.
    pub case: CaseKind,
    /// The roadmap item that completes its rules, if any.
    #[serde(default)]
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
    /// Its validation.
    pub validation: Validation,
}

/// A table that is not a feature.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotFeature {
    /// Dotted path of the table.
    pub path: String,
    /// Its case kind.
    pub case: CaseKind,
    /// Why it is not a feature.
    pub reason: String,
}

/// A requirement that does not hold, or a conflict that holds, for a feature that is on.
#[derive(Debug, Clone, PartialEq)]
pub struct Violation {
    /// The feature.
    pub feature: String,
    /// Requires or conflicts.
    pub kind: CondKind,
    /// The check that enforces it.
    pub enforced_by: String,
}

/// A condition of a top-level list, attached to the named feature.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    id: String,
    feature: String,
    kind: CondKind,
    when: Cond,
    enforced_by: String,
}

/// The registry file. The condition lists of the group items (`conditions_f1110` ..., ADR 0963 D3) are appended after
/// `conditions`, in this order.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    format: String,
    version: u32,
    #[serde(rename = "comment")]
    _comment: String,
    features: Vec<Feature>,
    not_features: Vec<NotFeature>,
    conditions: Vec<Listed>,
    conditions_f1110: Vec<Listed>,
    conditions_f1112: Vec<Listed>,
    conditions_f1113: Vec<Listed>,
    conditions_f1140: Vec<Listed>,
}

/// The parsed registry.
#[derive(Debug, Clone)]
pub struct FeatureRegistry {
    /// The features, in file order.
    pub features: Vec<Feature>,
    /// The tables that are not features.
    pub not_features: Vec<NotFeature>,
}

impl FeatureRegistry {
    /// Parse a registry text: unknown keys, an unknown case kind, region kind, status or operator, a duplicate feature
    /// name or condition id, a condition naming no feature and a group list's condition on a feature of another group are
    /// errors.
    pub fn parse(text: &str) -> Result<FeatureRegistry, String> {
        let file: File = serde_json::from_str(text).map_err(|e| format!("registry file: {e}"))?;
        if file.format != FORMAT || file.version != VERSION {
            return Err(format!("registry file: format must be \"{FORMAT}\" version {VERSION}"));
        }
        let mut features = file.features;
        let mut names = std::collections::BTreeSet::new();
        if let Some(f) = features.iter().find(|f| !names.insert(f.name.clone())) {
            return Err(format!("registry file: duplicate name {}", f.name));
        }
        let mut ids = std::collections::BTreeSet::new();
        // a group list's conditions belong to the features of its group (ADR 0963 D3)
        let lists = [
            (None, file.conditions),
            (Some("F-1110"), file.conditions_f1110),
            (Some("F-1112"), file.conditions_f1112),
            (Some("F-1113"), file.conditions_f1113),
            (Some("F-1110"), file.conditions_f1140),
        ];
        for (group, c) in lists.into_iter().flat_map(|(g, l)| l.into_iter().map(move |c| (g, c))) {
            if !ids.insert(c.id.clone()) {
                return Err(format!("registry file: duplicate id {}", c.id));
            }
            let f = features.iter_mut().find(|f| f.name == c.feature).ok_or(format!(
                "registry file: condition {}: no feature named '{}'",
                c.id, c.feature
            ))?;
            if let Some(g) = group.filter(|g| f.group.as_deref() != Some(*g)) {
                return Err(format!(
                    "registry file: condition {}: feature '{}' is of group {}, not {g}",
                    c.id,
                    c.feature,
                    f.group.as_deref().unwrap_or("none")
                ));
            }
            let cond = Condition {
                id: Some(c.id),
                when: c.when,
                enforced_by: c.enforced_by,
            };
            match c.kind {
                CondKind::Requires => f.requires.push(cond),
                CondKind::Conflicts => f.conflicts.push(cond),
            }
        }
        Ok(FeatureRegistry {
            features,
            not_features: file.not_features,
        })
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
            let roots = roots(f.case);
            let at = |p: &str| format!("{} ({}): {p}", f.name, f.case.name());
            let sw = &f.switch;
            match resolve(&roots, &sw.path) {
                None => out.push(format!("{}: switch path not in the schema", at(&sw.path))),
                Some((node, ext_top)) => {
                    let ok = match &sw.off {
                        Off::Absent => node.optional || ext_top,
                        Off::Empty => matches!(node.kind, Kind::Named(_) | Kind::List(_)),
                        Off::Value(v) => equal(v, &node.default_value()),
                    };
                    if !ok {
                        out.push(format!(
                            "{}: off value {} differs from the schema default {}",
                            at(&sw.path),
                            match &sw.off {
                                Off::Value(v) => v.to_string(),
                                Off::Absent => "absent".into(),
                                Off::Empty => "empty".into(),
                            },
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
                    if let Some(v) = &sw.variant {
                        let p = format!("{}.{{name}}.{}", sw.path, v.key);
                        match resolve(&roots, &p) {
                            None => out.push(format!("{}: variant path not in the schema", at(&p))),
                            Some((n, _)) if !allowed(n, &v.value) => {
                                out.push(format!("{}: variant value {} is not an allowed value", at(&p), v.value))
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
                for p in c.when.paths().into_iter().filter(|p| !p.starts_with("$mesh.")) {
                    if p.starts_with('@') {
                        out.push(format!("{}: '@' outside a count", at(&p)));
                    } else if resolve(&roots, &p).is_none() {
                        out.push(format!("{}: condition path not in the schema", at(&p)));
                    }
                }
            }
        }
        for n in &self.not_features {
            if !is_table(&roots(n.case), &n.path) {
                out.push(format!(
                    "not-feature {} ({}): not a table of the schema",
                    n.path,
                    n.case.name()
                ));
            }
        }
        out
    }

    /// Every table of the flow and the solid schema (ADR 0947 D4) that is neither covered by a feature nor listed as not a
    /// feature. Empty when every table is accounted for.
    pub fn coverage_problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for case in [CaseKind::Flow, CaseKind::Solid] {
            for t in schema_tables(case) {
                if !self.covers(case, &t) {
                    out.push(format!(
                        "{} table {t} is neither a feature nor listed as not a feature",
                        case.name()
                    ));
                }
            }
        }
        out
    }

    fn covers(&self, case: CaseKind, t: &str) -> bool {
        let under = |p: &str, t: &str| p == t || p.starts_with(&format!("{t}."));
        let by_feature = self.features.iter().filter(|f| f.case == case).any(|f| {
            under(&f.switch.path, t)
                || f.attachments.iter().any(|a| under(&a.path, t))
                || f.settings.iter().any(|s| under(t, s))
        });
        by_feature || self.not_features.iter().any(|n| n.case == case && under(t, &n.path))
    }

    /// Every `enforced_by` rule id that is not a setup rule of [`crate::rules`], and every function reference
    /// (`enforced_by`, `checked_by`) whose file under `<repo_root>/crates/rcfd-api/src` does not exist or holds no
    /// `fn <name>(`.
    pub fn reference_problems(&self, repo_root: &Path) -> Vec<String> {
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
                } else if !RULES_SRC.contains(&format!("\"{r}\",")) {
                    out.push(format!("{}: {r}: not a setup rule of rules.rs", f.name));
                }
            }
        }
        out
    }

    /// Whether the feature is on in the resolved settings (`case.tree().to_json()` for a flow case).
    pub fn is_on(feature: &Feature, settings: &Value) -> bool {
        let sw = &feature.switch;
        match (&sw.off, walk(settings, &sw.path)) {
            (_, None) => false,
            (Off::Absent, Some(_)) => true,
            (Off::Empty, Some(x)) => match (&sw.variant, x) {
                (None, Value::Object(o)) => !o.is_empty(),
                (None, Value::Array(a)) => !a.is_empty(),
                (Some(v), Value::Object(o)) => o.values().any(|e| e.get(&v.key).is_some_and(|k| equal(k, &v.value))),
                _ => false,
            },
            (Off::Value(off), Some(x)) => match &sw.on {
                Some(on) => equal(x, on),
                None => !equal(x, off),
            },
        }
    }

    /// The requirements that do not hold and the conflicts that hold, for the features that are on. A condition that
    /// needs the mesh context is not evaluated without one.
    pub fn violations(&self, settings: &Value, mesh: Option<&Value>) -> Vec<Violation> {
        let mut out = Vec::new();
        for f in self.features.iter().filter(|f| Self::is_on(f, settings)) {
            for (kind, list, fires_when) in [
                (CondKind::Requires, &f.requires, false),
                (CondKind::Conflicts, &f.conflicts, true),
            ] {
                for c in list {
                    if c.when.eval(settings, mesh) == Some(fires_when) {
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

/// The setup rules' source, where a rule id an `enforced_by` cites must appear (as `"SVnnn",`).
const RULES_SRC: &str = include_str!("rules.rs");

fn allowed(node: &Schema, v: &Value) -> bool {
    match &node.kind {
        Kind::Enum { allowed, .. } => v.as_str().is_some_and(|s| allowed.iter().any(|a| a == s)),
        _ => false,
    }
}

/// The schemas of a case kind, each with whether its top-level tables are taken out of the file before the main schema
/// checks it (the solid case's `intermediate_schema` and `nonlinear_schema`, ADR 0947 D3).
pub(crate) fn roots(case: CaseKind) -> Vec<(Schema, bool)> {
    match case {
        CaseKind::Flow => vec![(crate::schema::case_schema(), false)],
        CaseKind::Solid => vec![
            (crate::solid_case::schema(), false),
            (crate::solid_case::intermediate_schema(), true),
            (crate::solid_case::nonlinear_schema(), true),
        ],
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
pub(crate) fn resolve<'a>(roots: &'a [(Schema, bool)], path: &str) -> Option<(&'a Schema, bool)> {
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

/// The tables of a case kind (ADR 0947 D4): the fields of kind Object or Named at depth 1 and 2 of its schemas, outside
/// named items, in schema order.
pub fn schema_tables(case: CaseKind) -> Vec<String> {
    let mut out = Vec::new();
    for (root, _) in roots(case) {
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

/// The mesh context of the registry's mesh conditions (ADR 0963 D4): `{"mrf_non_axisymmetry": w}`, `w` the largest
/// [`rcfd_fv::sources::MrfZone::worst_non_axisymmetry`] over the `sources` entries of type `mrf`, each zone and MRF
/// zone built as [`crate::sources::Sources::from_case`] builds them; an entry whose zone cannot be built is left out, and `w`
/// is 0 without an MRF entry. Nothing in a case or a run calls it.
pub fn mesh_properties(case: &crate::case::Case, geom: &rcfd_fv::FvGeometry) -> Value {
    use crate::sim::{get_f, get_s};
    use crate::sources::gv;
    let mut worst = 0.0_f64;
    for n in crate::sources::names(case) {
        let prefix = format!("sources.{n}");
        let p = |f: &str| format!("{prefix}.{f}");
        if get_s(case, &p("type")) != "mrf" {
            continue;
        }
        let Ok(zone) = crate::sources::zone_cells(case, &prefix, geom, None) else {
            continue;
        };
        let m = rcfd_fv::sources::MrfZone {
            origin: gv(case, &p("rotation_origin")).flatten().unwrap_or([0.0; 3]),
            axis: rcfd_core::vec3::unit(gv(case, &p("rotation_axis")).flatten().unwrap_or([0.0, 0.0, 1.0])),
            omega: get_f(case, &p("angular_velocity")),
            cyclic_seams: case
                .tree()
                .get(&p("cyclic_seams"))
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
        };
        worst = worst.max(m.worst_non_axisymmetry(geom, &zone).0);
    }
    json!({ "mrf_non_axisymmetry": worst })
}

/// The settings a solid condition is evaluated on (ADR 0965 D1'): the file as parsed by TOML, as JSON, with no default
/// filled in, because the solid case's checks read presence by `SolidCase::given` on the raw file. Nothing in a case or a run
/// calls it.
pub fn solid_settings(text: &str) -> Result<Value, String> {
    toml::from_str::<Value>(text).map_err(|e| format!("does not parse: {e}"))
}

// ---------------------------------------------------------------- switches in a TOML case text (ADR 0956 D4, ADR 0960 D1, ADR 0965 D4)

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
fn toml_line_key(line: &str) -> Option<String> {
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
fn line_tables(lines: &[&str]) -> Vec<(String, Option<usize>)> {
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
