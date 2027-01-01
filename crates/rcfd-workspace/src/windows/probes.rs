//! Probes in the scene of a window, the window of their curves, and what of both is shown while a run computes (F-1422,
//! ADR 1543).
//!
//! A probe is kept in its window's file beside the scene: `probes: {<name>: {at | patch with side or near, field, run?,
//! monitor?, point, cell}}`. A window of curves has `curve: {of: "<window>"}` and an empty scene. Values are never kept:
//! [`Workspace::list_windows`] and `sample_field` read them from the run's store. A value is the stored value of the cell
//! that holds the point, which is also what a `probe` report of a case records.

use super::*;
use rcfd_post::derived::{cell_at, line_points, nearest_inside};
use std::sync::Arc;

/// Most probes of a window (ADR 1543 D4).
pub const MAX_PROBES: usize = 16;
/// Most points of one `sample_field`.
pub const MAX_POINTS: usize = 200;
/// Most snapshots of a history that are given one by one.
pub const MAX_HISTORY: usize = 2000;
/// The values of all histories of an answer, when the caller names no number.
const HISTORY_VALUES: usize = 600;
/// Meshes and pictures kept in memory.
pub(super) const KEPT: usize = 64;

/// The stored values of one cell: the mesh's hash, and step and value of each snapshot from the first.
type Series = (u64, Vec<(u64, f64)>);

/// What has been worked out for a snapshot and is not worked out again. A cache only: without it every answer is the same.
#[derive(Default)]
pub(crate) struct Live {
    meshes: BTreeMap<String, (u64, Arc<Mesh>)>,
    /// F-1616: by solid run: why its surfaces have no names, and the mesh file that hangs on as it was then.
    unnamed: BTreeMap<String, (Option<(mesh::Stamp, std::path::PathBuf)>, String)>,
    /// By scene run and object: the snapshot and `draw`.
    pub(super) drawn: BTreeMap<String, (usize, Value)>,
    /// By run, field, cell and the connectivity the cell's number belongs to (0 for a mesh at rest).
    series: BTreeMap<(String, String, usize, u64), Series>,
    /// By the mesh's hash: its connectivity.
    joined: BTreeMap<u64, u64>,
    /// F-1596: the meshes of scenes, by the path a scene names.
    pub(super) kept: BTreeMap<String, Arc<mesh::Kept>>,
    /// F-1596: what a surface says of itself, by its hash.
    pub(super) surfaces: BTreeMap<String, Value>,
    /// F-1596: by window, run and scene: the scene of a mesh gone on to a run, its first picture and the words.
    pub(super) begun: BTreeMap<String, (Value, Value, String)>,
    /// By run and probe: its place in the run that a window of a mesh has gone on to (F-1597).
    placed: BTreeMap<String, Map<String, Value>>,
    /// F-1596: the camera of a window opened before its first picture.
    pub(super) views: BTreeMap<String, Value>,
    /// By run: the lines of its residuals (F-1532).
    pub(super) lines: BTreeMap<String, chart::Lines>,
}

/// `map` with `key`, emptied first when it has grown too long.
pub(super) fn keep<K: Ord, V>(map: &mut BTreeMap<K, V>, most: usize, key: K, value: V) {
    if map.len() >= most && !map.contains_key(&key) {
        map.clear();
    }
    map.insert(key, value);
}

