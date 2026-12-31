//! A mould that opens along an axis of the block: a step between the filter and the projection that leaves no undercut and
//! keeps a smallest draft (F-1664, ADR 1746 M2 to M5).

use super::{failed, Grid};
use crate::error::Result;
use rayon::prelude::*;

/// The rounding of the larger of two values.
const ROUND: f64 = 1e-3;
/// The rounding of the length of a slope.
const FLAT: f64 = 1e-4;
/// The sweep is made for this times the draft, since the front lags a little (M6).
const LEAD: f64 = 1.1;
/// The most that a front may move in a layer, in cells.
const MOST_MOVE: f64 = 0.5;

/// How the mould opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mould {
    /// The axis of the block along which it opens.
    pub axis: usize,
    /// Whether a tool leaves towards greater coordinates; with two sides it makes no difference.
    pub up: bool,
    /// Whether a half leaves each way. Else one tool leaves, and the part is solid down to the far side of the block.
    pub two_sided: bool,
    /// The smallest draft, degrees.
    pub draft: f64,
}

/// The sweeps over a grid.
#[derive(Debug, Clone)]
pub struct Sweeps {
    mould: Mould,
    /// Layers, then cells of a layer along the two axes across the pull.
    n: [usize; 3],
    strides: [usize; 3],
    /// How far a front moves in a layer, in cells along the two axes across the pull.
    moves: [f64; 2],
}

/// The fields of the one or two sweeps, layer after layer from the side where each began.
#[derive(Debug, Clone)]
pub struct Swept(Vec<Vec<f64>>);

/// The larger of two values, a little more where they are close, and its slopes.
fn larger(a: f64, b: f64) -> (f64, [f64; 2]) {
    let d = a - b;
    let root = (d * d + ROUND * ROUND).sqrt();
    (0.5 * (a + b + root), [0.5 * (1.0 + d / root), 0.5 * (1.0 - d / root)])
}

impl Sweeps {
    /// The sweeps of `mould` over `grid`.
    pub fn new(grid: &Grid, mould: Mould) -> Result<Sweeps> {
        if mould.axis > 2 || !(0.0..=30.0).contains(&mould.draft) {
            return Err(failed(
                "a mould opens along axis 0, 1 or 2 with a draft from 0 to 30 degrees",
            ));
        }
        let all = [1, grid.n[0], grid.n[0] * grid.n[1]];
        let (a, [b, c]) = (mould.axis, across(mould.axis));
        let by = grid.cell[a] * (LEAD * mould.draft).to_radians().tan();
        let moves = [by / grid.cell[b], by / grid.cell[c]];
        if moves.iter().any(|&m| m > MOST_MOVE) {
            return Err(failed(format!(
                "a draft of {} degrees moves the wall by more than half a cell in a layer: use cells that are flatter along \
                 the pull, or less draft",
                mould.draft
            )));
        }
        Ok(Sweeps {
            mould,
            n: [grid.n[a], grid.n[b], grid.n[c]],
            strides: [all[a], all[b], all[c]],
            moves,
        })
    }

    /// The mould.
    pub fn mould(&self) -> &Mould {
        &self.mould
    }

    /// The ways of the sweeps: whether each begins at the greatest coordinate.
    fn ways(&self) -> Vec<bool> {
        match self.mould.two_sided {
            true => vec![true, false],
            false => vec![self.mould.up],
        }
    }

    /// The cell at place `p` of layer `l` of a sweep.
    fn cell(&self, from_top: bool, l: usize, p: usize) -> usize {
        let l = if from_top { self.n[0] - 1 - l } else { l };
        l * self.strides[0] + p % self.n[1] * self.strides[1] + p / self.n[1] * self.strides[2]
    }

    /// The first cell of row `j` of layer `l` of a sweep; the others follow at `strides[1]`.
    fn row(&self, from_top: bool, l: usize, j: usize) -> usize {
        self.cell(from_top, l, j * self.n[1])
    }

    /// The least number of rows that is worth a thread.
    fn rows(&self) -> usize {
        1 + 512 / self.n[1]
    }

    /// How much higher than the layer `a` at `p` its higher neighbour is, `step` before or after, in moves of the front,
    /// and which one it is; `at` is the place among the `n` along that axis.
    fn rise(&self, a: &[f64], p: usize, axis: usize, at: usize) -> (f64, usize) {
        let step = if axis == 0 { 1 } else { self.n[1] };
        let mut best = (0.0, p);
        if at > 0 && a[p - step] - a[p] > best.0 {
            best = (a[p - step] - a[p], p - step);
        }
        if at + 1 < self.n[1 + axis] && a[p + step] - a[p] > best.0 {
            best = (a[p + step] - a[p], p + step);
        }
        (best.0 * self.moves[axis], best.1)
    }

