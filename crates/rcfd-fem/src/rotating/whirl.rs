//! Coriolis coupling of a rotating part: the gyroscopic matrix, the whirl direction of a mode and the Campbell table with
//! directions (ADR 0411).
//!
//! The kinetic energy has the term `Omega u_t^T C u`, `C[(a, i), (b, j)] = int rho N_a N_b [a x]_ij`, skew; the free vibration
//! about the pre-stressed state is `M u_tt + G u_t + K_eff u = 0`, `G = 2 Omega C` ([`coriolis_matrix`]). The whirl number
//! `kappa = Im(phi^H C phi) / phi^H M phi` gives the direction: forward (`kappa > 0`) or backward. The modes are solved on a
//! modal subspace in [`crate::gyro`]; this module tracks them over the speeds by the complex-line assurance.

use super::{cluster_spaces, subspace_mac, unit_axis, CampbellTable, Crossing, ModeTrack, RotatingPart};
use crate::assemble::assemble_with;
use crate::element::{element_for, ElementMatrix};
use crate::error::Result;
use crate::mass::element_mass;
use crate::mesh::ElementKind;
use crate::model::SolidModel;
use rcfd_core::vec3::Vec3;
use rcfd_linalg::CsrMatrix;
use std::f64::consts::PI;
use std::fmt::Write as _;

/// `|kappa|` at or below which a mode has no whirl direction (ADR 0411 D3).
pub const WHIRL_TOLERANCE: f64 = 1e-6;

/// `max|Re s| / max|s|` at or below which a speed is stable (ADR 0416 D3).
pub const STABILITY_TOLERANCE: f64 = 1e-8;

/// The stability of a speed (ADR 0416 D3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stability {
    /// Every eigenvalue imaginary within [`STABILITY_TOLERANCE`]: every frequency real.
    Stable,
    /// An eigenvalue with a positive real part: the motion grows as `e^{growth t}`.
    Unstable {
        /// The growth rate `max Re s`, 1/s.
        growth: f64,
    },
}

impl Stability {
    /// Whether the speed is stable.
    pub fn is_stable(&self) -> bool {
        matches!(self, Stability::Stable)
    }
}

/// The Coriolis matrix per unit speed `C[(a, i), (b, j)] = 1/2 (m_ab + m_ba) [a x]_ij` of a rotation about `axis` (ADR 0411
/// D1), `m_ab` the scalar consistent mass of each element's mass rule, on the stiffness pattern; `G = 2 Omega C`. Skew bit
/// for bit; bit-identical for any thread count. A zero or non-finite axis is refused (key `"axis"`).
pub fn coriolis_matrix(model: &SolidModel, axis: Vec3, threads: Option<usize>) -> Result<CsrMatrix> {
    coriolis_assembly(model, axis, threads, false, false)
}

/// [`coriolis_matrix`] with Shell4 and Shell3 elements taking the Coriolis matrix of the shell director (ADR 0561 D2,
/// [`crate::shell::element_coriolis`], [`crate::shell3::element_coriolis`]); every other element as [`coriolis_matrix`]
/// (Beam2 refused by its solid-routine placeholder). [`RotatingPart::coriolis`] calls it with
/// [`crate::rotating::RotatingOptions::shells`] (ADR 0561 D1); with [`crate::model::CyclicOptions::shells`] it takes the
/// beam route, which gives these bits on a model without Beam2 (ADR 0799 D1).
pub fn coriolis_matrix_with_shells(model: &SolidModel, axis: Vec3, threads: Option<usize>) -> Result<CsrMatrix> {
    coriolis_assembly(model, axis, threads, true, false)
}

