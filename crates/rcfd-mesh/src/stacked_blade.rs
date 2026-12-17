//! Blade sections on surfaces of revolution from stacked plane sections (F-133, ADR 1230), as input of
//! [`crate::radial_impeller::impeller_passage`].
//!
//! A blade given as manufacturing sections (NASA TP-1337 Appendix C and figures 10, 11): each section lies in the plane at
//! distance `rad` from the axis, normal to the radial line through all stacking points; in that plane `L` runs along a
//! baseline at angle `gamma` to the axis and `H` normal to it towards the suction side. The surface between two sections is
//! linear in the section index at equal chord fraction `u = L / L_last` (and continues linearly beyond the end sections).
//! It is cut by `levels` surfaces of revolution from the hub to the casing less the clearance, and each cut is resampled at
//! common `z` on both sides, which gives sections `(z, r, theta_1, theta_2)` with `r` on the level.

use crate::radial_impeller::{ImpellerTables, SectionPoint};
use rcfd_core::{Error, Result};

/// One plane section of a stacked blade.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarSection {
    /// Distance of the section plane from the axis, m.
    pub rad: f64,
    /// `L` of the stacking point, m.
    pub l_sp: f64,
    /// `H` of the stacking point, m.
    pub h_sp: f64,
    /// Angle of the baseline to the axis, rad.
    pub gamma: f64,
    /// Rows `[L, HP, HS]` (m) from the leading edge (`L` = 0) to the trailing edge, `L` increasing.
    pub rows: Vec<[f64; 3]>,
}

/// A stacked blade in its flow path.
#[derive(Debug, Clone, PartialEq)]
pub struct StackedBlade {
    /// Plane sections by increasing `rad`.
    pub sections: Vec<PlanarSection>,
    /// Hub `(z, r)` from the inlet to the outlet, `z` increasing, m.
    pub hub: Vec<[f64; 2]>,
    /// Casing `(z, r)` from the inlet to the outlet, `z` increasing, m.
    pub casing: Vec<[f64; 2]>,
    /// Radial tip clearance, m.
    pub clearance: f64,
    /// `z` where the leading edge meets the hub, m.
    pub hub_le_z: f64,
    /// Number of blades.
    pub blades: usize,
}

/// Chord-fraction samples along each side of a level.
const SAMPLES: usize = 2000;

fn bad(msg: impl Into<String>) -> Error {
    Error::Mesh(format!("stacked blade: {}", msg.into()))
}

/// `r` of a `z`-monotone polyline at `z` (linear, extended linearly beyond its ends).
fn poly_r(p: &[[f64; 2]], z: f64) -> f64 {
    let j = p.partition_point(|q| q[0] <= z).clamp(1, p.len() - 1) - 1;
    let (a, b) = (p[j], p[j + 1]);
    a[1] + (z - a[0]) / (b[0] - a[0]) * (b[1] - a[1])
}

/// Point `(x, t, z - z_sp)` of side `side` (1 pressure, 2 suction) of section `s` at chord fraction `u`.
fn section_point(sec: &PlanarSection, u: f64, side: usize) -> [f64; 3] {
    let rows = &sec.rows;
    let l = u * rows[rows.len() - 1][0];
    let j = rows.partition_point(|r| r[0] <= l).clamp(1, rows.len() - 1) - 1;
    let f = (l - rows[j][0]) / (rows[j + 1][0] - rows[j][0]);
    let h = rows[j][side] + f * (rows[j + 1][side] - rows[j][side]);
    let (sg, cg) = sec.gamma.sin_cos();
    let (dl, dh) = (l - sec.l_sp, h - sec.h_sp);
    [sec.rad, dl * sg + dh * cg, dl * cg - dh * sg]
}

/// The surface of one side at section parameter `s` (linear between sections, extended beyond the ends).
fn surface(secs: &[PlanarSection], s: f64, u: f64, side: usize) -> [f64; 3] {
    let i = (s.floor().max(0.0) as usize).min(secs.len() - 2);
    let f = s - i as f64;
    let (a, b) = (section_point(&secs[i], u, side), section_point(&secs[i + 1], u, side));
    [0, 1, 2].map(|k| a[k] + f * (b[k] - a[k]))
}

/// The root of an increasing `g` on `[-3, n + 2]` by bisection; `None` if `g` does not change sign there.
fn root(n: usize, g: impl Fn(f64) -> f64) -> Option<f64> {
    let (mut lo, mut hi) = (-3.0, n as f64 + 2.0);
    if !(g(lo) < 0.0 && g(hi) > 0.0) {
        return None;
    }
    for _ in 0..100 {
        let m = 0.5 * (lo + hi);
        if g(m) < 0.0 {
            lo = m;
        } else {
            hi = m;
        }
    }
    Some(lo)
}

