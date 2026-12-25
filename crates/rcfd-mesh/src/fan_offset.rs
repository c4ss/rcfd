//! Axial-fan passage whose periodic seams match with an offset along the seam (F-1300, ADR 1368;
//! `mesh.fan.c_grid_construction = "offset_seam"`).
//!
//! In a passage whose suction and pressure lines meet the seam at the same chord station a walk from blade to blade must turn by
//! about the stagger, so no such mesh of a strongly staggered fan has a small non-orthogonality (ADR 1367). Here suction
//! node `u_s + x` meets pressure node `u_p + x`: the walk also moves along the blade, and [`walk_angle`] is what is left.
//! Every seam node still has one partner, its exact rotation image, so the solver sees an ordinary rotational pair.
//!
//! Blocks of a layer (unrolled plane `(z, s)`, `s = r theta`), indices as in [`OffsetSeamMesh`]:
//!
//! * **C** `(i, j)`: round the blade, `i` from the end of the wake strip on the suction side over the leading edge
//!   (`i = h`) to its end on the pressure side (`i = 2 h`), `j` from the wall outwards. The strip ends in a cap inside the domain.
//! * **F** `(a, b)`: from the inlet to the nose, between suction node `u_s` and pressure node `u_p`.
//! * **G** `(a, e)`: from the tail of the pressure side (the `u_s - u_p` nodes without a partner) and the cap to the outlet.
//! * **core**: the blade's footprint in the tip gap, with one polyhedral cell at the trailing edge.
//!
//! The nodes of a few master layers minimise a cell shape energy; the others are interpolated in the radius, and the wall
//! stacks `h1 g^q` are then set exactly. Not validated for fan performance prediction.
//!
//! [`build_refinable_offset_seam_mesh`] (F-1347, ADR 1422; `"offset_seam_refinable"`) is the same topology with four changes,
//! after which the largest angle no longer grows as the mesh is refined.
//! [`build_settled_offset_seam_mesh`] (F-1375, ADR 1466; `"offset_seam_settled"`) is that one with Newton's method at the end of
//! every master layer, after which the mesh no longer hangs on the last digits of its inputs.
//! A layer that it cannot unfold starts again from one with fewer free rows (F-1430, ADR 1549); so it builds fine meshes with
//! many cells across the passage that the other two refuse.

use crate::fan::{AxialFan, FanError, Side, Station};
use crate::fan_cgrid::{capped_cells, graded_two_sided, CGridSpec};
use crate::fan_mesh::{first_cell_height_from_yplus, FirstCell};
use crate::mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_core::vec3::Vec3;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

type P2 = [f64; 2];
/// `(block, first index, second index, corners)`; a corner is a node and the pitches it lies away.
type Quad = (u8, usize, usize, [(usize, f64); 4]);

/// The largest angle [deg] by which the offset may overshoot a square crossing (ADR 1368 D3).
const OVERSHOOT_DEG: f64 = 20.0;
/// The largest angle [deg] of [`walk_angle`] that is built.
const WALK_LIMIT_DEG: f64 = 70.0;
/// Master radii between two blade stations.
const MASTERS: usize = 5;
/// Growth of the wake cells behind the trailing edge.
const WAKE_GROWTH: f64 = 1.3;
/// Exponent of the weight `max(1, rows / distance)` near the seam's upstream end (ADR 1422 D2).
const CORNER_WEIGHT: f64 = 0.5;
/// Steps of Newton's method in one layer; from an open layer it takes about ten (ADR 1466 D1).
const NEWTON_STEPS: usize = 200;
/// A Newton step [pitches] from which rounding may have been reached.
const NEWTON_NEAR: f64 = 1e-8;

/// The angle [deg] against the normal of the channel at which a walk from blade to blade must go, when the lines leave and
/// arrive `offset` apart along the chord (ADR 1368): `atan(|P sin g - D| / (P cos g))`. Without an offset it is the stagger.
pub fn walk_angle(pitch: f64, stagger: f64, offset: f64) -> f64 {
    ((pitch * stagger.sin() - offset).abs() / (pitch * stagger.cos()))
        .atan()
        .to_degrees()
}

/// The mesh with its bookkeeping.
#[derive(Debug, Clone)]
pub struct OffsetSeamMesh {
    /// The mesh; patches `inlet`, `outlet`, `seam_lo`, `seam_hi`, `hub`, `shroud`, `blade`, cell zone `rotor`.
    pub mesh: Mesh,
    /// All nodes, those inside the blade included: node `n` of layer `k` is `grid[k * stride + n]`.
    pub grid: Vec<Vec3>,
    /// Nodes of one layer.
    pub stride: usize,
    /// Radii of the layers.
    pub radii: Vec<f64>,
    /// Suction and pressure node (counted from the leading edge) of the seam's upstream end; the offset is their difference.
    pub seam_nodes_from_nose: (usize, usize),
    /// Smallest and largest lean [deg] of a walk from blade to blade by [`walk_angle`], negative where the offset is too long:
    /// the smallest at the seam's upstream end, the largest over the whole seam, both over the span (ADR 1368 D3).
    pub lean: (f64, f64),
    /// Half the lines of the C block; the leading edge is line `h`.
    pub h: usize,
    /// Cells of the wake strip.
    pub n_wake: usize,
    /// First cell height on blade, hub and shroud side of the span.
    pub h1: f64,
    /// `(block, first index, second index, layer)` of every cell; block 0 C, 1 F, 2 G, 3 core.
    pub cell_tags: Vec<(u8, usize, usize, usize)>,
    /// Pairs of 2-D nodes on `seam_lo` and `seam_hi`.
    pub seam_pairs: Vec<(usize, usize)>,
    c: Vec<Vec<usize>>,
}

impl OffsetSeamMesh {
    /// The offset in nodes.
    pub fn offset(&self) -> usize {
        self.seam_nodes_from_nose.0 - self.seam_nodes_from_nose.1
    }

    /// Position of node `(i, j)` of the C block in layer `k`.
    pub fn c_point(&self, i: usize, j: usize, k: usize) -> Vec3 {
        self.grid[k * self.stride + self.c[i][j]]
    }
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// `a + w b`.
fn axpy(a: P2, w: f64, b: P2) -> P2 {
    [a[0] + w * b[0], a[1] + w * b[1]]
}

fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn len(a: P2) -> f64 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}

