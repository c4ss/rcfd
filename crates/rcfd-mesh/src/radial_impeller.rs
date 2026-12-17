//! One blade passage of a radial or mixed-flow impeller from tabulated blade sections and a tabulated flow path (F-1193,
//! ADR 1158), with the tip gap and the vaneless diffuser behind the impeller.
//!
//! The topology is that of [`crate::fan_mesh`] (ADR 0065): one structured index space `(i, j, k)` = (streamwise, pitchwise,
//! spanwise). The passage spans one pitch from the mean line `theta_c = (theta_1 + theta_2)/2` of blade A to `theta_c + P`
//! of blade B; pitchwise node 1 lies on `theta_1` of blade A, node `n_pitch + 1` on `theta_2 + P` of blade B, so the first
//! and last cell columns are blade halves. Their cells along the blade below the tip are solid and not built; the faces
//! of kept cells next to them form the patch `blade`. The sections are span levels, the stations along the blade are one
//! fractional table index common to all sections, so every blade node at a section level lies on its tabulated section.
//! The tip gap follows the line through the hub and tip nodes of a station up to the casing. Ahead of the leading edge
//! (which must be sharp, `theta_1 = theta_2`) the blade-half columns have no width and are left out; ahead of the leading
//! edge and behind the trailing edge the pitchwise lines keep the `theta` of that edge.

use crate::mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_core::{Error, Result};
use std::f64::consts::PI;

/// A point of a blade section: `[z, r, theta_1, theta_2]` in m, m, rad, rad, with `theta_2 <= theta_1`.
pub type SectionPoint = [f64; 4];

/// The tabulated geometry: `z` along the rotation axis, `r` from it, `theta` right-handed about `+z`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImpellerTables {
    /// Blade sections (surfaces of revolution) from the hub (first) to the blade tip (last), equal point counts, from the
    /// leading to the trailing edge.
    pub sections: Vec<Vec<SectionPoint>>,
    /// Hub `(z, r)` from the inlet to the leading edge; its last point is the first point of the hub section.
    pub hub_inlet: Vec<[f64; 2]>,
    /// Hub `(z, r)` from the trailing edge to the outlet; its first point is the last point of the hub section.
    pub hub_outlet: Vec<[f64; 2]>,
    /// Casing `(z, r)` from the inlet to the outlet.
    pub casing: Vec<[f64; 2]>,
    /// Number of blades; the passage spans `2 pi / blades`.
    pub blades: usize,
}

/// Cell counts of the passage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassageCounts {
    /// Streamwise cells from the inlet to the leading edge.
    pub n_up: usize,
    /// Streamwise cells along the blade.
    pub n_blade: usize,
    /// Streamwise cells from the trailing edge to the outlet.
    pub n_down: usize,
    /// Pitchwise cells across the fluid part of the passage.
    pub n_pitch: usize,
    /// Spanwise cells between two neighbouring sections.
    pub span_per_section: usize,
    /// Spanwise cells in the tip gap.
    pub n_gap: usize,
}

fn bad(msg: impl Into<String>) -> Error {
    Error::Mesh(format!("impeller passage: {}", msg.into()))
}

fn lerp(a: f64, b: f64, f: f64) -> f64 {
    a + f * (b - a)
}

fn lerp2(a: [f64; 2], b: [f64; 2], f: f64) -> [f64; 2] {
    [lerp(a[0], b[0], f), lerp(a[1], b[1], f)]
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Cumulative arc length of a polyline.
fn arc(p: &[[f64; 2]]) -> Vec<f64> {
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s[s.len() - 1] + dist(w[0], w[1]));
    }
    s
}

/// The point at arc length `s` of a polyline.
fn at_arc(p: &[[f64; 2]], cum: &[f64], s: f64) -> [f64; 2] {
    let j = cum.partition_point(|&c| c <= s).clamp(1, p.len() - 1) - 1;
    let len = cum[j + 1] - cum[j];
    lerp2(p[j], p[j + 1], if len > 0.0 { (s - cum[j]) / len } else { 0.0 })
}

/// `n + 1` points evenly in arc length on the polyline from arc `s0` to `s1`.
fn resample(p: &[[f64; 2]], s0: f64, s1: f64, n: usize) -> Vec<[f64; 2]> {
    let cum = arc(p);
    (0..=n)
        .map(|i| at_arc(p, &cum, lerp(s0, s1, i as f64 / n as f64)))
        .collect()
}

