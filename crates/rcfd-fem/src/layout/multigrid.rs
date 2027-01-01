//! The stiffness of a grid of equal cells with a factor for each, without a matrix, and the multigrid cycle that `cg` takes
//! as its preconditioner (ADR 1745 D9 to D11).

use super::{failed, Grid};
use crate::error::Result;
use rayon::prelude::*;

/// The components of the eight nodes of a cell.
const SIZE: usize = 24;
/// The values of the matrix of a cell.
const FULL: usize = SIZE * SIZE;
/// A level with at most so many components is solved directly.
const DIRECT: usize = 1000;
/// The steps of the power iteration for the largest eigenvalue of the damped step.
const POWER_STEPS: usize = 6;
/// Sums go over pieces of this length, so that their bits do not depend on the threads.
const PIECE: usize = 4096;

/// The sum of the products, with bits that do not depend on the number of threads.
pub(super) fn dot(a: &[f64], b: &[f64]) -> f64 {
    let pieces: Vec<f64> = a
        .par_chunks(PIECE)
        .zip(b.par_chunks(PIECE))
        .map(|(a, b)| a.iter().zip(b).map(|(a, b)| a * b).sum())
        .collect();
    pieces.iter().sum()
}

/// The matrices of the cells of a level.
#[derive(Debug, Clone)]
enum Cells {
    /// One matrix for all, times a factor for each cell.
    Same { matrix: Vec<f64>, factor: Vec<f64> },
    /// A matrix for each cell.
    Each(Vec<f64>),
}

#[derive(Debug, Clone)]
struct Level {
    grid: Grid,
    cells: Cells,
    /// The components that are held or have no stiffness.
    out: Vec<bool>,
    /// The inverse of the 3 x 3 block of each node, times the damping.
    step: Vec<[f64; 9]>,
}

impl Level {
    fn cell_matrix(&self, c: usize) -> (&[f64], f64) {
        match &self.cells {
            Cells::Same { matrix, factor } => (matrix, factor[c]),
            Cells::Each(all) => (&all[FULL * c..FULL * (c + 1)], 1.0),
        }
    }

    /// `y = K x`; `x` is zero in the components that are out, and so is `y`.
    fn apply(&self, x: &[f64], y: &mut [f64]) {
        let g = &self.grid;
        let [nx, ny, nz] = g.n;
        let layer = 3 * (nx + 1) * (ny + 1);
        y.par_chunks_mut(PIECE).for_each(|y| y.fill(0.0));
        for first in 0..2 {
            let from = (first * layer).min(y.len());
            y[from..].par_chunks_mut(2 * layer).enumerate().for_each(|(p, y)| {
                let k = 2 * p + first;
                if k >= nz {
                    return;
                }
                let base = k * layer;
                for c in nx * ny * k..nx * ny * (k + 1) {
                    let (matrix, factor) = self.cell_matrix(c);
                    if factor == 0.0 {
                        continue;
                    }
                    let nodes = g.nodes_of(c);
                    let mut force = [0.0; SIZE];
                    for (a, &node) in nodes.iter().enumerate() {
                        for d in 0..3 {
                            let u = factor * x[3 * node + d];
                            let row = &matrix[SIZE * (3 * a + d)..SIZE * (3 * a + d + 1)];
                            force.iter_mut().zip(row).for_each(|(f, k)| *f += k * u);
                        }
                    }
                    for (a, &node) in nodes.iter().enumerate() {
                        for d in 0..3 {
                            y[3 * node + d - base] += force[3 * a + d];
                        }
                    }
                }
            });
        }
        y.par_iter_mut().zip(&self.out).for_each(|(y, &out)| {
            if out {
                *y = 0.0;
            }
        });
    }

