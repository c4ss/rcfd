//! Aeroelastic stability table: the damping of every tracked mode over rotation and inflow speed, and where it changes sign
//! (F-1053, ADR 1577). It joins the tracks of a Campbell table with the results of [`crate::aerodamp_points::run_points`]
//! and changes neither.
//!
//! **Sign.** `zeta > 0` is stable. The **onset** of flutter is a crossing from positive to negative along a rising speed,
//! interpolated between two computed points, never beyond them.
//!
//! **Time step.** `zeta_a` of an implicit Euler flow contains damping of the time step. The driver's estimate of it stands in
//! every row; a row whose sign hangs on it is marked [`SIGN_FROM_TIME_STEP`]. The estimate is rough (ADR 1577): a row
//! without the mark is not proven. [`stability_table_extrapolated`] takes the damping without the first order of the step and
//! the measured share instead (F-1448, ADR 1584); its columns, marks and files have other names.

use crate::aerodamp_extrapolation::{Extrapolated, ExtrapolatedPoint};
use crate::aerodamp_points::{ModeResult, OperatingPoint, PointResult};
use rcfd_fem::rotating::{CampbellTable, Whirl, WhirlCampbell};
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// The modal assurance a track must exceed from speed to speed (the threshold of F-396).
pub const MAC_THRESHOLD: f64 = 0.9;
/// Mark of a row whose `zeta` would have another sign without the estimated share of the time step.
pub const SIGN_FROM_TIME_STEP: &str = "SIGN_FROM_TIME_STEP";
/// Mark of a row with the measured share: the run at `N` steps per cycle alone gives `zeta` another sign.
pub const SINGLE_RUN_HAS_OTHER_SIGN: &str = "SINGLE_RUN_HAS_OTHER_SIGN";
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
    /// Damping ratio of the flow, `zeta_a`; contains `step_share` unless that is `measured`.
    pub aerodynamic: f64,
    /// `zeta = zeta_s + zeta_a`.
    pub total: f64,
    /// The damping ratio that the time step adds to a single run: estimated, or measured by two runs.
    pub step_share: f64,
    /// The share is measured, and `aerodynamic` and `total` are without it (ADR 1584).
    pub measured: bool,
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
    /// `zeta` without the share of the time step.
    pub fn without_step(&self) -> f64 {
        if self.measured {
            self.total
        } else {
            self.total - self.step_share
        }
    }

    /// `zeta` of the single run, with the share of the time step.
    pub fn single_run(&self) -> f64 {
        if self.measured {
            self.total + self.step_share
        } else {
            self.total
        }
    }

    /// Whether the sign of `zeta` hangs on the share of the time step; zero is a sign of its own.
    pub fn sign_from_step(&self) -> bool {
        self.single_run().partial_cmp(&0.0) != self.without_step().partial_cmp(&0.0)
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
    /// Those of `zeta` without the share of the time step.
    pub without_step: Vec<Crossing>,
    /// Those of `zeta` of the single run, with the share.
    pub single_run: Vec<Crossing>,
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
    /// The share of the time step is measured in every row, not estimated.
    pub measured: bool,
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

fn series(rows: &[&Row], places: &[f64], value: fn(&Damping) -> f64) -> Vec<(f64, Option<f64>)> {
    let values = rows.iter().map(|r| r.damping.as_ref().ok().map(value));
    places.iter().copied().zip(values).collect()
}

/// The value of a row at a change of sign, interpolated between the rows beside it.
fn between(rows: &[&Row], c: &Change, of: fn(&Row) -> f64) -> f64 {
    let (a, b) = (of(rows[c.between.0]), of(rows[c.between.1]));
    a + (b - a) * c.fraction
}

fn crossing(rows: &[&Row], c: &Change) -> Crossing {
    let flagged = |i: usize| rows[i].damping.as_ref().is_ok_and(|d| d.flagged);
    Crossing {
        at: c.at,
        to_unstable: c.to_unstable,
        frequency: between(rows, c, |r| r.frequency),
        flagged: flagged(c.between.0) || flagged(c.between.1),
    }
}

fn not_located(rows: &[&Row], open: &[(usize, usize)]) -> Vec<String> {
    open.iter()
        .map(|&(i, j)| {
            format!(
                "the damping changes sign between '{}' and '{}', where a point has no result",
                rows[i].point.name, rows[j].point.name
            )
        })
        .collect()
}

fn smallest(rows: &[&Row]) -> Option<(f64, String)> {
    rows.iter()
        .filter_map(|r| r.damping.as_ref().ok().map(|d| (d.total, r.point.name.clone())))
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

fn line_of(along: Along, held: f64, rows: &[&Row]) -> Line {
    let places: Vec<f64> = rows.iter().map(|r| along.of(&r.point).0).collect();
    let changes = |value| sign_changes(&series(rows, &places, value));
    let crossings = |c: &[Change]| c.iter().map(|c| crossing(rows, c)).collect();
    let (total, open) = changes(|d| d.total);
    Line {
        along,
        held,
        crossings: crossings(&total),
        without_step: crossings(&changes(Damping::without_step).0),
        single_run: crossings(&changes(Damping::single_run).0),
        not_located: not_located(rows, &open),
        smallest: smallest(rows),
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

fn damping(r: &ModeResult, measured: bool, zeta_s: f64, frequency: f64, speed: f64) -> Result<Damping, String> {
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
        measured,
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
    measured: bool,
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
            Ok(r) => Ok(damping(r, measured, zeta_s, frequency, p.rotation_speed)?),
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
    table_of(modes, points, results, false)
}

/// An extrapolated result in the form of a single one, with the measured share in the place of the estimate.
fn as_result(e: &Extrapolated) -> ModeResult {
    let w = e.coarse.omega;
    ModeResult {
        added_mass: e.added_mass,
        stiffness: e.stiffness,
        damping: e.damping,
        work_per_cycle: e.work_per_cycle,
        damping_ratio: e.damping_ratio,
        step_damping_estimate: e.coarse.damping_ratio - e.damping_ratio,
        omega_effective: (w * w + e.stiffness / (e.coarse.modal_mass + e.added_mass)).sqrt(),
        flagged: e.coarse.flagged || e.fine.flagged,
        ..e.coarse.clone()
    }
}

/// [`stability_table`] with the results of [`crate::aerodamp_extrapolation::run_point_extrapolated`]: the damping is without
/// the first order of the time step, and the share of the step is measured (ADR 1584).
pub fn stability_table_extrapolated(
    modes: &[TrackedMode],
    points: &[OperatingPoint],
    results: &[Result<ExtrapolatedPoint, String>],
) -> Result<StabilityTable, String> {
    let one = |p: &ExtrapolatedPoint| PointResult {
        point: p.point.clone(),
        base: p.base.clone(),
        modes: p
            .modes
            .iter()
            .map(|(name, m)| (name.clone(), m.as_ref().map(as_result).map_err(Clone::clone)))
            .collect(),
    };
    let results: Vec<_> = results
        .iter()
        .map(|r| r.as_ref().map(one).map_err(Clone::clone))
        .collect();
    table_of(modes, points, &results, true)
}

fn table_of(
    modes: &[TrackedMode],
    points: &[OperatingPoint],
    results: &[Result<PointResult, String>],
    measured: bool,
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
                result: mode_rows(m, points, results, measured).map(|rows| {
                    let lines = lines(&rows);
                    (rows, lines)
                }),
            })
            .collect(),
        measured,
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
    let sign = if d.measured {
        SINGLE_RUN_HAS_OTHER_SIGN
    } else {
        SIGN_FROM_TIME_STEP
    };
    [(d.sign_from_step(), sign), (d.flagged, FLOW_CHANGES_FREQUENCY)]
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
    /// The second damping of the table's crossings, by its column name: that of the single run where `zeta` is without the
    /// share of the time step, and that without the share where `zeta` is the single run's.
    fn other<'l>(&self, line: &'l Line) -> (&'static str, &'l Vec<Crossing>) {
        if self.measured {
            ("zeta_single_run", &line.single_run)
        } else {
            ("zeta_without_step", &line.without_step)
        }
    }

    /// The crossings of every mode along a schedule (ADR 1584 D5): the points in the order of its parameter, joined by
    /// straight segments. An onset is the place on that line where the interpolated damping falls through zero.
    pub fn along(&self, schedule: &Schedule) -> Result<ScheduleTable, String> {
        let fail = |text: String| Err(format!("schedule '{}': {text}", schedule.name));
        if schedule.points.len() < 2 {
            return fail("needs at least two points".into());
        }
        let mut order = Vec::with_capacity(schedule.points.len());
        for (k, (place, name)) in schedule.points.iter().enumerate() {
            let rises = k == 0 || *place > schedule.points[k - 1].0;
            if !(place.is_finite() && rises) {
                return fail(format!(
                    "the parameter must rise from point to point, see '{name}' at {place}"
                ));
            }
            let Some(i) = self.points.iter().position(|p| p.name == *name) else {
                return fail(format!("the table has no point '{name}'"));
            };
            if order.contains(&i) {
                return fail(format!("the point '{name}' is named twice"));
            }
            order.push(i);
        }
        let places: Vec<f64> = schedule.points.iter().map(|p| p.0).collect();
        let line = |rows: &[Row]| {
            let rows: Vec<&Row> = order.iter().map(|&i| &rows[i]).collect();
            let (changes, open) = sign_changes(&series(&rows, &places, |d| d.total));
            ScheduleLine {
                crossings: changes
                    .iter()
                    .map(|c| ScheduleCrossing {
                        crossing: crossing(&rows, c),
                        inflow_speed: between(&rows, c, |r| r.point.inflow_speed),
                        rotation_speed: between(&rows, c, |r| r.point.rotation_speed),
                    })
                    .collect(),
                not_located: not_located(&rows, &open),
                smallest: smallest(&rows),
            }
        };
        Ok(ScheduleTable {
            schedule: schedule.clone(),
            measured: self.measured,
            modes: self
                .modes
                .iter()
                .map(|m| {
                    let result = m.result.as_ref().map(|(rows, _)| line(rows)).map_err(Clone::clone);
                    (m.name.clone(), m.harmonic, result)
                })
                .collect(),
        })
    }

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
                let from = self.measured.then(|| "measured".to_string());
                match rest {
                    Err(e) => {
                        l.extend(vec![String::new(); 4]);
                        l.extend(from);
                        l.extend(vec![String::new(); 3]);
                        l.push(e);
                    }
                    Ok(d) => {
                        let other = if d.measured { d.single_run() } else { d.without_step() };
                        l.extend([d.aerodynamic, d.total, d.step_share, other].map(|x| x.to_string()));
                        l.extend(from);
                        l.extend([d.work_per_cycle, d.stiffness, d.omega_effective].map(|x| x.to_string()));
                        l.push(row_marks(d).join(" "));
                    }
                }
                out.push(l);
            }
        }
        let step = if self.measured {
            "zeta_step_measured,zeta_single_run,zeta_step_from"
        } else {
            "zeta_step_estimate,zeta_without_step"
        };
        let header = format!(
            "mode,track,harmonic,point,rotation_speed_rad_s,rotation_speed_rpm,inflow_speed_m_s,frequency_hz,mac,whirl,\
             zeta_s,zeta_s_stated,zeta_a,zeta,{step},w_per_cycle,k_a,w_eff_rad_s,marks"
        );
        csv(&header, out)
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
                        for (name, list) in [("zeta", &line.crossings), self.other(line)] {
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
                    "zeta_a": d.aerodynamic, "zeta": d.total, "w_per_cycle": d.work_per_cycle, "k_a": d.stiffness,
                    "w_eff_rad_s": d.omega_effective, "marks": row_marks(d),
                }),
            };
            if let Ok(d) = &r.damping {
                if d.measured {
                    v["zeta_step_from"] = json!("measured");
                    v["zeta_step_measured"] = json!(d.step_share);
                    v["zeta_single_run"] = json!(d.single_run());
                } else {
                    v["zeta_step_estimate"] = json!(d.step_share);
                    v["zeta_without_step"] = json!(d.without_step());
                }
            }
            if let (Value::Object(v), Value::Object(more)) = (&mut v, more) {
                v.extend(more);
            }
            v
        };
        let line = |l: &Line| {
            let mut v = json!({
                "along": l.along.name(), "held_speed": l.held, "crossings": crossings(&l.crossings),
                "no_crossing_in_range": l.crossings.is_empty() && l.not_located.is_empty(),
                "not_located": l.not_located,
                "smallest_zeta": l.smallest.as_ref().map(|s| s.0),
                "smallest_zeta_point": l.smallest.as_ref().map(|s| &s.1),
            });
            let (name, other) = self.other(l);
            v[name.replacen("zeta", "crossings", 1)] = json!(crossings(other));
            v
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
    /// `campbell`, which is not touched. Returns the three paths. With the measured share the names end in `_extrapolated`,
    /// so that the files of both kinds can stand side by side.
    pub fn write_beside(&self, campbell: &Path) -> Result<Vec<PathBuf>, String> {
        let stem = campbell
            .file_stem()
            .filter(|_| campbell.is_file())
            .ok_or_else(|| format!("stability table: no Campbell table at {}", campbell.display()))?;
        let kind = if self.measured { "_extrapolated" } else { "" };
        let files = [
            ("_stability", "csv", self.to_csv()),
            ("_onset", "csv", self.onset_csv()),
            ("_stability", "json", self.to_json()),
        ];
        files
            .into_iter()
            .map(|(part, extension, content)| {
                let mut name = stem.to_os_string();
                name.push(format!("{part}{kind}.{extension}"));
                let path = campbell.with_file_name(name);
                std::fs::write(&path, content).map_err(|e| format!("stability table: {}: {e}", path.display()))?;
                Ok(path)
            })
            .collect()
    }
}