fn fade(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The counts of the mesh, with the offset fixed.
#[derive(Debug, Clone, Copy)]
struct Counts {
    nw: usize,
    nc: usize,
    ns: usize,
    nb: usize,
    us: usize,
    up: usize,
    nu: usize,
    no: usize,
    n_core: usize,
}

impl Counts {
    fn h(&self) -> usize {
        self.nw + self.nc
    }
    fn ni(&self) -> usize {
        2 * self.h()
    }
    fn m(&self) -> usize {
        self.us - self.up
    }
    fn nfe(&self) -> usize {
        self.us + self.up
    }
    /// Cells of the G block across the pitch when the C block has `rows` rows.
    fn ng(&self, rows: usize) -> usize {
        self.m() + 2 * rows
    }
    /// Free rows beyond the wall stack.
    fn nf(&self) -> usize {
        self.ns - self.nb
    }
    /// Cells of a layer outside the blade, and inside its footprint.
    fn layer_cells(&self) -> (usize, usize) {
        let outside = self.ni() * self.ns + self.nu * self.nfe() + self.no * self.ng(self.ns);
        (outside, (self.nc - 1) * self.n_core + 1)
    }
}

/// Block node tables: `(node, pitches to add to s)`.
struct Blocks {
    c: Vec<Vec<(usize, f64)>>,
    f: Vec<Vec<(usize, f64)>>,
    g: Vec<Vec<(usize, f64)>>,
    n: usize,
}

impl Blocks {
    /// `rows` rows in the C block. With `glued` a seam node and its partner are one node, one pitch apart; else two.
    fn new(t: &Counts, rows: usize, glued: bool) -> Blocks {
        let (h, ni, m, nfe, ng) = (t.h(), t.ni(), t.m(), t.nfe(), t.ng(rows));
        let mut ids: HashMap<(u8, usize, usize), usize> = HashMap::new();
        let mut new = |k: (u8, usize, usize)| -> usize {
            let n = ids.len();
            *ids.entry(k).or_insert(n)
        };
        let mut c = vec![vec![(0, 0.0); rows + 1]; ni + 1];
        for (i, line) in c.iter_mut().enumerate() {
            for (j, node) in line.iter_mut().enumerate() {
                let i = if j == 0 && i >= ni - t.nw { ni - i } else { i };
                *node = if glued && j == rows && i >= ni - m - (h - t.us) && i <= ni - m {
                    (new((0, ni - m - i, rows)), 1.0)
                } else {
                    (new((0, i, j)), 0.0)
                };
            }
        }
        let mut f = vec![vec![(0, 0.0); nfe + 1]; t.nu + 1];
        for (a, row) in f.iter_mut().enumerate() {
            for (b, node) in row.iter_mut().enumerate() {
                *node = if a == t.nu {
                    c[h - t.us + b][rows]
                } else if glued && b == nfe {
                    (new((1, a, 0)), 1.0)
                } else {
                    (new((1, a, b)), 0.0)
                };
            }
        }
        let mut g = vec![vec![(0, 0.0); ng + 1]; t.no + 1];
        for (a, row) in g.iter_mut().enumerate() {
            for (e, node) in row.iter_mut().enumerate() {
                *node = if a > 0 {
                    if glued && e == 0 {
                        (new((2, a, ng)), 1.0)
                    } else {
                        (new((2, a, e)), 0.0)
                    }
                } else if e <= m {
                    c[ni - m + e][rows]
                } else if e <= m + rows {
                    c[ni][rows - (e - m)]
                } else {
                    c[0][e - m - rows]
                };
            }
        }
        let n = ids.len();
        Blocks { c, f, g, n }
    }

    /// The quadrilaterals `(block, first, second, corners)`, counter-clockwise in `(z, s)`.
    fn quads(&self) -> Vec<Quad> {
        let mut q = Vec::new();
        for (tag, t) in [(0, &self.c), (1, &self.f)] {
            for a in 0..t.len() - 1 {
                for b in 0..t[a].len() - 1 {
                    q.push((tag, a, b, [t[a][b], t[a + 1][b], t[a + 1][b + 1], t[a][b + 1]]));
                }
            }
        }
        let t = &self.g;
        for a in 0..t.len() - 1 {
            for e in 0..t[a].len() - 1 {
                q.push((2, a, e, [t[a][e], t[a][e + 1], t[a + 1][e + 1], t[a + 1][e]]));
            }
        }
        q
    }
}

/// One cell of the shape energy: its corners, the wanted ratio of its first side to its second, its weight, and whether it
/// counts.
struct Shape {
    at: [(usize, f64); 4],
    ratio: f64,
    weight: f64,
    counts: bool,
}

fn corners(q: &Shape, x: &[P2], pitch: f64) -> [P2; 4] {
    q.at.map(|(n, o)| [x[n][0], x[n][1] + o * pitch])
}

/// `sum weight mu^3` over the corners, `mu = (|a|^2 / r + |b|^2 r) / (2 D)` with `D = (d + sqrt(d^2 + eps^2)) / 2` for the
/// corner's determinant `d`; its gradient goes to `grad`.
fn energy(cells: &[Shape], x: &[P2], pitch: f64, eps: f64, grad: &mut [P2]) -> f64 {
    grad.fill([0.0; 2]);
    let mut e = 0.0;
    for q in cells.iter().filter(|q| q.counts) {
        let p = corners(q, x, pitch);
        for k in 0..4 {
            let (k1, k3) = ((k + 1) % 4, (k + 3) % 4);
            let (a, b) = (sub(p[k1], p[k]), sub(p[k3], p[k]));
            let r = if k % 2 == 0 { q.ratio } else { 1.0 / q.ratio };
            let d = cross(a, b);
            let root = (d * d + eps * eps).sqrt();
            let (det, ddet) = (0.5 * (d + root), 0.5 * (1.0 + d / root));
            let top = 0.5 * ((a[0] * a[0] + a[1] * a[1]) / r + (b[0] * b[0] + b[1] * b[1]) * r);
            let mu = top / det;
            e += q.weight * (mu * mu * mu);
            let w = q.weight * (3.0 * mu * mu);
            let s = -w * top / (det * det) * ddet;
            let ga = [w / det / r * a[0] + s * b[1], w / det / r * a[1] - s * b[0]];
            let gb = [w / det * r * b[0] - s * a[1], w / det * r * b[1] + s * a[0]];
            for c in 0..2 {
                grad[q.at[k1].0][c] += ga[c];
                grad[q.at[k3].0][c] += gb[c];
                grad[q.at[k].0][c] -= ga[c] + gb[c];
            }
        }
    }
    e
}

fn dot(a: &[P2], b: &[P2]) -> f64 {
    a.iter().zip(b).map(|(p, q)| p[0] * q[0] + p[1] * q[1]).sum()
}

/// How [`minimise`] ended.
#[derive(Debug, Clone, Copy, PartialEq)]
enum End {
    /// All its steps taken.
    Steps,
    /// A step below the tolerance.
    Rest,
    /// No lower energy along the line of a step.
    Stuck,
}

/// Limited-memory BFGS (two-loop recursion, 20 pairs, backtracking); only the free coordinates move. Returns its steps and end.
fn minimise(
    cells: &[Shape],
    x: &mut Vec<P2>,
    free: &[[bool; 2]],
    pitch: f64,
    eps: f64,
    iterations: usize,
    tol: f64,
) -> (usize, End) {
    let hold = |g: &mut [P2]| {
        for (g, f) in g.iter_mut().zip(free) {
            for c in 0..2 {
                if !f[c] {
                    g[c] = 0.0;
                }
            }
        }
    };
    let mut g = vec![[0.0; 2]; x.len()];
    let mut e = energy(cells, x, pitch, eps, &mut g);
    hold(&mut g);
    // (step, change of the gradient, 1 / their product)
    let mut memory: std::collections::VecDeque<(Vec<P2>, Vec<P2>, f64)> = Default::default();
    for step in 0..iterations {
        let mut d = g.clone();
        let mut alpha = vec![0.0; memory.len()];
        for (al, (s, y, rho)) in alpha.iter_mut().zip(&memory).rev() {
            *al = rho * dot(s, &d);
            d.iter_mut().zip(y).for_each(|(d, y)| *d = axpy(*d, -*al, *y));
        }
        if let Some((_, y, rho)) = memory.back() {
            let gamma = 1.0 / (rho * dot(y, y));
            d.iter_mut().for_each(|d| *d = [d[0] * gamma, d[1] * gamma]);
        }
        for (al, (s, y, rho)) in alpha.iter().zip(&memory) {
            let beta = rho * dot(y, &d);
            d.iter_mut().zip(s).for_each(|(d, s)| *d = axpy(*d, al - beta, *s));
        }
        d.iter_mut().for_each(|d| *d = [-d[0], -d[1]]);
        let mut slope = dot(&d, &g);
        if slope >= 0.0 {
            memory.clear();
            d = g.iter().map(|g| [-g[0], -g[1]]).collect();
            slope = dot(&d, &g);
        }
        let largest = d.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
        if largest == 0.0 {
            return (step, End::Rest);
        }
        let mut t = (pitch / largest).min(1.0);
        let mut gn = vec![[0.0; 2]; x.len()];
        let mut found = None;
        for _ in 0..40 {
            let xn: Vec<P2> = x.iter().zip(&d).map(|(x, d)| axpy(*x, t, *d)).collect();
            let en = energy(cells, &xn, pitch, eps, &mut gn);
            if en.is_finite() && en <= e + 1e-4 * t * slope {
                found = Some((xn, en));
                break;
            }
            t *= 0.5;
        }
        let Some((xn, en)) = found else {
            return (step, End::Stuck);
        };
        hold(&mut gn);
        let s: Vec<P2> = xn.iter().zip(x.iter()).map(|(a, b)| sub(*a, *b)).collect();
        let y: Vec<P2> = gn.iter().zip(&g).map(|(a, b)| sub(*a, *b)).collect();
        let sy = dot(&s, &y);
        if sy > 1e-14 * (dot(&s, &s) * dot(&y, &y)).sqrt() {
            memory.push_back((s, y, 1.0 / sy));
            if memory.len() > 20 {
                memory.pop_front();
            }
        }
        let moved = d.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs())) * t;
        (*x, e, g) = (xn, en, gn);
        if moved < tol * pitch {
            return (step + 1, End::Rest);
        }
    }
    (iterations, End::Steps)
}

/// The cells and unknowns of a master layer.
struct Layer {
    cells: Vec<Shape>,
    x: Vec<P2>,
    free: Vec<[bool; 2]>,
    pitch: f64,
}

/// The smallest corner of the cells that count: twice the area of the triangle it spans.
fn least_corner(cells: &[Shape], x: &[P2], pitch: f64) -> f64 {
    cells.iter().filter(|q| q.counts).fold(f64::INFINITY, |m, q| {
        let p = corners(q, x, pitch);
        (0..4).fold(m, |m, k| {
            m.min(cross(sub(p[(k + 1) % 4], p[k]), sub(p[(k + 3) % 4], p[k])))
        })
    })
}

/// The place of every node in an order in which nodes that share a cell stand close together (Cuthill and McKee, from an end
/// of the layer), and the largest distance of two such places.
fn narrow_order(cells: &[Shape], n: usize) -> (Vec<usize>, usize) {
    let mut near = vec![Vec::new(); n];
    for q in cells {
        for (a, _) in q.at {
            near[a].extend(q.at.iter().map(|b| b.0).filter(|b| *b != a));
        }
    }
    for l in &mut near {
        l.sort_unstable();
        l.dedup();
    }
    let walk = |from: usize| -> Vec<usize> {
        let mut seen = vec![false; n];
        seen[from] = true;
        let mut order = vec![from];
        let mut at = 0;
        while at < order.len() {
            let mut next: Vec<usize> = near[order[at]].iter().copied().filter(|m| !seen[*m]).collect();
            next.sort_by_key(|m| (near[*m].len(), *m));
            next.iter().for_each(|m| seen[*m] = true);
            order.extend(next);
            at += 1;
        }
        order
    };
    let end = |from: usize| *walk(from).last().expect("a node");
    let order = walk(end(end(0)));
    // all blocks of a layer hang together
    assert_eq!(order.len(), n, "offset_seam: a node without a cell");
    let mut place = vec![0; n];
    order.iter().enumerate().for_each(|(p, m)| place[*m] = p);
    let width = near.iter().enumerate().fold(0, |w, (a, l)| {
        l.iter().fold(w, |w, b| w.max(place[a].abs_diff(place[*b])))
    });
    (place, width)
}

/// A symmetric matrix by its lower band: `band` entries a row, the diagonal last.
#[derive(Clone)]
struct Band {
    size: usize,
    band: usize,
    m: Vec<f64>,
}

impl Band {
    fn at(&self, row: usize, column: usize) -> usize {
        (row + 1) * self.band - 1 - (row - column)
    }

    /// The first column of a row.
    fn first(&self, row: usize) -> usize {
        (row + 1).saturating_sub(self.band)
    }

    /// The Cholesky factor in place; false where the matrix is not positive definite.
    fn factor(&mut self) -> bool {
        for u in 0..self.size {
            for v in self.first(u)..=u {
                let from = self.first(u).max(self.first(v));
                let (a, b, d) = (self.at(u, from), self.at(v, from), v - from);
                let s: f64 = self.m[a..a + d].iter().zip(&self.m[b..b + d]).map(|(x, y)| x * y).sum();
                let value = self.m[a + d] - s;
                self.m[a + d] = if v < u {
                    value / self.m[b + d]
                } else if value > 0.0 {
                    value.sqrt()
                } else {
                    return false;
                };
            }
        }
        true
    }