/// The tables of [`crate::radial_impeller::impeller_passage`] for a stacked blade: `levels` sections from the hub to the
/// tip, `points` points each, evenly in `z`. Also returns the range of the section parameter that was used (below 0 or
/// above `sections.len() - 1` the surface was extended).
pub fn stacked_blade_tables(b: &StackedBlade, levels: usize, points: usize) -> Result<(ImpellerTables, [f64; 2])> {
    let secs = &b.sections;
    if secs.len() < 2 || levels < 2 || points < 2 || b.hub.len() < 2 || b.casing.len() < 2 {
        return Err(bad("at least two sections, levels, points and flow-path points"));
    }
    if secs
        .iter()
        .any(|s| s.rows.len() < 2 || s.rows.windows(2).any(|w| w[1][0] <= w[0][0]))
        || secs.windows(2).any(|w| w[1].rad <= w[0].rad)
    {
        return Err(bad("sections by increasing rad, rows by increasing L"));
    }
    let n = secs.len() - 1;
    let rr = |p: [f64; 3]| p[0].hypot(p[1]);
    // The stacking line: where the leading-edge line reaches the hub radius at hub_le_z.
    let r_le = poly_r(&b.hub, b.hub_le_z);
    let s_le = root(n, |s| rr(surface(secs, s, 0.0, 1)) - r_le)
        .ok_or_else(|| bad("the leading edge does not reach the hub"))?;
    let z_sp = b.hub_le_z - surface(secs, s_le, 0.0, 1)[2];
    let mut range = [f64::INFINITY, f64::NEG_INFINITY];
    let mut sections = Vec::with_capacity(levels);
    for k in 0..levels {
        let eta = k as f64 / (levels - 1) as f64;
        let level = |z: f64| (1.0 - eta) * poly_r(&b.hub, z) + eta * (poly_r(&b.casing, z) - b.clearance);
        // (z, theta) of both sides at the chord-fraction samples
        let mut sides = [Vec::new(), Vec::new()];
        for (side, curve) in sides.iter_mut().enumerate() {
            for q in 0..=SAMPLES {
                let u = q as f64 / SAMPLES as f64;
                let s = root(n, |s| {
                    let p = surface(secs, s, u, side + 1);
                    rr(p) - level(p[2] + z_sp)
                })
                .ok_or_else(|| bad(format!("level {k} does not cut the blade at u = {u}")))?;
                range = [range[0].min(s), range[1].max(s)];
                let p = surface(secs, s, u, side + 1);
                curve.push([p[2] + z_sp, -p[1].atan2(p[0])]);
            }
            if curve.windows(2).any(|w| w[1][0] <= w[0][0]) {
                return Err(bad(format!("level {k}: a side is not monotone in z")));
            }
        }
        let (z0, z1) = (sides[0][0][0], sides[0][SAMPLES][0]);
        let at = |c: &[[f64; 2]], z: f64| {
            let j = c.partition_point(|p| p[0] <= z).clamp(1, c.len() - 1) - 1;
            c[j][1] + (z - c[j][0]) / (c[j + 1][0] - c[j][0]) * (c[j + 1][1] - c[j][1])
        };
        let sec: Vec<SectionPoint> = (0..points)
            .map(|i| {
                // the end points are the shared edge points of both sides
                let z = if i == 0 {
                    z0
                } else if i == points - 1 {
                    z1
                } else {
                    z0 + (z1 - z0) * i as f64 / (points - 1) as f64
                };
                let t1 = if i == 0 || i == points - 1 {
                    sides[0][if i == 0 { 0 } else { SAMPLES }][1]
                } else {
                    at(&sides[0], z)
                };
                let t2 = if i == 0 || i == points - 1 {
                    t1
                } else {
                    at(&sides[1], z)
                };
                [z, level(z), t1, t2]
            })
            .collect();
        sections.push(sec);
    }
    let (le, te) = (sections[0][0], sections[0][points - 1]);
    let tol = 1e-9 * b.casing.iter().map(|p| p[1]).fold(0.0, f64::max);
    let mut hub_inlet: Vec<[f64; 2]> = b.hub.iter().copied().filter(|p| p[0] < le[0] - tol).collect();
    hub_inlet.push([le[0], le[1]]);
    let mut hub_outlet = vec![[te[0], te[1]]];
    hub_outlet.extend(b.hub.iter().copied().filter(|p| p[0] > te[0] + tol));
    Ok((
        ImpellerTables {
            sections,
            hub_inlet,
            hub_outlet,
            casing: b.casing.clone(),
            blades: b.blades,
        },
        range,
    ))
}