fn said(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Where a probe stands: its point, its cell and, when the mesh moves, the connectivity the cell's number belongs to.
type Place = (V3, usize, Option<u64>);

/// Writes `place` into the probe `p`.
fn put(p: &mut Map<String, Value>, (q, c, joined): Place) {
    p.remove("connectivity");
    p.insert("point".into(), json!(q));
    p.insert("cell".into(), json!(c));
    if let Some(j) = joined {
        p.insert("connectivity".into(), json!(format!("{j:016x}")));
    }
}

/// Why a point of a moving mesh has no course over time (F-1581, ADR 1667 D3).
fn no_course(run: &str) -> String {
    format!("the mesh of {run} moves, so another cell is at this point at every time: a course is given for a probe on a patch")
}

/// The stored values of `field` (or `speed`) of snapshot `i` in `cells`.
pub(crate) fn cell_values(r: &mut Reader, i: usize, field: &str, cells: &[usize]) -> Result<Vec<f64>, String> {
    if field != "speed" {
        return r.read_subset(i, field, cells).map_err(said);
    }
    let three_d = r.fields(i).map_err(said)?.iter().any(|f| f.name == "uz");
    let (x, y) = (
        r.read_subset(i, "ux", cells).map_err(said)?,
        r.read_subset(i, "uy", cells).map_err(said)?,
    );
    let z = if three_d {
        r.read_subset(i, "uz", cells).map_err(said)?
    } else {
        vec![0.0; cells.len()]
    };
    Ok((0..cells.len()).map(|k| norm([x[k], y[k], z[k]])).collect())
}

/// The fields a cell has a value of: the stored ones and `speed`.
fn cell_field_names(st: &Stored) -> Vec<String> {
    let mut have: Vec<String> = st.cell_fields().into_iter().map(String::from).collect();
    if st.has_velocity() {
        have.push("speed".into());
    }
    have
}

/// The patch, its face furthest to the side `dir` or nearest to `near`.
fn face_of(mesh: &Mesh, patch: &str, dir: Option<V3>, near: Option<V3>) -> Option<usize> {
    let own = surfaces::faces(mesh, patch)?;
    let faces = own.iter().copied();
    let c = mesh.face_centres();
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let closest = |to: V3, among: &mut dyn Iterator<Item = usize>| {
        among.min_by(|&a, &b| norm(sub(c[a], to)).total_cmp(&norm(sub(c[b], to))))
    };
    match (dir, near) {
        (Some(d), _) => {
            let d = unit(d);
            let (lo, hi) = box_of(
                faces
                    .clone()
                    .flat_map(|f| mesh.face_points(f).iter().map(|&p| mesh.points()[p])),
            )?;
            let far = faces.clone().map(|f| dot(c[f], d)).fold(f64::NEG_INFINITY, f64::max);
            let equal = far - 1e-9 * norm(sub(hi, lo));
            let middle = [0, 1, 2].map(|k| 0.5 * (lo[k] + hi[k]));
            closest(middle, &mut faces.filter(|&f| dot(c[f], d) >= equal))
        }
        (_, Some(q)) => closest(q, &mut faces.clone()),
        _ => None,
    }
}

impl Workspace {
    /// The mesh of `run` at snapshot `i` as its store has it.
    pub(super) fn stored_mesh(&self, run: &str, r: &mut Reader, i: usize) -> Result<Arc<Mesh>, String> {
        let hash = r.mesh_hash_at(i).map_err(said)?;
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        {
            let live = lock();
            // a run without names is looked at again when its mesh file is another one now
            let waits = |f: &(mesh::Stamp, std::path::PathBuf)| mesh::stamp(&f.1) != f.0;
            let again = live
                .unnamed
                .get(run)
                .is_some_and(|(f, _)| f.as_ref().is_some_and(waits));
            if let Some((_, m)) = live.meshes.get(run).filter(|(h, _)| *h == hash && !again) {
                return Ok(m.clone());
            }
        }
        let mut m = r.mesh_at(i).map_err(said)?;
        let dir = self.project().run_dir(run).map_err(said)?;
        let named = crate::surfaces::recall(&dir, &mut m);
        let m = Arc::new(m);
        let mut live = lock();
        keep(&mut live.meshes, 4, run.to_string(), (hash, m.clone()));
        live.unnamed.remove(run);
        if let Err(e) = named {
            let file = e.file.map(|f| (mesh::stamp(&f), f));
            keep(&mut live.unnamed, KEPT, run.to_string(), (file, e.why));
        }
        Ok(m)
    }

    /// What a refusal of a surface's name adds when the surfaces of the solid run `run` have no names (F-1616, ADR 1699 D6).
    pub(super) fn no_names(&self, run: &Value) -> String {
        let live = self.live.lock().unwrap_or_else(|e| e.into_inner());
        let why = run.as_str().and_then(|r| live.unnamed.get(r));
        why.map_or_else(String::new, |(_, why)| {
            format!("; the surfaces of this run have no names: {why}")
        })
    }

    /// What the cell numbers of `run` at snapshot `i` belong to, for a mesh that moves (F-1581, ADR 1667 amendment 2).
    fn joined(&self, r: &mut Reader, i: usize, m: &Mesh) -> Result<u64, String> {
        let hash = r.mesh_hash_at(i).map_err(said)?;
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(j) = lock().joined.get(&hash) {
            return Ok(*j);
        }
        let j = rcfd_tsstore::connectivity(m);
        keep(&mut lock().joined, KEPT, hash, j);
        Ok(j)
    }

    /// The snapshot of `run` that is shown at `m` (F-1423): the clock's own, or the nearest in time or step; `None` when it has none.
    pub(super) fn shown_at(&self, m: &stage::Moment, run: &str) -> Option<usize> {
        let Some((own, i, step, time)) = &m.at else {
            return self.shown_snapshot(run);
        };
        let dir = self.project().run_dir(run).ok()?.join("fields");
        let r = Reader::open(&dir).ok()?;
        let last = r.snapshots().len().checked_sub(1)?;
        if own == run {
            return Some((*i).min(last));
        }
        let timed = r.snapshots().iter().any(|s| s.time != 0.0);
        if timed && m.report["x"] == "time" {
            r.by_time(*time, rcfd_tsstore::Pick::Nearest)
        } else {
            r.by_step(*step, rcfd_tsstore::Pick::Nearest)
        }
    }

    /// The snapshot that is shown of `run` now, by the clock of the windows (F-1423, [`Workspace::shown_at`]); while it
    /// follows live (the second value), the one of [`Workspace::shown_snapshot`].
    fn shown_now(&self, run: &str) -> (Option<usize>, bool) {
        let m = self.window_files().and_then(|f| self.moment(&f));
        m.map_or_else(
            |_| (self.shown_snapshot(run), true),
            |m| (self.shown_at(&m, run), m.at.is_none()),
        )
    }

    /// The snapshot that is shown of `run`: its newest (F-1422). A window's clock (F-1423) is asked here.
    fn shown_snapshot(&self, run: &str) -> Option<usize> {
        let dir = self.project().run_dir(run).ok()?.join("fields");
        Reader::open(&dir).ok()?.snapshots().len().checked_sub(1)
    }

    /// The run's state (`running`, `finished`, ...).
    fn state_of(&self, run: &str) -> Value {
        self.project()
            .read_status(run)
            .map_or(Value::Null, |s| json!(crate::queries::state_name(s.state)))
    }

    /// The windows of `list_windows` as they are now: what is drawn of an open window's objects and the values of its
    /// probes are those of the snapshot shown (ADR 1543 D5). Nothing is written.
    pub(super) fn bring_up_to_now(&self, windows: &mut BTreeMap<String, Map<String, Value>>, moment: &stage::Moment) {
        let mut shown: BTreeMap<String, Option<usize>> = BTreeMap::new();
        let mut at = |run: &str| *shown.entry(run.into()).or_insert_with(|| self.shown_at(moment, run));
        // the probes of a closed window are still those of the curves in an open one
        let curves: Vec<String> = windows
            .values()
            .filter(|o| is(o, "open"))
            .filter_map(|o| Some(o.get("curve")?["of"].as_str()?.to_string()))
            .collect();
        for (name, o) in windows {
            let open = is(o, "open");
            if let Some(c) = chart::chart_of(o).filter(|_| open).cloned() {
                o.insert("chart".into(), self.chart_now(&c, None));
            }
            if open {
                let scene = o["scene"].clone();
                for (n, d) in o.get_mut("draw").and_then(Value::as_object_mut).into_iter().flatten() {
                    let Some(i) = d["run"].as_str().and_then(&mut at) else {
                        continue;
                    };
                    if d["snapshot"] != json!(i) {
                        *d = self.redrawn(&scene, n, d, i);
                    }
                }
            }
            if open || curves.contains(name) {
                let run = o["scene"]["run"].clone();
                for p in o
                    .get_mut("probes")
                    .and_then(Value::as_object_mut)
                    .into_iter()
                    .flat_map(|m| m.values_mut())
                {
                    let i = p.get("run").unwrap_or(&run).as_str().and_then(&mut at);
                    let now = self.probe_now(&run, p, i, None);
                    if let Some(p) = p.as_object_mut() {
                        p.extend(now);
                    }
                }
            }
        }
    }

    /// Object `n` of `scene`, drawn as `d` before, at snapshot `i`; as before with the reason under `behind` when it cannot
    /// be made from that snapshot.
    pub(super) fn redrawn(&self, scene: &Value, n: &str, d: &Value, i: usize) -> Value {
        let object = &scene["objects"][n];
        let key = json!([scene["run"], object]).to_string();
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        let before = lock().drawn.get(&key).cloned();
        if let Some((_, v)) = before.as_ref().filter(|(s, _)| *s == i) {
            return v.clone();
        }
        let mut out = Issues::new();
        let v = match self.check_object(scene.get("run"), n, object, Some(i), &mut out) {
            Some(v) if out.is_empty() => v,
            _ => {
                let mut v = before.map_or_else(|| d.clone(), |b| b.1);
                v["behind"] = json!({"snapshot": i, "reason": out.first().map(|x| x.reason.clone())});
                v
            }
        };
        keep(&mut lock().drawn, KEPT, key, (i, v.clone()));
        v
    }

    /// Where a probe of a run whose mesh moves stands at snapshot `i`: its point and cell, and for a
    /// probe on a patch the connectivity that the cell's number belongs to (F-1581, ADR 1667 D3 and amendment 2). On a patch
    /// it goes with its cell; elsewhere it stays at its point, in whatever cell is there then.
    fn stands_at(&self, run: &str, r: &mut Reader, i: usize, p: &Value) -> Result<(V3, usize, Option<u64>), String> {
        let m = self.stored_mesh(run, r, i)?;
        let Some(patch) = p["patch"].as_str() else {
            let q = point(p.get("point")).ok_or("has no point")?;
            let c = cell_at(&m, q).ok_or_else(|| format!("the mesh of {run} has left this point at the time shown"))?;
            return Ok((q, c, None));
        };
        let c = p["cell"].as_u64().ok_or("has no cell")? as usize;
        let placed = p["connectivity"].as_str().ok_or_else(|| {
            format!("the mesh of {run} moves and the probe does not say in which mesh it was placed: place it again")
        })?;
        let joined = self.joined(r, i, &m)?;
        if placed != format!("{joined:016x}") {
            return Err(format!(
                "the cells of {run} are joined otherwise at the time shown than where the probe was placed, so its cell is not known there"
            ));
        }
        let was = point(p.get("point")).unwrap_or_default();
        let far = |f: usize| norm(sub(m.face_centres()[f], was));
        let faces = surfaces::faces(&m, patch).ok_or("names no patch of the mesh")?;
        let f = faces
            .into_iter()
            .filter(|&f| m.owner()[f] == c)
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .ok_or("its cell is no longer at the patch")?;
        Ok((m.face_centres()[f], c, Some(joined)))
    }

    /// What a probe says at snapshot `i` of its run: `{run, unit, snapshot, snapshots, step, time, state, value}` and with
    /// `history` (at most how many, and whether the clock follows live) its values so far; or `error`.
    pub(super) fn probe_now(
        &self,
        scene_run: &Value,
        p: &Value,
        i: Option<usize>,
        history: Option<(usize, bool)>,
    ) -> Map<String, Value> {
        let run = p.get("run").unwrap_or(scene_run);
        let read = || -> Result<Value, String> {
            if let Some(e) = p["error"].as_str() {
                return Err(e.into());
            }
            let id = run.as_str().ok_or("names no run")?;
            let (field, cell) = (p["field"].as_str().unwrap_or_default(), p["cell"].as_u64());
            let cell = cell.ok_or("has no cell")? as usize;
            let dir = self.project().run_dir(id).map_err(said)?.join("fields");
            let mut r = Reader::open(&dir).map_err(|e| format!("the fields of {id} do not read: {e}"))?;
            let n = r.snapshots().len();
            let i = i.filter(|i| *i < n).ok_or(format!("{id} has stored no snapshot"))?;
            let moved = r.moves().then(|| self.stands_at(id, &mut r, i, p)).transpose()?;
            let cell = moved.map_or(cell, |m| m.1);
            let unit = unit_at(&mut r, i, field)?;
            let value = cell_values(&mut r, i, field, &[cell])?[0];
            let s = r.snapshots()[i];
            let mut v = json!({"run": id, "unit": unit, "snapshot": i, "snapshots": n, "step": s.step, "time": s.time,
                "state": self.state_of(id), "value": value});
            if let Some((q, c, _)) = moved {
                v["point"] = json!(q);
                v["cell"] = json!(c);
            }
            if let Some((most, live)) = history {
                let joined = match moved {
                    None => None,
                    Some((_, _, None)) => return Err(no_course(id)),
                    Some((_, _, Some(joined))) => Some((i, joined)),
                };
                // of all there is, wherever the clock stands; live it ends where the clock is, also when the run has stored
                // one more since the clock was read
                let last = if live { i } else { n - 1 };
                v["history"] = self.history(id, &mut r, last, field, (cell, joined), most)?;
            }
            Ok(v)
        };
        match read() {
            Ok(Value::Object(m)) => m,
            Ok(_) => Map::new(),
            Err(e) => Map::from_iter([
                ("run".into(), run.clone()),
                ("value".into(), Value::Null),
                ("error".into(), json!(e)),
            ]),
        }
    }

    /// The value of `cell` at each snapshot up to `last`: `{x: "time" or "step", step, time, value, of}`, at most `most`,
    /// then the first, the last and every bucket's least and greatest. For a mesh that moves, `cell` has a snapshot with its
    /// connectivity: a course over another one is refused.
    fn history(
        &self,
        run: &str,
        r: &mut Reader,
        last: usize,
        field: &str,
        (cell, joined): (usize, Option<(usize, u64)>),
        most: usize,
    ) -> Result<Value, String> {
        let key = (run.to_string(), field.to_string(), cell, joined.map_or(0, |j| j.1));
        let hash = r.mesh_hash();
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        let steps: Vec<u64> = r.snapshots().iter().map(|s| s.step).collect();
        // the same store, only longer
        let same =
            |(h, v): &Series| *h == hash && v.len() <= steps.len() && v.iter().zip(&steps).all(|(a, s)| a.0 == *s);
        if let Some((own, _)) = joined {
            // what is kept was looked at when it was read
            let known = lock().series.get(&key).filter(|s| same(s)).map_or(0, |s| s.1.len());
            for (i, step) in steps.iter().enumerate().take(last + 1).skip(known) {
                if !r.same_connectivity(own, i).map_err(said)? {
                    return Err(format!(
                        "the cells of {run} are joined otherwise at step {step}, so a cell number means another cell there and the probe has no course over time"
                    ));
                }
            }
        }
        let mut all = match lock().series.get(&key) {
            Some(s) if same(s) => s.1.clone(),
            _ => Vec::new(),
        };
        let had = all.len();
        for (i, step) in steps.iter().enumerate().take(last + 1).skip(had) {
            all.push((*step, cell_values(r, i, field, &[cell])?[0]));
        }
        if all.len() > had {
            keep(&mut lock().series, KEPT, key, (hash, all.clone()));
        }
        let points: Vec<[f64; 2]> = all
            .iter()
            .take(last + 1)
            .enumerate()
            .map(|(i, v)| [i as f64, v.1])
            .collect();
        let kept = crate::series::decimate_minmax(&points, most);
        let at: Vec<usize> = kept.iter().map(|p| p[0] as usize).collect();
        let s = r.snapshots();
        // a steady run stores the time 0
        let x = if s[..=last].iter().any(|s| s.time != 0.0) {
            "time"
        } else {
            "step"
        };
        Ok(
            json!({"x": x, "of": last + 1, "step": at.iter().map(|&i| s[i].step).collect::<Vec<_>>(),
            "time": at.iter().map(|&i| s[i].time).collect::<Vec<_>>(),
            "value": kept.iter().map(|p| p[1]).collect::<Vec<_>>()}),
        )
    }

    /// `sample_field {run, field, points | line, snapshot | step | time, history?, max_points?}` or `{window, history?,
    /// max_points?}` (ADR 1543 D2): stored values at places, or of the probes of a window.
    pub fn sample_field(&self, args: &Value) -> Result<Value, RpcError> {
        Ok(self.said("sample_field", self.sampled(args)?))
    }

    pub(super) fn sampled(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = journal::reason_arg(args)?;
        let (mut v, extra) = self.sampled_values(args)?;
        // the probes of a window are on the screen already; every other reading leaves its trace (F-1597, ADR 1682)
        if let Some(extra) = extra {
            let more = self.leave("sample_field", reason, extra, &v);
            if let (Some(v), Value::Object(more)) = (v.as_object_mut(), more) {
                v.extend(more);
            }
        }
        Ok(v)
    }

    /// The answer of `sample_field`, and of a reading of a run what its record has beside the answer.
    fn sampled_values(&self, args: &Value) -> Result<(Value, Option<Map<String, Value>>), RpcError> {
        const KEYS: [&str; 11] = [
            "run",
            "field",
            "points",
            "line",
            "snapshot",
            "step",
            "time",
            "window",
            "history",
            "max_points",
            "reason",
        ];
        args_known(args, &KEYS)?;
        let given = |k: &str| args.get(k).filter(|v| !v.is_null());
        let history = match given("history") {
            None | Some(Value::Bool(false)) => false,
            Some(Value::Bool(true)) => true,
            Some(v) => return Err(err(PARAMS, format!("history must be true or false, not {v}"))),
        };
        let most = |n: usize| match given("max_points") {
            None => Ok(history.then_some((HISTORY_VALUES / n.max(1)).max(20))),
            Some(v) => match v.as_u64() {
                Some(m) if (4..=MAX_HISTORY as u64).contains(&m) => Ok(history.then_some(m as usize)),
                _ => Err(err(
                    PARAMS,
                    format!("max_points must be a whole number from 4 to {MAX_HISTORY}"),
                )),
            },
        };
        if given("window").is_some() {
            if let Some(k) = KEYS[..7].iter().find(|k| given(k).is_some()) {
                return Err(err(
                    PARAMS,
                    format!("'{k}' is not given with window: the probes have their own"),
                ));
            }
            let name = window_arg(args)?;
            let o = self.as_shown(&name, &self.window_of(&self.window_files()?, &name)?);
            if let Some(c) = chart::chart_of(&o) {
                // the three residuals and the watched values, so that an answer without max_points keeps its size
                let n = 3 + c["watch"].as_array().map_or(4, Vec::len);
                return Ok((json!({"window": name, "chart": self.chart_now(c, most(n)?)}), None));
            }
            let of = o
                .get("curve")
                .and_then(|c| c["of"].as_str())
                .unwrap_or(&name)
                .to_string();
            let o = if of == name {
                o
            } else {
                self.as_shown(&of, &self.window_of(&self.window_files()?, &of)?)
            };
            let mut probes = o.get("probes").and_then(Value::as_object).cloned().unwrap_or_default();
            let most = most(probes.len())?;
            let mut shown: BTreeMap<String, (Option<usize>, bool)> = BTreeMap::new();
            for p in probes.values_mut() {
                let run = p
                    .get("run")
                    .unwrap_or(&o["scene"]["run"])
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                let (i, live) = *shown.entry(run.clone()).or_insert_with(|| self.shown_now(&run));
                let now = self.probe_now(&o["scene"]["run"], p, i, most.map(|m| (m, live)));
                if let Some(p) = p.as_object_mut() {
                    p.extend(now);
                }
            }
            return Ok((json!({"window": of, "probes": probes}), None));
        }
        // F-1733 (ADR 1789): from the run's result file, not from its stored fields
        if given("line").is_some_and(|l| l["mean"] == "flow") {
            return Ok((self.along_line(args)?, None));
        }
        let mut out = Issues::new();
        let run = given("run")
            .cloned()
            .ok_or_else(|| err(PARAMS, "missing 'run' (or 'window', whose probes to read)"))?;
        let st = self.stored_at(&run, "run", None, &mut out);
        let Some(mut st) = st else {
            return Err(refused(&out));
        };
        let id = run.as_str().unwrap_or_default();
        let i = derive::snapshot_index(&st.reader, args)?;
        if st.reader.moves() {
            if history {
                return Err(err(VALIDATION, no_course(id)));
            }
            st.mesh = self
                .stored_mesh(id, &mut st.reader, i)
                .map_err(|e| err(INTERNAL, format!("run {id}: {e}")))?;
        }
        let have = cell_field_names(&st);
        let field = match given("field").and_then(Value::as_str) {
            Some(f) if have.iter().any(|h| h == f) => f.to_string(),
            _ => {
                let v = given("field").cloned().unwrap_or(Value::Null);
                issue(
                    &mut out,
                    "field",
                    format!("{v} is not stored by the run"),
                    Some(json!(have)),
                );
                return Err(refused(&out));
            }
        };
        if given("points").is_none() && readings::is_mean(given("line")) {
            if history {
                let m = "is not given with a mean: read it at each snapshot";
                issue(&mut out, "history", m, Some(json!([false])));
                return Err(refused(&out));
            }
            let line = given("line").cloned().unwrap_or_default();
            let (samples, beside, extra) = self.mean_samples(id, &mut st, (i, &field), &line)?;
            let unit = unit_at(&mut st.reader, i, &field).map_err(|e| err(INTERNAL, format!("run {id}: {e}")))?;
            let at = st.reader.snapshots()[i];
            let mut v = json!({"run": id, "field": field, "unit": unit, "snapshot": i,
                "snapshots": st.reader.snapshots().len(), "step": at.step, "time": at.time, "state": self.state_of(id),
                "outside": samples.iter().filter(|s| s["parts"] == 0).count(), "samples": samples});
            if let Some(v) = v.as_object_mut() {
                v.extend(beside);
            }
            return Ok((v, Some(extra)));
        }
        let mut extra = Map::from_iter([("what".to_string(), json!("points"))]);
        if let Some(l) = given("line") {
            extra.insert("what".into(), json!("line"));
            extra.insert("line".into(), json!({"from": l["from"], "to": l["to"]}));
        }
        let (s, points) = match (given("points"), given("line")) {
            (Some(p), None) => {
                let list = p.as_array().filter(|a| (1..=MAX_POINTS).contains(&a.len()));
                let list: Option<Vec<V3>> = list.and_then(|a| a.iter().map(|v| point(Some(v))).collect());
                match list {
                    Some(l) => (None, l),
                    None => {
                        let m = format!("is a list of 1 to {MAX_POINTS} places [x, y, z] of finite numbers");
                        issue(&mut out, "points", m, None);
                        return Err(refused(&out));
                    }
                }
            }
            (None, Some(l)) => {
                let n = l
                    .get("n")
                    .and_then(Value::as_u64)
                    .filter(|n| (2..=MAX_POINTS as u64).contains(n));
                match (point(l.get("from")), point(l.get("to")), n) {
                    (Some(a), Some(b), Some(n)) => {
                        let (s, p) = line_points(a, b, n as usize);
                        (Some(s), p)
                    }
                    _ => {
                        let m = format!("is {{from: [x, y, z], to: [x, y, z], n: 2 to {MAX_POINTS}}}");
                        issue(&mut out, "line", m, None);
                        return Err(refused(&out));
                    }
                }
            }
            _ => return Err(err(PARAMS, "give one of points and line")),
        };
        let cells: Vec<Option<usize>> = points.iter().map(|&p| cell_at(&st.mesh, p)).collect();
        let inside: Vec<usize> = cells.iter().flatten().copied().collect();
        if history && inside.len() > MAX_PROBES {
            return Err(err(
                PARAMS,
                format!("a history is given for at most {MAX_PROBES} places"),
            ));
        }
        let read = |e: String| err(INTERNAL, format!("run {id}: {e}"));
        let mut values = cell_values(&mut st.reader, i, &field, &inside)
            .map_err(read)?
            .into_iter();
        let most = most(inside.len())?;
        let mut samples = Vec::with_capacity(points.len());
        for (k, (p, c)) in points.iter().zip(&cells).enumerate() {
            let mut v = json!({"point": p, "cell": c, "value": c.and_then(|_| values.next())});
            if let Some(s) = &s {
                v["s"] = json!(s[k]);
            } else if c.is_none() {
                v["nearest"] = json!(nearest_inside(&st.mesh, *p).map(|n| n.0));
            }
            if let (Some(c), Some(most)) = (c, most) {
                v["history"] = self
                    .history(id, &mut st.reader, i, &field, (*c, None), most)
                    .map_err(read)?;
            }
            samples.push(v);
        }
        let unit = unit_at(&mut st.reader, i, &field).map_err(read)?;
        let at = st.reader.snapshots()[i];
        let v = json!({"run": id, "field": field, "unit": unit, "snapshot": i, "snapshots": st.reader.snapshots().len(),
            "step": at.step, "time": at.time, "state": self.state_of(id), "samples": samples,
            "outside": cells.iter().filter(|c| c.is_none()).count()});
        Ok((v, Some(extra)))
    }

    /// The store of `run`, with the mesh of the snapshot shown when its mesh moves.
    fn stored_as_shown(&self, run: &Value, key: &str, out: &mut Issues) -> Option<Stored> {
        let st = self.stored_at(run, key, None, out)?;
        match run
            .as_str()
            .filter(|_| st.reader.moves())
            .and_then(|id| self.shown_now(id).0)
        {
            Some(i) => self.stored_at(run, key, Some(i), out),
            None => Some(st),
        }
    }

    /// The probes of window `o` of a mesh in `run`, the one it shows now (F-1597, ADR 1682 D8). They are kept without a run.
    /// `on` names the run whose cells the kept place is of; in any other the place is looked for again, and nothing is
    /// written. A probe that has no place or no value there says why.
    pub(super) fn probes_on(&self, o: &mut Map<String, Value>, run: Option<&str>) {
        for (n, p) in o.get_mut("probes").and_then(Value::as_object_mut).into_iter().flatten() {
            let Some(p) = p.as_object_mut() else { continue };
            let on = p.remove("on");
            let place = match run {
                None => Err("no run is shown in this window now, so there is no value".to_string()),
                Some(r) if on == Some(json!(r)) => continue,
                Some(r) => self.anew(r, n, p),
            };
            p.remove("connectivity");
            match place {
                Ok(place) => p.extend(place),
                Err(e) => {
                    p.remove("cell");
                    p.insert("error".into(), json!(e));
                }
            }
        }
    }

    /// The place of probe `n` in the first snapshot of `run`.
    fn anew(&self, run: &str, n: &str, p: &Map<String, Value>) -> Result<Map<String, Value>, String> {
        let asked: Map<String, Value> = ["at", "patch", "side", "near", "field"]
            .iter()
            .filter_map(|k| Some((k.to_string(), p.get(*k)?.clone())))
            .collect();
        let key = json!([run, asked]).to_string();
        let lock = || self.live.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(place) = lock().placed.get(&key) {
            return Ok(place.clone());
        }
        let mut out = Issues::new();
        let stood = self.stand(Some(&json!(run)), n, &asked, Some(0), &mut out);
        let why = || {
            out.first()
                .map_or_else(String::new, |i| format!("run {run}: {} {}", i.key, i.reason))
        };
        let mut place = Map::new();
        put(&mut place, stood.ok_or_else(why)?);
        keep(&mut lock().placed, KEPT, key, place.clone());
        Ok(place)
    }

    /// Where probe `name`, asked as `p`, stands in the scene of `scene_run`, in the mesh of the snapshot shown or of `first`:
    /// `point` and `cell`, and when the mesh moves `connectivity`, what the cell's number belongs to; or an issue.
    fn stand(
        &self,
        scene_run: Option<&Value>,
        name: &str,
        p: &Map<String, Value>,
        first: Option<usize>,
        out: &mut Issues,
    ) -> Option<Place> {
        let k = |s: &str| format!("probes.{name}.{s}");
        let before = out.len();
        let Some(run) = p.get("run").or(scene_run) else {
            issue(
                out,
                k("run"),
                "is required: the scene names no run",
                Some(self.stored_runs()),
            );
            return None;
        };
        let st = match first {
            Some(i) => self.stored_at(run, &k("run"), Some(i), out)?,
            None => self.stored_as_shown(run, &k("run"), out)?,
        };
        let have = cell_field_names(&st);
        if !p
            .get("field")
            .and_then(Value::as_str)
            .is_some_and(|f| have.iter().any(|h| h == f))
        {
            let reason = match p.get("field") {
                None => "is required: a field that the run stores".to_string(),
                Some(v) => format!("{v} is not stored by the run"),
            };
            issue(out, k("field"), reason, Some(json!(have)));
        }
        let place = if let Some(at) = p.get("at") {
            match point(Some(at)) {
                None => {
                    issue(out, k("at"), "is [x, y, z] of finite numbers (m)", None);
                    None
                }
                Some(q) if first.is_some() && st.reader.moves() => {
                    // the cell at a point is looked for at every time ([`Workspace::stands_at`])
                    Some((q, cell_at(&st.mesh, q).unwrap_or(0)))
                }
                Some(q) => match cell_at(&st.mesh, q) {
                    Some(c) => Some((q, c)),
                    None => {
                        let near = nearest_inside(&st.mesh, q)
                            .map(|(n, _)| json!({"nearest": n, "distance": norm(sub(n, q))}));
                        issue(out, k("at"), format!("{at} is outside the mesh"), near);
                        None
                    }
                },
            }
        } else if let Some(patch) = p.get("patch") {
            let names = surfaces::names(&st.mesh);
            let known = patch.as_str().filter(|n| names.contains(n));
            if known.is_none() {
                issue(
                    out,
                    k("patch"),
                    format!("{patch} is not a patch of the run's mesh{}", self.no_names(run)),
                    Some(json!(names)),
                );
            }
            let (mut dir, mut near) = (None, None);
            if let Some(side) = p.get("side") {
                dir = self.side_direction(side, Some(run), k("side"), out);
            } else if let Some(q) = p.get("near") {
                near = point(Some(q));
                if near.is_none() {
                    issue(out, k("near"), "is [x, y, z] of finite numbers (m)", None);
                }
            } else {
                issue(
                    out,
                    k("side"),
                    "is required with patch, or near: [x, y, z]",
                    Some(json!(SIDES)),
                );
            }
            if out.len() > before {
                return None;
            }
            let f = face_of(&st.mesh, known?, dir, near);
            if f.is_none() {
                issue(out, k("patch"), "has no faces", None);
            }
            f.map(|f| (st.mesh.face_centres()[f], st.mesh.owner()[f]))
        } else {
            issue(
                out,
                k("at"),
                "is required: a place [x, y, z], or a patch with side or near",
                None,
            );
            None
        };
        let (q, c) = place.filter(|_| out.len() == before)?;
        Some((q, c, st.reader.moves().then(|| rcfd_tsstore::connectivity(&st.mesh))))
    }

    /// The probes of `file` after its scene was replaced: those without a run of their own are placed again in the scene's
    /// run. Gives the names of those that have no place there, with the reason.
    pub(super) fn place_again(&self, file: &mut Map<String, Value>) -> Map<String, Value> {
        let run = file["scene"].get("run").cloned();
        let mut gone = Map::new();
        if file["scene"].get("mesh").is_some() {
            // another scene of a mesh begins without probes (ADR 1682 D8)
            for (n, _) in file
                .remove("probes")
                .as_ref()
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                gone.insert(
                    n.clone(),
                    json!("the window shows a mesh, and a probe reads a field of a run"),
                );
            }
            return gone;
        }
        let Some(probes) = file.get_mut("probes").and_then(Value::as_object_mut) else {
            return gone;
        };
        let names: Vec<String> = probes.keys().cloned().collect();
        for n in names {
            let Some(p) = probes[&n].as_object().filter(|p| !p.contains_key("run")).cloned() else {
                continue;
            };
            let mut out = Issues::new();
            match self.stand(run.as_ref(), &n, &p, None, &mut out) {
                Some(place) => {
                    if let Some(p) = probes[&n].as_object_mut() {
                        p.remove("on");
                        put(p, place);
                    }
                }
                None => {
                    probes.remove(&n);
                    let why = out.first().map(|i| format!("{}: {}", i.key, i.reason));
                    gone.insert(n, json!(why));
                }
            }
        }
        gone
    }

    /// The case of `run` with the report `name` of the probe set: the arguments of `edit_case`, `None` when the case has it
    /// already; the case and the report's point.
    fn monitor_edit(
        &self,
        run: &Value,
        name: &str,
        field: &str,
        cell: usize,
    ) -> Result<(String, V3, Option<Value>), RpcError> {
        let no = |reason: String, possible: Option<Value>| {
            let mut i = Issues::new();
            issue(&mut i, format!("probes.{name}.monitor"), reason, possible);
            refused(&i)
        };
        let id = run.as_str().unwrap_or_default();
        let st = self.stored_as_shown(run, "run", &mut Issues::new());
        let point = st
            .ok_or_else(|| no(format!("{id} does not read"), None))?
            .mesh
            .cell_centres()[cell];
        let known = rcfd_api::schema::FIELD_NAMES;
        if !known.contains(&field) {
            return Err(no(
                format!("'{field}' is no field a case can record"),
                Some(json!(known)),
            ));
        }
        let case = self.project().read_run(id).map_err(project_error)?.case;
        let (path, norm, is_json) = self
            .case_target("place_probe", &case)
            .map_err(|e| no(format!("the case of {id} cannot be changed here: {}", e.message), None))?;
        let bytes = self.case_bytes(&path, &norm, None)?;
        let text = String::from_utf8_lossy(&bytes);
        let base = path.parent().unwrap_or(self.root()).to_path_buf();
        let parsed = if is_json {
            rcfd_api::case::Case::parse_json_with(&text, &base, Some(self.root()))
        } else {
            rcfd_api::case::Case::parse_toml_with(&text, &base, Some(self.root()))
        };
        // a case that does not read is refused by edit_case, with its reasons
        let now = |k: &str| {
            parsed
                .as_ref()
                .ok()
                .and_then(|c| c.get(&format!("reports.{name}.{k}")).ok())
        };
        match now("type") {
            Some(t) if t != json!("probe") => {
                return Err(no(
                    format!("{norm} has a report '{name}' of type {t}; give the probe another name"),
                    None,
                ))
            }
            Some(_) if now("field") == Some(json!(field)) && now("point") == Some(json!(point)) => {
                return Ok((norm, point, None))
            }
            _ => {}
        }
        let set = Map::from_iter(
            [
                ("type", json!("probe")),
                ("field", json!(field)),
                ("point", json!(point)),
            ]
            .map(|(k, v)| (format!("reports.{name}.{k}"), v)),
        );
        let args = json!({"path": norm, "base_hash": hash_bytes(&bytes), "set": set});
        Ok((norm, point, Some(args)))
    }

    /// `place_probe {window, probe, at | patch with side or near, field, run?, monitor?, curve?, remove?, reason?}` (ADR
    /// 1543 D3).
    pub fn place_probe(&self, args: &Value) -> Result<Value, RpcError> {
        let v = self.placed(args)?;
        self.leave_probe(journal::reason_arg(args)?, &v);
        Ok(self.said("place_probe", v))
    }

    fn placed(&self, args: &Value) -> Result<Value, RpcError> {
        const ASKED: [&str; 7] = ["at", "patch", "side", "near", "field", "run", "monitor"];
        let mut keys = vec!["window", "probe", "curve", "remove", "reason"];
        keys.extend(ASKED);
        args_known(args, &keys)?;
        let window = window_arg(args)?;
        let reason = journal::reason_arg(args)?;
        let given = |k: &str| args.get(k).filter(|v| !v.is_null());
        let name = match given("probe").and_then(Value::as_str) {
            Some(n) if good_name(n) => n.to_string(),
            _ => {
                let m = format!("probe is the probe's name: 1 to {MAX_NAME} letters, digits, '_' and '-'");
                return Err(err(PARAMS, m));
            }
        };
        let flag = |k: &str| match given(k) {
            None => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(v) => Err(err(PARAMS, format!("{k} must be true or false, not {v}"))),
        };
        let remove = flag("remove")? == Some(true);
        flag("monitor")?;
        if remove && (given("curve").is_some() || ASKED.iter().any(|k| given(k).is_some())) {
            return Err(err(PARAMS, "remove takes the probe away; no other key goes with it"));
        }
        let ways = [given("at"), given("side"), given("near")].iter().flatten().count();
        if ways > 1 || (given("at").is_some() && given("patch").is_some()) {
            return Err(err(
                PARAMS,
                "a probe has one place: at, or patch with side, or patch with near",
            ));
        }
        let curve = match given("curve") {
            None => None,
            Some(v) => match v.as_str() {
                Some(s) if good_window(s) && s != window => Some(s.to_string()),
                _ => {
                    return Err(err(
                        PARAMS,
                        format!("curve {v}: the name of another window, as open_window takes it"),
                    ))
                }
            },
        };
        // a set report of the case comes first: when it is refused, nothing has been written
        let plan = |files: &Files| -> Result<(Plan, Option<Value>), RpcError> {
            let mut file = self.window_of(files, &window)?;
            if let Some(of) = file.get("curve") {
                let m = format!(
                    "window '{window}' shows the curves of {}, and a probe stands in a scene: name that window",
                    of["of"]
                );
                return Err(err(REFUSED, m));
            }
            // a window of a mesh takes probes once it shows a run (ADR 1682 D8)
            let on = match file["scene"].get("mesh") {
                None => None,
                Some(of) => {
                    let now = self.as_shown(&window, &file);
                    let run = now.get("mesh").and_then(|m| m["run"].as_str()).map(String::from);
                    if run.is_none() && !remove {
                        let m = format!(
                            "window '{window}' shows the mesh {of} and no run yet, and a probe reads a field of a run: place it when the window shows one"
                        );
                        return Err(err(REFUSED, m));
                    }
                    run
                }
            };
            if chart::chart_of(&file).is_some() {
                let m = format!(
                    "window '{window}' shows a chart, and a probe stands in a scene of objects: name that window"
                );
                return Err(err(REFUSED, m));
            }
            let mut probes = file
                .get("probes")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let old = probes.get(&name).and_then(Value::as_object).cloned();
            let names = json!(probes.keys().collect::<Vec<_>>());
            let mut out = Issues::new();
            let key = format!("probes.{name}");
            if old.is_none() && remove {
                issue(&mut out, key, "is no probe of the window", Some(names));
                return Err(refused(&out));
            }
            if old.is_none() && probes.len() >= MAX_PROBES {
                issue(
                    &mut out,
                    key,
                    format!("a window has at most {MAX_PROBES} probes"),
                    Some(names),
                );
                return Err(refused(&out));
            }
            if let Some(c) = &curve {
                self.curve_window(files, &window, c)?;
            }
            let mut p = old.clone().unwrap_or_default();
            // another place takes the old one's
            for (new, gone) in [
                ("at", &["patch", "side", "near"][..]),
                ("patch", &["at"]),
                ("side", &["at", "near"]),
                ("near", &["at", "side"]),
            ] {
                if given(new).is_some() {
                    gone.iter().for_each(|k| drop(p.remove(*k)));
                }
            }
            for k in ASKED {
                if let Some(v) = given(k) {
                    p.insert(k.into(), v.clone());
                }
            }
            if let Some(on) = &on {
                // it goes on to the window's next run, so it is kept without one
                if p.remove("run").is_some_and(|r| r != json!(on)) {
                    let m = "is not the run that this window of a mesh shows";
                    issue(&mut out, format!("{key}.run"), m, Some(json!([on])));
                    return Err(refused(&out));
                }
                p.insert("on".into(), json!(on));
            }
            let mut answer = json!({"probe": name, "shown": is(&file, "open")});
            let mut monitor = None;
            if remove {
                probes.remove(&name);
                answer["did"] = json!("removed");
            } else {
                let scene_run = file["scene"].get("run").cloned().or(on.as_ref().map(|r| json!(r)));
                let Some((q, c, joined)) = self.stand(scene_run.as_ref(), &name, &p, None, &mut out) else {
                    return Err(refused(&out));
                };
                put(&mut p, (q, c, joined));
                let run = p.get("run").cloned().or(scene_run).unwrap_or(Value::Null);
                if is(&p, "monitor") {
                    let field = p["field"].as_str().unwrap_or_default();
                    let (case, point, edit) = self.monitor_edit(&run, &name, field, c)?;
                    answer["monitor"] = json!({"case": case, "report": name, "point": point,
                        "recorded": "from the next run of the case"});
                    monitor = edit;
                }
                answer["did"] = json!(match &old {
                    None => "placed",
                    Some(o) if *o == p => "unchanged",
                    _ => "changed",
                });
                let i = run.as_str().and_then(|r| self.shown_now(r).0);
                let mut p = Value::Object(p);
                probes.insert(name.clone(), p.clone());
                let now = self.probe_now(&run, &p, i, None);
                if let (Some(a), Some(p)) = (answer.as_object_mut(), p.as_object_mut()) {
                    p.remove("monitor");
                    p.remove("on");
                    a.append(p);
                    a.extend(now);
                }
            }
            let change = probes.get(&name).and_then(Value::as_object) != old.as_ref();
            file.insert("probes".into(), Value::Object(probes));
            let line = change.then(|| (WINDOW_CHANGED, json!({"parts": [key]})));
            Ok((
                Plan {
                    file: change.then_some(file),
                    line,
                    answer,
                },
                monitor,
            ))
        };
        let mut recorded = false;
        if let Some(mut edit) = plan(&self.window_files()?)?.1 {
            if let Some(r) = &reason {
                edit["reason"] = json!(r);
            }
            self.edit_case(&edit)?;
            recorded = true;
        }
        let mut answer = self.commit("place_probe", &window, reason.clone(), |files| Ok(plan(files)?.0))?;
        if answer["monitor"].is_object() {
            answer["monitor"]["changed"] = json!(recorded);
        }
        if let Some(c) = curve {
            let opened = self.commit("place_probe", &c, reason, |files| self.curve_window(files, &window, &c))?;
            answer["curve"] =
                json!({"window": c, "did": opened["did"], "place": opened["place"], "path": opened["path"]});
            answer["open"] = opened["open"].clone();
        }
        // ADR 1625 D4: the probe is written; the open window it stands in is shown if a Studio can be started
        if answer["shown"] == true && answer["studios"] == 0 {
            answer["studios"] = json!(self.studio_if_possible());
        }
        Ok(answer)
    }

    /// Open window `name` with the curves of the probes of `of`, beside it.
    fn curve_window(&self, files: &Files, of: &str, name: &str) -> Result<Plan, RpcError> {
        let old = match files.get(name) {
            Some(b) => Some(read_file(name, b)?),
            None => None,
        };
        if old.as_ref().is_some_and(|o| !o.contains_key("curve")) {
            let m = format!("window '{name}' shows a scene; give the curves a window of another name");
            return Err(err(REFUSED, m));
        }
        let was_open = old.as_ref().is_some_and(|o| is(o, "open"));
        let others = self.room(files, name, was_open)?;
        self.studio_open()?;
        let mut file = old.clone().unwrap_or_else(|| {
            Map::from_iter([
                ("scene".into(), json!({"version": VERSION, "objects": {}})),
                ("view".into(), json!({})),
                ("draw".into(), json!({})),
                ("pinned".into(), json!(false)),
            ])
        });
        if !file.contains_key("place") {
            // the other side of the screen at the same height, or the first corner that is free
            let taken = |p: &str| others.iter().any(|(_, o)| o["place"] == json!(p));
            let at = files.get(of).and_then(|b| read_file(of, b).ok());
            let beside = match at.as_ref().and_then(|o| o["place"].as_str()) {
                Some(p) if p.ends_with("left") => p.replace("left", "right"),
                Some(p) => p.replace("right", "left"),
                None => CORNERS[0].into(),
            };
            let free = CORNERS.iter().find(|c| !taken(c)).map(|c| c.to_string());
            file.insert(
                "place".into(),
                json!(if taken(&beside) { free.unwrap_or(beside) } else { beside }),
            );
        }
        file.insert("curve".into(), json!({"of": of}));
        file.insert("open".into(), json!(true));
        let did = match (&old, was_open) {
            (None, _) => "opened",
            (_, false) => "reopened",
            (_, true) => "reused",
        };
        let answer = json!({"did": did, "place": file["place"]});
        Ok(Plan {
            file: (old.as_ref() != Some(&file)).then_some(file),
            line: Some((WINDOW_OPENED, json!({"did": did}))),
            answer,
        })
    }
}

/// The unit of `field` (or `speed`) of snapshot `i`.
fn unit_at(r: &mut Reader, i: usize, field: &str) -> Result<String, String> {
    if field == "speed" {
        return Ok("m/s".into());
    }
    let all = r.known_fields(i).map_err(said)?;
    Ok(all
        .into_iter()
        .find(|f| f.name == field)
        .map(|f| f.unit)
        .unwrap_or_default())
}