    /// The 3 x 3 blocks of the nodes.
    fn blocks(&self) -> Vec<[f64; 9]> {
        let g = &self.grid;
        (0..g.nodes())
            .into_par_iter()
            .map(|node| {
                let mut block = [0.0; 9];
                for (c, a) in g.cells_of(node) {
                    let (matrix, factor) = self.cell_matrix(c);
                    for r in 0..3 {
                        for s in 0..3 {
                            block[3 * r + s] += factor * matrix[SIZE * (3 * a + r) + 3 * a + s];
                        }
                    }
                }
                block
            })
            .collect()
    }

    /// Marks the components without stiffness as out and sets the damped step.
    fn prepare(&mut self) {
        let blocks = self.blocks();
        let largest = blocks.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        for (node, b) in blocks.iter().enumerate() {
            for d in 0..3 {
                self.out[3 * node + d] |= b[4 * d] <= 1e-14 * largest;
            }
        }
        let out = &self.out;
        self.step = blocks
            .par_iter()
            .enumerate()
            .map(|(node, b)| inverse(b, [0, 1, 2].map(|d| out[3 * node + d])))
            .collect();
        let damping = 4.0 / (3.0 * 1.1 * self.largest_eigenvalue());
        self.step.par_iter_mut().flatten().for_each(|v| *v *= damping);
    }

    /// An estimate from below of the largest eigenvalue of the inverse blocks times the matrix.
    fn largest_eigenvalue(&self) -> f64 {
        let n = self.out.len();
        let mut v: Vec<f64> = (0..n)
            .map(|i| {
                if self.out[i] {
                    0.0
                } else {
                    ((i * 7919) % 101) as f64 - 50.0
                }
            })
            .collect();
        let mut w = vec![0.0; n];
        let mut value = 1.0;
        for _ in 0..POWER_STEPS {
            let size = dot(&v, &v).sqrt();
            if size == 0.0 {
                return 1.0;
            }
            v.par_iter_mut().for_each(|x| *x /= size);
            self.apply(&v, &mut w);
            self.steps(&w, &mut v, false);
            value = dot(&v, &v).sqrt();
        }
        value.max(1e-3)
    }

    /// `x = S r`, or `x += S r`, with the blocks `S` of the step.
    fn steps(&self, r: &[f64], x: &mut [f64], add: bool) {
        x.par_chunks_mut(3)
            .zip(r.par_chunks(3))
            .zip(&self.step)
            .for_each(|((x, r), s)| {
                for d in 0..3 {
                    let v = s[3 * d] * r[0] + s[3 * d + 1] * r[1] + s[3 * d + 2] * r[2];
                    x[d] = if add { x[d] + v } else { v };
                }
            });
    }

    /// `r = b - K x`.
    fn residual(&self, b: &[f64], x: &[f64], r: &mut [f64]) {
        self.apply(x, r);
        r.par_iter_mut().zip(b).for_each(|(r, b)| *r = b - *r);
    }
}

/// The inverse of a symmetric 3 x 3 block without the components that are out, whose rows and columns are zero.
fn inverse(b: &[f64; 9], out: [bool; 3]) -> [f64; 9] {
    let trace = b[0] + b[4] + b[8];
    let mut m = [0.0; 9];
    for r in 0..3 {
        for s in 0..3 {
            if !out[r] && !out[s] {
                m[3 * r + s] = b[3 * r + s];
            }
        }
        m[4 * r] = if out[r] { 1.0 } else { m[4 * r] + 1e-10 * trace };
    }
    let minor = |r: usize, s: usize| {
        let (r1, r2, s1, s2) = ((r + 1) % 3, (r + 2) % 3, (s + 1) % 3, (s + 2) % 3);
        m[3 * r1 + s1] * m[3 * r2 + s2] - m[3 * r1 + s2] * m[3 * r2 + s1]
    };
    let det = m[0] * minor(0, 0) + m[1] * minor(0, 1) + m[2] * minor(0, 2);
    let mut inv = [0.0; 9];
    for r in 0..3 {
        // the mean of both halves, so that the block is symmetric bit for bit
        for s in 0..3 {
            if !out[r] && !out[s] {
                inv[3 * r + s] = 0.5 * (minor(s, r) + minor(r, s)) / det;
            }
        }
    }
    inv
}

