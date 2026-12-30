//! Nodal fields of a mesh at any place (F-1659, ADR 1741 D2, D3): the cell that holds a point, and the weights of its nodes.
//!
//! The place in a cell is found from the map of the cell: from the point `xi` of the reference cell the next one is the
//! closest to the target in the cell's tangent space, among the points of the reference cell. For a target inside this is
//! Newton's method; for one outside it ends at the closest point of the cell. The weights are the shape functions there,
//! continued along their gradient to the target, so that a linear field is exact outside as well. Cells are found by a grid of
//! boxes, widened until no cell farther out can be closer.

use crate::constraint::parts;
use crate::element::element_for;
use crate::error::{FemError, Result};
use crate::mesh::{ElementKind, SolidMesh};
use crate::model::SolidModel;
use rcfd_core::cancel::step;
use rcfd_core::vec3::{cross, dot, norm, sub, Vec3};
use std::collections::HashMap;

/// A target closer to a cell than this share of its longest edge is in it.
const INSIDE: f64 = 1e-9;

/// The box of the nodes of a cell is widened by this share of its longest edge, for faces that bulge out of it.
const BULGE: f64 = 0.15;

/// Where a target lies in a mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The cell.
    pub element: usize,
    /// The weight of each node of the cell, in the order of its nodes. They sum to 1.
    pub weights: Vec<f64>,
    /// The shape functions at the closest point of the cell, not continued to the target.
    pub closest: Vec<f64>,
    /// The distance to the closest point of the cell; 0 for a target in it.
    pub distance: f64,
    /// The longest edge of the cell, between corners.
    pub size: f64,
}

/// Finds places in a mesh of Tet4, Hex8, Tet10 and Hex20.
#[derive(Debug, Clone)]
pub struct Sampler<'a> {
    mesh: &'a SolidMesh,
    /// The body of each cell: cells joined by nodes, numbered by their smallest node.
    part: Vec<usize>,
    boxes: Vec<(Vec3, Vec3)>,
    sizes: Vec<f64>,
    low: Vec3,
    /// The last box of the grid.
    top: [i64; 3],
    edge: f64,
    extent: f64,
    grid: HashMap<[i64; 3], Vec<u32>>,
}

fn key(low: Vec3, edge: f64, x: Vec3) -> [i64; 3] {
    [0, 1, 2].map(|k| ((x[k] - low[k]) / edge).floor() as i64)
}

/// The solution of `a x = b` for a symmetric matrix up to 3 by 3, or `None` if it is singular.
fn solve_small(mut a: [[f64; 3]; 3], mut b: [f64; 3], n: usize) -> Option<[f64; 3]> {
    let scale = (0..n).map(|i| a[i][i].abs()).fold(0.0, f64::max);
    for i in 0..n {
        let p = (i..n).max_by(|&p, &q| a[p][i].abs().total_cmp(&a[q][i].abs()))?;
        if a[p][i].abs() <= 1e-14 * scale {
            return None;
        }
        a.swap(i, p);
        b.swap(i, p);
        for r in i + 1..n {
            let f = a[r][i] / a[i][i];
            for c in i..n {
                a[r][c] -= f * a[i][c];
            }
            b[r] -= f * b[i];
        }
    }
    let mut x = [0.0; 3];
    for i in (0..n).rev() {
        let s: f64 = (i + 1..n).map(|c| a[i][c] * x[c]).sum();
        x[i] = (b[i] - s) / a[i][i];
    }
    Some(x)
}

/// The inverse of the matrix with the columns `j`, as rows; `None` for a cell without volume here.
fn inverse(j: [Vec3; 3]) -> Option<[Vec3; 3]> {
    let rows = [cross(j[1], j[2]), cross(j[2], j[0]), cross(j[0], j[1])];
    let det = dot(j[0], rows[0]);
    let size = norm(j[0]) * norm(j[1]) * norm(j[2]);
    (det > 1e-12 * size).then(|| rows.map(|r| r.map(|v| v / det)))
}

/// The planes `c . xi <= d` that bound the reference cell.
fn bounds(kind: ElementKind) -> &'static [(Vec3, f64)] {
    const TET: [(Vec3, f64); 4] = [
        ([-1.0, 0.0, 0.0], 0.0),
        ([0.0, -1.0, 0.0], 0.0),
        ([0.0, 0.0, -1.0], 0.0),
        ([1.0, 1.0, 1.0], 1.0),
    ];
    const HEX: [(Vec3, f64); 6] = [
        ([-1.0, 0.0, 0.0], 1.0),
        ([1.0, 0.0, 0.0], 1.0),
        ([0.0, -1.0, 0.0], 1.0),
        ([0.0, 1.0, 0.0], 1.0),
        ([0.0, 0.0, -1.0], 1.0),
        ([0.0, 0.0, 1.0], 1.0),
    ];
    match kind {
        ElementKind::Tet4 | ElementKind::Tet10 => &TET,
        _ => &HEX,
    }
}