    /// Solves with the factor.
    fn solve(&self, x: &mut [f64]) {
        for u in 0..self.size {
            let (from, end) = (self.first(u), self.at(u, u));
            let s: f64 = self.m[self.at(u, from)..end]
                .iter()
                .zip(&x[from..u])
                .map(|(l, x)| l * x)
                .sum();
            x[u] = (x[u] - s) / self.m[end];
        }
        for u in (0..self.size).rev() {
            x[u] /= self.m[self.at(u, u)];
            for v in self.first(u)..u {
                x[v] -= self.m[self.at(u, v)] * x[u];
            }
        }
    }
}

/// The second derivatives of one corner of [`energy`] without `eps` by `(a_z, a_s, b_z, b_s)`, its two sides.
fn corner_hessian(a: P2, b: P2, r: f64, weight: f64) -> [[f64; 4]; 4] {
    let d = cross(a, b);
    let top = 0.5 * ((a[0] * a[0] + a[1] * a[1]) / r + (b[0] * b[0] + b[1] * b[1]) * r);
    let mu = top / d;
    // `weight mu^3` by the numerator `top` and the determinant `d`
    let s = 3.0 * weight * mu / (d * d);
    let (by_top, by_d) = (s * top, -s * top * mu);
    let (top_top, top_d, d_d) = (2.0 * s, -3.0 * s * mu, 4.0 * s * mu * mu);
    let (gt, gd) = ([a[0] / r, a[1] / r, b[0] * r, b[1] * r], [b[1], -b[0], -a[1], a[0]]);
    let mut h = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            h[i][j] = top_top * gt[i] * gt[j] + top_d * (gt[i] * gd[j] + gd[i] * gt[j]) + d_d * gd[i] * gd[j];
        }
        h[i][i] += by_top * if i < 2 { 1.0 / r } else { r };
    }
    for (i, j, v) in [(0, 3, by_d), (1, 2, -by_d)] {
        h[i][j] += v;
        h[j][i] += v;
    }
    h
}

impl Layer {
    fn least_corner(&self) -> f64 {
        least_corner(&self.cells, &self.x, self.pitch)
    }

    fn minimise(&mut self, eps: f64, iterations: usize, tol: f64) -> (usize, End) {
        minimise(&self.cells, &mut self.x, &self.free, self.pitch, eps, iterations, tol)
    }

    /// Minimises with a determinant that stays positive, less and less smoothed, until nothing is folded; false if some cell is.
    fn open(&mut self, refinable: bool) -> bool {
        let least_area = self.cells.iter().fold(f64::INFINITY, |m, q| {
            let p = corners(q, &self.x, self.pitch);
            m.min(0.5 * cross(sub(p[2], p[0]), sub(p[3], p[1])))
        });
        let mut eps = (0.3 * (self.pitch / 60.0).powi(2)).max(-2.0 * least_area);
        for _ in 0..60 {
            self.minimise(eps, 150, 1e-6);
            // a layer that has only just opened stops the minimiser at once (ADR 1422 D4)
            if self.least_corner() > if refinable { eps } else { 0.0 } {
                return true;
            }
            eps *= 0.6;
        }
        false
    }

    /// The second derivatives of the energy without `eps`; a held coordinate has a row of its own.
    fn hessian(&self, row: &dyn Fn(usize, usize) -> usize, band: usize) -> Band {
        let size = 2 * self.x.len();
        let mut h = Band {
            size,
            band,
            m: vec![0.0; size * band],
        };
        for q in self.cells.iter().filter(|q| q.counts) {
            let p = corners(q, &self.x, self.pitch);
            for k in 0..4 {
                let (k1, k3) = ((k + 1) % 4, (k + 3) % 4);
                let r = if k % 2 == 0 { q.ratio } else { 1.0 / q.ratio };
                let c = corner_hessian(sub(p[k1], p[k]), sub(p[k3], p[k]), r, q.weight);
                // each side is a corner less the corner `k`
                let parts = [(k1, 0, 1.0), (k3, 2, 1.0), (k, 0, -1.0), (k, 2, -1.0)].map(|(k, i, w)| (q.at[k].0, i, w));
                for ((na, i, wa), (nb, j, wb)) in parts.iter().flat_map(|a| parts.iter().map(move |b| (*a, *b))) {
                    for (c0, c1) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                        let (u, v) = (row(na, c0), row(nb, c1));
                        if v <= u && self.free[na][c0] && self.free[nb][c1] {
                            let at = h.at(u, v);
                            h.m[at] += wa * wb * c[i + c0][j + c1];
                        }
                    }
                }
            }
        }
        for (n, f) in self.free.iter().enumerate() {
            for c in 0..2 {
                if !f[c] {
                    let at = h.at(row(n, c), row(n, c));
                    h.m[at] = 1.0;
                }
            }
        }
        h
    }

    /// Newton's method on the energy without `eps`, from an open layer, until a step no longer gets smaller (ADR 1466 D1). The
    /// layer then lies at the minimum to rounding, whichever way led to its start. False if it does not get there.
    fn settle(&mut self) -> bool {
        let n = self.x.len();
        let (place, width) = narrow_order(&self.cells, n);
        let row = |n: usize, c: usize| 2 * place[n] + c;
        let mut g = vec![[0.0; 2]; n];
        let mut e = energy(&self.cells, &self.x, self.pitch, 0.0, &mut g);
        let (mut lift, mut before) = (0.0_f64, f64::INFINITY);
        for _ in 0..NEWTON_STEPS {
            let h = self.hessian(&row, 2 * width + 2);
            // a matrix that is not positive definite gets a larger diagonal
            let l = loop {
                let mut l = h.clone();
                for u in 0..l.size {
                    let at = l.at(u, u);
                    l.m[at] *= 1.0 + lift;
                }
                if l.factor() {
                    break l;
                }
                lift = (10.0 * lift).max(1e-6);
                if lift > 1e6 {
                    return false;
                }
            };
            let mut step = vec![0.0; 2 * n];
            for (a, f) in self.free.iter().enumerate() {
                for c in 0..2 {
                    step[row(a, c)] = if f[c] { -g[a][c] } else { 0.0 };
                }
            }
            l.solve(&mut step);
            let largest = step.iter().fold(0.0_f64, |m, v| m.max(v.abs())) / self.pitch;
            if lift == 0.0 && largest < NEWTON_NEAR && largest >= 0.5 * before {
                return true;
            }
            let mut t = 1.0;
            loop {
                let x: Vec<P2> = (0..n)
                    .map(|a| axpy(self.x[a], t, [step[row(a, 0)], step[row(a, 1)]]))
                    .collect();
                if least_corner(&self.cells, &x, self.pitch) > 0.0 {
                    let en = energy(&self.cells, &x, self.pitch, 0.0, &mut g);
                    // so near the minimum the energy no longer sees a step
                    if en < e || largest < 1e-6 {
                        (self.x, e) = (x, en);
                        break;
                    }
                }
                t *= 0.5;
                if t < 1e-18 {
                    return false;
                }
            }
            before = if lift == 0.0 && t == 1.0 {
                largest
            } else {
                f64::INFINITY
            };
            lift = if lift > 1e-6 { 0.1 * lift } else { 0.0 };
        }
        false
    }
}

/// What is fixed over the whole passage.
#[derive(Clone)]
struct Passage<'a> {
    fan: &'a AxialFan,
    t: Counts,
    /// Free rows that set the lengths of the wake cells: those of the mesh, also for a layer with fewer rows (ADR 1549).
    wake_rows: usize,
    h1: f64,
    growth: f64,
    /// Thickness of the wall stack.
    dl: f64,
    /// Chord stations of the blade nodes.
    xs: Vec<f64>,
    /// The construction of ADR 1422.
    refinable: bool,
    /// Its layers end with Newton's method (ADR 1466).
    settled: bool,
}

/// The outline of the C block at one radius: its wall nodes and what follows from them.
struct Outline {
    st: Station,
    /// Pitch at this radius.
    pitch: f64,
    /// Height of a free row at the start.
    height: f64,
    /// Suction and pressure nodes from the leading edge.
    s: Vec<P2>,
    p: Vec<P2>,
    /// Lengths of the wake cells.
    wake: Vec<f64>,
}

/// The chord stations of [`crate::fan_cgrid`]: finer at both edges.
fn chord_stations(nc: usize) -> Vec<f64> {
    (0..=nc)
        .map(|i| i as f64 / nc as f64)
        .map(|u| 0.85 * 0.5 * (1.0 - (PI * u).cos()) + 0.15 * u)
        .collect()
}