/// `beams`: Beam2 takes the Coriolis matrix of its section kinematics (ADR 0598 D1, D2, [`crate::beam::element_coriolis`]).
fn coriolis_assembly(
    model: &SolidModel,
    axis: Vec3,
    threads: Option<usize>,
    shells: bool,
    beams: bool,
) -> Result<CsrMatrix> {
    let a = unit_axis(axis)?;
    let x = [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]];
    assemble_with(model, threads, |ctx| {
        // ADR 0598 D1: with the option a beam takes the Coriolis matrix of its section.
        if beams && ctx.kind == ElementKind::Beam2 {
            return crate::beam::model_coriolis(model.mesh(), ctx.element, ctx.coords, ctx.material, a);
        }
        // ADR 0561 D1, D2: with the option a shell takes the Coriolis matrix of its director.
        if shells {
            match ctx.kind {
                ElementKind::Shell4 => {
                    return crate::shell::model_coriolis(model.mesh(), ctx.element, ctx.coords, ctx.material, a)
                }
                ElementKind::Shell3 => {
                    let t = crate::shell::thickness_or_error(model.mesh(), ctx.element)?;
                    return crate::shell3::element_coriolis(ctx.coords, t, ctx.material.density(), a);
                }
                _ => {}
            }
        }
        let m = element_mass(element_for(ctx.kind), ctx.coords, ctx.material.density())?;
        let size = m.size();
        let n = size / 3;
        let mut out = ElementMatrix::zeros(size);
        let src = m.values();
        let v = out.values_mut();
        for ia in 0..n {
            for ib in 0..n {
                let mab = 0.5 * (src[(3 * ia) * size + 3 * ib] + src[(3 * ib) * size + 3 * ia]);
                for (i, row) in x.iter().enumerate() {
                    for (j, &xij) in row.iter().enumerate() {
                        v[(3 * ia + i) * size + 3 * ib + j] = mab * xij;
                    }
                }
            }
        }
        Ok(out)
    })
}

/// The direction of a whirl mode (ADR 0411 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whirl {
    /// `kappa > WHIRL_TOLERANCE`: the orbit turns in the sense of the rotation about the axis.
    Forward,
    /// `kappa < -WHIRL_TOLERANCE`: against it.
    Backward,
    /// `|kappa| <= WHIRL_TOLERANCE` (no orbit in the plane of rotation, or a mode at rest).
    Neutral,
}

impl Whirl {
    /// The direction of the whirl number `kappa`.
    pub fn of(kappa: f64) -> Whirl {
        if kappa > WHIRL_TOLERANCE {
            Whirl::Forward
        } else if kappa < -WHIRL_TOLERANCE {
            Whirl::Backward
        } else {
            Whirl::Neutral
        }
    }
    /// `"forward"`, `"backward"` or `"neutral"`.
    pub fn name(self) -> &'static str {
        match self {
            Whirl::Forward => "forward",
            Whirl::Backward => "backward",
            Whirl::Neutral => "neutral",
        }
    }
}

/// One whirl mode `u = Re((re + i im) e^{i omega t})` (ADR 0411 D2, D3).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WhirlMode {
    /// The frequency in the rotating frame, rad/s, positive.
    pub omega: f64,
    /// `omega^2`.
    pub eigenvalue: f64,
    /// `omega / (2 pi)`, Hz.
    pub frequency: f64,
    /// The real part of the mode (the model's equations; on a sector pair the cosine then the sine part), `phi^H M phi = 1`,
    /// the entry of largest modulus real and positive.
    pub re: Vec<f64>,
    /// The imaginary part.
    pub im: Vec<f64>,
    /// The whirl number `kappa = Im(phi^H C phi) / phi^H M phi`, in `[-1, 1]` (0 at rest).
    pub whirl: f64,
    /// The direction of `kappa`.
    pub direction: Whirl,
    /// On a sector pair the wave sense `tau = 2 Im(a^H M b) / (a^H M a + b^H M b)` (`+1` a wave travelling in the sense of the
    /// rotation, `-1` against, 0 standing); `None` on the whole part and on single indices.
    pub wave: Option<f64>,
    /// `||(K_eff - omega^2 M + i omega G) phi|| / (||K_eff phi|| + omega^2 ||M phi|| + omega ||G phi||)` on the reduced
    /// problem (the modal residual at rest).
    pub residual: f64,
}

