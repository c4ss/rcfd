//! Aeroelastic stability table: the damping of every tracked mode over rotation and inflow speed, and where it changes sign
//! (F-1053, ADR 1577). It joins the tracks of a Campbell table with the results of [`crate::aerodamp_points::run_points`]
//! and changes neither.
//!
//! **Sign.** `zeta > 0` is stable. The **onset** of flutter is a crossing from positive to negative along a rising speed,
//! interpolated between two computed points, never beyond them.
//!
//! **Time step.** `zeta_a` of an implicit Euler flow contains damping of the time step. The driver's estimate of it stands in
//! every row; a row whose sign hangs on it is marked [`SIGN_FROM_TIME_STEP`]. The estimate is rough (ADR 1577): a row
//! without the mark is not proven, repeat it with half the step.

use crate::aerodamp_points::{ModeResult, OperatingPoint, PointResult};
use rcfd_fem::rotating::{CampbellTable, Whirl, WhirlCampbell};
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// The modal assurance a track must exceed from speed to speed (the threshold of F-396).
pub const MAC_THRESHOLD: f64 = 0.9;
/// Mark of a row whose `zeta` would have another sign without the estimated share of the time step.
pub const SIGN_FROM_TIME_STEP: &str = "SIGN_FROM_TIME_STEP";
/// Mark of a row, or of a crossing beside one, where the flow changes the frequency too much for the method.
pub const FLOW_CHANGES_FREQUENCY: &str = "FLOW_CHANGES_FREQUENCY";

/// A track of a Campbell table that was driven at the operating points.
#[derive(Debug, Clone)]
pub struct TrackedMode<'a> {
    /// The name of the driven mode in the results.
    pub name: String,
    /// The track of the table.
    pub track: usize,
    /// The harmonic index of the wave it was driven with, on a cyclic case. Index `N - k` uses the track of index `k`.
    pub harmonic: Option<usize>,
    /// The speeds of the table, rad/s.
    pub speeds: &'a [f64],
    /// The frequency at each speed, Hz.
    pub frequencies: &'a [Option<f64>],
    /// The modal assurance with the track's mode before.
    pub mac: &'a [Option<f64>],
    /// The whirl direction at each speed; empty for a table without one.
    pub directions: &'a [Option<Whirl>],
    /// The structural damping ratio as stated; `None` counts as 0 and is written as not stated.
    pub structural_damping: Option<f64>,
}

impl<'a> TrackedMode<'a> {
    /// Track `track` of a table (F-396, or one index of a cyclic sector, F-500), driven under the name `name`.
    pub fn of(name: &str, table: &'a CampbellTable, track: usize) -> Result<Self, String> {
        let t = table.tracks.get(track).ok_or_else(|| {
            format!(
                "stability table: mode '{name}': no track {track}, the table has {}",
                table.tracks.len()
            )
        })?;
        Ok(TrackedMode {
            name: name.into(),
            track,
            harmonic: None,
            speeds: &table.speeds,
            frequencies: &t.frequencies,
            mac: &t.mac,
            directions: &[],
            structural_damping: None,
        })
    }

    /// Track `track` of a whirl table (F-499), with its direction.
    pub fn of_whirl(name: &str, table: &'a WhirlCampbell, track: usize) -> Result<Self, String> {
        let mode = TrackedMode::of(name, &table.table, track)?;
        Ok(TrackedMode {
            directions: &table.directions[track],
            ..mode
        })
    }

    /// With the harmonic index of the driven wave.
    pub fn with_harmonic(mut self, k: usize) -> Self {
        self.harmonic = Some(k);
        self
    }

    /// With a stated structural damping ratio.
    pub fn with_structural_damping(mut self, zeta: f64) -> Self {
        self.structural_damping = Some(zeta);
        self
    }

    /// The frequency, modal assurance and direction at a speed, or why there is none (ADR 1577 D4).
    fn at(&self, speed: f64) -> Result<(f64, Option<f64>, Option<Whirl>), String> {
        let j = self
            .speeds
            .iter()
            .position(|w| *w == speed)
            .ok_or_else(|| format!("the Campbell table has no speed {speed} rad/s"))?;
        let f = self.frequencies[j].ok_or_else(|| {
            format!("the track has no frequency at {speed} rad/s (loss of stiffness, or the track starts later)")
        })?;
        Ok((f, self.mac[j], self.directions.get(j).copied().flatten()))
    }