/// The point of the reference cell that is closest to `xi` when lengths are those of the map with the inverse `inv`.
fn nearest_in(planes: &[(Vec3, f64)], xi: Vec3, inv: &[Vec3; 3]) -> Vec3 {
    let inside = |x: Vec3, slack: f64| planes.iter().all(|&(c, d)| dot(c, x) <= d + slack);
    if inside(xi, 0.0) {
        return xi;
    }
    // G^-1 c with G = J^T J, for each plane; the length that a step of a plane costs is c . G^-1 c
    let pulled: Vec<Vec3> = planes
        .iter()
        .map(|&(c, _)| {
            let across: Vec3 = [0, 1, 2].map(|k| (0..3).map(|a| inv[a][k] * c[a]).sum());
            [0, 1, 2].map(|a| dot(inv[a], across))
        })
        .collect();
    let mut best: Option<(f64, Vec3)> = None;
    for held in 1u32..1 << planes.len() {
        let on: Vec<usize> = (0..planes.len()).filter(|p| held >> p & 1 == 1).collect();
        if on.len() > 3 {
            continue;
        }
        let (mut a, mut b) = ([[0.0; 3]; 3], [0.0; 3]);
        for (r, &p) in on.iter().enumerate() {
            for (c, &q) in on.iter().enumerate() {
                a[r][c] = dot(planes[p].0, pulled[q]);
            }
            b[r] = dot(planes[p].0, xi) - planes[p].1;
        }
        let Some(m) = solve_small(a, b, on.len()) else { continue };
        let mut x = xi;
        for (r, &p) in on.iter().enumerate() {
            for k in 0..3 {
                x[k] -= m[r] * pulled[p][k];
            }
        }
        let cost: f64 = (0..on.len()).map(|r| m[r] * b[r]).sum();
        if inside(x, 1e-12) && best.map_or(true, |(c, _)| cost < c) {
            best = Some((cost, x));
        }
    }
    best.map_or(xi, |(_, x)| x)
}

