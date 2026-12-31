//! A few numbers give a surface its shape and the mesh follows (F-1573, ADR 1757).
//!
//! * [`Field`]: the displacement at any place, by a lattice of control points (D2) or by displacements at places (D3);
//! * [`settle`]: the points inside follow, the move is spread over more cells where it spoils some, and the largest share
//!   that works is found (D5, D7, D8). It knows cells only through [`Cells`];
//! * [`FlowCells`]: the cells of a flow mesh (D6).
//!
//! Everything runs on one thread in the order of the points.

use crate::mesh::Mesh;
use crate::quality::{compute_metrics, Thresholds};
use crate::reshape::{follow_with, Hold};
use rcfd_core::cancel;
use rcfd_core::vec3::{add, axpy, dot, norm, scale, sub, Vec3};
use rcfd_core::{Error, Result};
use std::collections::BTreeSet;

/// Turns in which the move is spread further (D7).
const TURNS: usize = 30;
/// Turns without a larger share after which it is given up.
const IDLE: usize = 10;
/// A cell is made stiffer by this in a turn,
const STIFFER: f64 = 1.5;
/// and at most by this in all.
const STIFFEST: f64 = 65536.0;
/// Cells spoiled at this times the share that works are made stiffer.
const BEYOND: f64 = 1.05;
/// The share is found within this part of itself.
const RESOLUTION: f64 = 1.0 / 2048.0;
/// A place this far outside the box, by its size, still counts as in it.
const EDGE: f64 = 1e-9;

fn merr<T>(m: impl Into<String>) -> Result<T> {
    Err(Error::Mesh(m.into()))
}

/// A displacement at every place.
#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    /// Control points in a box, with Bernstein polynomials between them.
    Lattice {
        /// Least corner of the box.
        lo: Vec3,
        /// Largest corner of the box.
        hi: Vec3,
        /// Control points along x, y and z.
        counts: [usize; 3],
        /// The displacement of each control point, x first.
        moves: Vec<Vec3>,
    },
    /// Radial functions around places.
    Points {
        /// Beyond it a place has no share.
        radius: f64,
        /// Places and the coefficients of their functions.
        terms: Vec<(Vec3, Vec3)>,
    },
}

fn bernstein(n: usize, i: usize, t: f64) -> f64 {
    let c = (0..i).fold(1.0, |c, k| c * (n - k) as f64 / (k + 1) as f64);
    c * t.powi(i as i32) * (1.0 - t).powi((n - i) as i32)
}

/// The radial function of the points method: 1 at 0, smooth, and 0 from 1 on.
fn bump(x: f64) -> f64 {
    if x >= 1.0 {
        0.0
    } else {
        (1.0 - x).powi(4) * (4.0 * x + 1.0)
    }
}

impl Field {
    /// The lattice with these displacements of its control points; those named more than once are added up.
    pub fn lattice(lo: Vec3, hi: Vec3, counts: [usize; 3], given: &[([usize; 3], Vec3)]) -> Result<Field> {
        let mut moves = vec![[0.0; 3]; counts.iter().product()];
        for (at, v) in given {
            if (0..3).any(|d| at[d] >= counts[d]) {
                return merr(format!("control point {at:?} is outside the lattice of {counts:?}"));
            }
            axpy(&mut moves[at[0] + counts[0] * (at[1] + counts[1] * at[2])], 1.0, *v);
        }
        Ok(Field::Lattice { lo, hi, counts, moves })
    }