    /// The first speed up to `last` at which the track is not the same mode as before.
    fn broken(&self, last: f64) -> Option<(f64, f64)> {
        let macs = self.speeds.iter().zip(self.mac).filter(|(w, _)| **w <= last);
        macs.filter_map(|(w, m)| m.map(|m| (*w, m)))
            .find(|(_, m)| !matches!(m.partial_cmp(&MAC_THRESHOLD), Some(std::cmp::Ordering::Greater)))
    }
}

/// The numbers of a row that has a result.
#[derive(Debug, Clone, PartialEq)]
pub struct Damping {
    /// Damping ratio of the flow, `zeta_a`; contains `step_share`.
    pub aerodynamic: f64,
    /// `zeta = zeta_s + zeta_a`.
    pub total: f64,
    /// The estimated part of `zeta_a` that the time step makes.
    pub step_share: f64,
    /// Work of the fluid on the structure per cycle, `W`; negative when stable.
    pub work_per_cycle: f64,
    /// Aerodynamic stiffness `k_a`.
    pub stiffness: f64,
    /// Frequency with the flow, rad/s.
    pub omega_effective: f64,
    /// The flow changes the frequency above the driver's tolerance.
    pub flagged: bool,
}

impl Damping {
    /// `zeta` without the estimated share of the time step.
    pub fn without_step(&self) -> f64 {
        self.total - self.step_share
    }

    /// Whether the sign of `zeta` hangs on the share of the time step; zero is a sign of its own.
    pub fn sign_from_step(&self) -> bool {
        self.total.partial_cmp(&0.0) != self.without_step().partial_cmp(&0.0)
    }
}

/// One tracked mode at one operating point.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The operating point.
    pub point: OperatingPoint,
    /// Frequency of the track at the speed, Hz.
    pub frequency: f64,
    /// Modal assurance with the mode at the speed before (`None` at the start of the track).
    pub mac: Option<f64>,
    /// Whirl direction.
    pub direction: Option<Whirl>,
    /// The damping, or why the point has no result.
    pub damping: Result<Damping, String>,
}

/// The speed a line runs along; the other one is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Along {
    /// Inflow speed, m/s, at a held rotation speed.
    Inflow,
    /// Rotation speed, rad/s, at a held inflow speed.
    Rotation,
}

impl Along {
    fn name(self) -> &'static str {
        match self {
            Along::Inflow => "inflow_speed_m_s",
            Along::Rotation => "rotation_speed_rad_s",
        }
    }
    /// (the speed along the line, the held one)
    fn of(self, p: &OperatingPoint) -> (f64, f64) {
        // -0 becomes 0, so that both are one held speed
        let (inflow, rotation) = (p.inflow_speed + 0.0, p.rotation_speed + 0.0);
        match self {
            Along::Inflow => (inflow, rotation),
            Along::Rotation => (rotation, inflow),
        }
    }
}

/// A change of sign of the damping along a line.
#[derive(Debug, Clone, PartialEq)]
pub struct Crossing {
    /// The speed at the crossing.
    pub at: f64,
    /// Positive to negative: the onset of flutter. Otherwise the return to stability.
    pub to_unstable: bool,
    /// The frequency there, Hz.
    pub frequency: f64,
    /// A row beside it is flagged.
    pub flagged: bool,
}

impl Crossing {
    /// `positive to negative` or `negative to positive`.
    pub fn direction(&self) -> &'static str {
        if self.to_unstable {
            "positive to negative"
        } else {
            "negative to positive"
        }
    }
}

/// The damping of a mode along one speed.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The speed it runs along.
    pub along: Along,
    /// The held speed.
    pub held: f64,
    /// The changes of sign of `zeta`, by rising speed.
    pub crossings: Vec<Crossing>,
    /// Those of `zeta` without the estimated share of the time step.
    pub without_step: Vec<Crossing>,
    /// Changes of sign that are not located, as a point between has no result.
    pub not_located: Vec<String>,
    /// The smallest `zeta` and the name of its point (`None` without any result).
    pub smallest: Option<(f64, String)>,
}

impl Line {
    /// The crossings from stable to unstable.
    pub fn onsets(&self) -> impl Iterator<Item = &Crossing> {
        self.crossings.iter().filter(|c| c.to_unstable)
    }
}

/// The rows and lines of a mode.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeStability {
    /// Its name.
    pub name: String,
    /// The track of the Campbell table.
    pub track: usize,
    /// The harmonic index of the driven wave.
    pub harmonic: Option<usize>,
    /// The structural damping ratio as stated.
    pub structural_damping: Option<f64>,
    /// One row per operating point and the lines through them, or why the mode is refused.
    pub result: Result<(Vec<Row>, Vec<Line>), String>,
}

