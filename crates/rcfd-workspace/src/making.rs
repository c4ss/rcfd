//! The making of a mesh, as the windows show it (F-1596, ADR 1681 D5, amendments 1 and 2): one record for each mesh name,
//! `.rcfd/making/<mesh name>.json`, with the stages of [`STAGES`], and the pictures the windows draw from, in
//! `.rcfd/scenes/<hash>/`.
//!
//! `import_mesh` and `build_mesh` write the record through [`Making`]. A script outside rcfd writes it with `rcfd project
//! mesh-making` ([`Workspace::mesh_making`]) and may hand over its surface, an STL file, as soon as it has one. What such a
//! script gives, and the record itself when it is read, are untrusted: see the limits below and [`record`].

use crate::derive::{Derived, MAX_EDGES, MAX_TRIANGLES, SURFACE};
use crate::meshes::{cell_measure, check_mesh_name, resolve_mesh_file, MEASURES};
use crate::{err, project_error, RpcError, Workspace, INTERNAL, NOT_FOUND, PARAMS, REFUSED, VALIDATION};
use rcfd_mesh::Mesh;
use rcfd_post::picture::{add_lines, add_triangles, GlbBuilder, Triangles};
use rcfd_project::records::hash_bytes;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer, STORE_FILE};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// The folder of the records.
pub const DIR: &str = ".rcfd/making";
/// The folder of the meshes and surfaces that windows draw, by hash.
pub const SCENES: &str = ".rcfd/scenes";
/// The `format` of a record.
pub const FORMAT: &str = "rcfd-making";
/// The stages, in their order.
pub const STAGES: [&str; 4] = ["surface", "inside", "layers", "quality"];
/// What a stage can be.
pub const STATES: [&str; 5] = ["waiting", "now", "done", "not made", "failed"];
/// Largest record that is read, bytes.
pub const MAX_RECORD: u64 = 64 << 10;
/// Longest text in a record, characters.
pub const MAX_TEXT: usize = 200;
/// Largest surface file, bytes.
pub const MAX_SURFACE: u64 = 128 << 20;
/// Most regions of a surface.
pub const MAX_REGIONS: usize = 256;
/// Largest number in a record.
pub const MAX_NUMBER: u64 = 1 << 53;
/// The stores of meshes that are kept besides those an open window shows.
pub const KEPT_SCENES: usize = 8;
/// The surface of a scene folder.
const SURFACE_FILE: &str = "surface.glb";
/// The numbers of a stage.
const NUMBERS: [&str; 7] = ["triangles", "regions", "cells", "points", "layers", "edges", "steep"];

/// Whether `s` is a hash as a folder of [`SCENES`] is named.
pub fn is_hash(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `s` as a text of a record: no control characters, at most [`MAX_TEXT`] characters.
fn cut(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_TEXT)
        .collect()
}

fn rel(mesh: &str) -> String {
    format!("{DIR}/{mesh}.json")
}

fn io(at: &str, e: impl std::fmt::Display) -> RpcError {
    err(INTERNAL, format!("{at}: {e}"))
}

// ---- the record

/// A record with only what it may hold, or `None`: a foreign key, a value of another form or a name that is not `mesh`
/// makes it no record.
fn record(mesh: &str, bytes: &[u8]) -> Option<Map<String, Value>> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    let o = v.as_object()?;
    let text = |v: &Value| v.as_str().is_some_and(|s| cut(s) == s);
    let time = |v: &Value| v.as_str().is_some_and(|s| rcfd_project::time::parse_utc(s).is_some());
    let number = |v: &Value| v.as_u64().is_some_and(|n| n <= MAX_NUMBER);
    let finite = |v: &Value| v.as_f64().is_some_and(|x| x.is_finite() && x >= 0.0);
    let stage = |v: &Value| {
        let Some(s) = v.as_object() else { return false };
        s.get("state")
            .and_then(Value::as_str)
            .is_some_and(|s| STATES.contains(&s))
            && s.iter().all(|(k, v)| match k.as_str() {
                "state" => true,
                "since" => time(v),
                "seconds" | "area" => finite(v),
                "picture" => v.as_str().is_some_and(is_hash),
                k if NUMBERS.contains(&k) => number(v),
                k if MEASURES.contains(&k) => v
                    .as_object()
                    .is_some_and(|m| m.len() == 2 && ["max", "mean"].iter().all(|k| m.get(*k).is_some_and(finite))),
                _ => false,
            })
    };
    let good = o.iter().all(|(k, v)| match k.as_str() {
        "format" => v == FORMAT,
        "version" => v == &json!(1),
        "mesh" => v == mesh,
        "tool" | "reason" => text(v),
        "outside" => v.is_boolean(),
        "started" | "heard" => time(v),
        "ended" => v == "done" || v == "failed",
        "process" => v.as_object().is_some_and(|p| {
            p.len() == 2
                && p.get("pid")
                    .and_then(Value::as_u64)
                    .is_some_and(|n| n <= u64::from(u32::MAX))
                && p.get("name").is_some_and(text)
        }),
        "stages" => v.as_object().is_some_and(|s| {
            s.len() == STAGES.len() && s.iter().all(|(k, v)| STAGES.contains(&k.as_str()) && stage(v))
        }),
        _ => false,
    });
    let all = [
        "format", "version", "mesh", "tool", "outside", "started", "heard", "stages",
    ];
    (good && all.iter().all(|k| o.contains_key(*k))).then(|| o.clone())
}