impl Passage<'_> {
    fn outline(&self, r: f64) -> Outline {
        let st = self.fan.station_at(r);
        let pitch = r * self.fan.sector_angle();
        let at = |x: f64, side| -> P2 { self.fan.surface_zs(&st, x, side).into() };
        let s: Vec<P2> = self.xs.iter().map(|&x| at(x, Side::Suction)).collect();
        let mut p: Vec<P2> = self.xs.iter().map(|&x| at(x, Side::Pressure)).collect();
        let nc = self.t.nc;
        (p[0], p[nc]) = (s[0], s[nc]);
        let even = |rows: usize| ((0.5 * pitch * st.stagger.cos() - self.dl) / rows as f64).max(1e-4);
        let height = even(self.t.nf());
        let last = len(sub(s[nc], s[nc - 1]));
        let wake = (0..self.t.nw)
            .map(|q| (last * WAKE_GROWTH.powi(q as i32)).min(1.2 * even(self.wake_rows)))
            .collect();
        Outline {
            st,
            pitch,
            height,
            s,
            p,
            wake,
        }
    }

    /// How far column line `i` lies in the wake strip: 0 on the blade, 1 at the cap.
    fn along_wake(&self, i: usize) -> f64 {
        let (nw, ni) = (self.t.nw, self.t.ni());
        fade(nw.saturating_sub(i).max(i.saturating_sub(ni - nw)) as f64 / nw as f64)
    }

    /// ADR 1422 D1: the heights of the free rows on column line `i`, graded from the wall stack and even at the cap.
    fn graded_rows(&self, i: usize, height: f64) -> Result<Vec<f64>, FanError> {
        let (nf, w) = (self.t.nf(), self.along_wake(i));
        let first = self.h1 * self.growth.powi(self.t.nb as i32);
        let at = capped_cells(height * nf as f64, nf, first, false).map_err(|e| FanError::new("n_side", e))?;
        Ok(at.windows(2).map(|q| (1.0 - w) * (q[1] - q[0]) + w * height).collect())
    }

    /// ADR 1422 D2: the weight of cell `(a, b)` of a block, from its distance in cells to the seam's upstream end.
    fn weight(&self, tag: u8, a: usize, b: usize) -> f64 {
        let t = &self.t;
        let rows = (1 + t.nf()) as f64;
        let from = |x: usize, node: usize| (x as f64 + 0.5 - node as f64).abs();
        let distance = match tag {
            0 => from(a, t.h() - t.us)
                .min(from(a, t.h() + t.up))
                .max(rows - b as f64 - 0.5),
            1 => from(b, 0).min(from(b, t.nfe())).max(from(a, t.nu)),
            _ => rows,
        };
        (rows / distance).max(1.0).powf(CORNER_WEIGHT)
    }

    /// The radii at which the nodes are placed by the energy: Chebyshev points between neighbouring blade stations.
    fn master_radii(&self) -> Vec<Vec<f64>> {
        let node = |q: usize| (PI * q as f64 / (MASTERS - 1) as f64).cos();
        self.fan
            .stations
            .windows(2)
            .map(|w| (w[0].radius, w[1].radius))
            .map(|(a, b)| {
                (0..MASTERS)
                    .map(|q| match q {
                        0 => a,
                        q if q + 1 == MASTERS => b,
                        q => 0.5 * (a + b) - 0.5 * (b - a) * node(q),
                    })
                    .collect()
            })
            .collect()
    }

    /// The smallest and the largest `(P sin g - D) / (P cos g)` with the seam's upstream end at suction node `us`: the first
    /// at that end alone, the second over the whole seam, both over all master radii.
    fn crossing(&self, us: usize) -> (f64, f64) {
        let (nc, nw, up) = (self.t.nc, self.t.nw, self.t.up);
        let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
        for r in self.master_radii().concat() {
            let o = self.outline(r);
            let mut along: Vec<f64> = self.xs.iter().map(|x| x * o.st.chord).collect();
            for l in &o.wake {
                along.push(along.last().expect("a chord station") + l);
            }
            let (sg, cg) = o.st.stagger.sin_cos();
            for x in 0..=nc + nw - us {
                let b = (o.pitch * sg - (along[us + x] - along[up + x])) / (o.pitch * cg);
                if x == 0 {
                    least = least.min(b);
                }
                most = most.max(b);
            }
        }
        (least, most)
    }

    /// ADR 1368 D3: the suction node of the seam's upstream end.
    fn choose_offset(&self) -> Result<usize, FanError> {
        let bad = |m: String| FanError::new("c_grid_construction", m);
        let overshoot = if self.refinable { 0.0 } else { OVERSHOOT_DEG };
        let floor = -f64::to_radians(overshoot).tan();
        let us = (self.t.up..self.t.nc + self.t.nw)
            .rfind(|&us| self.crossing(us).0 >= floor)
            .ok_or_else(|| {
                bad(format!(
                    "offset_seam finds no offset: with none the lines from blade to blade already lean more than {overshoot} deg the other way; this construction is for blades with a large positive stagger"
                ))
            })?;
        let most = self.crossing(us).1.atan().to_degrees();
        if most > WALK_LIMIT_DEG {
            return Err(bad(format!(
                "offset_seam cannot reach {WALK_LIMIT_DEG} deg on this blade: with the largest usable offset, {} nodes, the lines from blade to blade still lean by {most:.1} deg somewhere on the span",
                us - self.t.up
            )));
        }
        Ok(us)
    }

    /// A master layer before its nodes are placed, one row of cells for the wall stack; `from` is a layer to start from.
    fn layer(&self, b: &Blocks, r: f64, from: Option<&[P2]>) -> Result<Layer, FanError> {
        let t = &self.t;
        let (h, ni, nw, rows) = (t.h(), t.ni(), t.nw, 1 + t.nf());
        let o = self.outline(r);
        let (pitch, height) = (o.pitch, o.height);
        let (sg, cg) = o.st.stagger.sin_cos();
        let tail = o.s[t.nc];
        let mut strip = vec![tail];
        for l in &o.wake {
            strip.push(axpy(*strip.last().expect("the trailing edge"), *l, [cg, -sg]));
        }
        let wall: Vec<P2> = (0..=ni)
            .map(|i| match i {
                i if i <= nw => strip[nw - i],
                i if i <= h => o.s[h - i],
                i if i <= ni - nw => o.p[i - h],
                i => strip[i - (ni - nw)],
            })
            .collect();
        let normal = normals(&wall);
        let graded: Option<Vec<Vec<f64>>> = if self.refinable {
            Some(
                (0..=ni)
                    .map(|i| self.graded_rows(i, height))
                    .collect::<Result<_, _>>()?,
            )
        } else {
            None
        };
        let mut x = vec![[0.0; 2]; b.n];
        let mut free = vec![[true; 2]; b.n];
        let mut put = |x: &mut Vec<P2>, (n, off): (usize, f64), p: P2, fixed: [bool; 2]| {
            x[n] = [p[0], p[1] - off * pitch];
            for c in 0..2 {
                free[n][c] &= !fixed[c];
            }
        };
        for i in 0..=ni {
            for j in 0..=rows {
                let y = match (j, &graded) {
                    (0, _) => 0.0,
                    (_, Some(rows)) => self.dl + rows[i][..j - 1].iter().sum::<f64>(),
                    _ => self.dl + (j - 1) as f64 * height,
                };
                let held = i >= nw && i <= ni - nw && j <= 1;
                put(&mut x, b.c[i][j], axpy(wall[i], y, normal[i]), [held; 2]);
            }
        }
        let nfe = t.nfe();
        for a in 0..t.nu {
            for e in 0..=nfe {
                let (n, off) = b.f[t.nu][e];
                let end = [x[n][0], x[n][1] + off * pitch];
                let start = [0.0, o.s[0][1] + (e as f64 / nfe as f64 - 0.5) * pitch];
                let p = axpy(start, a as f64 / t.nu as f64, sub(end, start));
                put(&mut x, b.f[a][e], p, [a == 0, false]);
            }
        }
        let ng = t.ng(rows);
        let first = {
            let (n, off) = b.g[0][0];
            x[n][1] + off * pitch
        };
        let length = self.fan.axial_extent;
        for a in 1..=t.no {
            for e in 0..=ng {
                let (n, off) = b.g[0][e];
                let start = [x[n][0], x[n][1] + off * pitch];
                let end = [length, first - e as f64 / ng as f64 * pitch];
                let p = axpy(start, a as f64 / t.no as f64, sub(end, start));
                put(&mut x, b.g[a][e], p, [a == t.no, false]);
            }
        }
        if let Some(from) = from {
            for ((x, f), q) in x.iter_mut().zip(&free).zip(from) {
                for c in 0..2 {
                    if f[c] {
                        x[c] = q[c];
                    }
                }
            }
        }
        // wanted ratios of the sides
        let capped = |l: f64, n: usize, key: &str| -> Result<Vec<f64>, FanError> {
            let at = capped_cells(l, n, height, false).map_err(|e| FanError::new(key, e))?;
            Ok(at.windows(2).map(|w| w[1] - w[0]).collect())
        };
        let front = capped(0.8 * (self.fan.z_le_root + o.st.sweep), t.nu, "n_up")?;
        let back = capped(length - tail[0], t.no, "n_down")?;
        let cells: Vec<Shape> = b
            .quads()
            .into_iter()
            .map(|(tag, a, e, at)| {
                let tall = match &graded {
                    _ if e == 0 => self.dl,
                    Some(rows) if tag == 0 => 0.5 * (rows[a][e - 1] + rows[a + 1][e - 1]),
                    _ => height,
                };
                let ratio = match tag {
                    0 => len(sub(wall[a + 1], wall[a])) / tall,
                    1 => front[t.nu - 1 - a] / (pitch / nfe as f64),
                    _ => (pitch / ng as f64) / back[a],
                };
                let held = tag == 0 && e == 0 && a >= nw && a < ni - nw;
                Shape {
                    at,
                    ratio,
                    weight: if self.refinable { self.weight(tag, a, e) } else { 1.0 },
                    counts: !held,
                }
            })
            .collect();
        Ok(Layer { cells, x, free, pitch })
    }

    /// An open layer from one with fewer free rows, whose rows are cut; `None` if none opens (ADR 1549 D1).
    fn open_from_fewer_rows(&self, b: &Blocks, r: f64) -> Option<Vec<P2>> {
        let nf = self.t.nf();
        [
            (3 * nf).div_ceil(4),
            nf.div_ceil(2),
            (3 * nf).div_ceil(8),
            nf.div_ceil(4),
        ]
        .map(|n| n.max(2))
        .into_iter()
        .filter(|rows| *rows < nf)
        .find_map(|rows| self.cut_from(b, r, rows))
    }

    /// The layer with `rows` free rows, if it opens, cut into those of this mesh.
    fn cut_from(&self, b: &Blocks, r: f64, rows: usize) -> Option<Vec<P2>> {
        let mut few = self.clone();
        few.t.ns = self.t.nb + rows;
        let blocks = Blocks::new(&few.t, 1 + rows, true);
        let mut l = few.layer(&blocks, r, None).ok()?;
        l.open(self.refinable)
            .then(|| cut_layer((&blocks, &few.t), &l.x, (b, &self.t), l.pitch))
    }

    /// The nodes of a master layer.
    fn master(&self, b: &Blocks, r: f64, from: Option<&[P2]>) -> Result<Vec<P2>, FanError> {
        let bad = |m: String| FanError::new("c_grid_construction", m);
        let mut l = self.layer(b, r, from)?;
        let mut open = l.open(self.refinable);
        if !open && self.settled {
            // the minimiser stands still in folds that it made itself; a layer with fewer rows opens (F-1430, ADR 1549)
            if let Some(x) = self.open_from_fewer_rows(b, r) {
                l.x = x;
                l.minimise(1e-30, 3000, 1e-9);
                open = true;
            }
        }
        if !open {
            return Err(bad(format!("offset_seam: the cells of the layer at r = {r:.5} m stay folded with these counts; change n_nose, n_side or n_chord")));
        }
        if !self.settled {
            l.minimise(1e-30, 3000, 1e-9);
        } else if !l.settle() {
            return Err(bad(format!("offset_seam_settled: the nodes of the layer at r = {r:.5} m do not come to rest with these counts; change n_nose, n_side or n_chord")));
        }
        Ok(l.x)
    }
}

