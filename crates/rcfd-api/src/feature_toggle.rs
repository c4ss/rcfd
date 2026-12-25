//! Switching a feature of the registry on or off in a case file's text (F-1115, ADR 1360): what `set_feature` writes.
//!
//! Everything comes from the feature's registry entry ([`crate::features`]: switch, attachments, settings tables) and the
//! case schema; no feature is known here by name. [`plan_on`] turns a call into settings and bare tables, [`apply`] places
//! them in the file's own lines by the rule of `edit_case` ([`crate::case_text`]), [`off_form`] writes the registry's off
//! form, and [`undo_of`] with [`undone`] take one edit back byte for byte. Each written text is parsed again and must hold
//! exactly the expected document. Nothing here reads or writes a file.

use crate::case_text::{apply_sets, json_set};
use crate::feature_catalogue::{allowed, node, roots};
use crate::features::{line_tables, toml_line_key, Feature, FeatureRegistry, Off};
use rcfd_core::settings::{Kind, Schema};
use serde_json::{json, Map, Value};

/// The most bytes of old text an [`undo_of`] holds.
pub const MAX_UNDO: usize = 4000;

/// A call that is refused: the place (a dotted path, `regions` or `params`) and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    /// The setting path or argument.
    pub path: String,
    /// Why.
    pub message: String,
}

fn refuse<T>(path: &str, message: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal {
        path: path.to_string(),
        message: message.into(),
    })
}

/// A region the call names: the path of its key, the name and the kinds the registry allows there.
#[derive(Debug, Clone, PartialEq)]
pub struct Named {
    /// The dotted path of the key (or entry) that names it.
    pub path: String,
    /// The region's name.
    pub name: String,
    /// The region kinds of the attachment.
    pub kinds: Vec<String>,
}

/// What switching on writes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    /// The settings, in order.
    pub set: Vec<(String, Value)>,
    /// Tables written without a key.
    pub tables: Vec<String>,
    /// The regions named.
    pub named: Vec<Named>,
}

/// The value at a dotted path.
pub fn at<'v>(v: &'v Value, path: &str) -> Option<&'v Value> {
    path.split('.').try_fold(v, |v, s| v.as_object()?.get(s))
}

/// Values equal, numbers compared as `f64`.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

/// The document of a case text.
pub fn document(text: &str, is_json: bool) -> Option<Value> {
    if is_json {
        serde_json::from_str(text).ok()
    } else {
        toml::from_str(text).ok()
    }
}

/// `resolved` with what only the file's `raw` document holds added: a solid case reads some tables outside its first schema.
pub fn with_raw(resolved: &Value, raw: &Value) -> Value {
    match (resolved, raw) {
        (Value::Object(a), Value::Object(b)) => {
            let mut out = a.clone();
            for (k, v) in b {
                let merged = a.get(k).map_or_else(|| v.clone(), |x| with_raw(x, v));
                out.insert(k.clone(), merged);
            }
            Value::Object(out)
        }
        _ => resolved.clone(),
    }
}

/// The entries of a collection switch that are this feature's: all, or those that hold its variant.
pub fn entries(f: &Feature, settings: &Value) -> Vec<String> {
    let Some(o) = at(settings, &f.switch.path).and_then(Value::as_object) else {
        return Vec::new();
    };
    o.iter()
        .filter(|(_, e)| match &f.switch.variant {
            Some((k, v)) => e.get(k).is_some_and(|x| same(x, v)),
            None => true,
        })
        .map(|(n, _)| n.clone())
        .collect()
}

/// The entry `path` fills in for `{name}` of `pattern`, if it has the pattern's form.
fn entry_in<'p>(pattern: &str, path: &'p str) -> Option<&'p str> {
    let (a, b) = pattern.split_once("{name}")?;
    let n = path.strip_prefix(a)?.strip_suffix(b)?;
    (!n.is_empty() && !n.contains('.')).then_some(n)
}