fn read(root: &Path, mesh: &str) -> Option<Map<String, Value>> {
    check_mesh_name(mesh, None).ok()?;
    let p = root.join(rel(mesh));
    // a link is not followed: the record is a file of this folder
    let m = std::fs::symlink_metadata(&p).ok()?;
    if !m.is_file() || m.len() > MAX_RECORD {
        return None;
    }
    record(mesh, &rcfd_project::atomic::read(&p).ok()?)
}

fn blank(mesh: &str, tool: &str, outside: bool, process: Option<Value>) -> Map<String, Value> {
    let now = rcfd_project::time::now();
    let mut o = Map::from_iter([
        ("format".to_string(), json!(FORMAT)),
        ("version".into(), json!(1)),
        ("mesh".into(), json!(mesh)),
        ("tool".into(), json!(cut(tool))),
        ("outside".into(), json!(outside)),
        ("started".into(), json!(now)),
        ("heard".into(), json!(now)),
        (
            "stages".into(),
            STAGES
                .iter()
                .map(|s| (s.to_string(), json!({"state": "waiting"})))
                .collect::<Map<_, _>>()
                .into(),
        ),
    ]);
    if let Some(p) = process {
        o.insert("process".into(), p);
    }
    o
}

/// Set `stage` of record `o` to `state` with `numbers`. The time a stage took is known when it was seen to begin.
fn step(o: &mut Map<String, Value>, stage: &str, state: &str, numbers: Map<String, Value>) {
    let now = rcfd_project::time::now();
    o.insert("heard".into(), json!(now));
    let s = &mut o["stages"][stage];
    let since = s["since"].as_str().map(String::from);
    if s["state"] != state {
        *s = json!({"state": state});
        if state == "now" {
            s["since"] = json!(now);
        } else if let Some(since) = since {
            let at = |t: &str| rcfd_project::time::parse_utc(t).unwrap_or(0.0);
            s["seconds"] = json!((at(&now) - at(&since)).max(0.0));
        }
    }
    for (k, v) in numbers {
        s[k] = v;
    }
}

fn end(o: &mut Map<String, Value>, failed: Option<&str>) {
    o.insert("heard".into(), json!(rcfd_project::time::now()));
    o.insert("ended".into(), json!(if failed.is_some() { "failed" } else { "done" }));
    if let Some(why) = failed.filter(|w| !w.is_empty()) {
        o.insert("reason".into(), json!(cut(why)));
    }
    for s in o["stages"].as_object_mut().into_iter().flat_map(|m| m.values_mut()) {
        if s["state"] == "now" {
            s["state"] = json!(if failed.is_some() { "failed" } else { "done" });
        } else if s["state"] == "waiting" {
            s["state"] = json!("not made");
        }
    }
}

fn write(root: &Path, mesh: &str, o: &Map<String, Value>) -> Result<(), RpcError> {
    std::fs::create_dir_all(root.join(DIR)).map_err(|e| io(DIR, e))?;
    let bytes = serde_json::to_vec_pretty(o).map_err(|e| io(DIR, e))?;
    rcfd_project::atomic::atomic_write(&root.join(rel(mesh)), &bytes).map_err(project_error)
}

/// This process, as a record names it.
fn own_process() -> Option<Value> {
    let exe = std::env::current_exe().ok()?;
    let name = exe.file_stem()?.to_str()?;
    // Linux keeps 15 bytes of a name
    let name = if cfg!(windows) {
        name
    } else {
        name.get(..15).unwrap_or(name)
    };
    Some(json!({"pid": std::process::id(), "name": name}))
}