/// The table.
#[derive(Debug, Clone, PartialEq)]
pub struct StabilityTable {
    /// The operating points, in the order given.
    pub points: Vec<OperatingPoint>,
    /// The modes, in the order given.
    pub modes: Vec<ModeStability>,
}

/// A change of sign in [`sign_changes`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct Change {
    at: f64,
    to_unstable: bool,
    /// The points beside it (the same one twice when it lies on a point) and the fraction of the way between them.
    between: (usize, usize),
    fraction: f64,
}

/// The changes of sign of values at rising places (ADR 1577 D6), and the pairs of points with opposite signs that have a
/// point without a value between them.
fn sign_changes(line: &[(f64, Option<f64>)]) -> (Vec<Change>, Vec<(usize, usize)>) {
    let (mut changes, mut open) = (Vec::new(), Vec::new());
    // the last point with a sign, and whether a value is missing since
    let (mut before, mut missing): (Option<(usize, f64)>, bool) = (None, false);
    for (j, &(p, value)) in line.iter().enumerate() {
        let Some(b) = value else {
            missing = true;
            continue;
        };
        if b == 0.0 {
            continue;
        }
        if let Some((i, a)) = before.filter(|(_, a)| (*a > 0.0) != (b > 0.0)) {
            let to_unstable = a > 0.0;
            if missing {
                open.push((i, j));
            } else if j == i + 1 {
                let fraction = a / (a - b);
                let at = line[i].0 + (p - line[i].0) * fraction;
                changes.push(Change {
                    at,
                    to_unstable,
                    between: (i, j),
                    fraction,
                });
            } else {
                // zeros between: the one on the stable side
                let zero = if to_unstable { i + 1 } else { j - 1 };
                changes.push(Change {
                    at: line[zero].0,
                    to_unstable,
                    between: (zero, zero),
                    fraction: 0.0,
                });
            }
        }
        before = Some((j, b));
        missing = false;
    }
    (changes, open)
}

fn line_of(along: Along, held: f64, rows: &[&Row]) -> Line {
    let place = |r: &Row| along.of(&r.point).0;
    let series = |value: &dyn Fn(&Damping) -> f64| -> Vec<(f64, Option<f64>)> {
        rows.iter()
            .map(|r| (place(r), r.damping.as_ref().ok().map(value)))
            .collect()
    };
    let crossing = |c: Change| {
        let (a, b) = (rows[c.between.0], rows[c.between.1]);
        let flagged = |r: &Row| r.damping.as_ref().is_ok_and(|d| d.flagged);
        Crossing {
            at: c.at,
            to_unstable: c.to_unstable,
            frequency: a.frequency + (b.frequency - a.frequency) * c.fraction,
            flagged: flagged(a) || flagged(b),
        }
    };
    let (changes, open) = sign_changes(&series(&|d| d.total));
    let (without_step, _) = sign_changes(&series(&Damping::without_step));
    let smallest = rows
        .iter()
        .filter_map(|r| r.damping.as_ref().ok().map(|d| (d.total, r.point.name.clone())))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    Line {
        along,
        held,
        crossings: changes.into_iter().map(crossing).collect(),
        without_step: without_step.into_iter().map(crossing).collect(),
        not_located: open
            .into_iter()
            .map(|(i, j)| {
                format!(
                    "the damping changes sign between '{}' and '{}', where a point has no result",
                    rows[i].point.name, rows[j].point.name
                )
            })
            .collect(),
        smallest,
    }
}

/// The lines along one speed through all rows that agree in the other one; a row alone makes no line.
fn lines(rows: &[Row]) -> Vec<Line> {
    let mut out = Vec::new();
    for along in [Along::Inflow, Along::Rotation] {
        let mut sorted: Vec<&Row> = rows.iter().collect();
        sorted.sort_by(|a, b| {
            let ((pa, ha), (pb, hb)) = (along.of(&a.point), along.of(&b.point));
            ha.total_cmp(&hb).then(pa.total_cmp(&pb))
        });
        for group in sorted.chunk_by(|a, b| along.of(&a.point).1 == along.of(&b.point).1) {
            if group.len() > 1 {
                out.push(line_of(along, along.of(&group[0].point).1, group));
            }
        }
    }
    out
}