/// How the cells of a level are joined along each axis: 2, or 1 where there is only one.
fn joined(n: [usize; 3]) -> [usize; 3] {
    n.map(|n| if n > 1 { 2 } else { 1 })
}

/// The weights of the coarse nodes `index` and `index + 1` at the fine node `i` of one axis.
fn weights(i: usize, factor: usize) -> (usize, [f64; 2]) {
    if factor == 2 && i % 2 == 1 {
        (i / 2, [0.5, 0.5])
    } else {
        (i / factor, [1.0, 0.0])
    }
}

/// The weights of the eight coarse nodes at the eight fine nodes of the part `part` of a coarse cell.
fn part_weights(part: [usize; 3], factor: [usize; 3]) -> [[f64; 8]; 8] {
    let share = |axis: usize, fine: usize, coarse: usize| {
        let at = (part[axis] + fine) as f64 / factor[axis] as f64;
        if coarse == 1 {
            at
        } else {
            1.0 - at
        }
    };
    let mut w = [[0.0; 8]; 8];
    for (a, row) in w.iter_mut().enumerate() {
        for (b, v) in row.iter_mut().enumerate() {
            let (f, c) = (Grid::CORNERS[a], Grid::CORNERS[b]);
            *v = (0..3).map(|d| share(d, f[d], c[d])).product();
        }
    }
    w
}

/// Adds `P^T K P` to `sum`, with the weights `p` of the nodes.
fn add_projected(sum: &mut [f64], k: &[f64], p: &[[f64; 8]; 8]) {
    let mut kp = [0.0; FULL];
    for i in 0..SIZE {
        for a in 0..8 {
            for b in 0..8 {
                let w = p[a][b];
                if w != 0.0 {
                    for d in 0..3 {
                        kp[SIZE * i + 3 * b + d] += k[SIZE * i + 3 * a + d] * w;
                    }
                }
            }
        }
    }
    for a in 0..8 {
        for b in 0..8 {
            let w = p[a][b];
            if w != 0.0 {
                for d in 0..3 {
                    let row = &kp[SIZE * (3 * a + d)..SIZE * (3 * a + d + 1)];
                    let to = SIZE * (3 * b + d);
                    sum[to..to + SIZE].iter_mut().zip(row).for_each(|(s, v)| *s += w * v);
                }
            }
        }
    }
}

/// The level of the joined cells of `fine`.
fn coarser(fine: &Level) -> Level {
    let factor = joined(fine.grid.n);
    let n = [0, 1, 2].map(|a| fine.grid.n[a].div_ceil(factor[a]));
    let grid = Grid {
        n,
        cell: [0, 1, 2].map(|a| fine.grid.cell[a] * factor[a] as f64),
        origin: fine.grid.origin,
    };
    let parts: Vec<[usize; 3]> = (0..8)
        .map(|p| Grid::CORNERS[p])
        .filter(|p| (0..3).all(|a| p[a] < factor[a]))
        .collect();
    let weights: Vec<[[f64; 8]; 8]> = parts.iter().map(|&p| part_weights(p, factor)).collect();
    // the projected matrix of a part, for the cells that all have the same matrix and no component out
    let known: Vec<Vec<f64>> = match &fine.cells {
        Cells::Same { matrix, .. } => {
            let one = |w: &[[f64; 8]; 8]| {
                let mut sum = vec![0.0; FULL];
                add_projected(&mut sum, matrix, w);
                sum
            };
            weights.iter().map(one).collect()
        }
        Cells::Each(_) => Vec::new(),
    };
    let mut all = vec![0.0; FULL * grid.cells()];
    all.par_chunks_mut(FULL).enumerate().for_each(|(c, sum)| {
        let at = grid.at(c);
        for (i, part) in parts.iter().enumerate() {
            let child = [0, 1, 2].map(|a| factor[a] * at[a] + part[a]);
            if (0..3).any(|a| child[a] >= fine.grid.n[a]) {
                continue;
            }
            let child = fine.grid.cell_index(child);
            let (matrix, scale) = fine.cell_matrix(child);
            if scale == 0.0 {
                continue;
            }
            let nodes = fine.grid.nodes_of(child);
            let out = |i: usize| fine.out[3 * nodes[i / 3] + i % 3];
            let whole = !(0..SIZE).any(out);
            if whole && !known.is_empty() {
                sum.iter_mut().zip(&known[i]).for_each(|(s, v)| *s += scale * v);
                continue;
            }
            let mut masked = [0.0; FULL];
            for r in (0..SIZE).filter(|&r| !out(r)) {
                for s in (0..SIZE).filter(|&s| !out(s)) {
                    masked[SIZE * r + s] = scale * matrix[SIZE * r + s];
                }
            }
            add_projected(sum, &masked, &weights[i]);
        }
    });
    let mut level = Level {
        out: vec![false; 3 * grid.nodes()],
        step: Vec::new(),
        cells: Cells::Each(all),
        grid,
    };
    level.prepare();
    level
}

