//! The filter of the numbers of the cells and its projection (ADR 1745 D3, D5, D6).

use super::Grid;
use rayon::prelude::*;

/// `C(s)`: the share of the weight of the cone `max(0, R - r)` between two parallel planes, one through its middle and one
/// `s R` away (ADR 1745 D5).
fn cone_share(s: f64) -> f64 {
    let a = s.abs().min(1.0);
    (a - a.powi(3) + a.powi(4) / 2.0).copysign(s)
}

/// The root of the rising function `f` in `[0, 2]`.
fn root(f: impl Fn(f64) -> f64) -> f64 {
    let (mut low, mut high) = (0.0, 2.0);
    for _ in 0..60 {
        let middle = 0.5 * (low + high);
        if f(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

/// The radius of the filter whose thinnest plate that keeps its middle at the threshold `skin` is `wall` thick at the
/// threshold 0.5 (ADR 1745 D5).
pub fn radius_of_wall(wall: f64, skin: f64) -> f64 {
    let half = root(|t| 2.0 * cone_share(t) - skin);
    let surface = root(|d| 0.5 - (cone_share(d + half) - cone_share(d - half)));
    wall / (2.0 * surface)
}

/// The projection `H(y, threshold, sharpness)`.
pub fn project(y: f64, threshold: f64, sharpness: f64) -> f64 {
    let low = (sharpness * threshold).tanh();
    (low + (sharpness * (y - threshold)).tanh()) / (low + (sharpness * (1.0 - threshold)).tanh())
}

/// The slope of [`project`] in `y`.
pub fn project_slope(y: f64, threshold: f64, sharpness: f64) -> f64 {
    let t = (sharpness * (y - threshold)).tanh();
    sharpness * (1.0 - t * t) / ((sharpness * threshold).tanh() + (sharpness * (1.0 - threshold)).tanh())
}

/// A row of the cone: the weights of the cells from `-reach` to `reach` along x at an offset of `dy`, `dz` cells.
#[derive(Debug, Clone)]
struct Row {
    dy: isize,
    dz: isize,
    weights: Vec<f64>,
}

/// The filter: a mean over the cells within a radius, weighted by a cone.
#[derive(Debug, Clone)]
pub struct Filter {
    n: [usize; 3],
    rows: Vec<Row>,
    /// One over the sum of the weights of each cell.
    scale: Vec<f64>,
}

impl Filter {
    /// The filter of `radius` on `grid`. In the mean of a cell what is outside the grid counts as empty, except beyond a side
    /// for which `goes_on(cell, side)` is true (`side`: xmin, xmax, ymin, ymax, zmin, zmax), where it is left out of the sum.
    pub fn new(grid: &Grid, radius: f64, goes_on: impl Fn(usize, usize) -> bool + Sync) -> Filter {
        Filter::with_holds(grid, radius, goes_on, &[], |_| false)
    }

    /// [`Filter::new`]; for the cells that are true in `holds` (empty: none) the sum leaves out all that is outside the grid
    /// and every cell that is `empty`.
    pub fn with_holds(
        grid: &Grid,
        radius: f64,
        goes_on: impl Fn(usize, usize) -> bool + Sync,
        holds: &[bool],
        empty: impl Fn(usize) -> bool + Sync,
    ) -> Filter {
        let n = grid.n;
        let reach = [0, 1, 2].map(|a| (radius / grid.cell[a]).ceil() as isize);
        let mut rows = Vec::new();
        for dz in -reach[2]..=reach[2] {
            for dy in -reach[1]..=reach[1] {
                let weight = |dx: isize| {
                    let d = [dx, dy, dz];
                    let squared: f64 = (0..3).map(|a| (d[a] as f64 * grid.cell[a]).powi(2)).sum();
                    (1.0 - squared.sqrt() / radius).max(0.0)
                };
                let last = (0..=reach[0]).rev().find(|&dx| weight(dx) > 0.0);
                if let Some(last) = last {
                    let weights = (-last..=last).map(weight).collect();
                    rows.push(Row { dy, dz, weights });
                }
            }
        }
        let whole: f64 = rows.iter().flat_map(|r| &r.weights).sum();
        let scale = (0..grid.cells())
            .into_par_iter()
            .map(|c| {
                let at = grid.at(c).map(|v| v as isize);
                let hold = holds.get(c) == Some(&true);
                if !hold && (0..3).all(|a| at[a] >= reach[a] && at[a] + reach[a] < n[a] as isize) {
                    return 1.0 / whole;
                }
                let mut sum = 0.0;
                for row in &rows {
                    let first = -(row.weights.len() as isize / 2);
                    for (i, w) in row.weights.iter().enumerate() {
                        let to = [at[0] + first + i as isize, at[1] + row.dy, at[2] + row.dz];
                        let within = counts(n, to, |side| hold || goes_on(c, side));
                        let nothing = || (0..3).all(|a| to[a] >= 0) && empty(grid.cell_index(to.map(|v| v as usize)));
                        if within && !(hold && nothing()) {
                            sum += w;
                        }
                    }
                }
                1.0 / sum
            })
            .collect();
        Filter { n, rows, scale }
    }

    /// The bytes the filter holds.
    pub fn bytes(&self) -> usize {
        8 * (self.scale.len() + self.rows.iter().map(|r| r.weights.len()).sum::<usize>())
    }

    /// The filtered field of `x`.
    pub fn apply(&self, x: &[f64]) -> Vec<f64> {
        let mut y = self.weighted_sums(x);
        y.par_iter_mut().zip(&self.scale).for_each(|(y, s)| *y *= s);
        y
    }

    /// The transpose of [`Filter::apply`].
    pub fn apply_transposed(&self, a: &[f64]) -> Vec<f64> {
        let scaled: Vec<f64> = a.par_iter().zip(&self.scale).map(|(a, s)| a * s).collect();
        self.weighted_sums(&scaled)
    }

    /// The sum of the weights times the values around each cell; symmetric.
    fn weighted_sums(&self, x: &[f64]) -> Vec<f64> {
        let [nx, ny, nz] = self.n;
        let mut out = vec![0.0; x.len()];
        out.par_chunks_mut(nx).enumerate().for_each(|(line, out)| {
            let (j, k) = ((line % ny) as isize, (line / ny) as isize);
            for row in &self.rows {
                let (j, k) = (j + row.dy, k + row.dz);
                if j < 0 || k < 0 || j >= ny as isize || k >= nz as isize {
                    continue;
                }
                let from = nx * (j as usize + ny * k as usize);
                let source = &x[from..from + nx];
                let middle = row.weights.len() / 2;
                for (i, w) in row.weights.iter().enumerate() {
                    // out[c] += w x[c + i - middle]
                    let (to, at) = if i >= middle { (0, i - middle) } else { (middle - i, 0) };
                    if to < nx && at < nx {
                        out[to..].iter_mut().zip(&source[at..]).for_each(|(o, s)| *o += w * s);
                    }
                }
            }
        });
        out
    }
}

/// Whether the cell at `to`, inside the grid or not, counts in the sum of the weights.
fn counts(n: [usize; 3], to: [isize; 3], goes_on: impl Fn(usize) -> bool) -> bool {
    let mut outside = false;
    for a in 0..3 {
        let high = to[a] >= n[a] as isize;
        if to[a] < 0 || high {
            outside = true;
            if !goes_on(2 * a + usize::from(high)) {
                return true;
            }
        }
    }
    !outside
}