/// Where the ray from `p` along `d` first meets the polyline: the point (on its segment) and its arc length.
fn ray_hit(p: [f64; 2], d: [f64; 2], poly: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    let cum = arc(poly);
    let mut best: Option<(f64, [f64; 2], f64)> = None;
    for (j, w) in poly.windows(2).enumerate() {
        let e = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let det = e[0] * d[1] - e[1] * d[0];
        if det == 0.0 {
            continue;
        }
        let q = [w[0][0] - p[0], w[0][1] - p[1]];
        let t = (e[0] * q[1] - e[1] * q[0]) / det;
        let s = (d[0] * q[1] - d[1] * q[0]) / det;
        if (-1e-12..=1.0 + 1e-12).contains(&s) && t >= 0.0 && best.map_or(true, |b| t < b.0) {
            let s = s.clamp(0.0, 1.0);
            best = Some((t, lerp2(w[0], w[1], s), cum[j] + s * (cum[j + 1] - cum[j])));
        }
    }
    best.map(|b| (b.1, b.2))
}

/// A face of a cell: its corners `(i, j, k)`, at the edge of the index space?, the neighbour cell, its patch at the edge.
type Side = ([(usize, usize, usize); 4], bool, Option<(usize, usize, usize)>, usize);

#[derive(Clone, Copy, PartialEq)]
enum State {
    Fluid,
    Solid,
    Void,
}