    /// The layer `a` made wider by the draft, at place `i` of row `j`; the slopes in the two higher neighbours, and those
    /// neighbours.
    fn widened(&self, a: &[f64], i: usize, j: usize) -> (f64, [(f64, usize); 2]) {
        let p = j * self.n[1] + i;
        let rises = [self.rise(a, p, 0, i), self.rise(a, p, 1, j)];
        let root = (rises[0].0.powi(2) + rises[1].0.powi(2) + FLAT * FLAT).sqrt();
        let slopes = [0, 1].map(|k| (self.moves[k] * rises[k].0 / root, rises[k].1));
        (a[p] + root - FLAT, slopes)
    }

    /// One sweep over the field `y`.
    fn sweep(&self, y: &[f64], from_top: bool) -> Vec<f64> {
        let m = self.n[1] * self.n[2];
        let mut all = vec![0.0; m * self.n[0]];
        for l in 0..self.n[0] {
            let (done, rest) = all.split_at_mut(l * m);
            let above = l.checked_sub(1).map(|k| &done[k * m..]);
            let rows = rest[..m].par_chunks_exact_mut(self.n[1]).with_min_len(self.rows());
            rows.enumerate().for_each(|(j, row)| {
                let first = self.row(from_top, l, j);
                for (i, v) in row.iter_mut().enumerate() {
                    let own = y[first + i * self.strides[1]];
                    *v = above.map_or(own, |a| larger(own, self.widened(a, i, j).0).0);
                }
            });
        }
        all
    }

    /// The sweeps over the filtered field `y`.
    pub fn sweep_all(&self, y: &[f64]) -> Swept {
        let ways = self.ways();
        Swept(ways.into_par_iter().map(|w| self.sweep(y, w)).collect())
    }

    /// The field of the part: that of the one sweep, or the smaller one of the two; at most 1.
    pub fn field(&self, swept: &Swept) -> Vec<f64> {
        let mut out = vec![1.0; self.n.iter().product()];
        for (way, all) in self.ways().into_iter().zip(&swept.0) {
            self.each_row(way, |first, own| {
                for (i, &v) in all[own..own + self.n[1]].iter().enumerate() {
                    let o = &mut out[first + i * self.strides[1]];
                    *o = f64::min(*o, v);
                }
            });
        }
        out
    }

    /// Calls `f` for each row with its first cell and its first value in a sweep.
    fn each_row(&self, from_top: bool, mut f: impl FnMut(usize, usize)) {
        for l in 0..self.n[0] {
            for j in 0..self.n[2] {
                f(self.row(from_top, l, j), (l * self.n[2] + j) * self.n[1]);
            }
        }
    }

    /// The slopes in the filtered field `y` from those in the field of the part.
    pub fn transposed(&self, y: &[f64], swept: &Swept, of_field: &[f64]) -> Vec<f64> {
        let (ways, m) = (self.ways(), self.n[1] * self.n[2]);
        let backs: Vec<Vec<f64>> = ways
            .par_iter()
            .enumerate()
            .map(|(k, &way)| {
                // a cell belongs to the sweep that gave its value, half to each when both did, and to none above 1
                let own = &swept.0[k];
                let mut share = vec![0.0; own.len()];
                self.each_row(way, |first, at| {
                    let mirrored = (self.n[0] - 1 - at / m) * m + at % m;
                    for i in 0..self.n[1] {
                        let (v, slope) = (own[at + i], of_field[first + i * self.strides[1]]);
                        let other = swept.0.get(1 - k).map_or(f64::INFINITY, |o| o[mirrored + i]);
                        share[at + i] = if v > 1.0 || v > other {
                            0.0
                        } else if v == other {
                            0.5 * slope
                        } else {
                            slope
                        };
                    }
                });
                self.back(y, way, own, share)
            })
            .collect();
        let mut out = vec![0.0; y.len()];
        for (&way, back) in ways.iter().zip(&backs) {
            self.each_row(way, |first, own| {
                for (i, v) in back[own..own + self.n[1]].iter().enumerate() {
                    out[first + i * self.strides[1]] += v;
                }
            });
        }
        out
    }