/// Where the nodes of a line with `1 + fine` rows lie on one with `1 + coarse` rows: the row below and the share of the next.
/// Every coarse row is cut into equal parts, so no fine row crosses a coarse line. The first row, the wall stack, stays.
fn cut_rows(coarse: usize, fine: usize) -> Vec<(usize, f64)> {
    let first = |k: usize| k * fine / coarse;
    let mut at = vec![(0, 0.0)];
    for k in 0..coarse {
        let parts = first(k + 1) - first(k);
        at.extend((0..parts).map(|q| (1 + k, q as f64 / parts as f64)));
    }
    at.push((1 + coarse, 0.0));
    at
}

/// The nodes of a layer with more free rows, `to`, on the lines of one with fewer, `from`, whose nodes are `x` (ADR 1549 D1).
/// A convex cell cut at equal shares of two opposite sides gives convex cells, so an open layer stays open.
fn cut_layer(from: (&Blocks, &Counts), x: &[P2], to: (&Blocks, &Counts), pitch: f64) -> Vec<P2> {
    let rows = cut_rows(from.1.nf(), to.1.nf());
    let (few, many) = (1 + from.1.nf(), 1 + to.1.nf());
    let place = |(n, off): (usize, f64)| -> P2 { [x[n][0], x[n][1] + off * pitch] };
    let between = |a: (usize, f64), b: (usize, f64), w: f64| axpy(place(a), w, sub(place(b), place(a)));
    let mut out = vec![[0.0; 2]; to.0.n];
    let mut put = |(n, off): (usize, f64), p: P2| out[n] = [p[0], p[1] - off * pitch];
    let on = |line: &[(usize, f64)], (k, w): (usize, f64)| match w {
        0.0 => place(line[k]),
        _ => between(line[k], line[k + 1], w),
    };
    for (line, old) in to.0.c.iter().zip(&from.0.c) {
        line.iter().zip(&rows).for_each(|(n, r)| put(*n, on(old, *r)));
    }
    for (line, old) in to.0.f.iter().zip(&from.0.f) {
        line.iter().zip(old).for_each(|(n, o)| put(*n, place(*o)));
    }
    // across the outlet block: the tail of the pressure side, the cap's rows down to the strip, and up again
    let m = to.1.m();
    for (line, old) in to.0.g.iter().zip(&from.0.g).skip(1) {
        for (e, n) in line.iter().enumerate() {
            let p = if e <= m {
                place(old[e])
            } else if e <= m + many {
                match rows[many - (e - m)] {
                    (k, 0.0) => place(old[m + few - k]),
                    (k, w) => between(old[m + few - k], old[m + few - k - 1], w),
                }
            } else {
                let (k, w) = rows[e - m - many];
                on(&old[m + few..], (k, w))
            };
            put(*n, p);
        }
    }
    out
}

/// Unit normals of a polyline, to the left of its direction; central differences inside.
fn normals(w: &[P2]) -> Vec<P2> {
    let n = w.len();
    (0..n)
        .map(|i| {
            let t = sub(w[(i + 1).min(n - 1)], w[i.saturating_sub(1)]);
            let l = len(t);
            [-t[1] / l, t[0] / l]
        })
        .collect()
}

/// The point at arc length `at` of the polyline `p` with the arc lengths `arc`.
fn on_line(p: &[P2], arc: &[f64], at: f64) -> P2 {
    let q = arc.partition_point(|&a| a <= at).clamp(1, arc.len() - 1);
    let u = (at - arc[q - 1]) / (arc[q] - arc[q - 1]);
    axpy(p[q - 1], u, sub(p[q], p[q - 1]))
}

/// The passage's fixed data for `fan` and `spec`, everything checked but the offset, which is left at none.
fn passage<'a>(fan: &'a AxialFan, spec: &CGridSpec) -> Result<Passage<'a>, Vec<FanError>> {
    let mut errs = fan.validate();
    let mut bad = |p: &str, m: String| errs.push(FanError::new(p, m));
    for (name, v, least) in [
        ("n_up", spec.n_up, 1),
        ("n_chord", spec.n_chord, 3),
        ("n_down", spec.n_down, 2),
        ("n_nose", spec.n_nose, 1),
        ("n_core", spec.n_core, 1),
        ("n_span", spec.n_span, 1),
        ("n_gap", spec.n_gap, 1),
        ("n_bl", spec.n_bl, 1),
        ("n_side", spec.n_side, spec.n_bl + 2),
    ] {
        if v < least {
            bad(name, format!("offset_seam needs at least {least}, has {v}"));
        }
    }
    if spec.n_nose + 2 > spec.n_chord {
        bad(
            "n_nose",
            format!("must be at most n_chord - 2 = {}", spec.n_chord.saturating_sub(2)),
        );
    }
    if !(spec.growth >= 1.0 && spec.growth <= 2.0) {
        bad("growth", "must lie in [1, 2]".into());
    }
    let h1 = match spec.first_cell {
        FirstCell::Height(h) => h,
        FirstCell::YPlus { y_plus, speed, nu } if y_plus > 0.0 && speed > 0.0 && nu > 0.0 => {
            first_cell_height_from_yplus(y_plus, speed, nu, fan.station_at(0.5 * (fan.r_hub + fan.r_tip)).chord)
        }
        FirstCell::YPlus { .. } => f64::NAN,
    };
    if !(h1.is_finite() && h1 > 0.0) {
        bad(
            "first_cell",
            "the first cell height must be positive, or y_plus, speed and nu must be".into(),
        );
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let nw = spec.n_down / 2;
    Ok(Passage {
        fan,
        t: Counts {
            nw,
            nc: spec.n_chord,
            ns: spec.n_side,
            nb: spec.n_bl,
            us: spec.n_nose,
            up: spec.n_nose,
            nu: spec.n_up,
            no: spec.n_down - nw,
            n_core: spec.n_core,
        },
        wake_rows: spec.n_side - spec.n_bl,
        h1,
        growth: spec.growth,
        dl: (0..spec.n_bl).map(|q| h1 * spec.growth.powi(q as i32)).sum(),
        xs: chord_stations(spec.n_chord),
        refinable: false,
        settled: false,
    })
}

/// The number of cells [`build_offset_seam_mesh`], or [`build_refinable_offset_seam_mesh`] with `refinable`, makes, without
/// building them; `None` where it would refuse.
pub fn offset_seam_cells_of(fan: &AxialFan, spec: &CGridSpec, refinable: bool) -> Option<usize> {
    let mut p = passage(fan, spec).ok()?;
    p.refinable = refinable;
    p.t.us = p.choose_offset().ok()?;
    let (outside, core) = p.t.layer_cells();
    let below = if spec.include_blade { spec.n_span } else { 0 };
    Some(outside * (spec.n_span + spec.n_gap) + core * (spec.n_span + spec.n_gap - below))
}

/// The number of outlet faces of each radial layer of that passage; `None` where it would refuse.
pub fn offset_seam_outlet_faces(fan: &AxialFan, spec: &CGridSpec, refinable: bool) -> Option<usize> {
    let mut p = passage(fan, spec).ok()?;
    p.refinable = refinable;
    p.t.us = p.choose_offset().ok()?;
    Some(p.t.ng(p.t.ns))
}

/// The number of cells [`build_offset_seam_mesh`] makes, without building them; `None` where it would refuse.
pub fn offset_seam_cells(fan: &AxialFan, spec: &CGridSpec) -> Option<usize> {
    offset_seam_cells_of(fan, spec, false)
}

/// Build the passage whose largest angle does not grow with refinement (F-1347, ADR 1422): the free rows are graded where the
/// nodes are placed and not divided again, cells near the seam's upstream end weigh more, the offset never overshoots, and the
/// layers are placed from the tip to the hub.
pub fn build_refinable_offset_seam_mesh(fan: &AxialFan, spec: &CGridSpec) -> Result<OffsetSeamMesh, Vec<FanError>> {
    let mut p = passage(fan, spec)?;
    p.refinable = true;
    p.t.us = p.choose_offset().map_err(|e| vec![e])?;
    build(&p, spec)
}

/// Build the passage of [`build_refinable_offset_seam_mesh`] with every master layer at the minimum of its energy to rounding
/// (F-1375, ADR 1466), so that the last digits of the inputs, and with them the operating system, do not change the mesh.
pub fn build_settled_offset_seam_mesh(fan: &AxialFan, spec: &CGridSpec) -> Result<OffsetSeamMesh, Vec<FanError>> {
    let mut p = passage(fan, spec)?;
    (p.refinable, p.settled) = (true, true);
    p.t.us = p.choose_offset().map_err(|e| vec![e])?;
    build(&p, spec)
}

