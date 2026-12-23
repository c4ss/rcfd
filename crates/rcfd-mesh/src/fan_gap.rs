//! F-1325 (ADR 1399): do the wall layers of a fan passage fit its tip gap, and if not, which first cell height does.
//!
//! The generators of [`crate::fan_mesh`], [`crate::fan_cgrid`] and [`crate::fan_offset`] put a stack of `n_bl` cells `h1 g^q` on
//! the blade tip and one on the shroud. [`gap_misfit`] asks their own functions whether the span and the gap divide; it builds
//! nothing and changes no mesh.

use crate::fan::AxialFan;
use crate::fan_cgrid::graded_two_sided;
use crate::fan_mesh::{first_cell_height_from_yplus, graded_cells, FirstCell, SectorSpec};

/// Least and largest ratio [`graded_cells`] gives the cells between the wall stacks.
const RATIOS: (f64, f64) = (0.02, 30.0);
/// Blade sections whose axial lines are taken into account (`h_slit`).
const SECTIONS: usize = 65;

/// How a generator divides the span and the tip gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialKind {
    /// `h_slit`: one growth ratio between the stacks, in the gap, along the blade and (unless `span_capped`) in the span.
    HSlit {
        /// The span cells stop at a cap (ADR 1365).
        span_capped: bool,
    },
    /// `c_grid`: capped cells between the stacks.
    CGrid {
        /// The first cell in the gap is lowered until it fits (ADR 0079 part 1, ADR 1368).
        gap_fitted: bool,
        /// The span is one geometric line, which always divides (ADR 0181).
        span_geometric: bool,
    },
}

/// A set of layers that fits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GapFit {
    /// Cells of each stack: the given number, or the largest smaller one that fits.
    pub n_bl: usize,
    /// First cell height [m].
    pub first_cell: f64,
    /// Whether `first_cell` is the height the caller gave.
    pub kept: bool,
}

/// Why the tip gap does not divide, and what would.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GapMisfit {
    /// First cell height of the caller [m].
    pub first_cell: f64,
    /// Height of both stacks [m].
    pub stacks: f64,
    /// The largest `n_bl` up to the given one that has a height, with that height.
    pub fit: Option<GapFit>,
}

/// Heights of the first cell between which [`graded_cells`] divides `len` into `n` cells with a stack of `nb` cells of growth
/// `g` at `ends` (1 or 2) ends; both edges are outside. `None` when no cell is left between the stacks.
pub fn first_cell_window(len: f64, n: usize, ends: usize, g: f64, nb: usize) -> Option<(f64, f64)> {
    let m = n.checked_sub(ends * nb).filter(|m| *m > 0)?;
    let stacks = ends as f64 * stack(g, nb);
    if m == 1 {
        return Some((0.0, len / stacks));
    }
    let edge = |ratio: f64| {
        // of the two ends' cells the smaller one counts: the nearer end's when they grow, the further end's when they shrink
        let rows = |q: usize| match ends {
            2 if ratio < 1.0 => q.max(m - 1 - q),
            2 => q.min(m - 1 - q),
            _ => q,
        };
        let middle: f64 = (0..m).map(|q| ratio.powi(rows(q) as i32)).sum();
        len / (stacks + g.powi(nb as i32) * middle)
    };
    Some((edge(RATIOS.1), edge(RATIOS.0)))
}

/// Sum of a stack of `nb` cells with a first cell of 1.
fn stack(g: f64, nb: usize) -> f64 {
    (0..nb).map(|q| g.powi(q as i32)).sum()
}

struct Lines<'a> {
    fan: &'a AxialFan,
    spec: &'a SectorSpec,
    kind: RadialKind,
    /// Lengths of the axial lines before, along and behind the blade at [`SECTIONS`] sections (`h_slit` only).
    axial: Vec<[f64; 3]>,
}