    /// The smooth displacement that takes the given one at each place; those at one place are added up.
    pub fn points(radius: f64, given: &[(Vec3, Vec3)]) -> Result<Field> {
        let mut at: Vec<(Vec3, Vec3)> = Vec::new();
        for (p, v) in given {
            match at.iter_mut().find(|(q, _)| q == p) {
                Some((_, sum)) => axpy(sum, 1.0, *v),
                None => at.push((*p, *v)),
            }
        }
        // Cholesky: the matrix of these functions is positive definite for places apart
        let n = at.len();
        let mut l = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..=i {
                let mut s = bump(norm(sub(at[i].0, at[j].0)) / radius);
                for k in 0..j {
                    s -= l[i * n + k] * l[j * n + k];
                }
                if i != j {
                    l[i * n + j] = s / l[j * n + j];
                } else if s > 1e-10 {
                    l[i * n + i] = s.sqrt();
                } else {
                    return merr(format!(
                        "the place {:?} is too near another one for this radius",
                        at[i].0
                    ));
                }
            }
        }
        let mut x: Vec<Vec3> = at.iter().map(|a| a.1).collect();
        for i in 0..n {
            for k in 0..i {
                let xk = x[k];
                axpy(&mut x[i], -l[i * n + k], xk);
            }
            x[i] = scale(x[i], 1.0 / l[i * n + i]);
        }
        for i in (0..n).rev() {
            for k in i + 1..n {
                let xk = x[k];
                axpy(&mut x[i], -l[k * n + i], xk);
            }
            x[i] = scale(x[i], 1.0 / l[i * n + i]);
        }
        let terms = at.iter().zip(x).map(|(a, x)| (a.0, x)).collect();
        Ok(Field::Points { radius, terms })
    }

    /// The displacement at `p`; `None` outside the box of a lattice.
    pub fn at(&self, p: Vec3) -> Option<Vec3> {
        let mut out = [0.0; 3];
        match self {
            Field::Lattice { lo, hi, counts, moves } => {
                let mut b: [Vec<f64>; 3] = Default::default();
                for d in 0..3 {
                    let size = hi[d] - lo[d];
                    // a flat box has one place across it
                    let t = if size > 0.0 { (p[d] - lo[d]) / size } else { 0.0 };
                    let off = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max) * EDGE;
                    if p[d] < lo[d] - off || p[d] > hi[d] + off {
                        return None;
                    }
                    let t = t.clamp(0.0, 1.0);
                    b[d] = (0..counts[d]).map(|i| bernstein(counts[d] - 1, i, t)).collect();
                }
                for (i, m) in moves.iter().enumerate().filter(|(_, m)| **m != [0.0; 3]) {
                    let (x, y, z) = (i % counts[0], i / counts[0] % counts[1], i / (counts[0] * counts[1]));
                    axpy(&mut out, b[0][x] * b[1][y] * b[2][z], *m);
                }
            }
            Field::Points { radius, terms } => {
                for (q, c) in terms {
                    axpy(&mut out, bump(norm(sub(p, *q)) / radius), *c);
                }
            }
        }
        Some(out)
    }
}

/// A cell that the moved points spoil.
#[derive(Debug, Clone, PartialEq)]
pub struct Spoiled {
    /// The cell.
    pub cell: usize,
    /// Its middle before the move.
    pub place: Vec3,
    /// What is wrong with it.
    pub why: String,
}

/// The cells of a mesh, as [`settle`] needs them.
pub trait Cells {
    /// The points of a cell, as far as edges join them.
    fn points_of(&self, cell: usize) -> Vec<usize>;
    /// The spoiled cells with the points at these places, ascending.
    fn spoiled(&self, points: &[Vec3]) -> Vec<Spoiled>;
    /// Sets the moves of points that no edge joins, from those of the others.
    fn complete(&self, _moves: &mut [Vec3]) {}
}

/// A move that works.
#[derive(Debug, Clone, PartialEq)]
pub struct Settled {
    /// The new places; a point without a move keeps its bits.
    pub points: Vec<Vec3>,
    /// The turns in which the move was spread further; 0 where the first try worked.
    pub turns: usize,
    /// The largest share that worked on the first try, at most 1.
    pub first_share: f64,
}

/// A move that spoils a cell however it is spread.
#[derive(Debug, Clone, PartialEq)]
pub struct NoRoom {
    /// The largest share of the move that works, rounded down to 0.001.
    pub share: f64,
    /// The first cell that is spoiled just beyond it.
    pub cell: Spoiled,
}