/// Build the passage with the offset that pitch and stagger ask for (ADR 1368 D3).
pub fn build_offset_seam_mesh(fan: &AxialFan, spec: &CGridSpec) -> Result<OffsetSeamMesh, Vec<FanError>> {
    let mut p = passage(fan, spec)?;
    p.t.us = p.choose_offset().map_err(|e| vec![e])?;
    build(&p, spec)
}

/// Build the passage with an offset of `nodes` whatever its [`walk_angle`]; 0 is a matching seam (verification).
pub fn build_with_offset(fan: &AxialFan, spec: &CGridSpec, nodes: usize) -> Result<OffsetSeamMesh, Vec<FanError>> {
    let mut p = passage(fan, spec)?;
    p.t.us = p.t.up + nodes;
    if p.t.us >= p.t.h() {
        return Err(vec![FanError::new(
            "c_grid_construction",
            format!("an offset of {nodes} nodes leaves no seam"),
        )]);
    }
    build(&p, spec)
}

fn build(p: &Passage, spec: &CGridSpec) -> Result<OffsetSeamMesh, Vec<FanError>> {
    let one = |path: &str, m: String| vec![FanError::new(path, m)];
    let (fan, t, g, nb) = (p.fan, &p.t, p.growth, p.t.nb);
    let (least, most) = p.crossing(t.us);
    let (nc, nw, h, ni, ns, nf) = (t.nc, t.nw, t.h(), t.ni(), t.ns, t.nf());
    // the layers' radii, as in fan_cgrid with the fitted tip gap
    let span = graded_two_sided(fan.r_tip - fan.r_hub, spec.n_span, p.h1, g, nb).map_err(|e| one("n_span", e))?;
    let stack: f64 = (0..nb).map(|q| g.powi(q as i32)).sum();
    let middle = spec.n_gap.saturating_sub(2 * nb) as f64 * g.powi(nb as i32);
    let h_gap = p.h1.min(fan.tip_clearance / (2.0 * stack + middle));
    let gap = graded_two_sided(fan.tip_clearance, spec.n_gap, h_gap, g, nb).map_err(|e| one("n_gap", e))?;
    let mut radii: Vec<f64> = span.iter().map(|x| fan.r_hub + x).collect();
    radii[spec.n_span] = fan.r_tip;
    radii.extend(gap[1..].iter().map(|x| fan.r_tip + x));
    *radii.last_mut().expect("layers") = fan.r_shroud();
    let n_k = radii.len() - 1;

    // master layers in (z, theta), each started from its neighbour: from the hub outwards, or from the tip inwards
    let glued = Blocks::new(t, 1 + nf, true);
    let segments = p.master_radii();
    let mut masters: Vec<Vec<Vec<P2>>> = segments.iter().map(|s| vec![Vec::new(); s.len()]).collect();
    let mut order: Vec<(usize, usize)> = (0..segments.len())
        .flat_map(|s| (0..segments[s].len()).map(move |q| (s, q)))
        .collect();
    if p.refinable {
        order.reverse();
    }
    let mut last: Option<Vec<P2>> = None;
    for (s, q) in order {
        let r = segments[s][q];
        let start: Option<Vec<P2>> = last.as_ref().map(|b| b.iter().map(|q| [q[0], q[1] * r]).collect());
        let x = p.master(&glued, r, start.as_deref()).map_err(|e| vec![e])?;
        let x: Vec<P2> = x.iter().map(|q| [q[0], q[1] / r]).collect();
        last = Some(x.clone());
        masters[s][q] = x;
    }

    // node numbers of a layer: the blocks, then the inside of the core
    let blocks = Blocks::new(t, ns, false);
    let id =
        |v: &[Vec<(usize, f64)>]| -> Vec<Vec<usize>> { v.iter().map(|r| r.iter().map(|n| n.0).collect()).collect() };
    let (c, f, out) = (id(&blocks.c), id(&blocks.f), id(&blocks.g));
    let stride = blocks.n + (nc - 1) * (t.n_core - 1);
    let core = |q: usize, e: usize| -> usize {
        if e == 0 || q == 0 || q == nc {
            c[h - q][0]
        } else if e == t.n_core {
            c[h + q][0]
        } else {
            blocks.n + (q - 1) * (t.n_core - 1) + e - 1
        }
    };

    let mut plane = vec![[0.0; 2]; stride * (n_k + 1)];
    let mut grid = vec![[0.0; 3]; stride * (n_k + 1)];
    for (k, &r_layer) in radii.iter().enumerate() {
        // the tip gap is a radial extrusion of the tip layer
        let r = r_layer.min(fan.r_tip);
        let q = segments
            .iter()
            .position(|s| r <= s[MASTERS - 1])
            .unwrap_or(segments.len() - 1);
        let weights = lagrange(&segments[q], r);
        let node: Vec<P2> = (0..glued.n)
            .map(|n| {
                weights
                    .iter()
                    .zip(&masters[q])
                    .fold([0.0; 2], |s, (w, l)| axpy(s, *w, [l[n][0], l[n][1] * r]))
            })
            .collect();
        let o = p.outline(r);
        let at = |(n, off): (usize, f64)| -> P2 { [node[n][0], node[n][1] + off * o.pitch] };
        let layer = &mut plane[k * stride..(k + 1) * stride];
        fill_c_block(p, &o, &glued.c, &at, &c, layer);
        for a in 0..t.nu {
            for (b, n) in f[a].iter().enumerate() {
                layer[*n] = at(glued.f[a][b]);
            }
        }
        // across the outlet block the two thick rows of the cap, one on each side of the wake, are divided evenly
        let thick = t.m() + nf;
        for a in 1..=t.no {
            let row: Vec<P2> = glued.g[a].iter().map(|n| at(*n)).collect();
            let mut e = 0;
            for (q, w) in row.windows(2).enumerate() {
                let parts = if q == thick || q == thick + 1 { nb } else { 1 };
                for d in 0..parts {
                    layer[out[a][e]] = axpy(w[0], d as f64 / parts as f64, sub(w[1], w[0]));
                    e += 1;
                }
            }
            layer[out[a][e]] = *row.last().expect("a row");
        }
        for q in 1..nc {
            for e in 1..t.n_core {
                layer[core(q, e)] = axpy(o.s[q], e as f64 / t.n_core as f64, sub(o.p[q], o.s[q]));
            }
        }
        // every corner still opens
        for (tag, a, b, cs) in blocks.quads() {
            let x = cs.map(|(n, _)| layer[n]);
            let turned = |v: usize| cross(sub(x[(v + 1) % 4], x[v]), sub(x[(v + 3) % 4], x[v]));
            // a NaN is no convex corner either
            if !(0..4).all(|v| turned(v) > 0.0) {
                return Err(one(
                    "c_grid_construction",
                    format!(
                        "offset_seam: cell ({a}, {b}) of block {} is folded in the layer at r = {r_layer:.5} m with these counts; change n_nose, n_side or n_chord",
                        ["C", "F", "G"][tag as usize]
                    ),
                ));
            }
        }
        for (x, v) in grid[k * stride..(k + 1) * stride].iter_mut().zip(layer.iter()) {
            let th = v[1] / r;
            *x = [r_layer * th.cos(), r_layer * th.sin(), v[0]];
        }
    }

    // 2-D cells: blocks, then the core (triangles at the leading edge, one polygon at the trailing edge)
    let mut flat: Vec<((u8, usize, usize), Vec<usize>)> = blocks
        .quads()
        .into_iter()
        .map(|(tag, a, b, cs)| ((tag, a, b), cs.iter().map(|n| n.0).collect()))
        .collect();
    let outside = flat.len();
    for q in 0..nc - 1 {
        for e in 0..t.n_core {
            let mut poly = vec![core(q, e), core(q + 1, e), core(q + 1, e + 1), core(q, e + 1)];
            poly.dedup();
            if poly.first() == poly.last() {
                poly.pop();
            }
            flat.push(((3, q, e), poly));
        }
    }
    let mut last = vec![core(nc - 1, 0), core(nc, 0)];
    last.extend((1..=t.n_core).rev().map(|e| core(nc - 1, e)));
    flat.push(((3, nc - 1, 0), last));

    // seam nodes from the outlet to the inlet
    let ng = t.ng(ns);
    let mut seam: Vec<(usize, usize)> = (1..=t.no).rev().map(|a| (out[a][ng], out[a][0])).collect();
    seam.extend((0..=h - t.us).map(|i| (c[i][ns], c[ni - t.m() - i][ns])));
    seam.extend((0..t.nu).rev().map(|a| (f[a][0], f[a][t.nfe()])));
    let edge = |a: usize, b: usize| (a.min(b), a.max(b));
    let edges = |v: &mut dyn Iterator<Item = usize>| -> HashSet<(usize, usize)> {
        let v: Vec<usize> = v.collect();
        v.windows(2).map(|w| edge(w[0], w[1])).collect()
    };
    let names = ["inlet", "outlet", "seam_lo", "seam_hi", "hub", "shroud", "blade"];
    let sides = [
        edges(&mut f[0].iter().copied()),
        edges(&mut out[t.no].iter().copied()),
        edges(&mut seam.iter().map(|s| s.0)),
        edges(&mut seam.iter().map(|s| s.1)),
    ];
    let wall = edges(&mut (nw..=ni - nw).map(|i| c[i][0]));

    let mut faces: Vec<Vec<Vec<usize>>> = vec![Vec::new(); names.len()];
    let mut cells = Vec::new();
    let mut cell_tags = Vec::new();
    let has_core = |k: usize| k >= spec.n_span || !spec.include_blade;
    for k in 0..n_k {
        for (n, ((tag, a, b), poly)) in flat.iter().enumerate() {
            if n >= outside && !has_core(k) {
                continue;
            }
            let ring = |k: usize| -> Vec<usize> { poly.iter().map(|v| v + k * stride).collect() };
            let (bottom, top) = (ring(k), ring(k + 1));
            let mut cell = Vec::with_capacity(poly.len() + 2);
            for (v, &m) in poly.iter().enumerate() {
                let w = (v + 1) % poly.len();
                let face = vec![bottom[v], bottom[w], top[w], top[v]];
                let e = edge(m, poly[w]);
                if let Some(s) = sides.iter().position(|s| s.contains(&e)) {
                    faces[s].push(face.clone());
                } else if !has_core(k) && wall.contains(&e) {
                    faces[6].push(face.clone());
                }
                cell.push(face);
            }
            if k == 0 {
                faces[4].push(bottom.clone());
            } else if n >= outside && !has_core(k - 1) {
                faces[6].push(bottom.clone());
            }
            if k + 1 == n_k {
                faces[5].push(top.clone());
            }
            cell.push(bottom);
            cell.push(top);
            cells.push(cell);
            cell_tags.push((*tag, *a, *b, k));
        }
    }
    // leave out the nodes inside the blade
    let mut number = vec![usize::MAX; grid.len()];
    cells.iter().flatten().flatten().for_each(|&n| number[n] = 0);
    let mut points = Vec::new();
    for (n, x) in number.iter_mut().zip(&grid) {
        if *n == 0 {
            *n = points.len();
            points.push(*x);
        }
    }
    let renumber = |faces: &mut Vec<Vec<usize>>| faces.iter_mut().flatten().for_each(|n| *n = number[*n]);
    cells.iter_mut().for_each(renumber);
    faces.iter_mut().for_each(renumber);
    let kinds = [
        PatchKind::Inlet,
        PatchKind::Outlet,
        PatchKind::Generic,
        PatchKind::Generic,
        PatchKind::Wall,
        PatchKind::Wall,
        PatchKind::Wall,
    ];
    let specs: Vec<BoundarySpec> = names
        .iter()
        .zip(kinds)
        .zip(faces)
        .filter(|(_, f)| !f.is_empty())
        .map(|((n, kind), faces)| BoundarySpec {
            name: (*n).into(),
            kind,
            faces,
        })
        .collect();
    let mesh_error = |e: rcfd_core::Error| one("mesh", format!("offset_seam: {e}"));
    let mut mesh = Mesh::from_cell_faces(points, &cells, &specs).map_err(mesh_error)?;
    mesh.set_periodic_rotation("seam_lo", "seam_hi", [0.0; 3], [0.0, 0.0, 1.0], fan.sector_angle())
        .map_err(mesh_error)?;
    mesh.add_cell_zone("rotor", (0..mesh.n_cells()).collect())
        .map_err(mesh_error)?;
    if let Some(n) = mesh.cell_volumes().iter().position(|&v| v.is_nan() || v <= 0.0) {
        return Err(one(
            "mesh",
            format!(
                "offset_seam: cell {:?} (block, indices, layer) has no volume",
                cell_tags[n]
            ),
        ));
    }
    Ok(OffsetSeamMesh {
        mesh,
        grid,
        stride,
        radii,
        seam_nodes_from_nose: (t.us, t.up),
        lean: (least.atan().to_degrees(), most.atan().to_degrees()),
        h,
        n_wake: nw,
        h1: p.h1,
        cell_tags,
        seam_pairs: seam,
        c,
    })
}