impl Lines<'_> {
    fn span(&self) -> f64 {
        self.fan.r_tip - self.fan.r_hub
    }

    fn span_divides(&self, h: f64, nb: usize) -> bool {
        let (g, n) = (self.spec.growth, self.spec.n_span);
        let wall = Some((h, g, nb));
        match self.kind {
            RadialKind::HSlit { span_capped: false } => graded_cells(self.span(), n, wall, wall).is_ok(),
            RadialKind::CGrid {
                span_geometric: true, ..
            } => true,
            _ => graded_two_sided(self.span(), n, h, g, nb).is_ok(),
        }
    }

    fn gap_divides(&self, h: f64, nb: usize) -> bool {
        let (g, n, len) = (self.spec.growth, self.spec.n_gap, self.fan.tip_clearance);
        let wall = Some((h, g, nb));
        match self.kind {
            RadialKind::HSlit { .. } => graded_cells(len, n, wall, wall).is_ok(),
            RadialKind::CGrid { gap_fitted: false, .. } => graded_two_sided(len, n, h, g, nb).is_ok(),
            RadialKind::CGrid { gap_fitted: true, .. } => n > 2 * nb,
        }
    }

    /// Whether every line takes the height: the gap and the span by the generators' functions, all by their windows.
    fn all_divide(&self, h: f64, nb: usize) -> bool {
        self.window(nb).is_some_and(|(lo, hi)| lo < h && h < hi) && self.gap_divides(h, nb) && self.span_divides(h, nb)
    }

    /// Heights that every line takes with stacks of `nb` cells.
    fn window(&self, nb: usize) -> Option<(f64, f64)> {
        let (s, g) = (self.spec, self.spec.growth);
        let two = |len: f64, n: usize, one_ratio: bool| {
            let w = first_cell_window(len, n, 2, g, nb)?;
            Some(if one_ratio {
                w
            } else {
                (0.0, len / (2.0 * stack(g, nb)))
            })
        };
        let slit = matches!(self.kind, RadialKind::HSlit { .. });
        let mut all = vec![two(self.fan.tip_clearance, s.n_gap, slit)?];
        if matches!(self.kind, RadialKind::CGrid { gap_fitted: true, .. }) {
            // the generator lowers the first cell in the gap by itself
            all[0].1 = f64::INFINITY;
        }
        if !matches!(
            self.kind,
            RadialKind::CGrid {
                span_geometric: true,
                ..
            }
        ) {
            let one_ratio = self.kind == RadialKind::HSlit { span_capped: false };
            all.push(two(self.span(), s.n_span, one_ratio)?);
        }
        for [up, chord, down] in &self.axial {
            all.push(first_cell_window(*up, s.n_up, 1, g, nb)?);
            all.push(two(*chord, s.n_chord, true)?);
            all.push(first_cell_window(*down, s.n_down, 1, g, nb)?);
        }
        let w = all
            .iter()
            .fold((0.0, f64::INFINITY), |a, b| (b.0.max(a.0), b.1.min(a.1)));
        (w.0 < w.1).then_some(w)
    }

    /// The height at which the middle cells of the gap continue the stacks, in few digits, or the nearest one inside the window.
    fn height(&self, nb: usize) -> Option<f64> {
        let (lo, hi) = self.window(nb)?;
        let g = self.spec.growth;
        let middle = (self.spec.n_gap - 2 * nb) as f64 * g.powi(nb as i32);
        let target = (self.fan.tip_clearance / (2.0 * stack(g, nb) + middle)).clamp(lo, hi);
        (2..=9)
            .flat_map(|digits| [rounded(target, digits, f64::floor), rounded(target, digits, f64::ceil)])
            .find(|h| self.all_divide(*h, nb))
    }
}

/// `x > 0` rounded to `digits` decimal digits by `how`; the result is the number its printed digits read back as.
fn rounded(x: f64, digits: i32, how: fn(f64) -> f64) -> f64 {
    let e = x.log10().floor() as i32 - (digits - 1);
    let m = how(x / 10f64.powi(e));
    format!("{m}e{e}").parse().unwrap_or(f64::NAN)
}

/// The misfit of the tip gap of `fan` with the counts and wall layers of `spec`, or `None` when the gap divides or when the
/// generator stops at something else first (the fan, a count, the span).
pub fn gap_misfit(fan: &AxialFan, spec: &SectorSpec, kind: RadialKind) -> Option<GapMisfit> {
    let h1 = match spec.first_cell {
        FirstCell::Height(h) => h,
        FirstCell::YPlus { y_plus, speed, nu } => {
            if !(y_plus > 0.0 && speed > 0.0 && nu > 0.0) || !fan.validate().is_empty() {
                return None;
            }
            first_cell_height_from_yplus(y_plus, speed, nu, fan.station_at(0.5 * (fan.r_hub + fan.r_tip)).chord)
        }
    };
    let counts = [spec.n_up, spec.n_chord, spec.n_down, spec.n_span, spec.n_gap, spec.n_bl];
    if counts.contains(&0)
        || spec.n_side <= spec.n_bl
        || !(1.0..=2.0).contains(&spec.growth)
        || !(h1.is_finite() && h1 > 0.0)
        || !fan.validate().is_empty()
    {
        return None;
    }
    let mut lines = Lines {
        fan,
        spec,
        kind,
        axial: Vec::new(),
    };
    if !lines.span_divides(h1, spec.n_bl) || lines.gap_divides(h1, spec.n_bl) {
        return None;
    }
    if matches!(kind, RadialKind::HSlit { .. }) {
        lines.axial = (0..SECTIONS)
            .map(|q| {
                let st = fan.station_at(fan.r_hub + lines.span() * q as f64 / (SECTIONS - 1) as f64);
                let a = fan.camber_zs(&st, spec.trunc_le).0;
                let b = fan.camber_zs(&st, 1.0 - spec.trunc_te).0;
                [a, b - a, fan.axial_extent - b]
            })
            .collect();
    }
    let fit = (1..=spec.n_bl).rev().find_map(|nb| {
        let kept = lines.all_divide(h1, nb);
        let first_cell = if kept { h1 } else { lines.height(nb)? };
        Some(GapFit {
            n_bl: nb,
            first_cell,
            kept,
        })
    });
    Some(GapMisfit {
        first_cell: h1,
        stacks: 2.0 * h1 * stack(spec.growth, spec.n_bl),
        fit,
    })
}