/// The places after `t` times the moves.
fn placed(points: &[Vec3], moves: &[Vec3], t: f64) -> Vec<Vec3> {
    let one = |(p, u): (&Vec3, &Vec3)| if *u == [0.0; 3] { *p } else { add(*p, scale(*u, t)) };
    points.iter().zip(moves).map(one).collect()
}

/// Moves the points of `given` and lets the others follow over `edges`, as far as `hold` lets them. Where that spoils a
/// cell the move is spread over more cells (D7); where it still does, the largest share that works is told (D8).
pub fn settle(
    points: &[Vec3],
    edges: &[[usize; 2]],
    hold: &[Hold],
    given: &[(usize, Vec3)],
    cells: &dyn Cells,
) -> Result<std::result::Result<Settled, NoRoom>> {
    let most = given.iter().map(|g| norm(g.1)).fold(0.0, f64::max);
    if most == 0.0 {
        let points = points.to_vec();
        return Ok(Ok(Settled {
            points,
            turns: 0,
            first_share: 1.0,
        }));
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in points {
        for d in 0..3 {
            lo[d] = lo[d].min(p[d]);
            hi[d] = hi[d].max(p[d]);
        }
    }
    let size = norm(sub(hi, lo));
    // everything below is in moves of the size 1, so that it does not depend on the size of the given ones
    let unit: Vec<(usize, Vec3)> = given.iter().map(|(i, v)| (*i, scale(*v, 1.0 / most))).collect();
    let mut stiff = vec![1.0f64; edges.len()];
    let mut best: Option<(f64, Spoiled)> = None;
    let mut first = None;
    let mut idle = 0;
    for turn in 0..=TURNS {
        cancel::point();
        let mut moves = follow_with(points, edges, hold, &unit, |e| stiff[e])?;
        cells.complete(&mut moves);
        let bad = |t: f64| {
            cancel::point();
            cells.spoiled(&placed(points, &moves, t))
        };
        if bad(most).is_empty() {
            let mut out = placed(points, &moves, most);
            for (i, v) in given.iter().filter(|g| g.1 != [0.0; 3]) {
                out[*i] = add(points[*i], *v);
            }
            if cells.spoiled(&out).is_empty() {
                return Ok(Ok(Settled {
                    points: out,
                    turns: turn,
                    first_share: first.unwrap_or(1.0),
                }));
            }
        }
        // the steps are halves of the mesh's size, whatever the size of the move
        let mut above = size;
        while above * 0.5 >= most {
            above *= 0.5;
        }
        if bad(above).is_empty() {
            above = most;
        }
        let mut works = 0.0;
        for _ in 0..40 {
            if bad(above * 0.5).is_empty() {
                works = above * 0.5;
                break;
            }
            above *= 0.5;
        }
        while works > 0.0 && above - works > RESOLUTION * works {
            let t = 0.5 * (works + above);
            if bad(t).is_empty() {
                works = t;
            } else {
                above = t;
            }
        }
        first.get_or_insert((works / most).min(1.0));
        let there = bad(above);
        let beyond = bad(BEYOND * above);
        let Some(cell) = there.first().or(beyond.first()).cloned() else {
            return merr("the cells that a move spoils were not found again");
        };
        if !best.as_ref().is_some_and(|b| works <= b.0) {
            best = Some((works, cell));
            idle = 0;
        } else {
            idle += 1;
        }
        if idle == IDLE || works == 0.0 {
            break;
        }
        let ids: BTreeSet<usize> = there.iter().chain(&beyond).map(|s| s.cell).collect();
        let mut own = BTreeSet::new();
        for c in ids {
            let p = cells.points_of(c);
            for (k, a) in p.iter().enumerate() {
                for b in &p[k + 1..] {
                    if let Ok(e) = edges.binary_search(&[*a.min(b), *a.max(b)]) {
                        own.insert(e);
                    }
                }
            }
        }
        for e in own {
            stiff[e] = (stiff[e] * STIFFER).min(STIFFEST);
        }
    }
    match best {
        Some((works, cell)) => {
            // below the whole move, which did not work
            let share = ((works / most).min(0.9995) * 1000.0 - 1e-6).floor().max(0.0) / 1000.0;
            Ok(Err(NoRoom { share, cell }))
        }
        None => merr("no share of the move was tried"),
    }
}

/// The edges of a flow mesh, ascending, each with its lower point first.
pub fn edges_of(mesh: &Mesh) -> Vec<[usize; 2]> {
    let mut out = Vec::new();
    for f in 0..mesh.n_faces() {
        let p = mesh.face_points(f);
        for (i, &a) in p.iter().enumerate() {
            let b = p[(i + 1) % p.len()];
            out.push([a.min(b), a.max(b)]);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The cells of a flow mesh (D6).
pub struct FlowCells<'a> {
    mesh: &'a Mesh,
    /// The pyramids that were not positive, by face and side, and the angles of the faces.
    flat: Vec<[bool; 2]>,
    angles: Vec<f64>,
}

/// Whether the pyramids from the cells beside a face to it are not positive.
fn flat(mesh: &Mesh, f: usize) -> [bool; 2] {
    let (s, x) = (mesh.face_area_vectors()[f], mesh.face_centres()[f]);
    // a number that is not finite counts as flat
    let thin = |c: usize, sign: f64| {
        let h = sign * dot(s, sub(x, mesh.cell_centres()[c]));
        h.is_nan() || h <= 0.0
    };
    let across = mesh.neighbour().get(f).is_some_and(|&n| thin(n, -1.0));
    [thin(mesh.owner()[f], 1.0), across]
}

impl<'a> FlowCells<'a> {
    /// The cells of `mesh` as they are before the move.
    pub fn new(mesh: &'a Mesh) -> FlowCells<'a> {
        FlowCells {
            flat: (0..mesh.n_faces()).map(|f| flat(mesh, f)).collect(),
            angles: compute_metrics(mesh).non_orthogonality,
            mesh,
        }
    }
}

impl Cells for FlowCells<'_> {
    fn points_of(&self, cell: usize) -> Vec<usize> {
        let of = |&f: &usize| self.mesh.face_points(f).to_vec();
        let points: BTreeSet<usize> = self.mesh.cell_faces(cell).iter().flat_map(of).collect();
        points.into_iter().collect()
    }

    fn spoiled(&self, points: &[Vec3]) -> Vec<Spoiled> {
        let m = self.mesh.at_points(points.to_vec());
        let limit = Thresholds::default().non_orthogonality_error;
        let mut why: Vec<Option<String>> = vec![None; m.n_cells()];
        let mut say = |c: usize, text: String| {
            why[c].get_or_insert(text);
        };
        for (c, v) in m.cell_volumes().iter().enumerate() {
            if v.is_nan() || *v <= 0.0 {
                say(c, format!("it is turned over: its volume would be {v:.3e} m^3"));
            }
        }
        let angles = compute_metrics(&m).non_orthogonality;
        for f in 0..m.n_faces() {
            let own = [Some(m.owner()[f]), m.neighbour().get(f).copied()];
            for (side, thin) in flat(&m, f).into_iter().enumerate() {
                if let (true, false, Some(c)) = (thin, self.flat[f][side], own[side]) {
                    say(c, "one of its faces folds over its middle".into());
                }
            }
            if angles[f] > limit && angles[f] > self.angles[f] {
                for c in own.into_iter().flatten() {
                    say(
                        c,
                        format!(
                            "one of its faces would lean by {:.1} degrees, above {limit} degrees",
                            angles[f]
                        ),
                    );
                }
            }
        }
        let place = |c: usize| self.mesh.cell_centres()[c];
        let one = |(cell, why): (usize, Option<String>)| {
            why.map(|why| Spoiled {
                cell,
                place: place(cell),
                why,
            })
        };
        why.into_iter().enumerate().filter_map(one).collect()
    }
}