/// Build the mesh of one passage. Patches: `inlet`, `outlet`, `hub`, `shroud`, `blade` and the rotationally cyclic pair
/// `periodic_low` / `periodic_high` (the angle `2 pi / blades` about `z` through the origin).
pub fn impeller_passage(t: &ImpellerTables, c: &PassageCounts) -> Result<Mesh> {
    let secs = &t.sections;
    let ns = secs.len();
    if ns < 2 || secs[0].len() < 2 || secs.iter().any(|s| s.len() != secs[0].len()) {
        return Err(bad("at least two sections of equal length, at least two points each"));
    }
    if [c.n_up, c.n_blade, c.n_down, c.n_pitch, c.span_per_section, c.n_gap].contains(&0) {
        return Err(bad("every count must be at least 1"));
    }
    if t.blades < 2 || t.hub_inlet.len() < 2 || t.hub_outlet.len() < 2 || t.casing.len() < 2 {
        return Err(bad("at least two blades and two points on each flow-path polyline"));
    }
    let pitch = 2.0 * PI / t.blades as f64;
    for s in secs {
        if s[0][2] != s[0][3] {
            return Err(bad(
                "the leading edge must be sharp (theta_1 = theta_2 at the first point)",
            ));
        }
        if s.iter().any(|p| !(p[3] <= p[2] && p[2] - p[3] < pitch)) {
            return Err(bad(
                "theta_2 <= theta_1 and a blade thinner than the pitch at every point",
            ));
        }
    }
    let np = secs[0].len();
    // A sharp trailing edge (every section's last point with theta_1 = theta_2) is treated as the leading edge is.
    let sharp_te = secs.iter().all(|s| s[np - 1][2] == s[np - 1][3]);
    if !sharp_te && secs.iter().any(|s| s[np - 1][2] == s[np - 1][3]) {
        return Err(bad("the trailing edge must be sharp on every section or on none"));
    }
    let (hub_le, hub_te) = ([secs[0][0][0], secs[0][0][1]], [secs[0][np - 1][0], secs[0][np - 1][1]]);
    let scale = t.casing.iter().map(|p| p[0].abs().max(p[1].abs())).fold(0.0, f64::max);
    if dist(t.hub_inlet[t.hub_inlet.len() - 1], hub_le) > 1e-9 * scale || dist(t.hub_outlet[0], hub_te) > 1e-9 * scale {
        return Err(bad("the hub polylines must end and start at the hub section's edges"));
    }

    // Stations along the blade: one fractional table index (segment, fraction) for all sections, from the mean normalised
    // meridional arc length, cosine-clustered at both edges.
    let mut mean = vec![0.0; np];
    for s in secs {
        let cum = arc(&s.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>());
        for (m, a) in mean.iter_mut().zip(&cum) {
            *m += a / cum[np - 1] / ns as f64;
        }
    }
    if mean.windows(2).any(|w| w[1] <= w[0]) {
        return Err(bad("section points must be distinct"));
    }
    let stations: Vec<(usize, f64)> = (0..=c.n_blade)
        .map(|i| {
            if i == c.n_blade {
                return (np - 2, 1.0);
            }
            let x = 0.5 * (1.0 - (PI * i as f64 / c.n_blade as f64).cos());
            let j = mean.partition_point(|&m| m <= x).clamp(1, np - 1) - 1;
            (j, (x - mean[j]) / (mean[j + 1] - mean[j]))
        })
        .collect();

    let m = c.span_per_section;
    let k_tip = (ns - 1) * m;
    let nk = k_tip + c.n_gap; // span cells
    let (i_le, i_te) = (c.n_up, c.n_up + c.n_blade);
    let ni = i_te + c.n_down; // streamwise cells
                              // per station and level: (z, r) and (theta_1, theta_2)
    let mut zr = vec![vec![[0.0; 2]; nk + 1]; ni + 1];
    let mut th = vec![vec![[0.0; 2]; nk + 1]; ni + 1];
    let mut casing_arc = [0.0; 2];
    for (b, &(j, f)) in stations.iter().enumerate() {
        let i = i_le + b;
        let at = |s: usize| -> SectionPoint { [0, 1, 2, 3].map(|q| lerp(secs[s][j][q], secs[s][j + 1][q], f)) };
        for k in 0..=k_tip {
            let (s, q) = (k / m, k % m);
            let p = if q == 0 {
                at(s)
            } else {
                let (a, bb) = (at(s), at(s + 1));
                [0, 1, 2, 3].map(|n| lerp(a[n], bb[n], q as f64 / m as f64))
            };
            zr[i][k] = [p[0], p[1]];
            th[i][k] = [p[2], p[3]];
        }
        let (hub, tip) = (zr[i][0], zr[i][k_tip]);
        let (cas, s_cas) = ray_hit(tip, [tip[0] - hub[0], tip[1] - hub[1]], &t.casing)
            .ok_or_else(|| bad(format!("the blade element of station {b} does not meet the casing")))?;
        for g in 1..=c.n_gap {
            zr[i][k_tip + g] = if g == c.n_gap {
                cas
            } else {
                lerp2(tip, cas, g as f64 / c.n_gap as f64)
            };
            th[i][k_tip + g] = th[i][k_tip];
        }
        if b == 0 {
            casing_arc[0] = s_cas;
        }
        if b == c.n_blade {
            casing_arc[1] = s_cas;
        }
    }
    // Upstream and downstream: hub and casing evenly in arc length, levels at the fractions of the edge station, theta of
    // the edge station.
    let total_casing = arc(&t.casing)[t.casing.len() - 1];
    let ends = [
        (&t.hub_inlet, 0.0, casing_arc[0], i_le, 0usize, c.n_up),
        (&t.hub_outlet, casing_arc[1], total_casing, i_te, i_te, c.n_down),
    ];
    for (hub_poly, s0, s1, edge, first, n) in ends {
        let hub = resample(hub_poly, 0.0, arc(hub_poly)[hub_poly.len() - 1], n);
        let cas = resample(&t.casing, s0, s1, n);
        let mut frac = vec![0.0; nk + 1];
        for k in 1..=nk {
            frac[k] = frac[k - 1] + dist(zr[edge][k - 1], zr[edge][k]);
        }
        let total = frac[nk];
        for f in frac.iter_mut() {
            *f /= total;
        }
        for (a, (h, cs)) in hub.iter().zip(&cas).enumerate() {
            let i = first + a;
            if i == edge {
                continue;
            }
            for k in 0..=nk {
                zr[i][k] = lerp2(*h, *cs, frac[k]);
                th[i][k] = th[edge][k];
            }
        }
    }

    // Nodes. Pitchwise node j of 0..=n_pitch + 2; ahead of and at the leading edge nodes 0 and 1 (and the last two) coincide.
    let njn = c.n_pitch + 3;
    let theta = |i: usize, j: usize, k: usize| -> f64 {
        let [t1, t2] = th[i][k];
        let tc = 0.5 * (t1 + t2);
        if j == 0 {
            tc
        } else if j == njn - 1 {
            tc + pitch
        } else if j == njn - 2 {
            t2 + pitch
        } else {
            t1 + (j - 1) as f64 / c.n_pitch as f64 * (t2 + pitch - t1)
        }
    };
    let merged = |i: usize| i <= i_le || (sharp_te && i >= i_te);
    let canon = |i: usize, j: usize| -> usize {
        if merged(i) && j == 0 {
            1
        } else if merged(i) && j == njn - 1 {
            njn - 2
        } else {
            j
        }
    };
    let flat = |i: usize, j: usize, k: usize| (i * njn + j) * (nk + 1) + k;
    let mut id = vec![usize::MAX; (ni + 1) * njn * (nk + 1)];
    let mut points = Vec::new();
    for i in 0..=ni {
        for j in 0..njn {
            if canon(i, j) != j {
                continue;
            }
            for k in 0..=nk {
                let ([z, r], a) = (zr[i][k], theta(i, j, k));
                id[flat(i, j, k)] = points.len();
                points.push([r * a.cos(), r * a.sin(), z]);
            }
        }
    }
    let node = |i: usize, j: usize, k: usize| id[flat(i, canon(i, j), k)];

    // Cells.
    let njc = njn - 1;
    let state = |i: usize, j: usize, k: usize| -> State {
        if j != 0 && j != njc - 1 {
            State::Fluid
        } else if i < i_le || (sharp_te && i >= i_te) {
            State::Void
        } else if i < i_te && k < k_tip {
            State::Solid
        } else {
            State::Fluid
        }
    };
    let names = [
        "inlet",
        "outlet",
        "hub",
        "shroud",
        "blade",
        "periodic_low",
        "periodic_high",
    ];
    let kinds = [
        PatchKind::Inlet,
        PatchKind::Outlet,
        PatchKind::Wall,
        PatchKind::Wall,
        PatchKind::Wall,
        PatchKind::Cyclic,
        PatchKind::Cyclic,
    ];
    let mut patch_faces: Vec<Vec<Vec<usize>>> = vec![Vec::new(); names.len()];
    let mut cells = Vec::new();
    for i in 0..ni {
        for k in 0..nk {
            for j in 0..njc {
                if state(i, j, k) != State::Fluid {
                    continue;
                }
                // (face corners, the patch at the edge of the index space, the neighbour cell, the patch next to a void)
                let faces: [Side; 6] = [
                    (
                        [(i, j, k), (i, j + 1, k), (i, j + 1, k + 1), (i, j, k + 1)],
                        i == 0,
                        i.checked_sub(1).map(|a| (a, j, k)),
                        0,
                    ),
                    (
                        [
                            (i + 1, j, k),
                            (i + 1, j + 1, k),
                            (i + 1, j + 1, k + 1),
                            (i + 1, j, k + 1),
                        ],
                        i == ni - 1,
                        Some((i + 1, j, k)),
                        1,
                    ),
                    (
                        [(i, j, k), (i + 1, j, k), (i + 1, j, k + 1), (i, j, k + 1)],
                        j == 0,
                        j.checked_sub(1).map(|a| (i, a, k)),
                        5,
                    ),
                    (
                        [
                            (i, j + 1, k),
                            (i + 1, j + 1, k),
                            (i + 1, j + 1, k + 1),
                            (i, j + 1, k + 1),
                        ],
                        j == njc - 1,
                        Some((i, j + 1, k)),
                        6,
                    ),
                    (
                        [(i, j, k), (i + 1, j, k), (i + 1, j + 1, k), (i, j + 1, k)],
                        k == 0,
                        k.checked_sub(1).map(|a| (i, j, a)),
                        2,
                    ),
                    (
                        [
                            (i, j, k + 1),
                            (i + 1, j, k + 1),
                            (i + 1, j + 1, k + 1),
                            (i, j + 1, k + 1),
                        ],
                        k == nk - 1,
                        Some((i, j, k + 1)),
                        3,
                    ),
                ];
                let mut cell = Vec::new();
                for (corners, edge, nb, patch) in faces {
                    let mut lp: Vec<usize> = corners.iter().map(|&(a, b, d)| node(a, b, d)).collect();
                    lp.dedup();
                    if lp.len() > 1 && lp[0] == lp[lp.len() - 1] {
                        lp.pop();
                    }
                    if lp.len() < 3 {
                        continue; // a face collapsed at the sharp leading edge
                    }
                    let target = match (edge, nb.map(|(a, b, d)| state(a, b, d))) {
                        (true, _) => Some(patch),
                        (false, Some(State::Solid)) => Some(4),
                        (false, Some(State::Void)) => Some(patch),
                        _ => None,
                    };
                    if let Some(p) = target {
                        patch_faces[p].push(lp.clone());
                    }
                    cell.push(lp);
                }
                cells.push(cell);
            }
        }
    }
    let specs: Vec<BoundarySpec> = names
        .iter()
        .zip(kinds)
        .zip(patch_faces)
        .map(|((n, kind), faces)| BoundarySpec {
            name: n.to_string(),
            kind,
            faces,
        })
        .collect();
    let mut mesh = Mesh::from_cell_faces(points, &cells, &specs)?;
    mesh.set_periodic_rotation("periodic_low", "periodic_high", [0.0; 3], [0.0, 0.0, 1.0], pitch)?;
    Ok(mesh)
}