/// The making of a mesh by a tool of this process. It ends by [`Making::end`]; one that is dropped before, as by a cancelled
/// request, ends as failed. Nothing it does can fail the tool.
pub(crate) struct Making<'a> {
    ws: &'a Workspace,
    mesh: String,
    at: RefCell<Map<String, Value>>,
    note: RefCell<Option<String>>,
}

impl Making<'_> {
    fn write(&self) {
        // amendment 2: only where there are windows
        if !self.ws.root().join(crate::windows::DIR).is_dir() {
            return;
        }
        if let Err(e) = write(self.ws.root(), &self.mesh, &self.at.borrow()) {
            *self.note.borrow_mut() = Some(e.message);
        }
    }

    pub(crate) fn step(&self, stage: &str, state: &str, numbers: Value) {
        let numbers = numbers.as_object().cloned().unwrap_or_default();
        step(&mut self.at.borrow_mut(), stage, state, numbers);
        self.write();
    }

    /// The quality stage of `mesh`, made only when an open window shows the mesh (amendment 1, A6).
    pub(crate) fn quality(&self, mesh: &Mesh) {
        if !self.ws.shows_mesh(&self.mesh) {
            return self.step("quality", "not made", Value::Null);
        }
        self.step("quality", "now", Value::Null);
        self.step("quality", "done", quality(mesh));
    }

    /// The end of the making with the tool's answer `r`, which gets a note when a record could not be written.
    pub(crate) fn end(self, mut r: Result<Value, RpcError>) -> Result<Value, RpcError> {
        end(&mut self.at.borrow_mut(), r.as_ref().err().map(|e| e.message.as_str()));
        self.write();
        if let (Ok(v), Some(n)) = (&mut r, self.note.borrow().as_ref()) {
            v["making_note"] = json!(format!("the stages of this mesh could not be shown: {n}"));
        }
        r
    }
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        if self.at.borrow().contains_key("ended") {
            return;
        }
        end(&mut self.at.borrow_mut(), Some("stopped before it was done"));
        self.write();
    }
}

/// The largest and the mean of each measure over the cells, and the faces of more than 70 degrees.
fn quality(mesh: &Mesh) -> Value {
    let mut out = Map::new();
    for m in MEASURES {
        let v = cell_measure(mesh, m).unwrap_or_default();
        let (sum, max) = v
            .iter()
            .filter(|x| x.is_finite())
            .fold((0.0, 0.0f64), |(s, h), &x| (s + x, h.max(x)));
        out.insert(m.into(), json!({"max": max, "mean": sum / v.len().max(1) as f64}));
    }
    let steep = rcfd_mesh::quality::compute_metrics(mesh)
        .non_orthogonality
        .iter()
        .filter(|a| **a > 70.0)
        .count();
    out.insert("steep".into(), json!(steep));
    Value::Object(out)
}

// ---- what is drawn

/// The folder of the scene `hash`.
pub(crate) fn scene_dir(root: &Path, hash: &str) -> PathBuf {
    root.join(SCENES).join(hash)
}

/// Make the folder `hash` of [`SCENES`] by `fill`, beside its place and renamed, unless `file` is there already.
fn scene(root: &Path, hash: &str, file: &str, fill: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), RpcError> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let to = scene_dir(root, hash);
    if to.join(file).is_file() {
        return Ok(());
    }
    if to.exists() {
        // what a clean-up could not finish
        let _ = std::fs::remove_dir_all(&to);
    }
    let n = N.fetch_add(1, Ordering::Relaxed);
    let tmp = root
        .join(SCENES)
        .join(format!(".tmp-{hash}-{}-{n}", std::process::id()));
    let done = std::fs::create_dir_all(&tmp)
        .map_err(|e| e.to_string())
        .and_then(|()| fill(&tmp))
        .and_then(|()| std::fs::rename(&tmp, &to).map_err(|e| e.to_string()));
    match done {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            // another process may have made the same one
            if to.join(file).is_file() {
                return Ok(());
            }
            Err(io(&format!("{SCENES}/{hash}"), e))
        }
    }
}

/// The unit of the measure `m`.
pub(crate) fn unit_of(m: &str) -> &'static str {
    if m == "non_orthogonality" {
        "deg"
    } else {
        "1"
    }
}