fn damping(r: &ModeResult, zeta_s: f64, frequency: f64, speed: f64) -> Result<Damping, String> {
    let omega = 2.0 * PI * frequency;
    if (r.omega - omega).abs() > 1e-9 * omega {
        return Err(format!(
            "at {speed} rad/s the driver ran at {} rad/s and the track has {omega} rad/s: not the same mode",
            r.omega
        ));
    }
    let d = Damping {
        aerodynamic: r.damping_ratio,
        total: zeta_s + r.damping_ratio,
        step_share: r.step_damping_estimate,
        work_per_cycle: r.work_per_cycle,
        stiffness: r.stiffness,
        omega_effective: r.omega_effective,
        flagged: r.flagged,
    };
    let all = [d.total, d.step_share, d.work_per_cycle, d.stiffness, d.omega_effective];
    if all.iter().any(|x| !x.is_finite()) {
        return Err(format!("at {speed} rad/s the driver's result is not finite"));
    }
    Ok(d)
}

fn mode_rows(
    mode: &TrackedMode,
    points: &[OperatingPoint],
    results: &[Result<PointResult, String>],
) -> Result<Vec<Row>, String> {
    let zeta_s = mode.structural_damping.unwrap_or(0.0);
    if !(zeta_s.is_finite() && zeta_s >= 0.0) {
        return Err(format!("the structural damping ratio {zeta_s} is not a number >= 0"));
    }
    let last = points
        .iter()
        .map(|p| p.rotation_speed)
        .fold(f64::NEG_INFINITY, f64::max);
    if let Some((speed, mac)) = mode.broken(last) {
        return Err(format!(
            "the tracking breaks at {speed} rad/s: modal assurance {mac}, needed above {MAC_THRESHOLD}"
        ));
    }
    let mut rows = Vec::with_capacity(points.len());
    for (p, result) in points.iter().zip(results) {
        let (frequency, mac, direction) = mode.at(p.rotation_speed)?;
        let found = result.as_ref().map_err(Clone::clone).and_then(|r| {
            let of_mode = r.modes.iter().find(|(name, _)| *name == mode.name);
            match of_mode {
                Some((_, m)) => m.as_ref().map_err(Clone::clone),
                None => Err("the driver did not run this mode at this point".into()),
            }
        });
        let damping = match found {
            Ok(r) => Ok(damping(r, zeta_s, frequency, p.rotation_speed)?),
            Err(e) => Err(e),
        };
        rows.push(Row {
            point: p.clone(),
            frequency,
            mac,
            direction,
            damping,
        });
    }
    Ok(rows)
}

/// The table of `modes` at `points`, with the results of [`crate::aerodamp_points::run_points`] on the same points in the
/// same order. A mode whose tracking breaks is refused with the speed and the others go on (ADR 1577 D4).
pub fn stability_table(
    modes: &[TrackedMode],
    points: &[OperatingPoint],
    results: &[Result<PointResult, String>],
) -> Result<StabilityTable, String> {
    let fail = |text: String| Err(format!("stability table: {text}"));
    if points.len() != results.len() {
        return fail(format!(
            "{} operating points for {} results",
            points.len(),
            results.len()
        ));
    }
    for (i, p) in points.iter().enumerate() {
        if !(p.inflow_speed.is_finite() && p.rotation_speed.is_finite()) {
            return fail(format!("the speeds of point '{}' are not finite", p.name));
        }
        let same = |q: &&OperatingPoint| {
            q.name == p.name || (q.inflow_speed == p.inflow_speed && q.rotation_speed == p.rotation_speed)
        };
        if let Some(q) = points[..i].iter().find(same) {
            return fail(format!("the points '{}' and '{}' are the same", q.name, p.name));
        }
        if let Some(r) = results[i].as_ref().ok().filter(|r| r.point != *p) {
            return fail(format!(
                "the result of point '{}' is that of '{}'",
                p.name, r.point.name
            ));
        }
    }
    for (i, m) in modes.iter().enumerate() {
        if modes[..i].iter().any(|n| n.name == m.name) {
            return fail(format!("two modes have the name '{}'", m.name));
        }
        let n = m.speeds.len();
        if m.frequencies.len() != n || m.mac.len() != n || !(m.directions.is_empty() || m.directions.len() == n) {
            return fail(format!("mode '{}': its lists do not have one entry per speed", m.name));
        }
    }
    Ok(StabilityTable {
        points: points.to_vec(),
        modes: modes
            .iter()
            .map(|m| ModeStability {
                name: m.name.clone(),
                track: m.track,
                harmonic: m.harmonic,
                structural_damping: m.structural_damping,
                result: mode_rows(m, points, results).map(|rows| {
                    let lines = lines(&rows);
                    (rows, lines)
                }),
            })
            .collect(),
    })
}