/// The factor of Cholesky of the matrix of the last level, by rows.
#[derive(Debug, Clone)]
struct Direct {
    n: usize,
    lower: Vec<f64>,
}

impl Direct {
    fn new(level: &Level) -> Result<Direct> {
        let n = level.out.len();
        let mut a = vec![0.0; n * n];
        for c in 0..level.grid.cells() {
            let (matrix, factor) = level.cell_matrix(c);
            let nodes = level.grid.nodes_of(c);
            for i in 0..SIZE {
                for j in 0..SIZE {
                    let (r, s) = (3 * nodes[i / 3] + i % 3, 3 * nodes[j / 3] + j % 3);
                    if !level.out[r] && !level.out[s] {
                        a[r * n + s] += factor * matrix[SIZE * i + j];
                    }
                }
            }
        }
        for i in 0..n {
            // coarse nodes that few fine nodes hang on can make the matrix singular: the small share keeps it definite
            a[i * n + i] = if level.out[i] { 1.0 } else { a[i * n + i] * (1.0 + 1e-9) };
        }
        for i in 0..n {
            for j in 0..=i {
                let (above, row) = a.split_at_mut(i * n);
                let sum: f64 = if i == j {
                    row[..j].iter().map(|v| v * v).sum()
                } else {
                    row[..j].iter().zip(&above[j * n..j * n + j]).map(|(p, q)| p * q).sum()
                };
                let left = row[j] - sum;
                if i == j {
                    if left <= 0.0 {
                        return Err(failed(
                            "the block is not held: the matrix of the coarsest cells is singular",
                        ));
                    }
                    row[j] = left.sqrt();
                } else {
                    row[j] = left / above[j * n + j];
                }
            }
        }
        Ok(Direct { n, lower: a })
    }

    fn solve(&self, b: &[f64], x: &mut [f64]) {
        let (n, l) = (self.n, &self.lower);
        x.copy_from_slice(b);
        for i in 0..n {
            let sum: f64 = l[i * n..i * n + i].iter().zip(&*x).map(|(l, x)| l * x).sum();
            x[i] = (x[i] - sum) / l[i * n + i];
        }
        for i in (0..n).rev() {
            x[i] /= l[i * n + i];
            let v = x[i];
            x[..i]
                .iter_mut()
                .zip(&l[i * n..i * n + i])
                .for_each(|(x, l)| *x -= l * v);
        }
    }
}

/// The stiffness of the grid and its coarser levels.
#[derive(Debug, Clone)]
pub struct Multigrid {
    levels: Vec<Level>,
    last: Direct,
    /// The damped steps before and after each coarser level.
    steps: usize,
}

/// What a solve took.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solved {
    /// The iterations of `cg`.
    pub iterations: usize,
    /// The residual over the load.
    pub residual: f64,
}