/// The whirl modes at one speed.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WhirlModes {
    /// The lowest modes, ascending.
    pub modes: Vec<WhirlMode>,
    /// Every positive frequency of the reduced problem, ascending, rad/s (at rest, and with the sparse solver of ADR 0427,
    /// only those of the returned modes).
    pub frequencies_all: Vec<f64>,
    /// The number of reduced unknowns.
    pub unknowns: usize,
}

// ------------------------------------------------------------------------------------------------------------------------
// The whole part.

impl<'a> RotatingPart<'a> {
    /// The Coriolis matrix per unit speed `C` of the part ([`coriolis_matrix`] about its axis; `G = 2 Omega C`).
    /// With [`crate::rotating::RotatingOptions::shells`] or a cyclic constraint with [`crate::model::CyclicOptions::shells`]
    /// the shells take the matrix of their director ([`coriolis_matrix_with_shells`], ADR 0561 D1). With
    /// [`crate::rotating::RotatingOptions::beams`] or a cyclic constraint with [`crate::model::CyclicOptions::shells`] the
    /// Beam2 elements take the matrix of their section ([`crate::beam::element_coriolis`], ADR 0598 D1, ADR 0799 D1).
    pub fn coriolis(&self) -> Result<CsrMatrix> {
        if crate::cyclic::shells_opted_in(self.model) {
            return coriolis_assembly(self.model, self.axis, self.options.modal.threads, true, true);
        }
        coriolis_matrix(self.model, self.axis, self.options.modal.threads)
    }
}

// ------------------------------------------------------------------------------------------------------------------------
// D4: tracking and the table.

/// The complex line of `r + i s` in real coordinates: `{(r, s), (-s, r)}`.
fn complex_line(re: &[f64], im: &[f64]) -> Vec<Vec<f64>> {
    let a: Vec<f64> = re.iter().chain(im).copied().collect();
    let b: Vec<f64> = im.iter().map(|x| -x).chain(re.iter().copied()).collect();
    vec![a, b]
}

/// The tracked whirl branches over the speeds of a [`WhirlCampbell`]: the table of F-396 (ADR 0403 D4) with the whirl
/// number, the direction and the wave sense of each track at each speed (ADR 0411 D4).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WhirlCampbell {
    /// The table: eigenvalues `omega^2`, frequencies Hz, the complex MAC with the previous assigned mode, the modes as the
    /// real vectors `(re, im)` concatenated.
    pub table: CampbellTable,
    /// Per track and speed, the whirl number `kappa`.
    pub whirl: Vec<Vec<Option<f64>>>,
    /// Per track and speed, the direction (`None` at rest and where the track has no mode).
    pub directions: Vec<Vec<Option<Whirl>>>,
    /// Per track and speed, the wave sense of a sector pair (`None` otherwise).
    pub waves: Vec<Vec<Option<f64>>>,
}

/// The tracks under construction.
struct Tracks {
    ns: usize,
    tracks: Vec<ModeTrack>,
    whirl: Vec<Vec<Option<f64>>>,
    directions: Vec<Vec<Option<Whirl>>>,
    waves: Vec<Vec<Option<f64>>>,
}

impl Tracks {
    fn open(&mut self) {
        let ns = self.ns;
        self.tracks.push(ModeTrack {
            eigenvalues: vec![None; ns],
            frequencies: vec![None; ns],
            mac: vec![None; ns],
            modes: vec![None; ns],
        });
        self.whirl.push(vec![None; ns]);
        self.directions.push(vec![None; ns]);
        self.waves.push(vec![None; ns]);
    }
    fn put(&mut self, t: usize, j: usize, w: &WhirlMode, line: &[f64], mac: Option<f64>, at_rest: bool) {
        let tr = &mut self.tracks[t];
        tr.eigenvalues[j] = Some(w.eigenvalue);
        tr.frequencies[j] = Some(w.frequency);
        tr.mac[j] = mac;
        tr.modes[j] = Some(line.to_vec());
        self.whirl[t][j] = Some(w.whirl);
        self.directions[t][j] = if at_rest { None } else { Some(w.direction) };
        self.waves[t][j] = w.wave;
    }
}