/// A line through points of a table along which both speeds may change, such as the operating line of a turbine or a fan.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    /// Its name.
    pub name: String,
    /// The name of its parameter, with the unit.
    pub parameter: String,
    /// The value of the parameter, rising, and the name of the operating point.
    pub points: Vec<(f64, String)>,
}

/// A change of sign of the damping along a schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleCrossing {
    /// The crossing; `at` is the schedule's parameter.
    pub crossing: Crossing,
    /// The inflow speed there, m/s, on the straight segment between the two points.
    pub inflow_speed: f64,
    /// The rotation speed there, rad/s.
    pub rotation_speed: f64,
}

/// The damping of a mode along a schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleLine {
    /// The changes of sign of `zeta`, by rising parameter.
    pub crossings: Vec<ScheduleCrossing>,
    /// Changes of sign that are not located, as a point between has no result.
    pub not_located: Vec<String>,
    /// The smallest `zeta` and the name of its point.
    pub smallest: Option<(f64, String)>,
}

/// The crossings of every mode along a schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleTable {
    /// The schedule.
    pub schedule: Schedule,
    /// `zeta` is without the measured share of the time step ([`StabilityTable::measured`]).
    pub measured: bool,
    /// Every mode's name and harmonic index with its line, or why it is refused.
    pub modes: Vec<(String, Option<usize>, Result<ScheduleLine, String>)>,
}

