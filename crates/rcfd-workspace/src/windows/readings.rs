//! What was read at a place, as a small record of the project (F-1597, ADR 1682): so that a person sees in the windows where
//! a number came from. One file for each reading, `.rcfd/readings/<number>.json`, the last [`KEPT`]. They are no results:
//! nothing else reads them, and a reading that cannot be kept changes no answer. As every file of a project they are
//! untrusted when they are read ([`readings`]).
//!
//! Here are also the means over a section or a patch (D5), which `sample_field` gives for some values of `line`.

use super::*;
use crate::view::live_canvases;
use rcfd_post::derived::cell_at;
use rcfd_post::section::{means, section, Means};
use std::path::{Path, PathBuf};

/// The folder of the readings.
pub const READINGS: &str = ".rcfd/readings";
/// The `format` of a reading's file.
pub const READING_FORMAT: &str = "rcfd-reading";
/// Most readings kept.
pub const KEPT: usize = 50;
/// Most bytes of one.
pub const MAX_BYTES: usize = 64 * 1024;
/// Most characters of a text that is shown from one.
pub const MAX_TEXT: usize = 200;
/// Most sections of one call.
pub const MAX_SECTIONS: usize = 50;
/// The points of all outlines of a reading.
const OUTLINE: usize = 1200;
/// How often the next number is looked for when another writer took it.
const TRIES: usize = 100;

/// Samples of means, the keys that go beside them in the answer, and what the record has more.
type Averaged = (Vec<Value>, Map<String, Value>, Map<String, Value>);

/// The keys of a reading's file.
const KEYS: [&str; 19] = [
    "format", "version", "by", "client", "at", "reason", "run", "field", "unit", "snapshot", "step", "time", "what",
    "samples", "outlines", "window", "probe", "patch", "line",
];
/// The keys of one of its samples.
const SAMPLE: [&str; 16] = [
    "point",
    "cell",
    "value",
    "s",
    "patch",
    "parts",
    "area",
    "mean",
    "rms",
    "min",
    "max",
    "mean_mass",
    "flow",
    "mass_flow",
    "report",
    "report_mean",
];

/// A number with the digits of single precision, enough for an outline.
fn short(x: f64) -> f64 {
    format!("{}", x as f32).parse().unwrap_or(x)
}

/// At most `most` of the points of a closed line, spread evenly.
fn thinned(line: &[V3], most: usize) -> Vec<V3> {
    if line.len() <= most {
        return line.to_vec();
    }
    (0..most).map(|i| line[i * line.len() / most]).collect()
}

/// The outlines of all sections, with at most [`OUTLINE`] points together.
fn outlines(all: &[Vec<Vec<V3>>]) -> Value {
    let each = (OUTLINE / all.len().max(1)).max(3);
    let one = |lines: &Vec<Vec<V3>>| {
        let points: usize = lines.iter().map(Vec::len).sum();
        let mut left = each;
        let mut out = Vec::new();
        for l in lines {
            let most = (l.len() * each / points.max(each)).max(3).min(left);
            if most < 3 {
                break;
            }
            let l = thinned(l, most);
            left -= l.len();
            out.push(l.into_iter().map(|p| p.map(short)).collect::<Vec<_>>());
        }
        out
    };
    json!(all.iter().map(one).collect::<Vec<_>>())
}

/// The folder of the readings of the project at `root`; refused when it, or `.rcfd`, is a link or a junction, by the rule for
/// every path of a project: it may lead to a folder of someone else.
fn folder(root: &Path) -> Result<PathBuf, String> {
    rcfd_project::paths::resolve_in(root, READINGS).map_err(|e| e.to_string())
}

/// The numbers of the files of a folder of readings, in order.
fn numbers(dir: &Path) -> Vec<u64> {
    let mut all: Vec<u64> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| f.file_name().to_str()?.strip_suffix(".json")?.parse().ok())
        .collect();
    all.sort_unstable();
    all
}

/// The newest number, or `None` without a reading.
pub fn newest(root: &Path) -> Option<u64> {
    numbers(&folder(root).ok()?).pop()
}