impl Multigrid {
    /// The stiffness of `grid` whose cell `c` has `factor[c]` times the 24 x 24 matrix `matrix`, with the components `held`
    /// (three for each node) at zero, and `steps` damped steps on each side of a coarser level.
    pub fn new(grid: &Grid, matrix: &[f64], factor: Vec<f64>, held: &[bool], steps: usize) -> Result<Multigrid> {
        let mut first = Level {
            grid: *grid,
            cells: Cells::Same {
                matrix: matrix.to_vec(),
                factor,
            },
            out: held.to_vec(),
            step: Vec::new(),
        };
        first.prepare();
        let mut levels = vec![first];
        while let Some(l) = levels.last() {
            if l.out.len() <= DIRECT || l.grid.cells() == 1 {
                break;
            }
            let next = coarser(l);
            levels.push(next);
        }
        let last = Direct::new(&levels[levels.len() - 1])?;
        Ok(Multigrid { levels, last, steps })
    }

    /// The number of levels.
    pub fn levels(&self) -> usize {
        self.levels.len()
    }

    /// The bytes that the levels and the vectors of a solve hold.
    pub fn bytes(&self) -> usize {
        let of = |l: &Level| {
            let cells = match &l.cells {
                Cells::Same { matrix, factor } => matrix.len() + factor.len(),
                Cells::Each(all) => all.len(),
            };
            // the step has 9 values for each node, three vectors of the cycle have 9 more
            8 * (cells + 6 * l.out.len()) + l.out.len()
        };
        let solve = 8 * 4 * self.levels[0].out.len();
        self.levels.iter().map(of).sum::<usize>() + solve + 8 * self.last.lower.len()
    }

    /// `K x`; `x` must be zero in the held components.
    pub fn apply(&self, x: &[f64]) -> Vec<f64> {
        let mut y = vec![0.0; x.len()];
        self.levels[0].apply(x, &mut y);
        y
    }

    /// The components that are held or have no stiffness.
    pub fn out(&self) -> &[bool] {
        &self.levels[0].out
    }

    /// One cycle for the load `b` from zero.
    pub fn cycle(&self, b: &[f64]) -> Vec<f64> {
        let mut x = vec![0.0; b.len()];
        self.cycle_at(0, b, &mut x);
        x
    }

    fn cycle_at(&self, at: usize, b: &[f64], x: &mut [f64]) {
        let level = &self.levels[at];
        if at + 1 == self.levels.len() {
            self.last.solve(b, x);
            x.iter_mut().zip(&level.out).for_each(|(x, &out)| {
                if out {
                    *x = 0.0;
                }
            });
            return;
        }
        let mut r = vec![0.0; b.len()];
        level.steps(b, x, false);
        for _ in 1..self.steps {
            level.residual(b, x, &mut r);
            level.steps(&r, x, true);
        }
        level.residual(b, x, &mut r);
        let coarse = &self.levels[at + 1];
        let mut coarse_b = vec![0.0; coarse.out.len()];
        restrict(level, coarse, &r, &mut coarse_b);
        let mut coarse_x = vec![0.0; coarse.out.len()];
        self.cycle_at(at + 1, &coarse_b, &mut coarse_x);
        prolong(level, coarse, &coarse_x, x);
        for _ in 0..self.steps {
            level.residual(b, x, &mut r);
            level.steps(&r, x, true);
        }
    }

