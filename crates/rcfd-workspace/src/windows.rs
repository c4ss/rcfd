//! Named Studio windows, each with one scene (F-1421, ADR 1533): which windows are open, their place, their pin, their
//! scene and the camera the engine worked out are files of the project, `.rcfd/windows/<name>.json` ([`DIR`]); a Studio
//! reads them ([`Workspace::list_windows`]) and draws them. The tools `open_window`, `change_scene`, `close_window` and
//! `list_windows` and the commands `rcfd project window-*` are the methods here. The pin is the person's: it is set by
//! [`Workspace::pin_window`], which is no tool, and a pinned window is not closed by [`Workspace::close_window`].
//!
//! A scene is checked against the project before anything is written. A refusal has the key of each wrong value, the
//! reason and, where there is a list or an interval, what is possible (`data.errors[].possible`). A change is worked out
//! without the lock and written under it if the folder is as it was, otherwise worked out again ([`Workspace::commit`]).
//!
//! Probes, the window of their curves and what is shown while a run computes are in [`probes`] (F-1422, ADR 1543); the
//! clock, the place selected and the controls the person holds in [`stage`] (F-1423, ADR 1552); the window of a chart, which
//! shows a run while it computes, in [`chart`] (F-1532, ADR 1637).

pub mod chart;
pub mod mesh;
pub mod probes;
pub mod readings;
pub mod stage;

use crate::view::{live_canvases, MAX_ERRORS};
use crate::{derive, err, journal, project_error, surfaces, RpcError, Workspace};
use crate::{BAD_STATE, CONFLICT, INTERNAL, NOT_FOUND, PARAMS, REFUSED, VALIDATION};
use rcfd_mesh::Mesh;
use rcfd_project::records::hash_bytes;
use rcfd_tsstore::{Location, Reader, STORE_FILE};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// The folder of the window files.
pub const DIR: &str = ".rcfd/windows";
/// The `format` of a window file.
pub const FORMAT: &str = "rcfd-window";
/// The version of a window file and of a scene.
pub const VERSION: u64 = 1;
/// Most windows open at a time (F-1421).
pub const MAX_OPEN: usize = 4;
/// Most objects of a scene (ADR 1533 D3).
pub const MAX_OBJECTS: usize = 16;
/// Longest name of a window or an object, in characters.
pub const MAX_NAME: usize = 32;
/// The keys of a scene.
pub const SCENE_KEYS: [&str; 7] = ["version", "run", "objects", "camera", "chart", "mesh", "follow"];
/// The kinds of object (`show`).
pub const SHOWS: [&str; 4] = ["surface", "cut", "iso", "streamlines"];
/// The places of a window.
pub const PLACES: [&str; 6] = ["left", "right", "top-left", "top-right", "bottom-left", "bottom-right"];
/// The places a window without one takes, the first that is free.
const CORNERS: [&str; 4] = ["top-right", "bottom-right", "top-left", "bottom-left"];
/// The sides a camera can look from (`camera.from`): the side the eye is on.
pub const SIDES: [&str; 13] = [
    "three-quarter",
    "x",
    "-x",
    "y",
    "-y",
    "z",
    "-z",
    "above",
    "below",
    "upstream",
    "downstream",
    "upstream-above",
    "downstream-above",
];
/// The field of view of a scene's camera, degrees (the field view's).
pub const FOV: f64 = 30.0;
/// The margin around the framed objects (the field view's `FRAME_MARGIN`).
pub const MARGIN: f64 = 1.08;
/// Where the eye is for `three-quarter`: against the field view's `THREE_QUARTER` direction.
const THREE_QUARTER: [f64; 3] = [1.0, -1.6, 1.1];
/// The part of the way up the eye is moved for `upstream-above` and `downstream-above`.
const ABOVE: f64 = 0.6;
/// Seeds of streamlines that name none.
const SEEDS: u64 = 10;
/// How often a change is worked out again when another writer was faster.
const TRIES: usize = 5;

/// The journal kinds of the windows.
pub const WINDOW_OPENED: &str = "window_opened";
/// See [`WINDOW_OPENED`].
pub const WINDOW_CHANGED: &str = "window_changed";
/// See [`WINDOW_OPENED`].
pub const WINDOW_CLOSED: &str = "window_closed";
/// See [`WINDOW_OPENED`].
pub const WINDOW_PINNED: &str = "window_pinned";

/// One wrong value: its key, why, and what is possible.
#[derive(Debug, Clone)]
struct Issue {
    key: String,
    reason: String,
    possible: Option<Value>,
}

type Issues = Vec<Issue>;

fn issue(out: &mut Issues, key: impl Into<String>, reason: impl Into<String>, possible: Option<Value>) {
    out.push(Issue {
        key: key.into(),
        reason: reason.into(),
        possible,
    });
}

fn refused(issues: &[Issue]) -> RpcError {
    let list: Vec<Value> = issues
        .iter()
        .take(MAX_ERRORS)
        .map(|i| {
            let mut m = json!({"key": i.key, "reason": i.reason});
            if let Some(p) = &i.possible {
                m["possible"] = p.clone();
            }
            m
        })
        .collect();
    let first = &issues[0];
    let possible = first
        .possible
        .as_ref()
        .map(|p| format!(" (possible: {})", words(p)))
        .unwrap_or_default();
    RpcError {
        code: VALIDATION,
        message: format!("{}: {}{possible}", first.key, first.reason),
        data: Some(json!({"errors": list, "errors_total": issues.len()})),
    }
}

/// A list or an interval in words.
fn words(p: &Value) -> String {
    match p {
        Value::Array(a) => a
            .iter()
            .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string))
            .collect::<Vec<_>>()
            .join(", "),
        Value::Object(o) if o.contains_key("above") => format!("above {} and below {}", o["above"], o["below"]),
        other => other.to_string(),
    }
}

fn between(lo: f64, hi: f64) -> Value {
    json!({"above": lo, "below": hi})
}

fn known_keys(o: &Map<String, Value>, allowed: &[&str], at: &str, out: &mut Issues) {
    for k in o.keys().filter(|k| !allowed.contains(&k.as_str())) {
        issue(out, format!("{at}.{k}"), "is not a key here", Some(json!(allowed)));
    }
}

/// Whether `s` is a name of an object: letters, digits, `_` and `-`.
fn good_name(s: &str) -> bool {
    (1..=MAX_NAME).contains(&s.chars().count()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Whether `s` is a name of a window, which is a file name on every system: lower case, not beginning with `-`.
fn good_window(s: &str) -> bool {
    const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];
    let device = |s: &str| {
        DEVICES.contains(&s)
            || (s.len() == 4 && (s.starts_with("com") || s.starts_with("lpt")) && s.as_bytes()[3].is_ascii_digit())
    };
    good_name(s) && !s.starts_with('-') && !s.chars().any(|c| c.is_ascii_uppercase()) && !device(s)
}

fn window_arg(args: &Value) -> Result<String, RpcError> {
    match args.get("window").and_then(Value::as_str) {
        Some(s) if good_window(s) => Ok(s.to_string()),
        Some(s) => Err(err(
            PARAMS,
            format!("window '{s}': a name is 1 to {MAX_NAME} lower-case letters, digits, '_' and '-', not beginning with '-'"),
        )),
        None => Err(err(PARAMS, "missing 'window', the name of the window")),
    }
}

fn args_known(args: &Value, allowed: &[&str]) -> Result<(), RpcError> {
    match args.as_object() {
        None if args.is_null() => Ok(()),
        None => Err(err(PARAMS, "the arguments must be an object")),
        Some(o) => match o.keys().find(|k| !allowed.contains(&k.as_str())) {
            Some(k) => Err(err(
                PARAMS,
                format!("unknown argument '{k}' (possible: {})", allowed.join(", ")),
            )),
            None => Ok(()),
        },
    }
}

fn place_arg(args: &Value) -> Result<Option<String>, RpcError> {
    match args.get("place") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_str() {
            Some(p) if PLACES.contains(&p) => Ok(Some(p.to_string())),
            _ => {
                let mut i = Issues::new();
                issue(&mut i, "place", format!("{v} is not a place"), Some(json!(PLACES)));
                Err(refused(&i))
            }
        },
    }
}

