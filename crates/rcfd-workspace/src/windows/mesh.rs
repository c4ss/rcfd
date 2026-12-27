//! A window whose scene names a mesh in place of a run (F-1596, ADR 1681): the mesh of a file in `meshes/` or of a case, what
//! is known of its making before it is there, and then the newest run on it.
//!
//! The window's file keeps what was asked for. What it shows now is worked out when it is read ([`Workspace::as_shown`]):
//! a run in the scene, objects coloured by what that run stores, and the key `mesh` with the words for the person. So a mesh
//! that comes into being and a run that starts change no file, and no `draw` that a file claims is believed.

use super::*;
use crate::making;
use crate::meshes::{cell_measure, DEFAULT_MEASURE, MEASURES};
use std::path::PathBuf;
use std::time::SystemTime;

/// The kinds of object a mesh can show (ADR 1681 D2).
pub const SHOWS_OF_MESH: [&str; 2] = ["surface", "cut"];
/// The field that gives each patch its colour.
pub const PATCH: &str = "patch";

/// Length and time of a file or folder; `None` when it is not there.
pub(super) type Stamp = Option<(u64, SystemTime)>;

/// What was read of a target, as long as `files` are as they were.
pub(crate) struct Kept {
    files: Vec<(PathBuf, Stamp)>,
    /// The mesh file, relative to the project, when there is one.
    file: Option<String>,
    got: Result<Arc<Drawn>, String>,
}

/// A mesh that is there.
pub(crate) struct Drawn {
    mesh: Mesh,
    /// The folder of its store ([`making::SCENES`]).
    hash: String,
    /// The hash a run on the file has in its record.
    of_file: Option<String>,
}

/// What `scene.mesh` names.
pub(super) struct Target {
    /// Relative to the project.
    rel: String,
    case: bool,
    /// The mesh file: `rel`, or the one the case names.
    file: Option<String>,
    /// `None` when the file is not there yet.
    mesh: Option<Arc<Drawn>>,
    /// Its store is there to draw from; always, but for a server that only reads (ADR 1681 R1).
    drawn: bool,
}

pub(super) fn stamp(p: &Path) -> Stamp {
    let m = std::fs::metadata(p).ok()?;
    let own = (m.len(), m.modified().ok()?);
    if !m.is_dir() {
        return Some(own);
    }
    let inside = std::fs::read_dir(p).ok()?.flatten().filter_map(|e| stamp(&e.path()));
    Some(inside.fold((0, own.1), |a, b| (a.0 + b.0, a.1.max(b.1))))
}