/// The name of the folder of `mesh` in [`SCENES`].
pub(crate) fn scene_hash(mesh: &Mesh) -> String {
    format!("{:016x}", mesh.content_hash())
}

/// The store of `mesh` with one snapshot, its cells' measures as fields (ADR 1681 D1): its hash.
pub(crate) fn mesh_scene(root: &Path, mesh: &Mesh) -> Result<String, RpcError> {
    let hash = scene_hash(mesh);
    scene(root, &hash, STORE_FILE, |dir| {
        let mut w = Writer::create(dir, mesh, WriteOptions::default()).map_err(|e| e.to_string())?;
        let mut s = w.snapshot(0, 0.0).map_err(|e| e.to_string())?;
        for m in MEASURES {
            let v = cell_measure(mesh, m).unwrap_or_default();
            s.field(m, unit_of(m), Location::Cell, &v, Precision::F64)
                .map_err(|e| e.to_string())?;
        }
        s.commit().map_err(|e| e.to_string())?;
        w.finish().map_err(|e| e.to_string())
    })?;
    Ok(hash)
}

/// Take away the oldest folders of [`SCENES`] but [`KEPT_SCENES`] and those in `shown`. A failure leaves them.
pub(crate) fn tidy(root: &Path, shown: &[String]) {
    let mut all: Vec<_> = std::fs::read_dir(root.join(SCENES))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|d| {
            let name = d.file_name().into_string().ok()?;
            let own = is_hash(&name) && !shown.contains(&name) && d.file_type().ok()?.is_dir();
            own.then_some((d.metadata().ok()?.modified().ok()?, d.path()))
        })
        .collect();
    all.sort();
    let n = all.len().saturating_sub(KEPT_SCENES);
    for (_, p) in all.into_iter().take(n) {
        let _ = std::fs::remove_dir_all(p);
    }
}

/// The surface in the STL file `bytes` as a GLB, triangles and edges by region, and its numbers.
fn surface_glb(bytes: &[u8]) -> Result<(Vec<u8>, Map<String, Value>), String> {
    let solids = rcfd_io::stl::read_bytes(bytes).map_err(|e| e.to_string())?;
    if solids.len() > MAX_REGIONS {
        return Err(format!("{} regions, over the limit of {MAX_REGIONS}", solids.len()));
    }
    let n: usize = solids.iter().map(|s| s.triangles.len()).sum();
    if n == 0 || n > MAX_TRIANGLES {
        return Err(format!("{n} triangles; 1 to {MAX_TRIANGLES} are drawn"));
    }
    let mut b = GlbBuilder::new();
    let (mut names, mut sides, mut area) = (Vec::new(), Vec::new(), 0.0);
    let mut every: std::collections::HashSet<[u32; 6]> = std::collections::HashSet::new();
    for (r, s) in solids.iter().enumerate() {
        area += s.area();
        names.push(match cut(s.name.trim()) {
            n if n.is_empty() => format!("region {}", r + 1),
            n => n,
        });
        let mut t = Triangles::default();
        let mut lines: Vec<[f32; 6]> = Vec::new();
        // a side between two regions belongs to both, so that one region can be drawn alone
        let mut own = std::collections::HashSet::new();
        for (i, q) in s.triangles.iter().enumerate() {
            let c = q.map(|p| p.map(|x| x as f32 + 0.0));
            if c.iter().flatten().any(|x| !x.is_finite()) {
                return Err(format!("triangle {} of region {}: a number is too large", i + 1, r + 1));
            }
            t.corners.extend(c);
            t.cells.push(0);
            t.source.push(i as u32);
            for k in 0..3 {
                let (p, q) = (c[k], c[(k + 1) % 3]);
                let key = |a: [f32; 3], b: [f32; 3]| {
                    let (a, b) = (a.map(f32::to_bits), b.map(f32::to_bits));
                    let (a, b) = if a <= b { (a, b) } else { (b, a) };
                    [a[0], a[1], a[2], b[0], b[1], b[2]]
                };
                if own.insert(key(p, q)) {
                    lines.push([p[0], p[1], p[2], q[0], q[1], q[2]]);
                    every.insert(key(p, q));
                }
            }
        }
        add_triangles(&mut b, &t, None, json!({"region": r}));
        sides.push(lines);
    }
    if every.len() <= MAX_EDGES {
        for (r, l) in sides.iter().enumerate() {
            add_lines(&mut b, l, json!({"region": r, "edges": true}));
        }
    }
    let (lo, hi) = solids
        .iter()
        .flat_map(|s| s.triangles.iter().flatten())
        .fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| {
            ([0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k])))
        });
    let extras = json!({"kind": SURFACE, "regions": names, "triangles": n, "edges": every.len(), "area": area,
        "bounds": {"min": lo, "max": hi}});
    let glb = b.finish("rcfd-surface", extras).map_err(|e| e.to_string())?;
    let numbers = Map::from_iter([
        ("triangles".to_string(), json!(n)),
        ("regions".into(), json!(solids.len())),
        ("edges".into(), json!(every.len())),
        ("area".into(), json!(area)),
    ]);
    Ok((glb, numbers))
}