/// `params` with its objects opened into dotted paths.
fn leaves(prefix: &str, v: &Value, out: &mut Vec<(String, Value)>) {
    match v {
        Value::Object(o) if !o.is_empty() => {
            for (k, x) in o {
                leaves(&format!("{prefix}.{k}"), x, out);
            }
        }
        _ => out.push((prefix.to_string(), v.clone())),
    }
}

/// The names given for one attachment.
fn names(path: &str, v: &Value) -> Result<Vec<String>, Refusal> {
    let list = match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) if a.iter().all(Value::is_string) => {
            a.iter().filter_map(Value::as_str).map(String::from).collect()
        }
        _ => return refuse(path, "give a region name or a list of names"),
    };
    if list.is_empty() || list.iter().any(String::is_empty) {
        return refuse(path, "give at least one region name, none of them empty");
    }
    for (i, n) in list.iter().enumerate() {
        if list[..i].contains(n) {
            return refuse(path, format!("'{n}' is given twice"));
        }
    }
    Ok(list)
}

/// The regions of a call by attachment: (index in the registry's list, the entry written in the path, the names).
type Given = Vec<(usize, Option<String>, Vec<String>)>;

fn given_regions(f: &Feature, regions: &Value) -> Result<Given, Refusal> {
    let paths = || {
        f.attachments
            .iter()
            .map(|a| a.path.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match regions {
        Value::Null => Ok(Vec::new()),
        _ if f.attachments.is_empty() => refuse(
            "regions",
            format!("the feature '{}' attaches to no region; leave regions out", f.name),
        ),
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| {
                let hit = f.attachments.iter().enumerate().find_map(|(i, a)| {
                    if a.path == *k {
                        Some((i, None))
                    } else {
                        entry_in(&a.path, k).map(|e| (i, Some(e.to_string())))
                    }
                });
                match hit {
                    Some((i, e)) => Ok((i, e, names(k, v)?)),
                    None => refuse(k, format!("not an attachment of '{}' (it has: {})", f.name, paths())),
                }
            })
            .collect(),
        v if f.attachments.len() == 1 => Ok(vec![(0, None, names("regions", v)?)]),
        _ => refuse(
            "regions",
            format!(
                "the feature '{}' has several attachments; give an object {{path: name or list}} with: {}",
                f.name,
                paths()
            ),
        ),
    }
}

/// One entry of a collection the call makes or changes, with the regions it names: (attachment index, names).
struct Entry {
    name: String,
    regions: Vec<(usize, Vec<String>)>,
}

/// The entries the regions of a collection feature stand for (ADR 1360 D3).
fn region_entries(f: &Feature, settings: &Value, given: &Given) -> Result<Vec<Entry>, Refusal> {
    let coll = at(settings, &f.switch.path).and_then(Value::as_object);
    let mine = entries(f, settings);
    let mut out: Vec<Entry> = Vec::new();
    for (i, e, list) in given {
        if let Some(e) = e {
            match out.iter_mut().find(|x| x.name == *e) {
                Some(x) => x.regions.push((*i, list.clone())),
                None => out.push(Entry {
                    name: e.clone(),
                    regions: vec![(*i, list.clone())],
                }),
            }
        }
    }
    let rows: Vec<_> = given.iter().filter(|g| g.1.is_none()).collect();
    let n = rows.first().map_or(0, |r| r.2.len());
    if rows.iter().any(|r| r.2.len() != n) {
        return refuse(
            "regions",
            "the lists of the attachments are paired by position and need equal lengths",
        );
    }
    for k in 0..n {
        let (first, region) = (&f.attachments[rows[0].0].path, &rows[0].2[k]);
        let suffix = first.split_once("{name}").map_or("", |(_, s)| s);
        let taken = |x: &str, out: &[Entry]| out.iter().any(|e| e.name == x);
        let name = if suffix.is_empty() {
            region.clone()
        } else {
            let holds = |e: &str| {
                at(settings, &first.replace("{name}", e)).is_some_and(|v| match v {
                    Value::Array(a) => a.len() == 1 && a[0] == region.as_str(),
                    v => v == region.as_str(),
                })
            };
            let free = |x: &str, out: &[Entry]| !coll.is_some_and(|c| c.contains_key(x)) && !taken(x, out);
            let longer = format!("{region}_{}", f.name);
            match mine.iter().find(|e| holds(e) && !taken(e, &out)) {
                Some(e) => e.clone(),
                None if free(region, &out) => region.clone(),
                None if free(&longer, &out) => longer,
                None => {
                    return refuse(
                        first,
                        format!("the entries '{region}' and '{longer}' are taken; write the entry's name in the path in place of {{name}}"),
                    )
                }
            }
        };
        if name.contains('.') {
            return refuse(
                first,
                format!("'{name}' cannot name an entry (it has a dot); write the entry's name in the path in place of {{name}}"),
            );
        }
        out.push(Entry {
            name,
            regions: rows.iter().map(|r| (r.0, vec![r.2[k].clone()])).collect(),
        });
    }
    Ok(out)
}

/// Add the keys that name `list` at `path` (an attachment of `kinds`).
fn attach(sch: &[Schema], path: &str, kinds: &[String], list: &[String], plan: &mut Plan) -> Result<(), Refusal> {
    let is_list = node(sch, path).is_some_and(|s| matches!(s.kind, Kind::List(_)));
    if !is_list && list.len() != 1 {
        return refuse(path, "takes one region");
    }
    // the key acts only while its table's `zone` selects it, where there is one (ADR 1007 D3)
    if let Some((table, key)) = path.rsplit_once('.') {
        let zone = format!("{table}.zone");
        if node(sch, &zone)
            .and_then(allowed)
            .is_some_and(|a| a.iter().any(|x| x == key))
        {
            plan.set.push((zone, json!(key)));
        }
    }
    plan.set
        .push((path.to_string(), if is_list { json!(list) } else { json!(list[0]) }));
    plan.named.extend(list.iter().map(|n| Named {
        path: path.to_string(),
        name: n.clone(),
        kinds: kinds.to_vec(),
    }));
    Ok(())
}

/// What switching `f` on writes, for a case with the resolved `settings` and the file's document `raw`: the switch in its
/// on form, the attachments of `regions` and the settings `params`. A setting the file already holds is left out.
pub fn plan_on(
    f: &Feature,
    settings: &Value,
    raw: &Value,
    regions: &Value,
    params: &Map<String, Value>,
) -> Result<Plan, Refusal> {
    let sch = roots(&f.case);
    let sw = &f.switch;
    let given = given_regions(f, regions)?;
    let mut leaf = Vec::new();
    for (k, v) in params {
        leaves(k, v, &mut leaf);
    }
    let mut plan = Plan::default();
    let mut switch_value = None;
    let mut others = Vec::new();
    for (k, v) in leaf {
        if k == sw.path && matches!(sw.off, Off::Value(_)) {
            switch_value = Some(v);
            continue;
        }
        if f.attachments
            .iter()
            .any(|a| a.path == k || entry_in(&a.path, &k).is_some())
        {
            return refuse(&k, "names a region: give it in regions, where it is checked");
        }
        if let Some((key, _)) = &sw.variant {
            if entry_in(&format!("{}.{{name}}.{key}", sw.path), &k).is_some() {
                return refuse(
                    &k,
                    format!("is what makes an entry '{}'; it is set by the call", f.name),
                );
            }
        }
        let inside = |t: &String| k == *t || k.starts_with(&format!("{t}."));
        if !f.settings.iter().any(inside) {
            return refuse(
                &k,
                format!(
                    "is not a setting of '{}' (its tables: {})",
                    f.name,
                    f.settings.join(", ")
                ),
            );
        }
        others.push((k, v));
    }
    match &sw.off {
        Off::Value(off) => {
            let v = match (switch_value, &sw.on) {
                (Some(v), Some(on)) if !same(&v, on) => {
                    return refuse(&sw.path, format!("'{}' is on at {on}, not at {v}", f.name))
                }
                (Some(v), _) if same(&v, off) => {
                    return refuse(&sw.path, format!("{v} is the off value of '{}'", f.name))
                }
                (Some(v), _) => v,
                (None, Some(on)) => on.clone(),
                (None, None) if *off == json!(false) => json!(true),
                (None, None) => match at(settings, &sw.path) {
                    Some(v) if !same(v, off) => v.clone(),
                    _ => {
                        let list: Vec<String> = node(&sch, &sw.path)
                            .and_then(allowed)
                            .map(|a| a.iter().filter(|x| json!(x) != *off).cloned().collect())
                            .unwrap_or_default();
                        return refuse(
                            &sw.path,
                            format!(
                                "'{}' has no single on value: give {} in params (one of: {})",
                                f.name,
                                sw.path,
                                list.join(", ")
                            ),
                        );
                    }
                },
            };
            plan.set.push((sw.path.clone(), v));
        }
        Off::Empty => {
            let mut touched = region_entries(f, settings, &given)?;
            let mine = entries(f, settings);
            let coll = at(settings, &sw.path).and_then(Value::as_object);
            let filled = format!("{}.{{name}}.", sw.path);
            for (k, _) in &others {
                if k.starts_with(&filled) {
                    if touched.is_empty() {
                        return refuse(k, "{name} stands for the entries of regions, and none is given");
                    }
                    continue;
                }
                let e = k
                    .strip_prefix(&format!("{}.", sw.path))
                    .and_then(|r| r.split_once('.'))
                    .map(|(e, _)| e.to_string());
                if let Some(e) = e.filter(|e| !touched.iter().any(|t| t.name == *e) && !mine.contains(e)) {
                    touched.push(Entry {
                        name: e,
                        regions: Vec::new(),
                    });
                }
            }
            if touched.is_empty() && mine.is_empty() {
                return refuse(
                    &sw.path,
                    format!(
                        "'{}' is on with an entry: give regions, or params under {}.<name>",
                        f.name, sw.path
                    ),
                );
            }
            for t in &touched {
                let path = format!("{}.{}", sw.path, t.name);
                if !mine.contains(&t.name) && coll.is_some_and(|c| c.contains_key(&t.name)) {
                    return refuse(&path, format!("this entry is another feature's, not '{}'", f.name));
                }
                if let Some((k, v)) = &sw.variant {
                    plan.set.push((format!("{path}.{k}"), v.clone()));
                }
                for (i, list) in &t.regions {
                    let a = &f.attachments[*i];
                    let p = a.path.replace("{name}", &t.name);
                    if a.path.ends_with("{name}") {
                        if list.len() != 1 || list[0] != t.name {
                            return refuse(&p, "the entry's name is the region's name here");
                        }
                        plan.named.push(Named {
                            path: p,
                            name: t.name.clone(),
                            kinds: a.kinds.clone(),
                        });
                    } else {
                        attach(&sch, &p, &a.kinds, list, &mut plan)?;
                    }
                }
            }
            let all: Vec<(String, Value)> = std::mem::take(&mut others);
            for (k, v) in all {
                if k.starts_with(&filled) {
                    others.extend(touched.iter().map(|t| (k.replace("{name}", &t.name), v.clone())));
                } else {
                    others.push((k, v));
                }
            }
            plan.tables = touched.iter().map(|t| format!("{}.{}", sw.path, t.name)).collect();
        }
        Off::Absent => plan.tables.push(sw.path.clone()),
    }
    if sw.off != Off::Empty {
        for (i, entry, list) in &given {
            let a = &f.attachments[*i];
            let mut paths = Vec::new();
            match (a.path.split_once("{name}"), entry) {
                (None, _) => paths.push((a.path.clone(), list.clone())),
                (Some(_), Some(e)) => paths.push((a.path.replace("{name}", e), list.clone())),
                (Some(_), None) => {
                    paths.extend(list.iter().map(|n| (a.path.replace("{name}", n), vec![n.clone()])));
                }
            }
            for (p, l) in paths {
                if a.path.ends_with("{name}") {
                    plan.named.extend(l.iter().map(|n| Named {
                        path: p.clone(),
                        name: n.clone(),
                        kinds: a.kinds.clone(),
                    }));
                    plan.tables.push(p);
                } else {
                    attach(&sch, &p, &a.kinds, &l, &mut plan)?;
                }
            }
        }
    }
    plan.set.extend(others);
    plan.set.retain(|(k, v)| !at(raw, k).is_some_and(|x| same(x, v)));
    let set = &plan.set;
    plan.tables
        .retain(|t| at(raw, t).is_none() && !set.iter().any(|(k, _)| k.starts_with(&format!("{t}."))));
    Ok(plan)
}

/// `text` with `plan` placed in its own lines and the document it holds; `None` when a part cannot be placed there.
pub fn apply(text: &str, is_json: bool, plan: &Plan) -> Option<(String, Value)> {
    if plan.set.is_empty() && plan.tables.is_empty() {
        return Some((text.to_string(), document(text, is_json)?));
    }
    let mut want = document(text, is_json)?;
    for (k, v) in &plan.set {
        json_set(&mut want, k, v)?;
    }
    for t in &plan.tables {
        json_set(&mut want, t, &json!({}))?;
    }
    let out = if is_json {
        let empty = json!({});
        let sets = plan.set.iter().map(|(k, v)| (k.as_str(), v));
        apply_sets(text, true, sets.chain(plan.tables.iter().map(|t| (t.as_str(), &empty))))?
    } else {
        let mut t = apply_sets(text, false, plan.set.iter().map(|(k, v)| (k.as_str(), v)))?;
        for path in &plan.tables {
            if !t.is_empty() && !t.ends_with('\n') {
                t.push('\n');
            }
            let quoted: Option<Vec<String>> = path.split('.').map(key).collect();
            t.push_str(&format!("\n[{}]\n", quoted?.join(".")));
        }
        t
    };
    (document(&out, is_json)? == want).then_some((out, want))
}

/// A key segment as TOML writes it.
fn key(s: &str) -> Option<String> {
    let bare = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    if s.is_empty() {
        None
    } else if s.bytes().all(bare) {
        Some(s.to_string())
    } else {
        serde_json::to_string(s).ok()
    }
}

/// Take the object member at `path` out of `doc`.
fn remove(doc: &mut Value, path: &str) -> Option<Value> {
    let (table, k) = path.rsplit_once('.').unwrap_or(("", path));
    let mut v = doc;
    for s in table.split('.').filter(|s| !s.is_empty()) {
        v = v.as_object_mut()?.get_mut(s)?;
    }
    v.as_object_mut()?.remove(k)
}

/// The paths switching off removes, none for a switch that is off at a value.
fn removed(f: &Feature, settings: &Value) -> Vec<String> {
    match (&f.switch.off, &f.switch.variant) {
        (Off::Value(_), _) => Vec::new(),
        (Off::Empty, Some(_)) => entries(f, settings)
            .into_iter()
            .map(|n| format!("{}.{n}", f.switch.path))
            .collect(),
        // a settings table beside the switch's means nothing without it ([solid] beside [cosim], ADR 0307) and goes with it
        (Off::Absent, _) => {
            let inside = |t: &String| *t == f.switch.path || t.starts_with(&format!("{}.", f.switch.path));
            let beside = f.settings.iter().filter(|t| !inside(t)).cloned();
            std::iter::once(f.switch.path.clone()).chain(beside).collect()
        }
        _ => vec![f.switch.path.clone()],
    }
}

/// The document `raw` with the feature off: its off value written, or its tables or entries taken out.
pub fn without(f: &Feature, settings: &Value, raw: &Value) -> Value {
    let mut doc = raw.clone();
    if let Off::Value(v) = &f.switch.off {
        if FeatureRegistry::is_on(f, settings) {
            json_set(&mut doc, &f.switch.path, v);
        }
    }
    for p in removed(f, settings) {
        remove(&mut doc, &p);
    }
    doc
}

/// TOML `text` without the tables at `paths` and under them. A comment after a removed table's last key stays: it belongs to
/// what follows. One blank line before each removed header goes with it.
fn without_tables(text: &str, paths: &[String]) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let table = line_tables(&lines);
    let hit = |t: &str| paths.iter().any(|p| t == p || t.starts_with(&format!("{p}.")));
    let mut keep = vec![true; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        let start = i;
        i += 1;
        if table[start].1 != Some(start) {
            continue;
        }
        while i < lines.len() && table[i].1 == Some(start) {
            i += 1;
        }
        if !hit(&table[start].0) {
            continue;
        }
        let last = (start..i).rev().find(|&j| {
            let t = lines[j].trim();
            j == start || !(t.is_empty() || t.starts_with('#')) || toml_line_key(lines[j]).is_some()
        });
        keep[start..=last.unwrap_or(start)].fill(false);
        if start > 0 && keep[start - 1] && lines[start - 1].trim().is_empty() {
            keep[start - 1] = false;
        }
    }
    lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect()
}