pub(crate) fn track_whirl(speeds: &[f64], entries: &[WhirlModes], m: &CsrMatrix) -> WhirlCampbell {
    let mut tk = Tracks {
        ns: speeds.len(),
        tracks: Vec::new(),
        whirl: Vec::new(),
        directions: Vec::new(),
        waves: Vec::new(),
    };
    let mut last: Vec<Vec<Vec<f64>>> = Vec::new();
    for (j, res) in entries.iter().enumerate() {
        let values: Vec<f64> = res.modes.iter().map(|w| w.eigenvalue).collect();
        let lines: Vec<Vec<Vec<f64>>> = res.modes.iter().map(|w| complex_line(&w.re, &w.im)).collect();
        let groups = cluster_spaces(&values, &lines);
        if tk.tracks.is_empty() {
            for (i, g) in groups.iter().enumerate() {
                tk.open();
                tk.put(i, j, &res.modes[i], &lines[i][0], None, speeds[j] == 0.0);
                last.push(g.clone());
            }
            continue;
        }
        let mut pairs = Vec::with_capacity(last.len() * groups.len());
        for (t, v) in last.iter().enumerate() {
            for (i, w) in groups.iter().enumerate() {
                pairs.push((subspace_mac(m, v, w), t, i));
            }
        }
        // Decreasing assurance; ties by the lower track, then the lower mode.
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut track_used = vec![false; tk.tracks.len()];
        let mut mode_used = vec![false; groups.len()];
        for (value, t, i) in pairs {
            if track_used[t] || mode_used[i] {
                continue;
            }
            track_used[t] = true;
            mode_used[i] = true;
            tk.put(t, j, &res.modes[i], &lines[i][0], Some(value), speeds[j] == 0.0);
            last[t] = groups[i].clone();
        }
    }
    WhirlCampbell {
        table: CampbellTable {
            speeds: speeds.to_vec(),
            tracks: tk.tracks,
            losses: Vec::new(),
        },
        whirl: tk.whirl,
        directions: tk.directions,
        waves: tk.waves,
    }
}

/// The speeds, rad/s, at which a whirl branch `omega(Omega)` (rad/s, `None` where it has no value) given at increasing speeds
/// crosses the engine-order line `omega = order Omega`: on each interval with values at both ends, `omega` linear in
/// `Omega`, the root of `omega - order Omega` (ADR 0411 D4). Exact for `omega_0 -/+ Omega`.
pub fn whirl_order_crossings(speeds: &[f64], omegas: &[Option<f64>], order: u32) -> Vec<f64> {
    let k = f64::from(order);
    let n = speeds.len().min(omegas.len());
    let g = |j: usize| omegas[j].map(|w| w - k * speeds[j]);
    let mut out = Vec::new();
    for j in 0..n {
        if g(j) == Some(0.0) {
            out.push(speeds[j]);
        }
        if j + 1 < n {
            if let (Some(ga), Some(gb)) = (g(j), g(j + 1)) {
                if (ga < 0.0 && gb > 0.0) || (ga > 0.0 && gb < 0.0) {
                    let (sa, sb) = (speeds[j], speeds[j + 1]);
                    out.push(sa - ga * (sb - sa) / (gb - ga));
                }
            }
        }
    }
    out
}

impl WhirlCampbell {
    /// The rotating-frame frequency, rad/s, of track `t` at each speed (`sqrt` of the stored `omega^2`, which gives `omega`
    /// back exactly).
    pub fn omegas(&self, t: usize) -> Vec<Option<f64>> {
        self.table.tracks[t]
            .eigenvalues
            .iter()
            .map(|l| l.map(f64::sqrt))
            .collect()
    }