/// The surface that a script handed over, from the folder of its scene (`rcfd post derive --kind surface`).
pub(crate) fn surface_picture(dir: &Path) -> Result<Derived, RpcError> {
    let p = dir.join(SURFACE_FILE);
    let no = |e: String| err(NOT_FOUND, format!("{}: {e}", p.display()));
    let glb = std::fs::read(&p).map_err(|e| no(e.to_string()))?;
    let (doc, _) = rcfd_post::picture::read_primitives(&glb).map_err(no)?;
    Ok(Derived {
        glb,
        summary: doc["asset"]["extras"].clone(),
    })
}

// ---- the workspace

/// Every wrong argument is refused by this.
fn bad(m: impl Into<String>) -> RpcError {
    err(PARAMS, format!("mesh-making: {}", m.into()))
}

impl Workspace {
    /// Begin the making of `mesh` (its name in `meshes/`) by the tool `tool`. What a script has said of the surface and the
    /// layers of this mesh stays, so an import does not take its picture away.
    pub(crate) fn making(&self, mesh: &str, tool: &str) -> Making<'_> {
        let mut at = blank(mesh, tool, false, own_process());
        if let Some(b) = read(self.root(), mesh).filter(|b| tool == "import_mesh" && b["outside"] == true) {
            for s in ["surface", "layers"] {
                if b["stages"][s]["state"] == "done" {
                    at["stages"][s] = b["stages"][s].clone();
                }
            }
        }
        Making {
            ws: self,
            mesh: mesh.into(),
            at: RefCell::new(at),
            note: RefCell::default(),
        }
    }

    /// The record of `mesh`, with `state`: `working`, `silent` (nothing says whether it still works), `lost` (its process is
    /// gone), `done` or `failed`. `None` when there is none.
    pub(crate) fn made(&self, mesh: &str) -> Option<Map<String, Value>> {
        let mut o = read(self.root(), mesh)?;
        let state = match (o.get("ended").and_then(Value::as_str), o.get("process")) {
            (Some(e), _) => e.to_string(),
            (None, None) => "silent".into(),
            (None, Some(p)) => {
                let (pid, name) = (p["pid"].as_u64().unwrap_or(0), p["name"].as_str().unwrap_or_default());
                let lives = pid == u64::from(std::process::id()) || rcfd_runner::sys::pid_alive(pid as u32, name);
                if lives { "working" } else { "lost" }.into()
            }
        };
        o.insert("state".into(), json!(state));
        Some(o)
    }

    /// `rcfd project mesh-making` (amendment 1): `{mesh, stage, state, surface?, triangles?, cells?, points?, tool?, pid?,
    /// reason?}` or `{mesh, end, reason?}`. It is no tool. The record as it is then.
    pub fn mesh_making(&self, args: &Value) -> Result<Value, RpcError> {
        const KEYS: [&str; 11] = [
            "mesh",
            "stage",
            "state",
            "end",
            "surface",
            "triangles",
            "cells",
            "points",
            "tool",
            "pid",
            "reason",
        ];
        let o = args.as_object().ok_or_else(|| bad("the arguments must be an object"))?;
        if let Some(k) = o.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(bad(format!("unknown argument '{k}'")));
        }
        let text = |k: &str| match o.get(k) {
            None => Ok(None),
            Some(v) => match v.as_str() {
                Some(s) if s.chars().count() <= MAX_TEXT => Ok(Some(s)),
                _ => Err(bad(format!("{k} is a text of at most {MAX_TEXT} characters"))),
            },
        };
        let mesh = text("mesh")?.ok_or_else(|| bad("missing the name of the mesh"))?;
        check_mesh_name(mesh, None).map_err(|m| bad(format!("name '{}': {m}", cut(mesh))))?;
        let (tool, reason) = (text("tool")?, text("reason")?);
        let mut numbers = Map::new();
        for k in ["triangles", "cells", "points"] {
            if let Some(v) = o.get(k) {
                if !v.as_u64().is_some_and(|n| n <= MAX_NUMBER) {
                    return Err(bad(format!("{k} is a whole number from 0 to {MAX_NUMBER}")));
                }
                numbers.insert(k.into(), v.clone());
            }
        }
        let process = match o.get("pid") {
            None => None,
            Some(v) => {
                let pid = v.as_u64().filter(|n| (1..=u64::from(u32::MAX)).contains(n));
                let name = pid.and_then(|n| rcfd_runner::sys::process_name(n as u32));
                let name = name.ok_or_else(|| bad(format!("pid {v} is no process that runs")))?;
                Some(json!({"pid": pid, "name": cut(&name)}))
            }
        };
        let before = read(self.root(), mesh);
        let same = |b: &Map<String, Value>| {
            !b.contains_key("ended")
                && b["outside"] == true
                && process.as_ref().is_none_or(|p| b.get("process") == Some(p))
        };
        let mut now = match before {
            Some(b) if same(&b) => b,
            _ => blank(mesh, tool.unwrap_or("a script"), true, process),
        };
        if let Some(t) = tool {
            now.insert("tool".into(), json!(cut(t)));
        }
        let fields = |k: &str| o.contains_key(k);
        if let Some(e) = o.get("end") {
            if fields("stage") || fields("state") || fields("surface") || !numbers.is_empty() {
                return Err(bad("end stands alone, with reason and pid"));
            }
            match e.as_str() {
                Some("done") => end(&mut now, None),
                Some("failed") => end(&mut now, Some(reason.unwrap_or_default())),
                _ => return Err(bad(format!("end is done or failed, not {e}"))),
            }
        } else {
            let one = |k: &str, of: &[&'static str]| {
                let v = o.get(k).and_then(Value::as_str);
                let v = v.and_then(|v| of.iter().find(|s| **s == v || s.replace(' ', "-") == v));
                v.copied()
                    .ok_or_else(|| bad(format!("{k} is one of {}", of.join(", "))))
            };
            let (stage, state) = (one("stage", &STAGES)?, one("state", &STATES[1..])?);
            if let Some(file) = text("surface")? {
                if (stage, state) != ("surface", "done") {
                    return Err(bad("surface goes with the stage surface when it is done"));
                }
                let (hash, own) = self.take_surface(file)?;
                numbers.extend(own);
                numbers.insert("picture".into(), json!(hash));
            }
            step(&mut now, stage, state, numbers);
            if let Some(r) = reason {
                now.insert("reason".into(), json!(cut(r)));
            }
        }
        write(self.root(), mesh, &now)?;
        if o.get("end").is_some_and(|e| e == "done") {
            self.draw_windows();
        }
        Ok(Value::Object(now))
    }

    /// Read the surface `file` of the project once and keep its picture: the hash and the numbers.
    fn take_surface(&self, file: &str) -> Result<(String, Map<String, Value>), RpcError> {
        let no = |m: String| err(VALIDATION, format!("mesh-making: the surface {}: {m}", cut(file)));
        let (path, _) = resolve_mesh_file(self.root(), self.root(), file)
            .map_err(|m| err(REFUSED, format!("mesh-making: the surface {}: {m}", cut(file))))?;
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("stl")) {
            return Err(no("is no .stl file".into()));
        }
        let mut bytes = Vec::new();
        let read = std::fs::File::open(&path).and_then(|f| {
            if !f.metadata()?.is_file() {
                return Err(std::io::Error::other("is no file"));
            }
            // one byte more than allowed: a file that grows meanwhile is over the limit too
            std::io::Read::read_to_end(&mut std::io::Read::take(f, MAX_SURFACE + 1), &mut bytes)
        });
        read.map_err(|e| no(e.to_string()))?;
        if bytes.len() as u64 > MAX_SURFACE {
            return Err(no(format!("is over {MAX_SURFACE} bytes")));
        }
        let (glb, numbers) = surface_glb(&bytes).map_err(no)?;
        let hash = hash_bytes(&glb).trim_start_matches("fnv64:").to_string();
        scene(self.root(), &hash, SURFACE_FILE, |dir| {
            std::fs::write(dir.join(SURFACE_FILE), &glb).map_err(|e| e.to_string())
        })?;
        Ok((hash, numbers))
    }
}