impl<'a> Sampler<'a> {
    /// Prepares the search. Refuses a mesh with another kind of cell.
    pub fn new(mesh: &'a SolidMesh) -> Result<Sampler<'a>> {
        use ElementKind::{Hex20, Hex8, Tet10, Tet4};
        let known = |k: ElementKind| matches!(k, Tet4 | Hex8 | Tet10 | Hex20);
        if let Some((block, b)) = mesh.blocks().iter().enumerate().find(|(_, b)| !known(b.kind())) {
            return Err(FemError::UnsupportedKind {
                block,
                kind: b.kind().name(),
                operation: "sample",
            });
        }
        let of_node = parts(&SolidModel::new(mesh.clone()));
        let x = mesh.nodes();
        let n = mesh.n_elements();
        let (mut part, mut boxes, mut sizes) = (Vec::new(), Vec::new(), Vec::new());
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for e in 0..n {
            step(e);
            let nodes = mesh.element_nodes(e);
            part.push(of_node[nodes[0]].unwrap_or(nodes[0]));
            let corners = &nodes[..mesh.element_kind(e).corners()];
            let mut size = 0.0f64;
            for (i, &a) in corners.iter().enumerate() {
                for &b in &corners[..i] {
                    size = size.max(norm(sub(x[a], x[b])));
                }
            }
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for &a in nodes {
                for k in 0..3 {
                    lo[k] = lo[k].min(x[a][k] - BULGE * size);
                    hi[k] = hi[k].max(x[a][k] + BULGE * size);
                }
            }
            for k in 0..3 {
                low[k] = low[k].min(lo[k]);
                high[k] = high[k].max(hi[k]);
            }
            boxes.push((lo, hi));
            sizes.push(size);
        }
        let sides = sub(high, low);
        let extent = norm(sides);
        // as many boxes as cells, and none so small that a large cell lies in very many
        let edge = (sides[0] * sides[1] * sides[2] / n.max(1) as f64)
            .cbrt()
            .max(extent / 512.0);
        let mut grid: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        for (e, (lo, hi)) in boxes.iter().enumerate() {
            step(e);
            let (a, b) = (key(low, edge, *lo), key(low, edge, *hi));
            for i in a[0]..=b[0] {
                for j in a[1]..=b[1] {
                    for k in a[2]..=b[2] {
                        grid.entry([i, j, k]).or_default().push(e as u32);
                    }
                }
            }
        }
        Ok(Sampler {
            mesh,
            part,
            boxes,
            sizes,
            low,
            top: key(low, edge, high),
            edge,
            extent,
            grid,
        })
    }

    /// The body of a cell: the smallest node of all cells that hang together with it.
    pub fn part_of(&self, element: usize) -> usize {
        self.part[element]
    }

    /// The place of `target`, in the body `part` alone if one is given; `None` if no cell is closer than `reach`.
    pub fn find(&self, target: Vec3, part: Option<usize>, reach: f64) -> Option<Place> {
        let mut best: Option<Place> = None;
        let mut radius = 0.0;
        let mut seen = Vec::new();
        loop {
            let a = key(self.low, self.edge, target.map(|v| v - radius));
            let b = key(self.low, self.edge, target.map(|v| v + radius));
            let mut list: Vec<u32> = Vec::new();
            for i in a[0].max(0)..=b[0].min(self.top[0]) {
                for j in a[1].max(0)..=b[1].min(self.top[1]) {
                    for k in a[2].max(0)..=b[2].min(self.top[2]) {
                        list.extend(self.grid.get(&[i, j, k]).into_iter().flatten());
                    }
                }
            }
            list.sort_unstable();
            list.dedup();
            for &e in list.iter().filter(|e| seen.binary_search(*e).is_err()) {
                let e = e as usize;
                if part.is_some_and(|p| p != self.part[e]) {
                    continue;
                }
                let closest = best.as_ref().map_or(f64::INFINITY, |b| b.distance);
                let (lo, hi) = self.boxes[e];
                let off = [0, 1, 2].map(|k| (lo[k] - target[k]).max(target[k] - hi[k]).max(0.0));
                if norm(off) >= closest {
                    continue;
                }
                if let Some(p) = self.place(e, target).filter(|p| p.distance < closest) {
                    if p.distance == 0.0 {
                        return Some(p);
                    }
                    best = Some(p);
                }
            }
            let closest = best.as_ref().map_or(f64::INFINITY, |b| b.distance);
            if radius >= closest.min(reach) || radius > 2.0 * self.extent + self.away(target) {
                return best.filter(|b| b.distance <= reach);
            }
            seen = list;
            radius = closest.min(reach).min((2.0 * radius).max(self.edge));
        }
    }

    /// The distance of `target` from the low corner of the grid.
    fn away(&self, target: Vec3) -> f64 {
        norm(sub(target, self.low))
    }

    /// The closest point of the cell `e` to `target`.
    fn place(&self, e: usize, target: Vec3) -> Option<Place> {
        let kind = self.mesh.element_kind(e);
        let element = element_for(kind);
        let x: Vec<Vec3> = self
            .mesh
            .element_nodes(e)
            .iter()
            .map(|&n| self.mesh.nodes()[n])
            .collect();
        let planes = bounds(kind);
        let mut xi = match kind {
            ElementKind::Tet4 | ElementKind::Tet10 => [0.25; 3],
            _ => [0.0; 3],
        };
        for _ in 0..40 {
            let (_, inv, _, left) = map(element, &x, xi, target)?;
            let wanted = [0, 1, 2].map(|k| xi[k] + dot(inv[k], left));
            let next = nearest_in(planes, wanted, &inv);
            let moved = norm(sub(next, xi));
            xi = next;
            if moved < 1e-14 {
                break;
            }
        }
        let (n, inv, dn, left) = map(element, &x, xi, target)?;
        let along = [0, 1, 2].map(|k| dot(inv[k], left));
        let weights = n.iter().zip(&dn).map(|(n, g)| n + dot(*g, along)).collect();
        let distance = norm(left);
        let size = self.sizes[e];
        Some(Place {
            element: e,
            weights,
            closest: n,
            distance: if distance <= INSIDE * size { 0.0 } else { distance },
            size,
        })
    }
}

/// Shape functions, their gradients, the vector from the image of `xi` to a target, all at one point of a cell.
type Mapped = (Vec<f64>, [Vec3; 3], Vec<[f64; 3]>, Vec3);

/// The shape functions at `xi`, the inverse of the map there, their gradients, and the way from the image of `xi` to `target`.
fn map(element: &dyn crate::element::Element, x: &[Vec3], xi: Vec3, target: Vec3) -> Option<Mapped> {
    let n = element.shape_functions(xi);
    let dn = element.shape_derivatives(xi);
    let mut left = target;
    let mut j = [[0.0; 3]; 3];
    for ((p, n), d) in x.iter().zip(&n).zip(&dn) {
        for k in 0..3 {
            left[k] -= n * p[k];
            for (a, col) in j.iter_mut().enumerate() {
                col[k] += d[a] * p[k];
            }
        }
    }
    Some((n, inverse(j)?, dn, left))
}