// ---- vectors

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn along(a: V3, b: V3, s: f64) -> V3 {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}
fn norm(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn unit(a: V3) -> V3 {
    let n = norm(a);
    [a[0] / n, a[1] / n, a[2] / n]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn point(v: Option<&Value>) -> Option<V3> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    let p: Vec<f64> = a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
    (p.len() == 3).then(|| [p[0], p[1], p[2]])
}

/// The up of a camera that looks along `d`: z, or y when it looks along z.
fn up_for(d: V3) -> V3 {
    let d = unit(d);
    if d[0].hypot(d[1]) < 1e-3 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// The camera that has the box `lo` to `hi` in view from the side `dir` (ADR 1533 D4).
fn framed(lo: V3, hi: V3, dir: V3) -> Value {
    let target = [0, 1, 2].map(|k| 0.5 * (lo[k] + hi[k]));
    let r = match 0.5 * norm(sub(hi, lo)) {
        r if r > 0.0 => r,
        _ => 1.0,
    };
    let distance = MARGIN * r / (FOV.to_radians() / 2.0).sin();
    let eye = along(target, unit(dir), distance);
    json!({"eye": eye, "target": target, "up": up_for(dir), "fov": FOV})
}

// ---- what a run stores

/// A stored snapshot of a run, the last unless another is asked for.
struct Stored {
    reader: Reader,
    last: usize,
    mesh: Arc<Mesh>,
    /// Name, unit, whether it is a field of the cells.
    fields: Vec<(String, String, bool)>,
}

impl Stored {
    fn cell_fields(&self) -> Vec<&str> {
        self.fields.iter().filter(|f| f.2).map(|f| f.0.as_str()).collect()
    }
    fn unit(&self, field: &str) -> String {
        if field == "speed" {
            return "m/s".into();
        }
        self.fields
            .iter()
            .find(|f| f.0 == field)
            .map(|f| f.1.clone())
            .unwrap_or_default()
    }
    fn has_velocity(&self) -> bool {
        let c = self.cell_fields();
        c.contains(&"ux") && c.contains(&"uy")
    }
    fn values(&mut self, field: &str) -> Result<Vec<f64>, String> {
        self.reader.read_field(self.last, field).map_err(|e| e.to_string())
    }
}

/// What every kind of object may have: its range, and whether its cells' edges are drawn.
fn look(o: &Map<String, Value>, here: &str, out: &mut Issues) -> (Option<[f64; 2]>, Option<bool>) {
    let k = |s: &str| format!("{here}.{s}");
    let range = o.get("range").and_then(|r| {
        let p = r.as_array().filter(|a| a.len() == 2);
        let p = p.and_then(|a| Some((a[0].as_f64()?, a[1].as_f64()?)));
        match p {
            Some((lo, hi)) if lo < hi => Some([lo, hi]),
            _ => {
                let reason = format!("{r} is not [low, high] with low below high");
                issue(out, k("range"), reason, None);
                None
            }
        }
    });
    if let Some(a) = o.get("opacity") {
        if !a.as_f64().is_some_and(|x| x > 0.0 && x <= 1.0) {
            issue(out, k("opacity"), format!("{a} is not above 0 and at most 1"), None);
        }
    }
    let edges = o.get("edges");
    if edges.is_some_and(|e| !e.is_boolean()) {
        issue(out, k("edges"), format!("{} is not true or false", o["edges"]), None);
    }
    (range, edges.and_then(Value::as_bool))
}

/// The coordinate of the plane of a cut, inside `mesh` when there is one.
fn plane(o: &Map<String, Value>, mesh: Option<&Mesh>, here: &str, out: &mut Issues) -> Option<f64> {
    let k = |s: &str| format!("{here}.{s}");
    let axis = ["x", "y", "z"].iter().position(|a| o.get("axis") == Some(&json!(a)));
    if axis.is_none() {
        let v = o.get("axis").cloned().unwrap_or(Value::Null);
        issue(
            out,
            k("axis"),
            format!("{v} is not an axis"),
            Some(json!(["x", "y", "z"])),
        );
    }
    let x = o.get("at").and_then(Value::as_f64);
    if let (Some(a), Some(mesh)) = (axis, mesh) {
        let (lo, hi) = box_of(mesh.points().iter().copied()).unwrap_or_default();
        if !x.is_some_and(|x| x > lo[a] && x < hi[a]) {
            let v = o.get("at").cloned().unwrap_or(Value::Null);
            issue(
                out,
                k("at"),
                format!("{v} is not a coordinate (m) inside the mesh"),
                Some(between(lo[a], hi[a])),
            );
        }
    } else if x.is_none() {
        issue(out, k("at"), "is required: the coordinate of the plane (m)", None);
    }
    x
}

/// Say in `draw` that `n` edges are drawn, or that they are too many (ADR 1681 D4).
fn say_edges(draw: &mut Value, n: usize) {
    let k = if n <= derive::MAX_EDGES { "edges" } else { "edges_over" };
    draw[k] = json!(n);
}

/// The file name of a window.
fn rel(name: &str) -> String {
    format!("{DIR}/{name}.json")
}

/// The window files as they are: name and bytes.
type Files = BTreeMap<String, Vec<u8>>;
/// Windows by name, as read.
type Named = Vec<(String, Map<String, Value>)>;

/// What a command does to its window.
struct Plan {
    /// The new file; `None` leaves it as it is.
    file: Option<Map<String, Value>>,
    /// The journal kind and the fields of its line; `None` writes none.
    line: Option<(&'static str, Value)>,
    /// The answer.
    answer: Value,
}

/// A window file as a JSON object, or its key and what is wrong with it.
fn read_file(name: &str, bytes: &[u8]) -> Result<Map<String, Value>, RpcError> {
    let bad = |key: &str, reason: String, possible: Option<Value>| {
        let mut i = Issues::new();
        issue(&mut i, format!("{}: {key}", rel(name)), reason, possible);
        refused(&i)
    };
    let v: Value = serde_json::from_slice(bytes).map_err(|e| bad("file", format!("does not read: {e}"), None))?;
    let Value::Object(o) = v else {
        return Err(bad("file", "is not an object".into(), None));
    };
    if o.get("format") != Some(&json!(FORMAT)) {
        return Err(bad("format", "is not that of a window".into(), Some(json!([FORMAT]))));
    }
    for (at, v) in [
        ("version", o.get("version")),
        ("scene.version", o.get("scene").and_then(|s| s.get("version"))),
    ] {
        if v != Some(&json!(VERSION)) {
            let v = v.cloned().unwrap_or(Value::Null);
            return Err(bad(
                at,
                format!("{v} is not read by this engine"),
                Some(json!([VERSION])),
            ));
        }
    }
    let object = |k: &str| o.get(k).is_some_and(Value::is_object);
    let flag = |k: &str| o.get(k).is_some_and(Value::is_boolean);
    for (k, ok) in [
        ("open", flag("open")),
        ("pinned", flag("pinned")),
        (
            "place",
            o.get("place")
                .and_then(Value::as_str)
                .is_some_and(|p| PLACES.contains(&p)),
        ),
        ("scene.objects", o["scene"].get("objects").is_some_and(Value::is_object)),
        ("view", object("view")),
        ("draw", object("draw")),
    ] {
        if !ok {
            return Err(bad(k, "is missing or not of its form".into(), None));
        }
    }
    Ok(o)
}

fn is(o: &Map<String, Value>, k: &str) -> bool {
    o.get(k) == Some(&Value::Bool(true))
}

fn names_of(files: &Files) -> Vec<&String> {
    files.keys().collect()
}

/// The names of the open windows. A file that does not read counts as none.
fn open_ones(files: &Files) -> Named {
    files
        .iter()
        .filter_map(|(n, b)| Some((n.clone(), read_file(n, b).ok()?)))
        .filter(|(_, o)| is(o, "open"))
        .collect()
}

/// The dotted keys in which two objects differ, `at` in front.
fn differ(old: &Value, new: &Value, at: &str) -> Vec<String> {
    let empty = Map::new();
    let (a, b) = (old.as_object().unwrap_or(&empty), new.as_object().unwrap_or(&empty));
    let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| format!("{at}.{k}"))
        .collect()
}

impl Workspace {
    /// The answer of window tool `name`; `None` if it is none.
    pub fn window_tool(&self, name: &str, args: &Value) -> Option<Result<Value, RpcError>> {
        Some(match name {
            "open_window" => self.open_window(args),
            "change_scene" => self.change_scene(args),
            "close_window" => self.close(args, true),
            "list_windows" => self.list_windows(args),
            "place_probe" => self.place_probe(args),
            "sample_field" => self.sample_field(args),
            "seek" => self.seek(args, false),
            "play" => self.play(args, false),
            "take_control" => self.take_control(args),
            _ => return None,
        })
    }

    /// The answers of the window tools that only read, without `value_state` (F-1456).
    pub(crate) fn unmarked_window(&self, name: &str, args: &Value) -> Option<Result<Value, RpcError>> {
        match name {
            "list_windows" => Some(self.listed(args)),
            "sample_field" => Some(self.sampled(args)),
            _ => None,
        }
    }

    fn window_files(&self) -> Result<Files, RpcError> {
        let io = |e: std::io::Error| err(INTERNAL, format!("{DIR}: {e}"));
        let mut out = Files::new();
        let rd = match std::fs::read_dir(self.root().join(DIR)) {
            Ok(rd) => rd,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
            Err(e) => return Err(io(e)),
        };
        for f in rd {
            let f = f.map_err(io)?.file_name();
            let Some(name) = f
                .to_str()
                .and_then(|n| n.strip_suffix(".json"))
                .filter(|n| good_window(n))
            else {
                continue;
            };
            let bytes = rcfd_project::atomic::read(&self.root().join(rel(name))).map_err(project_error)?;
            out.insert(name.to_string(), bytes);
        }
        Ok(out)
    }

    /// Work out a change of window `name` from the files as they are, and write it if they still are so under the lock.
    fn commit(
        &self,
        who: &str,
        name: &str,
        reason: Option<String>,
        plan: impl Fn(&Files) -> Result<Plan, RpcError>,
    ) -> Result<Value, RpcError> {
        for _ in 0..TRIES {
            // who holds which control is part of what the plan is made from
            let stage = self.stage_bytes()?;
            let files = self.window_files()?;
            let p = plan(&files)?;
            let mut answer = p.answer;
            answer["window"] = json!(name);
            answer["path"] = json!(rel(name));
            if p.file.is_some() || p.line.is_some() {
                rcfd_api::cancel::begin_write();
                std::fs::create_dir_all(self.root().join(DIR)).map_err(|e| err(INTERNAL, format!("{DIR}: {e}")))?;
                let _held = rcfd_project::atomic::lock_edit(self.root(), DIR, who).map_err(project_error)?;
                let now = self.window_files()?;
                if now != files || self.stage_bytes()? != stage {
                    continue;
                }
                let mut bytes = files.get(name).cloned().unwrap_or_default();
                if let Some(mut f) = p.file {
                    f.insert("format".into(), json!(FORMAT));
                    f.insert("version".into(), json!(VERSION));
                    f.insert("name".into(), json!(name));
                    f.insert("changed".into(), json!(rcfd_project::time::now()));
                    f.remove("actor");
                    f.remove("reason");
                    f.extend(self.origin(who, reason.clone()).fields());
                    bytes = serde_json::to_vec_pretty(&Value::Object(f)).map_err(|e| err(INTERNAL, e.to_string()))?;
                    rcfd_project::atomic::atomic_write(&self.root().join(rel(name)), &bytes).map_err(project_error)?;
                }
                if let Some((kind, Value::Object(mut line))) = p.line {
                    line.insert("window".into(), json!(name));
                    line.insert("path".into(), json!(rel(name)));
                    line.insert("hash".into(), json!(hash_bytes(&bytes)));
                    journal::append(self.root(), kind, &self.origin(who, reason.clone()), line);
                }
            }
            let files = self.window_files()?;
            answer["hash"] = json!(files.get(name).map(|b| hash_bytes(b)));
            answer["open"] = json!(open_ones(&files).into_iter().map(|(n, _)| n).collect::<Vec<_>>());
            answer["studios"] = json!(live_canvases(self.root()));
            self.add_studio_note(&mut answer);
            return Ok(answer);
        }
        Err(err(
            CONFLICT,
            format!(
                "window '{name}': another client changed the windows at the same time; nothing was written, call again"
            ),
        ))
    }

    fn window_of(&self, files: &Files, name: &str) -> Result<Map<String, Value>, RpcError> {
        match files.get(name) {
            Some(b) => read_file(name, b),
            None => Err(RpcError {
                code: NOT_FOUND,
                message: if files.is_empty() {
                    format!("no window '{name}': the project has none; open_window makes one with a scene")
                } else {
                    let have: Vec<&str> = files.keys().map(String::as_str).collect();
                    format!("no window '{name}' (possible: {})", have.join(", "))
                },
                data: Some(json!({"possible": names_of(files)})),
            }),
        }
    }

    /// `open_window {window, scene?, place?, reason?}` (ADR 1533 D5): make, bring back or reuse a window.
    pub fn open_window(&self, args: &Value) -> Result<Value, RpcError> {
        args_known(args, &["window", "scene", "place", "reason"])?;
        let name = window_arg(args)?;
        let reason = journal::reason_arg(args)?;
        let place = place_arg(args)?;
        let scene = args.get("scene").filter(|s| !s.is_null());
        let opened = rcfd_project::time::now();
        // checked once, not again when another writer was faster
        let checked = scene.map(|s| self.check_scene(s)).transpose()?;
        self.commit("open_window", &name, reason, |files| {
            let old = match files.get(&name) {
                Some(b) => Some(read_file(&name, b)?),
                None => None,
            };
            let was_open = old.as_ref().is_some_and(|o| is(o, "open"));
            let others = self.room(files, &name, was_open)?;
            let mut file = match (&old, &checked) {
                (None, None) => {
                    let mut i = Issues::new();
                    issue(
                        &mut i,
                        "scene",
                        format!("is required: '{name}' is a new window"),
                        Some(json!(names_of(files))).filter(|v| v != &json!([])),
                    );
                    return Err(refused(&i));
                }
                (o, _) => o.clone().unwrap_or_default(),
            };
            self.studio_open()?;
            let (stage, _) = self.stage()?;
            if was_open && place.as_ref().is_some_and(|p| file.get("place") != Some(&json!(p))) {
                stage::guard(&stage, "window", &name)?;
            }
            let before = file.clone();
            let mut gone = Map::new();
            if let Some(c) = &checked {
                file.extend(c.clone());
                file.remove("curve");
                file.remove("since");
                if c["scene"].get("mesh").is_some() {
                    // the runs that this window goes on with start after this (ADR 1681 D7)
                    file.insert("since".into(), json!(opened));
                }
                gone = self.place_again(&mut file);
                if chart::chart_of(&file).is_some() {
                    // no scene, no probes: also not those with a run of their own
                    if let Some(Value::Object(probes)) = file.remove("probes") {
                        gone.extend(
                            probes
                                .into_iter()
                                .map(|(n, _)| (n, json!("the window shows a chart now"))),
                        );
                    }
                }
            } else if !was_open {
                // it comes back as it was, if its runs still are there
                if file.contains_key("since") {
                    file.insert("since".into(), json!(opened));
                }
                let s = &file["scene"];
                if let Some(s) = s.as_object().filter(|s| s.contains_key("chart")) {
                    self.check_chart(s)?;
                }
                let mut i = Issues::new();
                // a mesh may be there or not (ADR 1681 D6)
                let objects = s["objects"].as_object().filter(|_| s.get("mesh").is_none());
                for (n, o) in objects.into_iter().flatten() {
                    self.check_object(s.get("run"), n, o, None, &mut i);
                }
                if !i.is_empty() {
                    return Err(refused(&i));
                }
            }
            if let Some(p) = &place {
                file.insert("place".into(), json!(p));
            } else if !file.contains_key("place") {
                let free = CORNERS
                    .iter()
                    .find(|c| !others.iter().any(|(_, o)| o["place"] == json!(c)));
                file.insert("place".into(), json!(free.unwrap_or(&CORNERS[0])));
            }
            file.insert("open".into(), json!(true));
            file.entry("pinned").or_insert(json!(false));
            let did = match (&old, was_open) {
                (None, _) => "opened",
                (_, false) => "reopened",
                (_, true) => "reused",
            };
            let mut answer = json!({"did": did, "place": file["place"], "view": file["view"],
                "objects": file["scene"]["objects"].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>())});
            if file["scene"].get("mesh").is_some() {
                answer["mesh"] = self.as_shown(&name, &file).remove("mesh").unwrap_or_default();
            }
            if !gone.is_empty() {
                answer["probes_gone"] = Value::Object(gone);
            }
            if checked.is_some() && stage::held(&stage, "camera", &name).is_some() {
                answer["held"] = json!(["camera"]);
            }
            Ok(Plan {
                file: (file != before).then_some(file),
                line: Some((WINDOW_OPENED, json!({"did": did}))),
                answer,
            })
        })
    }

    /// The other open windows, or a refusal when there is no room for one more.
    fn room(&self, files: &Files, name: &str, was_open: bool) -> Result<Named, RpcError> {
        let others: Named = open_ones(files).into_iter().filter(|(n, _)| n != name).collect();
        if was_open || others.len() < MAX_OPEN {
            return Ok(others);
        }
        let list: Vec<String> = others
            .iter()
            .map(|(n, o)| {
                if is(o, "pinned") {
                    format!("{n} (pinned)")
                } else {
                    n.clone()
                }
            })
            .collect();
        Err(RpcError {
            code: REFUSED,
            message: format!(
                "{MAX_OPEN} windows are open, the most there can be: {}; show the scene in one of them (open_window with its name and the scene) or close one that is not pinned",
                list.join(", ")
            ),
            data: Some(json!({"limit": MAX_OPEN,
                "possible": others.iter().map(|(n, _)| n).collect::<Vec<_>>()})),
        })
    }

    /// `change_scene {window, object with set or remove | camera | place, reason?}` (ADR 1533 D5): one named part.
    pub fn change_scene(&self, args: &Value) -> Result<Value, RpcError> {
        args_known(
            args,
            &["window", "object", "set", "remove", "camera", "place", "reason"],
        )?;
        let name = window_arg(args)?;
        let reason = journal::reason_arg(args)?;
        let place = place_arg(args)?;
        let given = |k: &str| args.get(k).filter(|v| !v.is_null());
        let remove = match given("remove") {
            None | Some(Value::Bool(false)) => false,
            Some(Value::Bool(true)) => true,
            Some(v) => return Err(err(PARAMS, format!("remove must be true or false, not {v}"))),
        };
        let parts = [given("object").is_some(), given("camera").is_some(), place.is_some()];
        if parts.iter().filter(|p| **p).count() != 1 {
            return Err(err(
                PARAMS,
                "a call changes one part: object (with set or remove), camera or place",
            ));
        }
        let object = match given("object") {
            None if remove || given("set").is_some() => {
                return Err(err(PARAMS, "set and remove are given with the object they change"))
            }
            None => None,
            Some(v) => match v.as_str() {
                Some(s) if good_name(s) => Some(s.to_string()),
                _ => {
                    return Err(err(
                        PARAMS,
                        format!("object {v}: a name is 1 to {MAX_NAME} letters, digits, '_' and '-'"),
                    ))
                }
            },
        };
        let set = match (object.is_some(), given("set")) {
            (true, None) if !remove => return Err(err(PARAMS, "an object is changed by set or taken away by remove")),
            (true, Some(_)) if remove => return Err(err(PARAMS, "give one of set and remove")),
            (_, None) => None,
            (_, Some(Value::Object(m))) => Some(m.clone()),
            (_, Some(v)) => return Err(err(PARAMS, format!("set must be an object of keys, not {v}"))),
        };
        self.commit("change_scene", &name, reason, |files| {
            let old = self.window_of(files, &name)?;
            if let Some(of) = old.get("curve").filter(|_| place.is_none()) {
                return Err(err(
                    REFUSED,
                    format!(
                        "window '{name}' shows the curves of {}; it has a place, but no object and no camera",
                        of["of"]
                    ),
                ));
            }
            if chart::chart_of(&old).is_some() && place.is_none() {
                let m = format!("window '{name}' shows a chart; it has a place, but no object and no camera (open_window with another scene shows that)");
                return Err(err(REFUSED, m));
            }
            let mut file = old.clone();
            let (stage, _) = self.stage()?;
            let changed = if let Some(p) = &place {
                stage::guard(&stage, "window", &name)?;
                file.insert("place".into(), json!(p));
                Vec::from_iter((old["place"] != json!(p)).then(|| "place".to_string()))
            } else if let Some(c) = given("camera") {
                stage::guard(&stage, "camera", &name)?;
                let mut i = Issues::new();
                let now = self.as_shown(&name, &file);
                let view = match now["draw"].as_object().is_some_and(Map::is_empty) {
                    // no picture yet: only an eye is a camera already
                    true => self.camera_later(Some(c), &file["scene"], &mut i),
                    false => self.camera(Some(c), &now["scene"], &now["draw"], &mut i),
                };
                let Some(view) = view.filter(|_| i.is_empty()) else {
                    return Err(refused(&i));
                };
                file["scene"]["camera"] = c.clone();
                file.insert("view".into(), view);
                Vec::from_iter((old != file).then(|| "camera".to_string()))
            } else {
                self.change_object(&mut file, object.as_deref().unwrap_or_default(), set.as_ref())?
            };
            let answer =
                json!({"changed": changed, "place": file["place"], "view": file["view"], "shown": is(&file, "open")});
            let line = (!changed.is_empty()).then(|| (WINDOW_CHANGED, json!({"parts": changed})));
            Ok(Plan {
                file: line.is_some().then_some(file),
                line,
                answer,
            })
        })
    }

    /// Merge `set` into object `name` (or take the object away): the keys that changed.
    fn change_object(
        &self,
        file: &mut Map<String, Value>,
        name: &str,
        set: Option<&Map<String, Value>>,
    ) -> Result<Vec<String>, RpcError> {
        let key = format!("scene.objects.{name}");
        let objects = file["scene"]["objects"].as_object().cloned().unwrap_or_default();
        let old = objects.get(name).cloned();
        let mut i = Issues::new();
        let names = json!(objects.keys().collect::<Vec<_>>());
        let Some(set) = set else {
            if old.is_none() {
                issue(&mut i, key, "is no object of the scene", Some(names));
                return Err(refused(&i));
            }
            if objects.len() == 1 {
                issue(
                    &mut i,
                    key,
                    "is the only object; a scene has at least one (close_window closes the window)",
                    None,
                );
                return Err(refused(&i));
            }
            for at in ["scene", "draw"] {
                let m = if at == "scene" {
                    &mut file["scene"]["objects"]
                } else {
                    &mut file["draw"]
                };
                if let Some(m) = m.as_object_mut() {
                    m.remove(name);
                }
            }
            // the camera stays where it is; what it was asked to frame names no object that is gone
            if let Some(f) = file["scene"].pointer_mut("/camera/frame").and_then(Value::as_array_mut) {
                f.retain(|v| v != name);
                if f.is_empty() {
                    if let Some(c) = file["scene"]["camera"].as_object_mut() {
                        c.remove("frame");
                    }
                }
            }
            return Ok(vec![format!("objects.{name}")]);
        };
        if old.is_none() && objects.len() >= MAX_OBJECTS {
            issue(
                &mut i,
                key,
                format!("a scene has at most {MAX_OBJECTS} objects"),
                Some(names),
            );
            return Err(refused(&i));
        }
        let was = old.clone().unwrap_or(json!({}));
        let mut o = was.as_object().cloned().unwrap_or_default();
        for (k, v) in set {
            if v.is_null() {
                o.remove(k);
            } else {
                o.insert(k.clone(), v.clone());
            }
        }
        // a range belongs to the field it was given for
        if was.get("field") != o.get("field") && !set.contains_key("range") {
            o.remove("range");
        }
        let o = Value::Object(o);
        let drawn = match file["scene"].get("mesh") {
            Some(m) => self.check_on_mesh(m, name, &o, &mut i),
            None => self.check_object(file["scene"].get("run"), name, &o, None, &mut i),
        };
        let Some(drawn) = drawn.filter(|_| i.is_empty()) else {
            return Err(refused(&i));
        };
        let at = format!("objects.{name}");
        let mut changed = if old.is_none() { vec![at] } else { differ(&was, &o, &at) };
        // the run may have stored more since: the picture of the object is the newest one
        if changed.is_empty() && !drawn.is_null() && file["draw"][name] != drawn {
            changed.push(format!("objects.{name}"));
        }
        file["scene"]["objects"][name] = o;
        if !drawn.is_null() {
            file["draw"][name] = drawn;
        }
        Ok(changed)
    }

    /// `close_window {window, reason?}` (ADR 1533 D5): the file stays, so the window can come back. Refused for a
    /// pinned window.
    pub fn close_window(&self, args: &Value) -> Result<Value, RpcError> {
        self.close(args, false)
    }

    /// A close ends what is held of the window, so a tool's is also refused while the person holds its camera (ADR 1556 D7).
    fn close(&self, args: &Value, by_tool: bool) -> Result<Value, RpcError> {
        args_known(args, &["window", "reason"])?;
        let name = window_arg(args)?;
        let reason = journal::reason_arg(args)?;
        self.commit("close_window", &name, reason, |files| {
            let mut file = self.window_of(files, &name)?;
            let was_open = is(&file, "open");
            if was_open && is(&file, "pinned") {
                return Err(RpcError {
                    code: REFUSED,
                    message: format!(
                        "window '{name}' is pinned by the person, so no tool closes it; its scene can still be changed, and the person can take the pin off in the window"
                    ),
                    data: Some(json!({"pinned": true})),
                });
            }
            if was_open {
                stage::guard(&self.stage()?.0, "window", &name)?;
                if by_tool {
                    stage::guard(&self.stage()?.0, "camera", &name)?;
                }
            }
            file.insert("open".into(), json!(false));
            Ok(Plan {
                file: was_open.then_some(file),
                line: was_open.then(|| (WINDOW_CLOSED, json!({}))),
                answer: json!({"closed": true, "was_open": was_open}),
            })
        })
        .and_then(|answer| self.let_go(&name).map(|()| answer))
    }

    /// Set or take off the pin of an open window (ADR 1533 D5): the person's, by the window's button or
    /// `rcfd project window-pin`. It is not a tool.
    pub fn pin_window(&self, args: &Value) -> Result<Value, RpcError> {
        args_known(args, &["window", "pinned", "reason"])?;
        let name = window_arg(args)?;
        let reason = journal::reason_arg(args)?;
        let pin = match args.get("pinned") {
            None => true,
            Some(Value::Bool(b)) => *b,
            Some(v) => return Err(err(PARAMS, format!("pinned must be true or false, not {v}"))),
        };
        // the pin and the hold of a window end together: both are the person's (ADR 1552 D5)
        if !pin && stage::held(&self.stage()?.0, "window", &name).is_some() {
            self.hand_control(&json!({"control": "window", "window": name, "give": true}))?;
        }
        self.commit("pin_window", &name, reason, |files| {
            let mut file = self.window_of(files, &name)?;
            if pin && !is(&file, "open") {
                return Err(err(
                    BAD_STATE,
                    format!("window '{name}' is closed; only an open window is pinned"),
                ));
            }
            let change = is(&file, "pinned") != pin;
            file.insert("pinned".into(), json!(pin));
            Ok(Plan {
                file: change.then_some(file),
                line: change.then(|| (WINDOW_PINNED, json!({"pinned": pin}))),
                answer: json!({"pinned": pin}),
            })
        })
    }

    /// `list_windows {}` (ADR 1533 D5): every window, open and closed. A file that does not read is listed with its error.
    /// With `readings: true` an open window of a scene has what was read of its runs (ADR 1682 D4).
    pub fn list_windows(&self, args: &Value) -> Result<Value, RpcError> {
        Ok(self.said("list_windows", self.listed(args)?))
    }

    fn listed(&self, args: &Value) -> Result<Value, RpcError> {
        args_known(args, &["readings"])?;
        let files = self.window_files()?;
        let mut good = BTreeMap::new();
        let mut list = BTreeMap::new();
        for (n, b) in &files {
            match read_file(n, b) {
                Ok(o) => drop(good.insert(n.clone(), self.as_shown(n, &o))),
                Err(e) => drop(list.insert(n, json!({"name": n, "open": false, "error": e.message}))),
            }
        }
        let moment = self.moment(&files)?;
        self.bring_up_to_now(&mut good, &moment);
        self.tidy_scenes(&good);
        if args.get("readings") == Some(&json!(true)) {
            for o in good.values_mut() {
                if let Some(all) = self.readings_in(o, |run| self.shown_at(&moment, run)) {
                    o.insert("readings".into(), json!(all));
                }
            }
        }
        for (n, b) in &files {
            if let Some(mut o) = good.remove(n) {
                o.remove("format");
                o.insert("name".into(), json!(n));
                o.insert("hash".into(), json!(hash_bytes(b)));
                list.insert(n, Value::Object(o));
            }
        }
        let list: Vec<Value> = list.into_values().collect();
        let mut answer = json!({"windows": list, "open": open_ones(&files).len(), "limit": MAX_OPEN,
            "studios": live_canvases(self.root()), "stage": self.stage_report(&moment)?});
        self.add_studio_note(&mut answer);
        Ok(answer)
    }

    // ---- the check of a scene

    /// The `scene`, `view` and `draw` of a window file for the scene `s`, or every wrong key.
    fn check_scene(&self, s: &Value) -> Result<Map<String, Value>, RpcError> {
        let mut i = Issues::new();
        let Some(o) = s.as_object() else {
            issue(&mut i, "scene", "is an object", Some(json!(SCENE_KEYS)));
            return Err(refused(&i));
        };
        if o.contains_key("chart") {
            return self.check_chart(o);
        }
        known_keys(o, &SCENE_KEYS, "scene", &mut i);
        if o.get("version") != Some(&json!(VERSION)) {
            let v = o.get("version").cloned().unwrap_or(Value::Null);
            issue(
                &mut i,
                "scene.version",
                format!("{v} is not a version of a scene"),
                Some(json!([VERSION])),
            );
        }
        let on_mesh = o.get("mesh");
        match (o.get("run"), on_mesh) {
            (Some(_), Some(_)) => issue(&mut i, "scene.mesh", "stands in place of run: give one of them", None),
            (Some(r), None) => drop(self.stored_at(r, "scene.run", None, &mut i)),
            (None, Some(m)) => {
                if let Err(e) = self.target(m) {
                    issue(&mut i, "scene.mesh", e, Some(self.mesh_names()));
                }
            }
            (None, None) => {}
        }
        match o.get("follow") {
            None | Some(Value::Bool(_)) if on_mesh.is_some() => {}
            None => {}
            Some(_) if on_mesh.is_none() => issue(&mut i, "scene.follow", "goes with mesh", None),
            Some(v) => issue(&mut i, "scene.follow", format!("{v} is not true or false"), None),
        }
        let mut draw = Map::new();
        match o.get("objects").and_then(Value::as_object) {
            Some(m) if (1..=MAX_OBJECTS).contains(&m.len()) => {
                // a wrong run of the scene is said once, not again for each object
                let run = o.get("run").filter(|_| !i.iter().any(|x| x.key == "scene.run"));
                let wrong = i.iter().any(|x| x.key == "scene.mesh");
                for (n, x) in m {
                    let own = x.get("run").is_some();
                    if !good_name(n) {
                        issue(
                            &mut i,
                            format!("scene.objects.{n}"),
                            format!("a name is 1 to {MAX_NAME} letters, digits, '_' and '-'"),
                            None,
                        );
                    } else if let Some(m) = on_mesh {
                        if wrong {
                            continue;
                        }
                        if let Some(d) = self.check_on_mesh(m, n, x, &mut i).filter(|d| !d.is_null()) {
                            draw.insert(n.clone(), d);
                        }
                    } else if own || run.is_some() || o.get("run").is_none() {
                        if let Some(d) = self.check_object(run, n, x, None, &mut i) {
                            draw.insert(n.clone(), d);
                        }
                    }
                }
            }
            _ => issue(
                &mut i,
                "scene.objects",
                format!("is required: 1 to {MAX_OBJECTS} objects by name, each with show"),
                Some(json!(SHOWS)),
            ),
        }
        let draw = Value::Object(draw);
        // the camera is worked out from the objects, so only when they are right; its own keys are checked in any case
        let mut c = Issues::new();
        let later = on_mesh.is_some() && draw == json!({});
        let view = match later {
            true => self.camera_later(o.get("camera"), s, &mut c),
            false => self.camera(o.get("camera"), s, &draw, &mut c),
        };
        // an object that is wrong has no box: its name in `frame` is not a second error
        c.retain(|x| i.is_empty() || x.key != "scene.camera.frame");
        i.extend(c);
        match view {
            Some(view) if i.is_empty() => Ok(Map::from_iter([
                ("scene".into(), s.clone()),
                ("view".into(), view),
                ("draw".into(), draw),
            ])),
            _ => Err(refused(&i)),
        }
    }

    /// The runs that store fields, newest first, at most 20.
    fn stored_runs(&self) -> Value {
        let mut ids: Vec<String> = std::fs::read_dir(self.root().join("runs"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|d| d.path().join("fields").join(STORE_FILE).is_file())
            .filter_map(|d| d.file_name().into_string().ok())
            .collect();
        ids.sort_by(|a, b| b.cmp(a));
        ids.truncate(20);
        json!(ids)
    }

    /// Snapshot `at` of run `v`, the last without it, or an issue at `key`.
    fn stored_at(&self, v: &Value, key: &str, at: Option<usize>, out: &mut Issues) -> Option<Stored> {
        let mut no = |reason: String| {
            issue(out, key, reason, Some(self.stored_runs()));
            None
        };
        let Some(id) = v.as_str() else {
            return no(format!("{v} is not a run id"));
        };
        let dir = match self.project().run_dir(id) {
            Ok(d) if d.join("run.json").is_file() => d.join("fields"),
            Ok(_) => return no(format!("{id}: no such run")),
            Err(e) => return no(format!("{id}: not a run id ({e})")),
        };
        if !dir.join(STORE_FILE).is_file() {
            return no(format!("{id} has no stored fields"));
        }
        let mut reader = match Reader::open(&dir) {
            Ok(r) => r,
            Err(e) => return no(format!("the fields of {id} do not read: {e}")),
        };
        let Some(last) = reader.snapshots().len().checked_sub(1) else {
            return no(format!("{id} has stored no snapshot yet"));
        };
        let last = at.map_or(last, |i| i.min(last));
        let mesh = match self.stored_mesh(id, &mut reader, last) {
            Ok(m) => m,
            Err(e) => return no(format!("the mesh of {id} does not read: {e}")),
        };
        let cells = mesh.n_cells();
        match reader.known_fields(last) {
            Ok(f) => {
                let fields = f
                    .into_iter()
                    .map(|f| (f.name, f.unit, f.location == Location::Cell && f.n == cells))
                    .collect();
                Some(Stored {
                    reader,
                    last,
                    mesh,
                    fields,
                })
            }
            Err(e) => no(format!("the fields of {id} do not read: {e}")),
        }
    }

    /// Check object `name` of a scene whose run is `scene_run`: what the Studio draws of it (`draw.<name>` of a window
    /// file) at snapshot `at`, the last without it, `{run, snapshot, show, box, field, unit, range, triangles?, lines?, patch? | derive?}`.
    fn check_object(
        &self,
        scene_run: Option<&Value>,
        name: &str,
        v: &Value,
        at: Option<usize>,
        out: &mut Issues,
    ) -> Option<Value> {
        let here = format!("scene.objects.{name}");
        let k = |s: &str| format!("{here}.{s}");
        let before = out.len();
        let Some(o) = v.as_object() else {
            issue(out, here, "is an object with show", Some(json!(SHOWS)));
            return None;
        };
        let Some(show) = o.get("show").and_then(Value::as_str).filter(|s| SHOWS.contains(s)) else {
            let v = o.get("show").cloned().unwrap_or(Value::Null);
            issue(
                out,
                k("show"),
                format!("{v} is not a kind of object"),
                Some(json!(SHOWS)),
            );
            return None;
        };
        let mut keys = vec!["show", "run", "field", "range", "opacity"];
        keys.extend(match show {
            "surface" => &["patch", "edges"][..],
            "cut" => &["axis", "at", "edges"],
            "iso" => &["of", "level"],
            _ => &["seeds"],
        });
        known_keys(o, &keys, &here, out);
        let (range, edges) = look(o, &here, out);
        let own = o.get("run");
        let Some(run) = own.or(scene_run) else {
            issue(
                out,
                k("run"),
                "is required: neither the object nor the scene names a run",
                Some(self.stored_runs()),
            );
            return None;
        };
        let mut st = self.stored_at(run, &k("run"), at, out)?;
        // a stored field of the cells under the key `key`
        let stored_field = |key: &str, st: &Stored, extra: &[&str], out: &mut Issues| -> Option<String> {
            let mut have: Vec<&str> = st.cell_fields();
            have.extend(extra);
            match o.get(key).and_then(Value::as_str) {
                Some(f) if have.contains(&f) => Some(f.to_string()),
                _ => {
                    let given = o.get(key).cloned().unwrap_or(Value::Null);
                    let reason = if given.is_null() {
                        "is required: a field that the run stores".to_string()
                    } else {
                        format!("{given} is not stored by the run")
                    };
                    issue(out, k(key), reason, Some(json!(have)));
                    None
                }
            }
        };
        let speed: &[&str] = if st.has_velocity() { &["speed"] } else { &[] };
        let args = match show {
            "surface" => {
                let field = match o.get("field") {
                    None => None,
                    Some(_) => stored_field("field", &st, &[], out),
                };
                if let Some(p) = o.get("patch") {
                    let names = surfaces::names(&st.mesh);
                    if !p.as_str().is_some_and(|p| names.contains(&p)) {
                        issue(
                            out,
                            k("patch"),
                            format!("{p} is not a patch of the run's mesh{}", self.no_names(run)),
                            Some(json!(names)),
                        );
                    }
                }
                if out.len() > before {
                    return None;
                }
                return self.surface(&mut st, run, o, field, range, &here, out);
            }
            "cut" => {
                let field = stored_field("field", &st, speed, out);
                let x = plane(o, Some(&st.mesh), &here, out);
                let mut args = json!({"kind": "slice", "field": field, "axis": o.get("axis"), "at": x});
                if edges == Some(true) {
                    args["edges"] = json!(true);
                }
                args
            }
            "iso" => {
                let of = stored_field("of", &st, speed, out);
                let colour = match o.get("field") {
                    None => of.clone(),
                    Some(_) => stored_field("field", &st, speed, out),
                };
                let layers = rcfd_post::picture::store_surface(&st.mesh)
                    .map(|s| rcfd_post::picture::mesh_layers(&s, st.mesh.n_cells()));
                if layers.is_ok_and(|l| l.two_d) {
                    issue(
                        out,
                        k("show"),
                        "a 2D run (one layer of cells) has no volume for an iso-surface",
                        Some(json!(["surface", "cut", "streamlines"])),
                    );
                }
                let level = o.get("level").and_then(Value::as_f64);
                let values = match of.as_deref() {
                    Some("speed") => speeds(&mut st),
                    Some(f) => st.values(f),
                    None => Ok(Vec::new()),
                };
                match values {
                    Ok(v) if of.is_some() => {
                        let (lo, hi) = span(v.into_iter());
                        if !level.is_some_and(|l| l > lo && l < hi) {
                            let v = o.get("level").cloned().unwrap_or(Value::Null);
                            issue(
                                out,
                                k("level"),
                                format!("{v} is not inside the values of the field"),
                                Some(between(lo, hi)),
                            );
                        }
                    }
                    Ok(_) if level.is_none() => issue(out, k("level"), "is required: a value of the field", None),
                    Ok(_) => {}
                    Err(e) => issue(out, k("of"), format!("does not read: {e}"), None),
                }
                json!({"kind": "iso", "field": of, "level": level, "colour_by": colour})
            }
            _ => {
                if o.get("field").is_some_and(|f| f != "speed") {
                    issue(
                        out,
                        k("field"),
                        format!("{} does not colour streamlines", o["field"]),
                        Some(json!(["speed"])),
                    );
                }
                if !st.has_velocity() {
                    let names = st.cell_fields();
                    issue(
                        out,
                        k("run"),
                        format!(
                            "streamlines need the stored velocity ux and uy; the run stores {}",
                            names.join(", ")
                        ),
                        Some(self.stored_runs()),
                    );
                }
                let n = o.get("seeds").map_or(Some(SEEDS), Value::as_u64);
                let n = n.filter(|n| (1..=derive::MAX_SEEDS as u64).contains(n));
                if n.is_none() {
                    issue(
                        out,
                        k("seeds"),
                        format!("{} is not a whole number from 1 to {}", o["seeds"], derive::MAX_SEEDS),
                        None,
                    );
                }
                json!({"kind": "streamlines", "seeds": rake(&st.mesh, n.unwrap_or(SEEDS))})
            }
        };
        if out.len() > before {
            return None;
        }
        let last = st.last;
        let d = match derive::derive(&mut st.reader, last, &args) {
            Ok(d) => d.summary,
            Err(e) => {
                issue(out, k("show"), e.message, None);
                return None;
            }
        };
        if d["bounds"].is_null() {
            issue(
                out,
                k("show"),
                format!("this {show} is empty: there is nothing to draw"),
                None,
            );
            return None;
        }
        let field = match show {
            "cut" => args["field"].clone(),
            "iso" => args["colour_by"].clone(),
            _ => json!("speed"),
        };
        let mut v = json!({"run": run, "snapshot": last, "show": show, "box": d["bounds"],
            "unit": st.unit(field.as_str().unwrap_or_default()), "field": field,
            "range": range.map_or(d["range"].clone(), |r| json!(r)),
            "triangles": d.get("triangles"), "lines": d.get("lines_drawn"), "derive": args});
        if let Some(n) = d.get("edges").and_then(Value::as_u64) {
            say_edges(&mut v, n as usize);
        }
        Some(v)
    }

    /// The outer surface of a run, or one patch of it.
    #[allow(clippy::too_many_arguments)]
    fn surface(
        &self,
        st: &mut Stored,
        run: &Value,
        o: &Map<String, Value>,
        field: Option<String>,
        range: Option<[f64; 2]>,
        at: &str,
        out: &mut Issues,
    ) -> Option<Value> {
        let patch = o.get("patch").and_then(Value::as_str);
        let faces = surfaces::faces_or_all(&st.mesh, patch).unwrap_or_default();
        let mesh = &st.mesh;
        let corners = faces
            .iter()
            .flat_map(|&f| mesh.face_points(f).iter().map(|&p| mesh.points()[p]));
        let Some((lo, hi)) = box_of(corners) else {
            issue(out, format!("{at}.patch"), "has no faces", None);
            return None;
        };
        let triangles: usize = faces.iter().map(|&f| mesh.face_points(f).len().saturating_sub(2)).sum();
        let owners: Vec<usize> = faces.iter().map(|&f| mesh.owner()[f]).collect();
        let values = match &field {
            None => None,
            Some(f) => match st.values(f) {
                Ok(v) => Some(span(owners.iter().map(|&c| v[c]))),
                Err(e) => {
                    issue(out, format!("{at}.field"), format!("does not read: {e}"), None);
                    return None;
                }
            },
        };
        let range = range.or(values.map(|(lo, hi)| [lo, hi])).filter(|_| field.is_some());
        let unit = field.as_ref().map(|f| st.unit(f));
        let index = patch.and_then(|p| st.mesh.patches().iter().position(|q| q.name == p));
        let mut v = json!({"run": run, "snapshot": st.last, "show": "surface", "box": {"min": lo, "max": hi},
            "field": field, "unit": unit, "range": range, "triangles": triangles, "patch": patch,
            "patch_index": index});
        let edges = o.get("edges") == Some(&json!(true));
        if let (Some(p), None) = (patch, index) {
            // a surface that is no patch of the store: the engine makes its picture (F-1616, ADR 1699 D5)
            v["derive"] = json!({"kind": derive::PATCH, "patch": p, "field": field, "edges": edges});
        }
        if edges {
            say_edges(&mut v, derive::surface_sides(&st.mesh, patch).map_or(0, |s| s.len()));
        }
        Some(v)
    }

    /// The camera `c` asks for (ADR 1533 D4) over the objects' boxes in `draw`.
    fn camera(&self, c: Option<&Value>, scene: &Value, draw: &Value, out: &mut Issues) -> Option<Value> {
        const AT: &str = "scene.camera";
        let k = |s: &str| format!("{AT}.{s}");
        let empty = json!({});
        let c = c.unwrap_or(&empty);
        let Some(o) = c.as_object() else {
            issue(
                out,
                AT,
                "is an object",
                Some(json!(["frame", "from", "eye", "target", "up"])),
            );
            return None;
        };
        let before = out.len();
        if o.contains_key("eye") || o.contains_key("target") || o.contains_key("up") {
            known_keys(o, &["eye", "target", "up"], AT, out);
            for key in ["eye", "target", "up"] {
                if point(o.get(key)).is_none() && (key != "up" || o.contains_key(key)) {
                    issue(out, k(key), "is [x, y, z] of finite numbers", None);
                }
            }
            if out.len() > before {
                return None;
            }
            let (eye, target) = (point(o.get("eye"))?, point(o.get("target"))?);
            let d = sub(eye, target);
            if norm(d) <= 0.0 {
                issue(out, k("eye"), "is the target itself", None);
                return None;
            }
            let up = point(o.get("up")).unwrap_or_else(|| up_for(d));
            if norm(cross(up, unit(d))) <= 1e-6 * norm(up) {
                issue(out, k("up"), "is along the direction of view", None);
                return None;
            }
            return Some(json!({"eye": eye, "target": target, "up": unit(up), "fov": FOV}));
        }
        known_keys(o, &["frame", "from", "eye", "target", "up"], AT, out);
        let none = Map::new();
        let boxes = draw.as_object().unwrap_or(&none);
        let all: Vec<&String> = boxes.keys().collect();
        let names: Vec<String> = match o.get("frame") {
            None => all.iter().map(|s| s.to_string()).collect(),
            Some(f) => {
                let list = f.as_array().filter(|a| !a.is_empty()).cloned().unwrap_or_default();
                let named: Vec<String> = list
                    .iter()
                    .filter_map(|v| v.as_str().filter(|s| boxes.contains_key(*s)).map(String::from))
                    .collect();
                if named.is_empty() || named.len() != list.len() {
                    issue(
                        out,
                        k("frame"),
                        format!("{f} is not a list of objects of the scene"),
                        Some(json!(all)),
                    );
                }
                named
            }
        };
        let from = o.get("from").cloned().unwrap_or(json!(SIDES[0]));
        let dir = self.side_direction(&from, scene.get("run"), k("from"), out);
        if out.len() > before {
            return None;
        }
        let corners = names.iter().flat_map(|n| {
            let b = &boxes[n]["box"];
            [point(b.get("min")), point(b.get("max"))].into_iter().flatten()
        });
        let (lo, hi) = box_of(corners)?;
        Some(framed(lo, hi, dir?))
    }

    /// The direction towards the side `from` (one of [`SIDES`]), or an issue at `key`.
    fn side_direction(&self, from: &Value, run: Option<&Value>, key: String, out: &mut Issues) -> Option<V3> {
        match from.as_str().filter(|s| SIDES.contains(s)) {
            None => {
                issue(out, key, format!("{from} is not a side"), Some(json!(SIDES)));
                None
            }
            Some("x") => Some([1.0, 0.0, 0.0]),
            Some("-x") => Some([-1.0, 0.0, 0.0]),
            Some("y") => Some([0.0, 1.0, 0.0]),
            Some("-y") => Some([0.0, -1.0, 0.0]),
            Some("z" | "above") => Some([0.0, 0.0, 1.0]),
            Some("-z" | "below") => Some([0.0, 0.0, -1.0]),
            Some("three-quarter") => Some(THREE_QUARTER),
            Some(s) => match self.flow_direction(run) {
                None => {
                    let sides: Vec<&str> = SIDES.iter().copied().filter(|s| !s.contains("stream")).collect();
                    issue(
                        out,
                        key,
                        format!("'{s}' needs a run of the scene that stores a velocity with a mean direction"),
                        Some(json!(sides)),
                    );
                    None
                }
                Some(d) => {
                    let sign = if s.starts_with("up") { -1.0 } else { 1.0 };
                    let up = if s.ends_with("above") { ABOVE } else { 0.0 };
                    Some([sign * d[0], sign * d[1], sign * d[2] + up])
                }
            },
        }
    }

    /// The direction of the volume mean of the stored velocity of `run`, none when there is no velocity or no mean flow.
    fn flow_direction(&self, run: Option<&Value>) -> Option<V3> {
        let mut st = self.stored_at(run?, "", None, &mut Issues::new())?;
        let u = velocity(&mut st).ok()?;
        let vol = st.mesh.cell_volumes();
        let mean = [0, 1, 2].map(|k| u[k].iter().zip(vol).map(|(x, v)| x * v).sum::<f64>());
        let size: f64 = (0..vol.len()).map(|c| norm([u[0][c], u[1][c], u[2][c]]) * vol[c]).sum();
        // less than a thousandth of the mean speed is no direction (a cavity)
        (norm(mean) > 1e-3 * size).then(|| unit(mean))
    }
}

fn velocity(st: &mut Stored) -> Result<[Vec<f64>; 3], String> {
    if !st.has_velocity() {
        return Err("no velocity is stored".into());
    }
    let uz = if st.cell_fields().contains(&"uz") {
        st.values("uz")?
    } else {
        vec![0.0; st.mesh.n_cells()]
    };
    Ok([st.values("ux")?, st.values("uy")?, uz])
}

fn speeds(st: &mut Stored) -> Result<Vec<f64>, String> {
    let u = velocity(st)?;
    Ok((0..u[0].len()).map(|c| norm([u[0][c], u[1][c], u[2][c]])).collect())
}

/// The least and the largest finite value.
fn span(v: impl Iterator<Item = f64>) -> (f64, f64) {
    v.filter(|x| x.is_finite())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)))
}