impl ScheduleTable {
    /// One line per crossing, or `no crossing in range`; `zeta_step_from` says whether the share of the time step is
    /// `measured` and taken out of `zeta`, or `estimated` and still in it.
    pub fn to_csv(&self) -> String {
        let from = if self.measured { "measured" } else { "estimated" };
        let mut out = Vec::new();
        for (name, harmonic, result) in &self.modes {
            let mut push = |event: String, at: Option<&ScheduleCrossing>, smallest: Option<&(f64, String)>| {
                out.push(vec![
                    name.clone(),
                    text(*harmonic),
                    self.schedule.name.clone(),
                    self.schedule.parameter.clone(),
                    from.into(),
                    event,
                    text(at.map(|c| c.crossing.at)),
                    text(at.map(|c| c.inflow_speed)),
                    text(at.map(|c| c.rotation_speed)),
                    text(at.map(|c| rpm(c.rotation_speed))),
                    text(at.map(|c| c.crossing.frequency)),
                    text(smallest.map(|s| s.0)),
                    text(smallest.map(|s| &s.1)),
                ]);
            };
            match result {
                Err(e) => push(format!("REFUSED: {e}"), None, None),
                Ok(line) => {
                    let smallest = line.smallest.as_ref();
                    for c in &line.crossings {
                        let mark = if c.crossing.flagged { FLOW_CHANGES_FREQUENCY } else { "" };
                        let event = format!("{} {mark}", c.crossing.direction());
                        push(event.trim_end().into(), Some(c), smallest);
                    }
                    if line.crossings.is_empty() {
                        push("no crossing in range".into(), None, smallest);
                    }
                    for g in &line.not_located {
                        push(format!("not located: {g}"), None, smallest);
                    }
                }
            }
        }
        csv(
            "mode,harmonic,schedule,parameter,zeta_step_from,event,at,inflow_speed_m_s,rotation_speed_rad_s,\
             rotation_speed_rpm,frequency_hz,smallest_zeta,smallest_zeta_point",
            out,
        )
    }
}