/// `text` with the feature in the registry's off form (ADR 1360 D7), and the document it holds; `None` when the file's own
/// lines do not allow it (a table written inline or by dotted keys).
pub fn off_form(text: &str, is_json: bool, f: &Feature, settings: &Value) -> Option<(String, Value)> {
    let raw = document(text, is_json)?;
    let want = without(f, settings, &raw);
    let paths = removed(f, settings);
    let out = match &f.switch.off {
        Off::Value(v) => apply_sets(text, is_json, [(f.switch.path.as_str(), v)])?,
        _ if is_json => serde_json::to_string_pretty(&want).ok()? + "\n",
        _ => without_tables(text, &paths),
    };
    let got = document(&out, is_json)?;
    // a table that only its removed members implied is gone from a TOML text
    let mut wanted = want;
    let mut parent = paths.first().map(String::as_str).unwrap_or_default();
    loop {
        if got == wanted {
            return Some((out, got));
        }
        parent = parent.rsplit_once('.')?.0;
        if at(&wanted, parent)?.as_object()?.is_empty() {
            remove(&mut wanted, parent);
        } else {
            return None;
        }
    }
}

/// What takes the edit `old` to `new` back: the byte range of `new` that differs and the old text there; `None` when that
/// text is over [`MAX_UNDO`] bytes.
pub fn undo_of(old: &str, new: &str) -> Option<Value> {
    let (a, b) = (old.as_bytes(), new.as_bytes());
    let mut p = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    while !old.is_char_boundary(p) || !new.is_char_boundary(p) {
        p -= 1;
    }
    let most = a.len().min(b.len()) - p;
    let mut s = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(most)
        .take_while(|(x, y)| x == y)
        .count();
    while !old.is_char_boundary(a.len() - s) || !new.is_char_boundary(b.len() - s) {
        s -= 1;
    }
    let text = &old[p..a.len() - s];
    (text.len() <= MAX_UNDO).then(|| json!({"at": p, "len": b.len() - s - p, "old": text}))
}

/// `new` with an [`undo_of`] applied; `None` when it does not fit the text.
pub fn undone(new: &str, undo: &Value) -> Option<String> {
    let at = undo["at"].as_u64()? as usize;
    let end = at.checked_add(undo["len"].as_u64()? as usize)?;
    Some(format!(
        "{}{}{}",
        new.get(..at)?,
        undo["old"].as_str()?,
        new.get(end..)?
    ))
}