/// The readings kept in the project at `root`, oldest first, each with its number `n`. A file that is no reading by the
/// rules of ADR 1682 D2 is left out.
pub fn readings(root: &Path) -> Vec<Value> {
    let Ok(dir) = folder(root) else {
        return Vec::new();
    };
    let all = numbers(&dir);
    let last = all.len().saturating_sub(KEPT);
    all[last..].iter().filter_map(|&n| read(&dir, n)).collect()
}

fn read(dir: &Path, n: u64) -> Option<Value> {
    let path = dir.join(format!("{n}.json"));
    let m = std::fs::symlink_metadata(&path).ok()?;
    if !m.is_file() || m.len() > MAX_BYTES as u64 {
        return None;
    }
    let Value::Object(mut o) = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()? else {
        return None;
    };
    good(&o).then(|| {
        o.values_mut().for_each(tidy);
        o.remove("format");
        o.remove("version");
        o.insert("n".into(), json!(n));
        Value::Object(o)
    })
}

/// A text without control characters, at most [`MAX_TEXT`] characters; in lists and objects too.
fn tidy(v: &mut Value) {
    match v {
        Value::String(s) => *s = s.chars().filter(|c| !c.is_control()).take(MAX_TEXT).collect(),
        Value::Array(a) => a.iter_mut().for_each(tidy),
        Value::Object(o) => o.values_mut().for_each(tidy),
        _ => {}
    }
}

/// Whether a file has the form of a reading: known keys, each with a value of its kind.
fn good(o: &Map<String, Value>) -> bool {
    let known = |o: &Map<String, Value>, keys: &[&str]| o.keys().all(|k| keys.contains(&k.as_str()));
    let text = |k: &str| o.get(k).is_some_and(Value::is_string);
    let maybe = |k: &str| o.get(k).is_none_or(Value::is_string);
    let place = |v: &Value| point(Some(v)).is_some();
    let flow = |v: &Value| {
        v.is_null()
            || v.as_object()
                .is_some_and(|f| known(f, &["out", "back"]) && f.values().all(Value::is_number))
    };
    let sample = |v: &Value| {
        v.as_object().is_some_and(|s| {
            known(s, &SAMPLE)
                && s.iter().all(|(k, v)| match k.as_str() {
                    "point" => place(v),
                    "flow" | "mass_flow" => flow(v),
                    "patch" => v.is_string(),
                    "report" | "report_mean" => v.as_object().is_some_and(|r| {
                        known(r, &["name", "value", "unit"]) && r.values().all(|v| v.is_string() || v.is_number())
                    }),
                    _ => v.is_null() || v.is_number(),
                })
        })
    };
    let outline = |v: &Value| {
        let lines = v.as_array().into_iter().flatten();
        v.is_array()
            && lines
                .into_iter()
                .all(|l| l.as_array().is_some_and(|l| l.iter().all(place)))
    };
    let samples = o.get("samples").and_then(Value::as_array);
    let lines = o
        .get("outlines")
        .map(|v| v.as_array().filter(|a| a.iter().all(outline)));
    known(o, &KEYS)
        && o.get("format") == Some(&json!(READING_FORMAT))
        && o.get("version") == Some(&json!(1))
        && ["by", "at", "run", "field", "unit"].into_iter().all(text)
        && ["client", "reason", "window", "probe", "patch"].into_iter().all(maybe)
        && ["snapshot", "step"]
            .iter()
            .all(|k| o.get(*k).is_some_and(Value::is_u64))
        && o.get("time").is_some_and(Value::is_number)
        && matches!(
            o.get("what").and_then(Value::as_str),
            Some("points" | "line" | "plane" | "patch" | "probe")
        )
        && o.get("line").is_none_or(|l| {
            l.as_object()
                .is_some_and(|l| known(l, &["from", "to"]) && l.len() == 2 && l.values().all(place))
        })
        && samples.is_some_and(|s| (1..=probes::MAX_POINTS).contains(&s.len()) && s.iter().all(sample))
        && lines.is_none_or(|l| l.is_some())
}