    /// The transpose of one sweep whose values are `all`; takes the slopes in them and gives those in the filtered field, in
    /// the order of the sweep.
    fn back(&self, y: &[f64], from_top: bool, all: &[f64], mut slope: Vec<f64>) -> Vec<f64> {
        let (n, m) = (self.n[1], self.n[1] * self.n[2]);
        // what each cell of a layer hands to the widened layer above it, and the slopes of that
        let mut handed = vec![(0.0, [(0.0, 0usize); 2]); m];
        for l in (1..self.n[0]).rev() {
            let above = &all[(l - 1) * m..l * m];
            let (before, own) = slope.split_at_mut(l * m);
            let rows = own[..m].par_chunks_exact_mut(n).zip(handed.par_chunks_exact_mut(n));
            rows.with_min_len(self.rows())
                .enumerate()
                .for_each(|(j, (own, handed))| {
                    let first = self.row(from_top, l, j);
                    for (i, (s, h)) in own.iter_mut().zip(handed).enumerate() {
                        let (wide, slopes) = self.widened(above, i, j);
                        let (_, [mine, up]) = larger(y[first + i * self.strides[1]], wide);
                        *h = (*s * up, slopes);
                        *s *= mine;
                    }
                });
            let gives = |from: usize, to: usize, axis: usize| {
                let (up, slopes) = handed[from];
                if slopes[axis].1 == to {
                    up * slopes[axis].0
                } else {
                    0.0
                }
            };
            let rows = before[(l - 1) * m..].par_chunks_exact_mut(n);
            rows.with_min_len(self.rows()).enumerate().for_each(|(j, row)| {
                for (i, t) in row.iter_mut().enumerate() {
                    let p = j * n + i;
                    let (up, slopes) = handed[p];
                    let mut sum = up * (1.0 - slopes[0].0 - slopes[1].0);
                    for (axis, step, at) in [(0, 1, i), (1, n, j)] {
                        if at > 0 {
                            sum += gives(p - step, p, axis);
                        }
                        if at + 1 < self.n[1 + axis] {
                            sum += gives(p + step, p, axis);
                        }
                    }
                    *t += sum;
                }
            });
        }
        slope
    }

    /// The cells that are not of the part and that the mould cannot leave, and the area of the part's walls at the sides of the
    /// block along the pull, which have no draft (M7, M8).
    pub fn left(&self, grid: &Grid, part: &[f64]) -> Moulded {
        let m = self.n[1] * self.n[2];
        let full = |l: usize, p: usize| part[self.cell(false, l, p)] >= 0.5;
        let mut undercut = 0;
        for p in 0..m {
            let layers = || (0..self.n[0]).filter(|&l| full(l, p));
            let (Some(first), Some(last)) = (layers().next(), layers().next_back()) else {
                continue;
            };
            let (from, to) = match (self.mould.two_sided, self.mould.up) {
                (true, _) => (first, last),
                (false, true) => (0, last),
                (false, false) => (first, self.n[0] - 1),
            };
            undercut += (from..=to).filter(|&l| !full(l, p)).count();
        }
        let [b, c] = across(self.mould.axis);
        let deep = grid.cell[self.mould.axis];
        let mut area = 0.0;
        for p in 0..m {
            let (i, j) = (p % self.n[1], p / self.n[1]);
            let ends = |at: usize, n: usize| (usize::from(at == 0) + usize::from(at + 1 == n)) as f64;
            // a slab one cell thick has no walls there
            let of_b = if self.n[1] > 1 { ends(i, self.n[1]) } else { 0.0 };
            let of_c = if self.n[2] > 1 { ends(j, self.n[2]) } else { 0.0 };
            let wall = deep * (of_b * grid.cell[c] + of_c * grid.cell[b]);
            if wall > 0.0 {
                area += wall * (0..self.n[0]).filter(|&l| full(l, p)).count() as f64;
            }
        }
        Moulded {
            undercut_cells: undercut,
            area_without_draft: area,
        }
    }
}

/// The two axes across `axis`, in rising order.
fn across(axis: usize) -> [usize; 2] {
    match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    }
}

/// What the mould leaves open in a part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moulded {
    /// The empty cells that the mould cannot leave: they lie in empty places and need a pin, a slide or a drill.
    pub undercut_cells: usize,
    /// The area of the walls at the sides of the block along the pull, m^2.
    pub area_without_draft: f64,
}