fn lagrange(xs: &[f64], x: f64) -> Vec<f64> {
    (0..xs.len())
        .map(|i| {
            (0..xs.len())
                .filter(|j| *j != i)
                .map(|j| (x - xs[j]) / (xs[i] - xs[j]))
                .product()
        })
        .collect()
}

/// The C block of a layer: the exact wall and stacks on the blade, the interpolated lines `at(from[i][..])` beyond, their free
/// rows graded from the stack; along the wake strip both fade to even rows at the cap.
fn fill_c_block(
    p: &Passage,
    o: &Outline,
    from: &[Vec<(usize, f64)>],
    at: &dyn Fn((usize, f64)) -> P2,
    to: &[Vec<usize>],
    layer: &mut [P2],
) {
    let t = &p.t;
    let (nw, h, ni, nb, nf) = (t.nw, t.h(), t.ni(), t.nb, t.nf());
    let mut wall: Vec<P2> = (0..=ni).map(|i| at(from[i][0])).collect();
    for q in 0..=t.nc {
        wall[h - q] = o.s[q];
        wall[h + q] = o.p[q];
    }
    // the trailing edge's normals see the wake leave along the chord, as in the master layers
    let mut normal = normals(&wall);
    let (sg, cg) = o.st.stagger.sin_cos();
    let next = axpy(wall[nw], o.wake[0], [cg, -sg]);
    normal[nw] = normals(&[next, wall[nw], wall[nw + 1]])[1];
    normal[ni - nw] = normals(&[wall[ni - nw - 1], wall[nw], next])[1];
    let mut stack = vec![0.0; nb + 1];
    for q in 0..nb {
        stack[q + 1] = stack[q] + p.h1 * p.growth.powi(q as i32);
    }
    for i in 0..=ni {
        let mut line: Vec<P2> = from[i].iter().map(|n| at(*n)).collect();
        line[0] = wall[i];
        let behind = nw.saturating_sub(i).max(i.saturating_sub(ni - nw));
        // 0 on the blade, 1 at the cap
        let w = fade(behind as f64 / nw as f64);
        if behind == 0 {
            let shift = sub(axpy(wall[i], p.dl, normal[i]), line[1]);
            for (j, q) in line.iter_mut().enumerate().skip(1) {
                *q = axpy(*q, 1.0 - fade((j - 1) as f64 / nf as f64), shift);
            }
        }
        let foot = sub(line[1], line[0]);
        for j in 0..=nb {
            let y = (1.0 - w) * stack[j] / p.dl + w * j as f64 / nb as f64;
            layer[to[i][j]] = axpy(line[0], y, foot);
        }
        let mut arc = vec![0.0];
        for q in line[1..].windows(2) {
            arc.push(arc.last().expect("a length") + len(sub(q[1], q[0])));
        }
        let total = arc[nf];
        let first = len(foot) * ((1.0 - w) * p.growth.powi(nb as i32) * p.h1 / p.dl + w / nb as f64);
        // a line without length is caught by the fold check
        let graded = if p.refinable {
            // the energy has placed the rows at their heights (ADR 1422 D1)
            arc.clone()
        } else {
            capped_cells(total, nf, first, false).unwrap_or_else(|_| arc.clone())
        };
        for j in 1..nf {
            let s = (1.0 - w) * graded[j] + w * arc[j];
            layer[to[i][nb + j]] = on_line(&line[1..], &arc, s);
        }
        layer[to[i][nb + nf]] = line[nf + 1];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fan_design::ComputerFan;

    /// D2 of ADR 1466: which step of a master layer makes a last digit grow, and which end forgets it.
    #[test]
    fn a_last_digit_grows_in_the_passes_and_only_newton_forgets_it() {
        let spec = CGridSpec {
            n_up: 10,
            n_chord: 21,
            n_down: 14,
            n_side: 10,
            n_nose: 3,
            n_core: 1,
            n_span: 21,
            n_gap: 8,
            n_bl: 3,
            growth: 1.2,
            first_cell: FirstCell::Height(7.07e-5),
            front_gap: 0.3,
            include_blade: true,
        };
        // the tip layer after one pass, after the last pass, and after each of the two ends
        let states = |k: f64| -> [Vec<P2>; 4] {
            let mut fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
            fan.stations.iter_mut().for_each(|s| s.stagger *= 1.0 + k * 2.3e-16);
            let mut p = passage(&fan, &spec).unwrap();
            p.refinable = true;
            p.t.us = p.choose_offset().unwrap();
            let blocks = Blocks::new(&p.t, 1 + p.t.nf(), true);
            let mut l = p.layer(&blocks, fan.r_tip, None).unwrap();
            let mut eps = 0.3 * (l.pitch / 60.0).powi(2);
            l.minimise(eps, 150, 1e-6);
            let first = l.x.clone();
            while l.least_corner() <= eps {
                eps *= 0.6;
                l.minimise(eps, 150, 1e-6);
            }
            let open = l.x.clone();
            l.minimise(1e-30, 3000, 1e-9);
            let today = std::mem::replace(&mut l.x, open.clone());
            assert!(l.settle());
            [first, open, today, l.x].map(|x| x.iter().map(|q| [q[0] / l.pitch, q[1] / l.pitch]).collect())
        };
        let (a, b) = (states(0.0), states(1.0));
        let far = |i: usize| {
            a[i].iter()
                .zip(&b[i])
                .fold(0.0_f64, |m, (a, b)| m.max(len(sub(*a, *b))))
        };
        let d = [0, 1, 2, 3].map(far);
        println!(
            "D2: distance over the pitch after one pass {:.1e}, the last {:.1e}, today's end {:.1e}, Newton's method {:.1e}",
            d[0], d[1], d[2], d[3]
        );
        assert!(d[0] >= 1e-10, "D2: the passes, {d:?}");
        assert!(d[2] >= 1e-9, "D2: today's end, {d:?}");
        assert!(d[3] <= 1e-12, "D2: Newton's method, {d:?}");
    }

    /// A mesh of ADR 1549 by its counts `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl`.
    fn counted(n: [usize; 9], first: f64, growth: f64) -> CGridSpec {
        CGridSpec {
            n_up: n[0],
            n_chord: n[1],
            n_down: n[2],
            n_side: n[3],
            n_nose: n[4],
            n_core: n[5],
            n_span: n[6],
            n_gap: n[7],
            n_bl: n[8],
            growth,
            first_cell: FirstCell::Height(first),
            front_gap: 0.3,
            include_blade: true,
        }
    }

    fn settled<'a>(fan: &'a AxialFan, spec: &CGridSpec) -> Passage<'a> {
        let mut p = passage(fan, spec).unwrap();
        (p.refinable, p.settled) = (true, true);
        p.t.us = p.choose_offset().unwrap();
        p
    }

    /// Folded corners of the cells chosen, and the smallest corner over the square of the pitch.
    fn folded(l: &Layer, x: &[P2], choose: &dyn Fn(&Shape) -> bool) -> (usize, f64) {
        let (mut n, mut least) = (0, f64::INFINITY);
        for q in l.cells.iter().filter(|q| choose(q)) {
            let p = corners(q, x, l.pitch);
            for k in 0..4 {
                let d = cross(sub(p[(k + 1) % 4], p[k]), sub(p[(k + 3) % 4], p[k])) / l.pitch.powi(2);
                n += usize::from(d <= 0.0);
                least = least.min(d);
            }
        }
        (n, least)
    }

    /// The first phase of [`Passage::master`], round by round; `tell` prints.
    fn rounds(l: &mut Layer, tell: bool) -> bool {
        let area = l.cells.iter().fold(f64::INFINITY, |m, q| {
            let p = corners(q, &l.x, l.pitch);
            m.min(0.5 * cross(sub(p[2], p[0]), sub(p[3], p[1])))
        });
        let mut eps = (0.3 * (l.pitch / 60.0).powi(2)).max(-2.0 * area);
        for round in 0..60 {
            let (steps, end) = l.minimise(eps, 150, 1e-6);
            let open = l.least_corner() > eps;
            if tell {
                let (n, least) = folded(l, &l.x, &|q| q.counts);
                println!(
                    "  round {round}: eps {:.2e}, {steps} steps, {end:?}, folded {n}, smallest {least:.2e}",
                    eps / l.pitch.powi(2)
                );
            }
            if open {
                return true;
            }
            eps *= 0.6;
        }
        false
    }

    /// C1 of ADR 1549, step 1: the refused layers, their held cells, the rounds, and an open layer cut into their rows.
    #[test]
    #[ignore = "measures the refused layers of ADR 1549, some minutes"]
    fn c1_why_a_layer_stays_folded() {
        let fine = |side| counted([20, 42, 28, side, 6, 3, 42, 17, 6], 3.54e-5, 1.1376);
        let fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
        for (name, spec) in [
            ("F2", fine(79)),
            ("A56", fine(56)),
            ("A59", fine(59)),
            ("X", counted([20, 42, 28, 56, 6, 2, 30, 12, 4], 5e-5, 1.2)),
            ("A40", fine(40)),
        ] {
            let p = settled(&fan, &spec);
            let blocks = Blocks::new(&p.t, 1 + p.t.nf(), true);
            let mut radii = p.master_radii().concat();
            radii.reverse();
            let mut last: Option<Vec<P2>> = None;
            for (at, r) in radii.into_iter().enumerate() {
                let start: Option<Vec<P2>> = last.as_ref().map(|b| b.iter().map(|q| [q[0], q[1] * r]).collect());
                let mut l = p.layer(&blocks, r, start.as_deref()).unwrap();
                let begin = l.x.clone();
                if rounds(&mut l, false) {
                    assert!(l.settle());
                    println!("C1 {name}: layer {at} at {r:.5} m opens, offset {}", p.t.m());
                    last = Some(l.x.iter().map(|q| [q[0], q[1] / r]).collect());
                    continue;
                }
                println!("C1 {name}: layer {at} at {r:.5} m stays folded, offset {}", p.t.m());
                let held = |q: &Shape| q.at.iter().all(|(n, _)| l.free[*n] == [false; 2]);
                println!("  held cells: folded {:?}", folded(&l, &begin, &held));
                println!("  start: folded {:?}", folded(&l, &begin, &|q| q.counts));
                l.x = begin;
                rounds(&mut l, true);
                for (n, q) in l.cells.iter().enumerate().filter(|(_, q)| q.counts) {
                    let p = corners(q, &l.x, l.pitch);
                    for k in 0..4 {
                        let d = cross(sub(p[(k + 1) % 4], p[k]), sub(p[(k + 3) % 4], p[k])) / l.pitch.powi(2);
                        if d <= 0.0 {
                            let (tag, a, b, _) = blocks.quads()[n];
                            println!("  folded: block {tag} ({a}, {b}) corner {k}: {d:.2e}, at {:.5?}", p[k]);
                        }
                    }
                }
                let nf = p.t.nf();
                for rows in [
                    (3 * nf).div_ceil(4),
                    nf.div_ceil(2),
                    (3 * nf).div_ceil(8),
                    nf.div_ceil(4),
                ] {
                    match p.cut_from(&blocks, r, rows) {
                        Some(x) => {
                            // the held nodes of the cut layer are those of the layer itself
                            let off = (x.iter().zip(&l.x).zip(&l.free))
                                .flat_map(|((a, b), f)| (0..2).filter(|c| !f[*c]).map(|c| (a[c] - b[c]).abs()))
                                .fold(0.0_f64, f64::max);
                            println!(
                                "  {rows} of {nf} rows open; cut: folded {:?}, held nodes off by {off:.1e} m",
                                folded(&l, &x, &|q| q.counts)
                            );
                        }
                        None => println!("  {rows} of {nf} rows stay folded too"),
                    }
                }
                break;
            }
        }
    }

    /// Q2 of ADR 1549: cutting an open layer into more rows folds nothing and moves no held node.
    #[test]
    fn q2_the_cut_of_an_open_layer_is_open() {
        let fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
        // 4 free rows cut into 8 and into 11
        for side in [11, 14] {
            let p = settled(&fan, &counted([10, 21, 14, side, 3, 1, 21, 8, 3], 7.07e-5, 1.2));
            for r in [fan.r_tip, fan.r_hub] {
                let blocks = Blocks::new(&p.t, 1 + p.t.nf(), true);
                let l = p.layer(&blocks, r, None).unwrap();
                let x = p.cut_from(&blocks, r, 4).expect("the layer with four rows opens");
                let (n, least) = folded(&l, &x, &|q| q.counts);
                assert!(n == 0 && least > 0.0, "Q2: {side} at {r}: {n} folded, {least:e}");
                for ((a, b), f) in x.iter().zip(&l.x).zip(&l.free) {
                    assert!(
                        (0..2).all(|c| f[c] || (a[c] - b[c]).abs() <= 1e-15),
                        "Q2: held {a:?} {b:?}"
                    );
                }
            }
        }
        assert_eq!(
            cut_rows(2, 5),
            [
                (0, 0.0),
                (1, 0.0),
                (1, 0.5),
                (2, 0.0),
                (2, 1.0 / 3.0),
                (2, 2.0 / 3.0),
                (3, 0.0)
            ]
        );
    }

    /// The first and the last master layer both ways: the largest distance over the pitch between Newton's end from today's
    /// first phase, layer after layer, and Newton's end from a cut layer.
    fn both_ways(spec: &CGridSpec) -> [f64; 2] {
        let fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
        let p = settled(&fan, spec);
        let blocks = Blocks::new(&p.t, 1 + p.t.nf(), true);
        let mut radii = p.master_radii().concat();
        radii.reverse();
        let mut last: Option<Vec<P2>> = None;
        let mut far = Vec::new();
        for r in radii {
            let start: Option<Vec<P2>> = last.as_ref().map(|b| b.iter().map(|q| [q[0], q[1] * r]).collect());
            let mut l = p.layer(&blocks, r, start.as_deref()).unwrap();
            assert!(l.open(true) && l.settle(), "{r}");
            last = Some(l.x.iter().map(|q| [q[0], q[1] / r]).collect());
            if r == fan.r_tip || r == fan.r_hub {
                let today = std::mem::replace(&mut l.x, p.open_from_fewer_rows(&blocks, r).expect("fewer rows open"));
                l.minimise(1e-30, 3000, 1e-9);
                assert!(l.settle(), "{r}");
                far.push(
                    l.x.iter()
                        .zip(&today)
                        .fold(0.0_f64, |m, (a, b)| m.max(len(sub(*a, *b))))
                        / l.pitch,
                );
            }
        }
        far.try_into().unwrap()
    }

    /// Q1 of ADR 1549: the cut layer ends at the minimum that today's way finds.
    #[test]
    fn q1_the_cut_layer_ends_at_the_same_minimum() {
        let far = both_ways(&counted([10, 21, 14, 10, 3, 1, 21, 8, 3], 7.07e-5, 1.2));
        println!("Q1 S1: {far:?} of the pitch at tip and hub");
        assert!(far.iter().all(|d| *d <= 1e-9), "Q1: {far:?}");
    }

    #[test]
    #[ignore = "ten layers of a fine mesh, about two minutes"]
    fn q1_on_the_finest_mesh_that_was_built() {
        let far = both_ways(&counted([20, 42, 28, 40, 6, 3, 42, 17, 6], 3.54e-5, 1.1376));
        println!("Q1 A40: {far:?} of the pitch at tip and hub");
        assert!(far.iter().all(|d| *d <= 1e-9), "Q1: {far:?}");
    }

    /// B1 of ADR 1549 in small: hub layers that start on their own and that the first phase leaves folded on hosted Linux. Whether
    /// it does hangs on the last digit, so only the result is checked: the layer opens and lies at its minimum.
    #[test]
    fn b1_a_layer_with_many_rows_opens_from_one_with_fewer() {
        let fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
        for side in [70, 80] {
            let p = settled(&fan, &counted([10, 21, 14, side, 3, 1, 21, 8, 3], 7.07e-5, 1.2942));
            let blocks = Blocks::new(&p.t, 1 + p.t.nf(), true);
            let mut l = p.layer(&blocks, fan.r_hub, None).unwrap();
            println!(
                "B1 small: {side} rows, the first phase alone opens: {}",
                rounds(&mut l, false)
            );
            l.x = p
                .master(&blocks, fan.r_hub, None)
                .unwrap_or_else(|e| panic!("B1: {side}: {e:?}"));
            assert_eq!(folded(&l, &l.x, &|q| q.counts).0, 0, "B1: {side}");
        }
    }
}