    /// Solves `K x = b` by `cg` from the `x` given until the residual is at most `tolerance` of `b`.
    pub fn solve(&self, b: &[f64], x: &mut [f64], tolerance: f64) -> Result<Solved> {
        const MOST: usize = 1000;
        let level = &self.levels[0];
        x.iter_mut().zip(&level.out).for_each(|(x, &out)| {
            if out {
                *x = 0.0;
            }
        });
        let load: Vec<f64> = b
            .iter()
            .zip(&level.out)
            .map(|(&b, &out)| if out { 0.0 } else { b })
            .collect();
        let size = dot(&load, &load).sqrt();
        if size == 0.0 {
            x.fill(0.0);
            return Ok(Solved {
                iterations: 0,
                residual: 0.0,
            });
        }
        let mut r = vec![0.0; b.len()];
        level.residual(&load, x, &mut r);
        let mut q = vec![0.0; b.len()];
        let mut p = vec![0.0; b.len()];
        let mut before = 0.0;
        for iterations in 0..=MOST {
            let residual = dot(&r, &r).sqrt() / size;
            if residual <= tolerance {
                return Ok(Solved { iterations, residual });
            }
            if !residual.is_finite() {
                break;
            }
            let z = self.cycle(&r);
            let now = dot(&r, &z);
            let share = if iterations == 0 { 0.0 } else { now / before };
            before = now;
            p.par_iter_mut().zip(&z).for_each(|(p, z)| *p = z + share * *p);
            level.apply(&p, &mut q);
            let length = now / dot(&p, &q);
            x.par_iter_mut().zip(&p).for_each(|(x, p)| *x += length * p);
            r.par_iter_mut().zip(&q).for_each(|(r, q)| *r -= length * q);
        }
        Err(failed(format!(
            "the solve did not come to a relative residual of {tolerance:e} in {MOST} iterations: is the block held?"
        )))
    }
}

/// `b = P^T r`.
fn restrict(fine: &Level, coarse: &Level, r: &[f64], b: &mut [f64]) {
    let factor = joined(fine.grid.n);
    let nodes = |g: &Grid| [g.n[0] + 1, g.n[1] + 1, g.n[2] + 1];
    let (f, c) = (nodes(&fine.grid), nodes(&coarse.grid));
    // the fine nodes around the coarse node i of an axis and their weights
    let around = |i: usize, axis: usize| -> Vec<(usize, f64)> {
        let first = (factor[axis] * i).saturating_sub(1);
        (first..=(factor[axis] * i + 1).min(f[axis] - 1))
            .filter_map(|at| {
                let (low, w) = weights(at, factor[axis]);
                let w = [(low, w[0]), (low + 1, w[1])].iter().find(|(n, _)| *n == i)?.1;
                (w > 0.0).then_some((at, w))
            })
            .collect()
    };
    let along: Vec<Vec<(usize, f64)>> = (0..c[0]).map(|i| around(i, 0)).collect();
    b.par_chunks_mut(3 * c[0]).enumerate().for_each(|(line, b)| {
        let (ys, zs) = (around(line % c[1], 1), around(line / c[1], 2));
        for &(k, wk) in &zs {
            for &(j, wj) in &ys {
                let base = f[0] * (j + f[1] * k);
                for (i, xs) in along.iter().enumerate() {
                    for &(at, wi) in xs {
                        for d in 0..3 {
                            b[3 * i + d] += wk * wj * wi * r[3 * (base + at) + d];
                        }
                    }
                }
            }
        }
    });
    b.par_iter_mut().zip(&coarse.out).for_each(|(b, &out)| {
        if out {
            *b = 0.0;
        }
    });
}

/// `x += P c`.
fn prolong(fine: &Level, coarse: &Level, c: &[f64], x: &mut [f64]) {
    let factor = joined(fine.grid.n);
    let f = [fine.grid.n[0] + 1, fine.grid.n[1] + 1];
    let n = [coarse.grid.n[0] + 1, coarse.grid.n[1] + 1];
    x.par_chunks_mut(3 * f[0]).enumerate().for_each(|(line, x)| {
        let (j0, wj) = weights(line % f[1], factor[1]);
        let (k0, wk) = weights(line / f[1], factor[2]);
        for i in 0..f[0] {
            let (i0, wi) = weights(i, factor[0]);
            for corner in Grid::CORNERS {
                let w = wi[corner[0]] * wj[corner[1]] * wk[corner[2]];
                if w > 0.0 {
                    let from = i0 + corner[0] + n[0] * (j0 + corner[1] + n[1] * (k0 + corner[2]));
                    let base = 3 * f[0] * line + 3 * i;
                    for d in 0..3 {
                        if !fine.out[base + d] {
                            x[3 * i + d] += w * c[3 * from + d];
                        }
                    }
                }
            }
        }
    });
}