    /// The crossings of every track with the engine order `order` by [`whirl_order_crossings`], track by track.
    pub fn crossings(&self, order: u32) -> Vec<Crossing> {
        let mut out = Vec::new();
        for t in 0..self.table.tracks.len() {
            for speed in whirl_order_crossings(&self.table.speeds, &self.omegas(t), order) {
                out.push(Crossing {
                    track: t,
                    order,
                    speed,
                    frequency: f64::from(order) * speed / (2.0 * PI),
                });
            }
        }
        out
    }

    /// The table as CSV: the columns of [`CampbellTable::to_csv`] followed by `track_t_dir` per track (`forward`,
    /// `backward`, `neutral`, empty where the track has no mode or at rest).
    pub fn to_csv(&self) -> String {
        let base = self.table.to_csv();
        let mut s = String::new();
        for (j, line) in base.lines().enumerate() {
            s.push_str(line);
            if j == 0 {
                for t in 0..self.table.tracks.len() {
                    let _ = write!(s, ",track_{t}_dir");
                }
            } else {
                let r = j - 1;
                let at_rest = self.table.speeds[r] == 0.0;
                for d in &self.directions {
                    s.push(',');
                    if let (Some(d), false) = (d[r], at_rest) {
                        s.push_str(d.name());
                    }
                }
            }
            s.push('\n');
        }
        s
    }

    /// The table as JSON: the speeds, each track's frequencies (Hz), MAC, whirl numbers and directions (`null` where it has
    /// none), the losses of stiffness and the crossings ([`WhirlCampbell::crossings`]) with the given orders.
    pub fn to_json(&self, orders: &[u32]) -> String {
        fn opt(v: Option<f64>) -> String {
            v.map_or_else(|| "null".to_string(), |x| format!("{x}"))
        }
        fn list(v: impl Iterator<Item = String>) -> String {
            format!("[{}]", v.collect::<Vec<_>>().join(", "))
        }
        let mut s = String::from("{\n");
        let _ = writeln!(
            s,
            "  \"speeds_rad_s\": {},",
            list(self.table.speeds.iter().map(|w| format!("{w}")))
        );
        s.push_str("  \"tracks\": [\n");
        let nt = self.table.tracks.len();
        for (t, tr) in self.table.tracks.iter().enumerate() {
            let _ = write!(
                s,
                "    {{\"track\": {t}, \"frequencies_hz\": {}, \"mac\": {}, \"whirl\": {}, \"direction\": {}}}",
                list(tr.frequencies.iter().map(|&f| opt(f))),
                list(tr.mac.iter().map(|&m| opt(m))),
                list(self.whirl[t].iter().map(|&k| opt(k))),
                list(
                    self.directions[t]
                        .iter()
                        .map(|d| d.map_or_else(|| "null".to_string(), |d| format!("\"{}\"", d.name())))
                )
            );
            s.push_str(if t + 1 < nt { ",\n" } else { "\n" });
        }
        s.push_str("  ],\n");
        let _ = writeln!(
            s,
            "  \"losses_of_stiffness\": {},",
            list(self.table.losses.iter().map(|l| format!(
                "{{\"speed_rad_s\": {}, \"negative_eigenvalues\": {}}}",
                l.speed,
                l.negative.map_or_else(|| "null".to_string(), |n| n.to_string())
            )))
        );
        let crossings: Vec<Crossing> = orders.iter().flat_map(|&k| self.crossings(k)).collect();
        let _ = writeln!(
            s,
            "  \"crossings\": {}",
            list(crossings.iter().map(|c| format!(
                "{{\"track\": {}, \"order\": {}, \"speed_rad_s\": {}, \"frequency_hz\": {}}}",
                c.track, c.order, c.speed, c.frequency
            )))
        );
        s.push_str("}\n");
        s
    }
}