fn count(n: u64, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// One stage in words, only with what is known of it (ADR 1681 D5).
fn stage_words(name: &str, s: &Value, read: bool) -> String {
    let what = if read && name == "inside" { "read" } else { name };
    let state = s["state"].as_str().unwrap_or_default();
    let mut all = vec![format!("{what}: {state}")];
    for (k, one) in [
        ("triangles", "triangle"),
        ("regions", "region"),
        ("layers", "layer"),
        ("cells", "cell"),
        ("points", "point"),
    ] {
        if let Some(n) = s[k].as_u64() {
            all.push(count(n, one));
        }
    }
    if let Some(a) = s["area"].as_f64() {
        all.push(format!("{a:.4} m2"));
    }
    for m in MEASURES {
        if let (Some(max), Some(mean)) = (s[m]["max"].as_f64(), s[m]["mean"].as_f64()) {
            all.push(format!("{} at most {max:.3}, mean {mean:.3}", m.replace('_', " ")));
        }
    }
    if let Some(n) = s["steep"].as_u64() {
        all.push(format!("{} over 70 degrees", count(n, "face")));
    }
    if let Some(t) = s["seconds"].as_f64() {
        all.push(format!("{t:.1} s"));
    }
    all.join(", ")
}

impl Workspace {
    /// What `scene.mesh` = `v` names, or why it cannot be shown.
    pub(super) fn target(&self, v: &Value) -> Result<Target, String> {
        let given = v
            .as_str()
            .ok_or_else(|| format!("{v} is not the path of a mesh or a case"))?;
        let path = self.project().resolve(given).map_err(|e| format!("{given}: {e}"))?;
        let rel = self.rel(&path);
        let case = !rel.starts_with("meshes/");
        if case && !path.extension().is_some_and(|e| e == "toml" || e == "json") {
            return Err(format!("{rel} is neither in meshes/ nor a case file"));
        }
        if case && !path.is_file() {
            return Err(format!("{rel}: there is no such case"));
        }
        let mut t = Target {
            file: (!case).then(|| rel.clone()),
            rel,
            case,
            mesh: None,
            drawn: false,
        };
        if !case && !path.exists() {
            let name = t.rel.trim_start_matches("meshes/");
            crate::meshes::check_mesh_name(name, None).map_err(|m| format!("{}: {m}", t.rel))?;
            return Ok(t);
        }
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        let kept = lock().kept.get(&t.rel).cloned();
        let there = |k: &Kept| match &k.got {
            Ok(d) => making::scene_dir(self.root(), &d.hash).join(STORE_FILE).is_file(),
            Err(_) => true,
        };
        let same = |k: &Kept| k.files.iter().all(|(p, s)| stamp(p) == *s) && (self.read_only || there(k));
        let kept = match kept.filter(|k| same(k)) {
            Some(k) => k,
            None => {
                let k = Arc::new(self.read_target(&t, &path));
                probes::keep(&mut lock().kept, 4, t.rel.clone(), k.clone());
                k
            }
        };
        t.file.clone_from(&kept.file);
        t.mesh = Some(kept.got.clone()?);
        t.drawn = there(&kept);
        Ok(t)
    }

    fn read_target(&self, t: &Target, path: &Path) -> Kept {
        // the stamps are taken before the files are read: one that changes meanwhile is read again
        let mut files = vec![(path.to_path_buf(), stamp(path))];
        let mut file = t.file.clone();
        let said = |e: RpcError| match e.data.as_ref().and_then(|d| d["diagnostics"][0]["message"].as_str()) {
            Some(m) if !e.message.contains(m) => format!("{}: {m}", e.message),
            _ => e.message,
        };
        let got = (|| {
            let mesh = if t.case {
                let bytes = rcfd_project::atomic::read(path).map_err(|e| e.to_string())?;
                if rcfd_runner::mesh::solid_case(&bytes, path) {
                    return Err(format!(
                        "{} is a solid case; a window does not draw the mesh of one",
                        t.rel
                    ));
                }
                let mesh = self.case_run_mesh(&t.rel, |p, rel| {
                    files.push((p.to_path_buf(), stamp(p)));
                    file = Some(rel.to_string());
                });
                mesh.map_err(said)?
            } else {
                let cells = rcfd_api::mesh_preview::file_cells(path);
                self.within_limit(&t.rel, cells).map_err(said)?;
                self.mesh_of_file(&t.rel)
                    .map_err(said)?
                    .ok_or_else(|| format!("{} holds solid elements; a window does not draw them", t.rel))?
            };
            // also where the cells could not be counted before
            self.within_limit(&t.rel, Some(mesh.n_cells() as u64)).map_err(said)?;
            let hash = match self.read_only {
                true => making::scene_hash(&mesh),
                false => making::mesh_scene(self.root(), &mesh).map_err(said)?,
            };
            let of_file = (!t.case).then(|| rcfd_runner::mesh::mesh_hash(path)).flatten();
            Ok(Arc::new(Drawn { mesh, hash, of_file }))
        })();
        Kept { files, file, got }
    }

    /// The meshes and cases that a scene can name, at most 20.
    pub(super) fn mesh_names(&self) -> Value {
        let mut all = crate::meshes::mesh_paths(self.root());
        all.extend(self.project().cases().unwrap_or_default());
        all.truncate(20);
        json!(all)
    }

    /// Whether an open window shows the mesh `name` of `meshes/`, by itself or as the mesh file of a case.
    pub(crate) fn shows_mesh(&self, name: &str) -> bool {
        let file = format!("meshes/{name}");
        let files = self.window_files().unwrap_or_default();
        open_ones(&files).iter().any(|(_, o)| {
            let Some(given) = o["scene"]["mesh"].as_str() else {
                return false;
            };
            given == file || (!given.starts_with("meshes/") && self.case_mesh_file(given).is_some_and(|f| f == file))
        })
    }

    /// [`Workspace::check_object`] for a scene of a mesh: what is drawn of object `name`, null while the mesh is not there.
    pub(super) fn check_on_mesh(&self, m: &Value, name: &str, v: &Value, out: &mut Issues) -> Option<Value> {
        match self.target(m) {
            Ok(t) => self.on_mesh(t.mesh.as_deref(), name, v, out),
            Err(e) => {
                issue(out, "scene.mesh", e, Some(self.mesh_names()));
                None
            }
        }
    }

    fn on_mesh(&self, d: Option<&Drawn>, name: &str, v: &Value, out: &mut Issues) -> Option<Value> {
        let here = format!("scene.objects.{name}");
        let k = |s: &str| format!("{here}.{s}");
        let before = out.len();
        let Some(o) = v.as_object() else {
            issue(out, here, "is an object with show", Some(json!(SHOWS_OF_MESH)));
            return None;
        };
        let show = match o.get("show").and_then(Value::as_str) {
            Some(s) if SHOWS_OF_MESH.contains(&s) => s,
            Some(s) if SHOWS.contains(&s) => {
                let why = format!("{s} is made from a field that a run stores, and this scene shows a mesh");
                issue(out, k("show"), why, Some(json!(SHOWS_OF_MESH)));
                return None;
            }
            _ => {
                let v = o.get("show").cloned().unwrap_or(Value::Null);
                let why = format!("{v} is not a kind of object");
                issue(out, k("show"), why, Some(json!(SHOWS_OF_MESH)));
                return None;
            }
        };
        let surface = show == "surface";
        let mut keys = vec!["show", "field", "range", "opacity"];
        keys.extend(if surface {
            &["patch", "edges"][..]
        } else {
            &["axis", "at", "edges"]
        });
        known_keys(o, &keys, &here, out);
        let (range, edges) = look(o, &here, out);
        let edges = edges.unwrap_or(true);
        let mut have: Vec<&str> = MEASURES.to_vec();
        if surface {
            have.insert(0, PATCH);
        }
        let field = match o.get("field") {
            None if surface => PATCH,
            None => DEFAULT_MEASURE,
            Some(f) => match have.iter().find(|h| f == **h) {
                Some(h) => h,
                None => {
                    let why = format!("{f} is not known of a mesh");
                    issue(out, k("field"), why, Some(json!(have)));
                    PATCH
                }
            },
        };
        if range.is_some() && field == PATCH {
            issue(
                out,
                k("range"),
                "goes with a measure; a patch has a colour and no value",
                None,
            );
        }
        let at = (!surface).then(|| plane(o, d.map(|d| &d.mesh), &here, out)).flatten();
        let patch = o.get("patch").filter(|_| surface);
        if let Some(p) = patch {
            let names: Option<Vec<&str>> = d.map(|d| d.mesh.patches().iter().map(|p| p.name.as_str()).collect());
            let there = p
                .as_str()
                .is_some_and(|p| names.as_ref().is_none_or(|n| n.contains(&p)));
            if !there {
                issue(
                    out,
                    k("patch"),
                    format!("{p} is not a patch of the mesh"),
                    names.map(|n| json!(n)),
                );
            }
        }
        if out.len() > before {
            return None;
        }
        let Some(d) = d else {
            return Some(Value::Null);
        };
        let key = json!([d.hash, o]).to_string();
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, v)) = lock().drawn.get(&key) {
            return Some(v.clone());
        }
        let v = if surface {
            self.mesh_surface(d, patch.and_then(Value::as_str), field, range, edges)
        } else {
            let args =
                json!({"kind": "slice", "field": field, "axis": o["axis"], "at": at, "whole": true, "edges": edges});
            self.mesh_cut(d, args, range)
        };
        match v {
            Ok(v) => {
                probes::keep(&mut lock().drawn, probes::KEPT, key, (0, v.clone()));
                Some(v)
            }
            Err(e) => {
                issue(out, k("show"), e, None);
                None
            }
        }
    }

    fn mesh_surface(
        &self,
        d: &Drawn,
        patch: Option<&str>,
        field: &str,
        range: Option<[f64; 2]>,
        edges: bool,
    ) -> Result<Value, String> {
        let mesh = &d.mesh;
        let index = patch.and_then(|p| mesh.patches().iter().position(|q| q.name == p));
        let faces = match index {
            Some(i) => mesh.patches()[i].faces(),
            None => mesh.n_internal_faces()..mesh.n_faces(),
        };
        let corners = faces
            .clone()
            .flat_map(|f| mesh.face_points(f).iter().map(|&p| mesh.points()[p]));
        let (lo, hi) = box_of(corners).ok_or("this surface has no faces")?;
        let triangles: usize = faces.clone().map(|f| mesh.face_points(f).len().saturating_sub(2)).sum();
        let mut v = json!({"mesh": d.hash, "snapshot": 0, "show": "surface", "box": {"min": lo, "max": hi},
            "field": field, "triangles": triangles, "patch": patch, "patch_index": index});
        if field == PATCH {
            v["patches"] = json!(mesh.patches().iter().map(|p| &p.name).collect::<Vec<_>>());
        } else {
            let all = cell_measure(mesh, field).ok_or("this measure is not known")?;
            let (lo, hi) = span(faces.map(|f| all[mesh.owner()[f]]));
            v["range"] = json!(range.unwrap_or([lo, hi]));
            v["unit"] = json!(making::unit_of(field));
        }
        if edges {
            say_edges(&mut v, derive::surface_sides(mesh, patch).map_or(0, |s| s.len()));
        }
        Ok(v)
    }

    fn mesh_cut(&self, d: &Drawn, args: Value, range: Option<[f64; 2]>) -> Result<Value, String> {
        let mut r = Reader::open(&making::scene_dir(self.root(), &d.hash)).map_err(|e| e.to_string())?;
        let s = derive::derive(&mut r, 0, &args).map_err(|e| e.message)?.summary;
        if s["bounds"].is_null() {
            return Err("this cut is empty: there is nothing to draw".into());
        }
        let field = args["field"].as_str().unwrap_or_default();
        let mut v = json!({"mesh": d.hash, "snapshot": 0, "show": "cut", "box": s["bounds"], "field": field,
            "unit": making::unit_of(field), "range": range.map_or(s["range"].clone(), |r| json!(r)),
            "triangles": s["triangles"], "cells": s["stats"]["cells_cut"], "derive": args});
        if let Some(n) = s["edges"].as_u64() {
            say_edges(&mut v, n as usize);
        }
        Ok(v)
    }

    /// The camera that `c` asks for when there is no picture yet: an eye is one already, anything else is checked and worked
    /// out from the first picture (ADR 1681 D6), `{}` until then.
    pub(super) fn camera_later(&self, c: Option<&Value>, scene: &Value, out: &mut Issues) -> Option<Value> {
        let unit = json!({"box": {"min": [0.0, 0.0, 0.0], "max": [1.0, 1.0, 1.0]}});
        let names = scene["objects"].as_object().into_iter().flat_map(|o| o.keys());
        let any: Map<String, Value> = names.map(|n| (n.clone(), unit.clone())).collect();
        let v = self.camera(c, scene, &Value::Object(any), out)?;
        let eye = c.is_some_and(|c| c.get("eye").is_some());
        Some(if eye { v } else { json!({}) })
    }

    // ---- what the window shows now

    /// The window files, those of open windows with a mesh as they are shown.
    pub(super) fn shown_files(&self, files: &Files) -> Files {
        let one = |n: &String, b: &Vec<u8>| {
            let o = read_file(n, b)
                .ok()
                .filter(|o| is(o, "open") && o["scene"].get("mesh").is_some())?;
            serde_json::to_vec(&Value::Object(self.as_shown(n, &o))).ok()
        };
        files
            .iter()
            .map(|(n, b)| (n.clone(), one(n, b).unwrap_or_else(|| b.clone())))
            .collect()
    }

    /// Window `name` with the file `o` as it is shown: for an open window of a mesh the picture of the run, of the mesh or of
    /// its surface, the newest there is, and `mesh: {of, showing, says, stages?, making?, run?}`. Any other window as it is.
    pub(super) fn as_shown(&self, name: &str, o: &Map<String, Value>) -> Map<String, Value> {
        let mut out = o.clone();
        let Some(of) = o["scene"].get("mesh") else {
            return out;
        };
        if !is(o, "open") {
            self.probes_on(&mut out, None);
            return out;
        }
        let mut says: Vec<String> = Vec::new();
        let target = self.target(of);
        let file = match &target {
            Ok(t) => t.file.clone(),
            Err(_) => of.as_str().and_then(|m| match m.starts_with("meshes/") {
                true => Some(m.to_string()),
                false => self.case_mesh_file(m),
            }),
        };
        let made = file.as_deref().and_then(|f| self.made(f.trim_start_matches("meshes/")));
        let objects = o["scene"]["objects"].as_object().cloned().unwrap_or_default();
        let mut mesh = json!({"of": of});
        let mut shown: Option<(&str, Value)> = None;
        if let (Ok(t), true) = (&target, o["scene"].get("follow") != Some(&json!(false))) {
            let (run, why) = self.run_on(t, o.get("since").and_then(Value::as_str).unwrap_or_default());
            says.extend(why);
            if let Some(run) = run {
                match self.on_run(name, &run, &o["scene"]) {
                    Ok((scene, draw, words)) => {
                        out.insert("scene".into(), scene);
                        mesh["run"] = json!(run);
                        says.push(words);
                        shown = Some(("run", draw));
                    }
                    Err(e) => says.push(format!(
                        "stays with the mesh: run {run} cannot be shown in its place, {e}"
                    )),
                }
            }
        }
        // a surface that a script gave after the mesh file was written belongs to the next mesh
        let newer = |m: &Map<String, Value>| {
            let written = file.as_ref().and_then(|f| stamp(&self.root().join(f)));
            let started = m["started"].as_str().and_then(rcfd_project::time::parse_utc);
            let written = written.and_then(|s| s.1.duration_since(SystemTime::UNIX_EPOCH).ok());
            started.zip(written).is_none_or(|(s, w)| s > w.as_secs_f64())
        };
        let there = target.as_ref().ok().and_then(|t| t.mesh.clone());
        let undrawn = there.is_some() && target.as_ref().is_ok_and(|t| !t.drawn);
        if shown.is_none() {
            let hash = made
                .as_ref()
                .filter(|m| there.is_none() || undrawn || newer(m))
                .and_then(|m| m["stages"]["surface"]["picture"].as_str());
            if let Some(draw) = hash.and_then(|h| self.on_surface(h, &objects, &mut says)) {
                shown = Some(("surface", draw));
            }
        }
        if shown.as_ref().is_none_or(|s| s.0 == "surface") && undrawn {
            let of = target.as_ref().map(|t| t.rel.as_str()).unwrap_or_default();
            says.push(format!(
                "the picture of {of} is not made yet, and this server only reads the project: list_windows or open_window of a server that may write makes it"
            ));
        }
        if let (None, Some(d), false) = (&shown, &there, undrawn) {
            let mut draw = Map::new();
            for (n, v) in &objects {
                let mut i = Issues::new();
                match self.on_mesh(Some(d), n, v, &mut i) {
                    Some(x) if i.is_empty() => drop(draw.insert(n.clone(), x)),
                    _ => says.extend(i.first().map(|i| format!("{}: {}", i.key, i.reason))),
                }
            }
            shown = Some(("mesh", Value::Object(draw)));
        }
        if let Err(e) = &target {
            says.push(e.clone());
        }
        if let Some(m) = &made {
            let words = self.making_words(m, there.is_some() && !newer(m));
            says.extend(words);
            let read = m["tool"] == "import_mesh" && m["outside"] == false;
            mesh["stages"] = making::STAGES
                .iter()
                .map(|s| {
                    let v = &m["stages"][*s];
                    json!({"stage": s, "state": v["state"], "since": v.get("since"), "says": stage_words(s, v, read)})
                })
                .collect();
            let mut m = m.clone();
            for k in ["format", "version", "stages", "process"] {
                m.remove(k);
            }
            mesh["making"] = Value::Object(m);
        } else if there.is_none() && target.is_ok() {
            says.push(format!(
                "waits for {}: it is not there yet",
                file.as_deref().unwrap_or_default()
            ));
        }
        let (showing, draw) = shown.unwrap_or(("waiting", json!({})));
        mesh["showing"] = json!(showing);
        mesh["says"] = json!(says);
        self.probes_on(&mut out, mesh["run"].as_str());
        out.insert("draw".into(), draw);
        out.insert("mesh".into(), mesh);
        self.first_view(name, &mut out);
        out
    }

    /// What a making says beside its stages.
    fn making_words(&self, m: &Map<String, Value>, there: bool) -> Vec<String> {
        let mut all = Vec::new();
        let inside = m["stages"]["inside"]["state"] == "now";
        match m["state"].as_str().unwrap_or_default() {
            "lost" => all.push("ended without a result".to_string()),
            "failed" => all.push("failed".to_string()),
            "done" if !there && m["outside"] == true => all.push("made; not imported yet".into()),
            "done" => {}
            state => {
                if state == "silent" {
                    let at = m["heard"].as_str().unwrap_or_default();
                    all.push(format!(
                        "the last word came at {at}; whether it still works is not known"
                    ));
                }
                if inside {
                    all.push("no picture of this stage".into());
                }
            }
        }
        all
    }

    /// The camera of a window that was opened before its first picture: worked out once and then left (ADR 1681 D6).
    fn first_view(&self, name: &str, o: &mut Map<String, Value>) {
        let empty = |v: &Value| v.as_object().is_none_or(Map::is_empty);
        if !empty(&o["view"]) || empty(&o["draw"]) {
            return;
        }
        let key = json!([name, o.get("since"), o["scene"].get("camera")]).to_string();
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        let known = lock().views.get(&key).cloned();
        let view = known.or_else(|| {
            let v = self.camera(o["scene"].get("camera"), &o["scene"], &o["draw"], &mut Issues::new());
            // a frame may name an object that this picture does not have
            let v = v.or_else(|| self.camera(None, &o["scene"], &o["draw"], &mut Issues::new()))?;
            probes::keep(&mut lock().views, probes::KEPT, key, v.clone());
            Some(v)
        });
        if let Some(v) = view {
            o.insert("view".into(), v);
        }
    }

    /// The picture of a surface that a script handed over, for the surfaces of the scene; `None` when it does not read.
    fn on_surface(&self, hash: &str, objects: &Map<String, Value>, says: &mut Vec<String>) -> Option<Value> {
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        let known = lock().surfaces.get(hash).cloned();
        let s = known.or_else(|| {
            let s = making::surface_picture(&making::scene_dir(self.root(), hash))
                .ok()?
                .summary;
            probes::keep(&mut lock().surfaces, probes::KEPT, hash.to_string(), s.clone());
            Some(s)
        })?;
        let mut draw = Map::new();
        for (n, o) in objects {
            if o["show"] != "surface" {
                says.push(format!("{n}: a cut waits for the mesh"));
                continue;
            }
            let regions = s["regions"].as_array()?;
            let patch = o.get("patch");
            let index = patch.and_then(|p| regions.iter().position(|r| r == p));
            if patch.is_some() && index.is_none() {
                says.push(format!("{n}: the surface has no region of this name"));
                continue;
            }
            let by_patch = o.get("field").is_none_or(|f| f == PATCH);
            if !by_patch {
                says.push(format!("{n}: a surface has no measure yet, so it has one colour"));
            }
            let mut v = json!({"mesh": hash, "snapshot": 0, "show": "surface", "box": s["bounds"],
                "field": by_patch.then_some(PATCH), "triangles": s["triangles"], "patch": patch, "patch_index": index,
                "derive": {"kind": derive::SURFACE}});
            if by_patch {
                v["patches"] = s["regions"].clone();
            }
            if o.get("edges") != Some(&json!(false)) {
                say_edges(&mut v, s["edges"].as_u64().unwrap_or(0) as usize);
            }
            draw.insert(n.clone(), v);
        }
        Some(Value::Object(draw))
    }

    /// The newest run on `t` that was created after `since` and has a snapshot (ADR 1681 D7), and why a newer one is not shown.
    fn run_on(&self, t: &Target, since: &str) -> (Option<String>, Option<String>) {
        // `r-<yyyymmddThhmmss>-<hex>`, so older runs need not be read
        let first: String = since.chars().take(19).filter(|c| !"-:".contains(*c)).collect();
        let to_ms = |s: &str| s.get(..23).unwrap_or(s).to_string();
        let mut why = None;
        let ids = if since.is_empty() {
            Vec::new()
        } else {
            self.project().run_ids().unwrap_or_default()
        };
        for id in ids
            .into_iter()
            .rev()
            .take_while(|id| id.get(2..17).is_none_or(|t| t >= first.as_str()))
        {
            let Ok(r) = self.project().read_run(&id) else { continue };
            let mesh = t.mesh.as_ref().and_then(|m| m.of_file.as_ref());
            let same = if t.case {
                r.case == t.rel
            } else {
                mesh.is_some() && r.mesh_hash.as_ref() == mesh
            };
            if !same || to_ms(&r.created) < to_ms(since) {
                continue;
            }
            let dir = self.project().run_dir(&id).map(|d| d.join("fields"));
            let store = dir.ok().filter(|d| d.join(STORE_FILE).is_file());
            let n = store.and_then(|d| Reader::open(&d).ok()).map(|r| r.snapshots().len());
            match n {
                Some(n) if n > 0 => return (Some(id), why),
                _ => why = why.or(Some(format!("run {id} has stored no picture yet"))),
            }
        }
        (None, why)
    }

    /// The scene on `run` in place of the mesh, its first picture and what changed in words (ADR 1681 A5).
    fn on_run(&self, name: &str, run: &str, scene: &Value) -> Result<(Value, Value, String), String> {
        let key = json!([name, run, scene]).to_string();
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(b) = lock().begun.get(&key) {
            return Ok(b.clone());
        }
        let mut i = Issues::new();
        let said = |i: &Issues| {
            i.first()
                .map_or_else(String::new, |i| format!("{}: {}", i.key, i.reason))
        };
        let st = self
            .stored_at(&json!(run), "run", None, &mut i)
            .ok_or_else(|| said(&i))?;
        let have = st.cell_fields();
        let first = have.first().ok_or("it stores no field of the cells")?;
        let on_surface = if have.contains(&"p") { "p" } else { first };
        let on_cut = if st.has_velocity() { "speed" } else { on_surface };
        let mut scene = scene.clone();
        scene["run"] = json!(run);
        let (mut draw, mut words) = (Map::new(), Vec::new());
        for (n, o) in scene["objects"].as_object_mut().into_iter().flatten() {
            let surface = o["show"] == "surface";
            let field = if surface { on_surface } else { on_cut };
            let was = o["field"]
                .as_str()
                .unwrap_or(if surface { PATCH } else { DEFAULT_MEASURE });
            words.push(format!("{n} by {field} in place of {was}"));
            let Some(o) = o.as_object_mut() else { continue };
            o.insert("field".into(), json!(field));
            o.remove("range");
            o.entry("edges").or_insert(json!(true));
            let d = self.check_object(Some(&json!(run)), n, &Value::Object(o.clone()), None, &mut i);
            draw.insert(n.clone(), d.filter(|_| i.is_empty()).ok_or_else(|| said(&i))?);
        }
        let b = (
            scene,
            Value::Object(draw),
            format!("shows run {run}: {}", words.join(", ")),
        );
        probes::keep(&mut lock().begun, probes::KEPT, key, b.clone());
        Ok(b)
    }

    /// Make what the open windows of meshes draw from (ADR 1681 R2): cheap when it is there. What cannot be made is said by
    /// `list_windows`.
    pub fn draw_windows(&self) {
        let files = self.window_files().unwrap_or_default();
        let shown: BTreeMap<String, Map<String, Value>> = open_ones(&files)
            .into_iter()
            .filter(|(_, o)| o["scene"].get("mesh").is_some())
            .map(|(n, o)| (n.to_string(), self.as_shown(&n, &o)))
            .collect();
        if !shown.is_empty() {
            self.tidy_scenes(&shown);
        }
    }

    /// Take old stores away, but not those that the windows in `shown` draw from.
    pub(super) fn tidy_scenes(&self, shown: &BTreeMap<String, Map<String, Value>>) {
        if self.read_only {
            return;
        }
        let used: Vec<String> = shown
            .values()
            .flat_map(|o| o["draw"].as_object().into_iter().flat_map(|d| d.values()))
            .filter_map(|d| d["mesh"].as_str().map(String::from))
            .collect();
        making::tidy(self.root(), &used);
    }
}