fn box_of(points: impl Iterator<Item = V3>) -> Option<(V3, V3)> {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo[0] <= hi[0]).then_some((lo, hi))
}

/// The seeds of streamlines: `n` on a line through the middle of the mesh, across its longest direction, 2% inside the
/// box, as the field view starts them (`startRake`, `rakeEnds` of the Studio's derived.ts).
fn rake(mesh: &Mesh, n: u64) -> Value {
    let (lo, hi) = box_of(mesh.points().iter().copied()).unwrap_or_default();
    let thin = rcfd_post::picture::store_surface(mesh)
        .map(|s| rcfd_post::picture::mesh_layers(&s, mesh.n_cells()))
        .ok()
        .filter(|l| l.two_d)
        .map(|l| l.thin);
    let axes: Vec<usize> = (0..3).filter(|k| Some(*k) != thin).collect();
    let extent = |k: usize| hi[k] - lo[k];
    let longest = axes
        .iter()
        .copied()
        .fold(axes[0], |b, k| if extent(k) > extent(b) { k } else { b });
    let across = axes.iter().copied().find(|k| *k != longest).unwrap_or(longest);
    let mut p0 = [0, 1, 2].map(|k| 0.5 * (lo[k] + hi[k]));
    let mut p1 = p0;
    p0[across] = lo[across] + 0.02 * extent(across);
    p1[across] = hi[across] - 0.02 * extent(across);
    json!({"rake": {"p0": p0, "p1": p1, "n": n}})
}