/// A field of a CSV file, in quotes where it needs them.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.into()
    }
}

fn row_marks(d: &Damping) -> Vec<&'static str> {
    [
        (d.sign_from_step(), SIGN_FROM_TIME_STEP),
        (d.flagged, FLOW_CHANGES_FREQUENCY),
    ]
    .into_iter()
    .filter_map(|(on, mark)| on.then_some(mark))
    .collect()
}

fn rpm(speed: f64) -> f64 {
    speed * 60.0 / (2.0 * PI)
}

fn csv(header: &str, lines: Vec<Vec<String>>) -> String {
    let mut out = format!("{header}\n");
    for l in lines {
        out.push_str(&l.iter().map(|x| field(x)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    out
}

fn text<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(String::new, |x| x.to_string())
}

impl StabilityTable {
    /// One line per mode and operating point. `marks` holds [`SIGN_FROM_TIME_STEP`] and [`FLOW_CHANGES_FREQUENCY`], or
    /// `NO_RESULT: ` or `REFUSED: ` with the reason; `zeta_s_stated` is `no` where no structural damping was given.
    pub fn to_csv(&self) -> String {
        let mut out = Vec::new();
        for m in &self.modes {
            for (i, p) in self.points.iter().enumerate() {
                let mut l = vec![
                    m.name.clone(),
                    m.track.to_string(),
                    text(m.harmonic),
                    p.name.clone(),
                    p.rotation_speed.to_string(),
                    rpm(p.rotation_speed).to_string(),
                    p.inflow_speed.to_string(),
                ];
                let zeta_s = m.structural_damping.unwrap_or(0.0).to_string();
                let stated = if m.structural_damping.is_some() { "yes" } else { "no" };
                let (known, rest) = match &m.result {
                    Err(e) => (vec![String::new(); 3], Err(format!("REFUSED: {e}"))),
                    Ok((rows, _)) => {
                        let r = &rows[i];
                        let direction = r.direction.map(Whirl::name);
                        (
                            vec![r.frequency.to_string(), text(r.mac), text(direction)],
                            r.damping.as_ref().map_err(|e| format!("NO_RESULT: {e}")),
                        )
                    }
                };
                l.extend(known);
                l.extend([zeta_s, stated.into()]);
                match rest {
                    Err(e) => {
                        l.extend(vec![String::new(); 7]);
                        l.push(e);
                    }
                    Ok(d) => {
                        l.extend(
                            [
                                d.aerodynamic,
                                d.total,
                                d.step_share,
                                d.without_step(),
                                d.work_per_cycle,
                                d.stiffness,
                                d.omega_effective,
                            ]
                            .map(|x| x.to_string()),
                        );
                        l.push(row_marks(d).join(" "));
                    }
                }
                out.push(l);
            }
        }
        csv(
            "mode,track,harmonic,point,rotation_speed_rad_s,rotation_speed_rpm,inflow_speed_m_s,frequency_hz,mac,whirl,\
             zeta_s,zeta_s_stated,zeta_a,zeta,zeta_step_estimate,zeta_without_step,w_per_cycle,k_a,w_eff_rad_s,marks",
            out,
        )
    }

    /// The crossings of every mode and line, those of `zeta` and those without the share of the time step; a line without
    /// one has `no crossing in range`. Each line has the smallest `zeta` and its point.
    pub fn onset_csv(&self) -> String {
        let mut out = Vec::new();
        for m in &self.modes {
            let head = |rest: Vec<String>| {
                let mut l = vec![m.name.clone(), text(m.harmonic)];
                l.extend(rest);
                l
            };
            let bare = |event: String| {
                let mut l = vec![String::new(); 8];
                l[3] = event;
                head(l)
            };
            match &m.result {
                Err(e) => out.push(bare(format!("REFUSED: {e}"))),
                Ok((_, lines)) if lines.is_empty() => {
                    out.push(bare("no two points differ in one speed alone: not sought".into()));
                }
                Ok((_, lines)) => {
                    for line in lines {
                        let mut push = |damping: &str, event: &str, at: Option<&Crossing>| {
                            out.push(head(vec![
                                line.along.name().into(),
                                line.held.to_string(),
                                damping.into(),
                                event.into(),
                                text(at.map(|c| c.at)),
                                text(at.map(|c| c.frequency)),
                                text(line.smallest.as_ref().map(|s| s.0)),
                                line.smallest.as_ref().map_or_else(String::new, |s| s.1.clone()),
                            ]));
                        };
                        for (name, list) in [("zeta", &line.crossings), ("zeta_without_step", &line.without_step)] {
                            for c in list {
                                let flag = if c.flagged { " " } else { "" };
                                let mark = if c.flagged { FLOW_CHANGES_FREQUENCY } else { "" };
                                push(name, &format!("{}{flag}{mark}", c.direction()), Some(c));
                            }
                            if list.is_empty() {
                                push(name, "no crossing in range", None);
                            }
                        }
                        for g in &line.not_located {
                            push("zeta", &format!("not located: {g}"), None);
                        }
                    }
                }
            }
        }
        csv(
            "mode,harmonic,along,held_speed,damping,event,at,frequency_hz,smallest_zeta,smallest_zeta_point",
            out,
        )
    }

    /// The rows and the lines of every mode.
    pub fn to_json(&self) -> String {
        let crossings = |list: &[Crossing]| -> Vec<Value> {
            list.iter()
                .map(|c| {
                    json!({"at": c.at, "direction": c.direction(), "frequency_hz": c.frequency,
                           "flow_changes_frequency": c.flagged})
                })
                .collect()
        };
        let row = |r: &Row| {
            let mut v = json!({
                "point": r.point.name, "rotation_speed_rad_s": r.point.rotation_speed,
                "inflow_speed_m_s": r.point.inflow_speed, "frequency_hz": r.frequency, "mac": r.mac,
                "whirl": r.direction.map(Whirl::name),
            });
            let more = match &r.damping {
                Err(e) => json!({"no_result": e}),
                Ok(d) => json!({
                    "zeta_a": d.aerodynamic, "zeta": d.total, "zeta_step_estimate": d.step_share,
                    "zeta_without_step": d.without_step(), "w_per_cycle": d.work_per_cycle, "k_a": d.stiffness,
                    "w_eff_rad_s": d.omega_effective, "marks": row_marks(d),
                }),
            };
            if let (Value::Object(v), Value::Object(more)) = (&mut v, more) {
                v.extend(more);
            }
            v
        };
        let line = |l: &Line| {
            json!({
                "along": l.along.name(), "held_speed": l.held,
                "crossings": crossings(&l.crossings), "crossings_without_step": crossings(&l.without_step),
                "no_crossing_in_range": l.crossings.is_empty() && l.not_located.is_empty(),
                "not_located": l.not_located,
                "smallest_zeta": l.smallest.as_ref().map(|s| s.0),
                "smallest_zeta_point": l.smallest.as_ref().map(|s| &s.1),
            })
        };
        let modes: Vec<Value> = self
            .modes
            .iter()
            .map(|m| {
                let mut v = json!({
                    "mode": m.name, "track": m.track, "harmonic": m.harmonic,
                    "zeta_s": m.structural_damping.unwrap_or(0.0), "zeta_s_stated": m.structural_damping.is_some(),
                });
                match &m.result {
                    Err(e) => v["refused"] = json!(e),
                    Ok((rows, lines)) => {
                        v["rows"] = rows.iter().map(row).collect();
                        v["lines"] = lines.iter().map(line).collect();
                    }
                }
                v
            })
            .collect();
        format!("{:#}\n", json!({ "modes": modes }))
    }

    /// Writes `<stem>_stability.csv`, `<stem>_onset.csv` and `<stem>_stability.json` beside the existing Campbell file
    /// `campbell`, which is not touched. Returns the three paths.
    pub fn write_beside(&self, campbell: &Path) -> Result<Vec<PathBuf>, String> {
        let stem = campbell
            .file_stem()
            .filter(|_| campbell.is_file())
            .ok_or_else(|| format!("stability table: no Campbell table at {}", campbell.display()))?;
        let files = [
            ("_stability.csv", self.to_csv()),
            ("_onset.csv", self.onset_csv()),
            ("_stability.json", self.to_json()),
        ];
        files
            .into_iter()
            .map(|(end, content)| {
                let mut name = stem.to_os_string();
                name.push(end);
                let path = campbell.with_file_name(name);
                std::fs::write(&path, content).map_err(|e| format!("stability table: {}: {e}", path.display()))?;
                Ok(path)
            })
            .collect()
    }
}