/// Write `v` under the next free number and take the oldest away that are too many.
fn write(root: &Path, v: &Value) -> Result<(), String> {
    let said = |e: std::io::Error| e.to_string();
    let bytes = v.to_string().into_bytes();
    if bytes.len() > MAX_BYTES {
        return Err("too large".into());
    }
    let dir = folder(root)?;
    std::fs::create_dir_all(&dir).map_err(said)?;
    for _ in 0..TRIES {
        let n = numbers(&dir).pop().unwrap_or(0) + 1;
        match rcfd_project::atomic::write_new(&dir.join(format!("{n}.json")), &bytes) {
            Ok(()) => {
                let all = numbers(&dir);
                for old in &all[..all.len().saturating_sub(KEPT)] {
                    // another writer may have been faster
                    let _ = std::fs::remove_file(dir.join(format!("{old}.json")));
                }
                return Ok(());
            }
            Err(rcfd_project::ProjectError::Exists { .. }) => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("no free number".into())
}

fn numbers_of(m: &Means) -> Value {
    json!({"area": m.area, "mean": m.mean, "rms": m.rms, "min": m.min, "max": m.max})
}

/// Whether `line` asks for means over a section or a patch.
pub(super) fn is_mean(line: Option<&Value>) -> bool {
    line.is_some_and(|l| l.get("mean").is_some() || l.get("patch").is_some())
}

impl Workspace {
    /// The open windows of a scene of `run`, by name, when a Studio lives that shows them; and whether one of them goes to a
    /// new reading (ADR 1682 D3 and amendment 1).
    fn watching(&self, run: &str) -> (Vec<String>, bool) {
        if live_canvases(self.root()) == 0 {
            return (Vec::new(), false);
        }
        // a window of a mesh shows the run it has gone on to
        let Ok(files) = self.window_files().map(|f| self.shown_files(&f)) else {
            return (Vec::new(), false);
        };
        let shows = |o: &Map<String, Value>| {
            let draw = o.get("draw").and_then(Value::as_object);
            !o.contains_key("curve")
                && chart::chart_of(o).is_none()
                && (o["scene"]["run"] == run || draw.is_some_and(|d| d.values().any(|d| d["run"] == run)))
        };
        let names: Vec<String> = open_ones(&files)
            .into_iter()
            .filter(|(_, o)| shows(o))
            .map(|(n, _)| n)
            .collect();
        let stage = self.stage().map(|s| s.0).unwrap_or_default();
        let on = stage.get(stage::FOLLOW) != Some(&json!(false));
        let free = names.iter().any(|n| stage::held(&stage, "camera", n).is_none());
        (names, on && free)
    }

    /// The answer `v` of a reading of a run leaves its trace: a record, and in the answer the windows that show it. `extra`
    /// is what the record has beside the answer.
    pub(super) fn leave(&self, by: &str, reason: Option<String>, extra: Map<String, Value>, v: &Value) -> Value {
        let mut out = Map::new();
        let run = v["run"].as_str().unwrap_or_default();
        let (windows, follows) = self.watching(run);
        if !windows.is_empty() {
            out.insert("followed".into(), json!(follows));
        }
        out.insert("windows".into(), json!(windows));
        // a project that never had a window has nobody who looks
        if self.root().join(DIR).is_dir() && (self.read_only || self.record(by, reason, extra, v).is_err()) {
            out.insert("kept".into(), json!(false));
        }
        Value::Object(out)
    }

    fn record(&self, by: &str, reason: Option<String>, extra: Map<String, Value>, v: &Value) -> Result<(), String> {
        let mut o = Map::from_iter([
            ("format".to_string(), json!(READING_FORMAT)),
            ("version".into(), json!(1)),
            ("by".into(), json!(by)),
            ("at".into(), json!(rcfd_project::time::now())),
        ]);
        if let Some(a) = self.actor() {
            o.insert("client".into(), json!(a.client));
        }
        if let Some(r) = reason {
            o.insert("reason".into(), json!(r));
        }
        for k in ["run", "field", "unit", "snapshot", "step", "time"] {
            o.insert(k.into(), v[k].clone());
        }
        if let Some(s) = v["samples"].as_array() {
            let short = |s: &Value| {
                let of = s.as_object().into_iter().flatten();
                Value::Object(
                    of.filter(|(k, _)| SAMPLE.contains(&k.as_str()))
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect(),
                )
            };
            o.insert("samples".into(), s.iter().map(short).collect());
        }
        o.extend(extra);
        let mut o = Value::Object(o);
        if o.to_string().len() > MAX_BYTES {
            if let Some(o) = o.as_object_mut() {
                o.remove("outlines");
            }
        }
        write(self.root(), &o)
    }

    /// A probe placed or moved is a reading too.
    pub(super) fn leave_probe(&self, reason: Option<String>, v: &Value) {
        if !matches!(v["did"].as_str(), Some("placed" | "changed")) || !v["value"].is_number() {
            return;
        }
        let extra = Map::from_iter([
            ("what".to_string(), json!("probe")),
            ("window".into(), v["window"].clone()),
            ("probe".into(), v["probe"].clone()),
            (
                "samples".into(),
                json!([{"point": v["point"], "cell": v["cell"], "value": v["value"]}]),
            ),
        ]);
        self.leave("place_probe", reason, extra, v);
    }

    /// The readings of the runs that window `o` shows, oldest first, for `list_windows` with `readings` (D4). `at` gives the
    /// snapshot shown of a run.
    pub(super) fn readings_in(
        &self,
        o: &Map<String, Value>,
        mut at: impl FnMut(&str) -> Option<usize>,
    ) -> Option<Vec<Value>> {
        if !is(o, "open") || o.contains_key("curve") || o.contains_key("chart") {
            return None;
        }
        let draw = o.get("draw").and_then(Value::as_object);
        let of = draw.into_iter().flat_map(|d| d.values()).chain([&o["scene"]]);
        let runs: std::collections::BTreeSet<&str> = of.filter_map(|v| v["run"].as_str()).collect();
        let mut all: Vec<Value> = runs
            .into_iter()
            .flat_map(|r| self.readings_at(r, at(r).unwrap_or(0)))
            .collect();
        all.sort_by_key(|r| r["n"].as_u64());
        Some(all)
    }

    /// The readings of `run` for a window that shows its snapshot `i` (D6): as they are kept, a patch with `draw`, its
    /// surface at `i`, and when the mesh moves with `there: false` at a point that is outside the mesh then, and without an
    /// outline of another time.
    pub fn readings_at(&self, run: &str, i: usize) -> Vec<Value> {
        let mut all: Vec<Value> = readings(self.root()).into_iter().filter(|r| r["run"] == run).collect();
        for v in all.iter_mut().filter(|v| v["what"] == "patch") {
            let scene = json!({"run": run, "objects": {"reading": {"show": "surface", "patch": v["patch"]}}});
            let draw = self.redrawn(&scene, "reading", &json!({}), i);
            if draw["behind"].is_null() {
                v["draw"] = draw;
            }
        }
        let reader = || Reader::open(&self.project().run_dir(run).ok()?.join("fields")).ok();
        let Some(mut r) = reader().filter(|r| r.moves() && i < r.snapshots().len()) else {
            return all;
        };
        let Ok(mesh) = self.stored_mesh(run, &mut r, i) else {
            return all;
        };
        for v in &mut all {
            if v["snapshot"] != json!(i) {
                if let Some(o) = v.as_object_mut() {
                    o.remove("outlines");
                }
            }
            // a probe goes its own way (ADR 1667), and a patch is drawn where it is
            if !matches!(v["what"].as_str(), Some("points" | "line")) {
                continue;
            }
            for s in v["samples"].as_array_mut().into_iter().flatten() {
                if point(s.get("point")).is_some_and(|q| cell_at(&mesh, q).is_none()) {
                    s["there"] = json!(false);
                }
            }
        }
        all
    }

    /// The samples of `line: {from, to, n, mean: "plane"}` or `{patch}` (D5) of `field` at snapshot `i`, the keys that go
    /// beside them, and what the record has more.
    pub(super) fn mean_samples(
        &self,
        id: &str,
        st: &mut Stored,
        (i, field): (usize, &str),
        line: &Value,
    ) -> Result<Averaged, RpcError> {
        let mut out = Issues::new();
        let known: &[&str] = if line.get("patch").is_some() {
            &["patch"]
        } else {
            &["from", "to", "n", "mean"]
        };
        for k in line.as_object().into_iter().flat_map(Map::keys) {
            if !known.contains(&k.as_str()) {
                let m = format!("does not go with {}", known[known.len() - 1]);
                issue(&mut out, format!("line.{k}"), m, Some(json!(known)));
            }
        }
        if !out.is_empty() {
            return Err(refused(&out));
        }
        match line.get("patch") {
            Some(p) => self.over_patch(id, st, (i, field), p),
            None => self.over_planes(id, st, (i, field), line),
        }
    }

    fn over_planes(
        &self,
        id: &str,
        st: &mut Stored,
        (i, field): (usize, &str),
        line: &Value,
    ) -> Result<Averaged, RpcError> {
        let mut out = Issues::new();
        if line["mean"] != "plane" {
            let m = format!("{} is no mean along a line", line["mean"]);
            issue(&mut out, "line.mean", m, Some(json!(["plane"])));
        }
        let n = line["n"].as_u64().filter(|n| (2..=MAX_SECTIONS as u64).contains(n));
        if n.is_none() {
            issue(
                &mut out,
                "line.n",
                format!("is a whole number from 2 to {MAX_SECTIONS} with mean"),
                None,
            );
        }
        let (a, b) = (point(line.get("from")), point(line.get("to")));
        for (k, p) in [("from", a), ("to", b)] {
            if p.is_none() {
                issue(
                    &mut out,
                    format!("line.{k}"),
                    "is [x, y, z] of finite numbers (m)",
                    None,
                );
            }
        }
        if a.is_some() && a == b {
            issue(
                &mut out,
                "line.to",
                "is the same place as from: the line has no direction",
                None,
            );
        }
        let (Some(a), Some(b), Some(n), true) = (a, b, n, out.is_empty()) else {
            return Err(refused(&out));
        };
        let read = |e: String| err(INTERNAL, format!("run {id}: {e}"));
        let normal = unit(sub(b, a));
        let (along, places) = rcfd_post::derived::line_points(a, b, n as usize);
        let density = self.density(id, st);
        let (mut samples, mut lines) = (Vec::new(), Vec::new());
        for (k, (s, q)) in along.into_iter().zip(places).enumerate() {
            rcfd_api::cancel::step(k);
            let mut v = json!({"point": q, "s": s});
            let Some(cut) = section(&st.mesh, q, normal).map_err(|e| read(e.to_string()))? else {
                v["parts"] = json!(0);
                samples.push(v);
                lines.push(Vec::new());
                continue;
            };
            let cells = cut.cells();
            let mut own = cells.clone();
            own.sort_unstable();
            own.dedup();
            let mut of = |f: &str| -> Result<Vec<f64>, RpcError> {
                let v = probes::cell_values(&mut st.reader, i, f, &own).map_err(read)?;
                Ok(cells
                    .iter()
                    .map(|c| v[own.binary_search(c).unwrap_or_default()])
                    .collect())
            };
            let values = of(field)?;
            // a value that is not finite has no mean
            if let Ok(m) = cut.means(&values) {
                v = merged(v, numbers_of(&m));
            }
            v["parts"] = json!(cut.parts);
            if density.velocity {
                let (x, y) = (of("ux")?, of("uy")?);
                let z = if density.three_d { of("uz")? } else { vec![0.0; x.len()] };
                let u: Vec<V3> = (0..x.len()).map(|k| [x[k], y[k], z[k]]).collect();
                let flow = cut.flow(&u, None, &values);
                v["flow"] = json!({"out": flow.out, "back": flow.back});
                let rho = match density.constant {
                    _ if density.stored => Some(of("rho")?),
                    Some(rho) => Some(vec![rho; cells.len()]),
                    None => None,
                };
                let mass = rho.map(|rho| cut.flow(&u, Some(&rho), &values));
                v["mass_flow"] = mass.map_or(Value::Null, |m| json!({"out": m.out, "back": m.back}));
                v["mean_mass"] = json!(mass.and_then(|m| m.mean));
            }
            samples.push(v);
            lines.push(cut.outline());
        }
        let beside = json!({"mean": "plane", "from": "cells", "flow_unit": "m3/s", "mass_flow_unit": "kg/s"});
        let extra = json!({"what": "plane", "outlines": outlines(&lines), "line": {"from": a, "to": b}});
        Ok((samples, object(beside), object(extra)))
    }

    fn over_patch(
        &self,
        id: &str,
        st: &mut Stored,
        (i, field): (usize, &str),
        patch: &Value,
    ) -> Result<Averaged, RpcError> {
        let read = |e: String| err(INTERNAL, format!("run {id}: {e}"));
        let mesh = st.mesh.clone();
        let faces = patch.as_str().and_then(|p| surfaces::faces(&mesh, p));
        let Some(faces) = faces.filter(|f| !f.is_empty()) else {
            let full = |n: &&str| surfaces::faces(&mesh, n).is_some_and(|f| !f.is_empty());
            let names: Vec<&str> = surfaces::names(&mesh).into_iter().filter(full).collect();
            let mut out = Issues::new();
            let why = self.no_names(&json!(id));
            let m = format!("{patch} is not a patch with faces of the run's mesh{why}");
            issue(&mut out, "line.patch", m, Some(json!(names)));
            return Err(refused(&out));
        };
        let name = patch.as_str().unwrap_or_default();
        let cells: Vec<usize> = faces.iter().map(|&f| mesh.owner()[f]).collect();
        let values = probes::cell_values(&mut st.reader, i, field, &cells).map_err(read)?;
        let areas: Vec<f64> = faces.iter().map(|&f| norm(mesh.face_area_vectors()[f])).collect();
        // the label stands on the face nearest to the middle
        let total: f64 = areas.iter().sum();
        let c = mesh.face_centres();
        let middle = [0, 1, 2].map(|k| faces.iter().zip(&areas).map(|(&f, a)| c[f][k] * a).sum::<f64>() / total);
        let far = |f: usize| norm(sub(c[f], middle));
        let label = faces
            .iter()
            .copied()
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .map(|f| c[f]);
        let mut v = json!({"patch": name, "point": label});
        if let Ok(m) = means(&values, &areas) {
            v = merged(v, numbers_of(&m));
        }
        let step = st.reader.snapshots()[i].step;
        let (flow, mean) = self.patch_reports(id, name, field, step);
        for (k, r) in [("report", flow), ("report_mean", mean)] {
            if let Some(r) = r {
                v[k] = r;
            }
        }
        let beside = json!({"mean": "patch", "from": "cells"});
        let extra = json!({"what": "patch", "patch": name});
        Ok((vec![v], object(beside), object(extra)))
    }

    /// What is known of the flow of run `id`.
    fn density(&self, id: &str, st: &Stored) -> Density {
        let fields = st.cell_fields();
        let stored = fields.contains(&"rho");
        let case = || {
            let dir = self.project().run_dir(id).ok()?;
            let case = self.settings_of(id, &dir)?;
            // the density of a gas is not one number, and two fluids have two
            let one = case.get("fluid.density").ok()? == json!("constant")
                && case.get("multiphase.enabled").ok()? != json!(true)
                && case.get("solver.algorithm").ok()? != json!("compressible");
            case.get("physics.rho").ok()?.as_f64().filter(|_| one)
        };
        Density {
            velocity: st.has_velocity(),
            three_d: fields.contains(&"uz"),
            stored,
            constant: if stored { None } else { case() },
        }
    }
}

struct Density {
    velocity: bool,
    three_d: bool,
    /// The run stores `rho`.
    stored: bool,
    constant: Option<f64>,
}

fn object(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(o) => o,
        _ => Map::new(),
    }
}

fn merged(a: Value, b: Value) -> Value {
    let mut a = object(a);
    a.extend(object(b));
    Value::Object(a)
}
