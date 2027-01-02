//! The least-squares gradient of `linear_upwind` over all cells that share a point with a cell
//! (`solver.linear_upwind_gradient = "point_neighbours"`, F-1570, ADR 1670 amendment 3). On tetrahedra the fit to the four cells
//! across the faces lets waves of the convection grow (Haider, Croisille, Courbet, Numer. Math. 113 (2009), Sec. 4.5).

use crate::field::rotate;
use crate::geometry::FvGeometry;
use crate::gradient::{faces_ascending, solve_masked};
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::map_indexed;
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// The point neighbours of every cell.
#[derive(Debug)]
struct Neighbours {
    /// Where those of cell `c` start in `cells`; one entry more than cells.
    start: Vec<usize>,
    cells: Vec<u32>,
}

/// A cell behind one or more periodic faces, seen from the cell that it touches there (F-1777, ADR 1833).
#[derive(Debug, Clone, Copy)]
struct Image {
    cell: u32,
    /// From the centre of the cell that sees it to the centre of the image.
    d: Vec3,
    /// Turns a vector of `cell` into the frame of the cell that sees it.
    turn: [[f64; 3]; 3],
}

/// Where the images of each cell start, one entry more than cells, and the images; both empty without a periodic side.
#[derive(Debug, Clone, Default)]
struct Images {
    start: Vec<usize>,
    all: Vec<Image>,
}

/// The point neighbours of every cell and the inverse matrix of its fit.
#[derive(Debug, Clone)]
pub struct PointFit {
    near: Arc<Neighbours>,
    images: Images,
    /// `xx, xy, xz, yy, yz, zz` of the inverse of `sum w d d^T`, neighbours and own boundary faces with their face values.
    inverse: Vec<[f64; 6]>,
}

/// Sum of the fit: the matrix and the right-hand side.
#[derive(Default)]
struct Sums {
    mat: [[f64; 3]; 3],
    rhs: Vec3,
}

impl Sums {
    fn add(&mut self, d: Vec3, dphi: f64) {
        let w = 1.0 / vec3::dot(d, d);
        for i in 0..3 {
            for j in 0..3 {
                self.mat[i][j] += w * d[i] * d[j];
            }
            self.rhs[i] += w * d[i] * dphi;
        }
    }
}

/// Whether the value on face `f` is a term of the fit of its cell. Behind a periodic face stands an image.
fn own_value(geom: &FvGeometry, f: usize) -> bool {
    f >= geom.n_internal && !geom.empty[f] && !geom.coupled_face[f - geom.n_internal]
}

/// The cells other than `c` that share a point with it and are reached from it through faces that hold the point, ascending.
pub fn neighbours(mesh: &Mesh, c: usize) -> Vec<u32> {
    let (own, nei, n_int) = (mesh.owner(), mesh.neighbour(), mesh.n_internal_faces());
    let mut points: Vec<usize> = (mesh.cell_faces(c).iter())
        .flat_map(|&f| mesh.face_points(f).iter().copied())
        .collect();
    points.sort_unstable();
    points.dedup();
    let mut all = Vec::new();
    let mut seen = Vec::new();
    for p in points {
        seen.clear();
        seen.push(c);
        let mut next = 0;
        while next < seen.len() {
            let x = seen[next];
            next += 1;
            for &f in mesh.cell_faces(x) {
                if f < n_int && mesh.face_points(f).contains(&p) {
                    let other = if own[f] == x { nei[f] } else { own[f] };
                    if !seen.contains(&other) {
                        seen.push(other);
                    }
                }
            }
        }
        all.extend(seen[1..].iter().map(|&x| x as u32));
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// The most periodic faces between a cell and an image. Around the axis of a sector whose angle does not divide the full turn the
/// search would find new images for ever.
const MOST_CROSSINGS: usize = 64;

impl Images {
    /// The images that touch each cell of `geom` in a point, found through faces that hold the point.
    fn new(geom: &FvGeometry, near: &Neighbours) -> Self {
        let mesh = &geom.mesh;
        let n_int = geom.n_internal;
        // the partner face and the patch of each periodic face, and the points of those faces
        let mut across = vec![None; mesh.n_faces() - n_int];
        let mut on_side = vec![false; mesh.points().len()];
        for (pi, p) in mesh.patches().iter().enumerate() {
            let Some(map) = &geom.periodic_partner[pi] else {
                continue;
            };
            for (f, &g) in p.faces().zip(map) {
                across[f - n_int] = Some((g, pi));
                mesh.face_points(f).iter().for_each(|&q| on_side[q] = true);
            }
        }
        if across.iter().all(Option::is_none) {
            return Images::default();
        }
        let lists = map_indexed(mesh.n_cells(), |c| {
            images_of(
                geom,
                &across,
                &on_side,
                c,
                &near.cells[near.start[c]..near.start[c + 1]],
            )
        });
        let mut start = vec![0];
        let mut all = Vec::new();
        for l in lists {
            all.extend(l);
            start.push(all.len());
        }
        Images { start, all }
    }

    fn of(&self, c: usize) -> &[Image] {
        if self.start.is_empty() {
            return &[];
        }
        &self.all[self.start[c]..self.start[c + 1]]
    }
}

/// The images that touch cell `c`; `near` are its neighbours inside the mesh.
fn images_of(
    geom: &FvGeometry,
    across: &[Option<(usize, usize)>],
    on_side: &[bool],
    c: usize,
    near: &[u32],
) -> Vec<Image> {
    /// A cell on the way around a point: its place is `turn x + shift`, `point` is the point in its own frame.
    #[derive(Clone, Copy)]
    struct Seen {
        cell: usize,
        turn: [[f64; 3]; 3],
        shift: Vec3,
        centre: Vec3,
        point: usize,
        crossings: usize,
    }
    const HERE: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mesh = &geom.mesh;
    let (own, nei, n_int) = (mesh.owner(), mesh.neighbour(), geom.n_internal);
    let (x, fc, points) = (mesh.cell_centres(), mesh.face_centres(), mesh.points());
    let mut corners: Vec<usize> = (mesh.cell_faces(c).iter())
        .flat_map(|&f| mesh.face_points(f).iter().copied())
        .filter(|&q| on_side[q])
        .collect();
    corners.sort_unstable();
    corners.dedup();
    let mut found: Vec<Image> = Vec::new();
    if corners.is_empty() {
        return found;
    }
    // two images of one cell are at least the width of a cell apart; the same one found on two ways differs by rounding
    let width = (mesh.cell_faces(c).iter()).map(|&f| vec3::norm(geom.delta[f]));
    let same = 0.01 * width.fold(f64::INFINITY, f64::min);
    let close = |a: Vec3, b: Vec3| vec3::norm(vec3::sub(a, b)) < same;
    for point in corners {
        let mut seen = vec![Seen {
            cell: c,
            turn: HERE,
            shift: [0.0; 3],
            centre: x[c],
            point,
            crossings: 0,
        }];
        let mut next = 0;
        while next < seen.len() {
            let at = seen[next];
            next += 1;
            for &f in mesh.cell_faces(at.cell) {
                if !mesh.face_points(f).contains(&at.point) {
                    continue;
                }
                let mut to = at;
                if f < n_int {
                    to.cell = if own[f] == at.cell { nei[f] } else { own[f] };
                } else if let Some((g, patch)) = across[f - n_int] {
                    if at.crossings == MOST_CROSSINGS {
                        continue;
                    }
                    let side = geom.periodic_rot[patch].unwrap_or(HERE);
                    let back = [0, 1, 2].map(|i| [0, 1, 2].map(|j| side[j][i]));
                    to.cell = own[g];
                    to.turn = [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| at.turn[i][k] * side[k][j]).sum()));
                    let moved = vec3::sub(fc[f], rotate(&side, fc[g]));
                    to.shift = vec3::add(rotate(&at.turn, moved), at.shift);
                    let there = vec3::add(fc[g], rotate(&back, vec3::sub(points[at.point], fc[f])));
                    let off = |q: usize| vec3::norm(vec3::sub(points[q], there));
                    let twin = mesh
                        .face_points(g)
                        .iter()
                        .copied()
                        .min_by(|&a, &b| off(a).total_cmp(&off(b)));
                    to.point = twin.expect("a face has points");
                    to.crossings += 1;
                } else {
                    continue;
                }
                to.centre = vec3::add(rotate(&to.turn, x[to.cell]), to.shift);
                if !seen.iter().any(|s| s.cell == to.cell && close(s.centre, to.centre)) {
                    seen.push(to);
                }
            }
        }
        for s in &seen[1..] {
            let d = vec3::sub(s.centre, x[c]);
            // a neighbour inside the mesh is in the other list already, and around an axis the way can lead back to it
            let inside = near.binary_search(&(s.cell as u32)).is_ok() && close(s.centre, x[s.cell]);
            if !inside && !found.iter().any(|i| i.cell as usize == s.cell && close(i.d, d)) {
                found.push(Image {
                    cell: s.cell as u32,
                    d,
                    turn: s.turn,
                });
            }
        }
    }
    found
}

impl PointFit {
    /// The fit for the mesh of `geom`.
    pub fn new(geom: &FvGeometry) -> Self {
        let mesh = &geom.mesh;
        let n = mesh.n_cells();
        assert!(
            u32::try_from(n).is_ok(),
            "point_neighbours: more cells than a 32-bit index holds"
        );
        let lists = map_indexed(n, |c| neighbours(mesh, c));
        let mut start = Vec::with_capacity(n + 1);
        start.push(0);
        let mut cells = Vec::with_capacity(lists.iter().map(Vec::len).sum());
        for l in &lists {
            cells.extend_from_slice(l);
            start.push(cells.len());
        }
        Self::form(geom, Arc::new(Neighbours { start, cells }))
    }

    /// The fit for `geom`, whose mesh is that of this fit with its points moved.
    pub fn moved(&self, geom: &FvGeometry) -> Self {
        Self::form(geom, self.near.clone())
    }

    fn form(geom: &FvGeometry, near: Arc<Neighbours>) -> Self {
        let mesh = &geom.mesh;
        let mut fit = PointFit {
            images: Images::new(geom, &near),
            near,
            inverse: Vec::new(),
        };
        fit.inverse = map_indexed(mesh.n_cells(), |c| {
            let x = mesh.cell_centres();
            let mut s = Sums::default();
            for &o in fit.of(c) {
                s.add(vec3::sub(x[o as usize], x[c]), 0.0);
            }
            for i in fit.images.of(c) {
                s.add(i.d, 0.0);
            }
            for f in faces_ascending(mesh, c) {
                if own_value(geom, f) {
                    s.add(geom.delta[f], 0.0);
                }
            }
            let col = [0, 1, 2].map(|k| {
                let mut e = [0.0; 3];
                e[k] = 1.0;
                solve_masked(s.mat, e, geom.active)
            });
            [col[0][0], col[0][1], col[0][2], col[1][1], col[1][2], col[2][2]]
        });
        fit
    }

    /// The point neighbours of cell `c`, ascending.
    pub fn of(&self, c: usize) -> &[u32] {
        &self.near.cells[self.near.start[c]..self.near.start[c + 1]]
    }

    /// The memory of the fit in bytes.
    pub fn bytes(&self) -> usize {
        size_of_val(&self.near.start[..])
            + size_of_val(&self.near.cells[..])
            + size_of_val(&self.inverse[..])
            + size_of_val(&self.images.start[..])
            + size_of_val(&self.images.all[..])
    }

    /// Component `k` of the vectors `at(cell)` in the images behind turned sides, as [`PointFit::gradient`] takes it; empty without such
    /// a side.
    pub fn turned(&self, geom: &FvGeometry, at: impl Fn(usize) -> Vec3 + Sync, k: usize) -> Vec<f64> {
        if geom.periodic_rot.iter().all(Option::is_none) {
            return Vec::new();
        }
        map_indexed(self.images.all.len(), |i| {
            let i = &self.images.all[i];
            rotate(&i.turn, at(i.cell as usize))[k]
        })
    }

    /// The gradient of `cells` with the boundary values `bvals`; `turned` is that of [`PointFit::turned`] for a component of a vector
    /// and empty for a scalar. Each cell sums its own terms in a fixed order: the bits do not depend on the number of threads.
    pub fn gradient(&self, geom: &FvGeometry, cells: &[f64], bvals: &[f64], turned: &[f64]) -> Vec<Vec3> {
        let mesh = &geom.mesh;
        let x = mesh.cell_centres();
        map_indexed(mesh.n_cells(), |c| {
            let mut b = [0.0; 3];
            let mut add = |d: Vec3, dphi: f64| vec3::axpy(&mut b, dphi / vec3::dot(d, d), d);
            for &o in self.of(c) {
                let o = o as usize;
                add(vec3::sub(x[o], x[c]), cells[o] - cells[c]);
            }
            for (k, i) in self.images.of(c).iter().enumerate() {
                let value = match turned {
                    [] => cells[i.cell as usize],
                    t => t[self.images.start[c] + k],
                };
                add(i.d, value - cells[c]);
            }
            for f in faces_ascending(mesh, c).filter(|&f| own_value(geom, f)) {
                add(geom.delta[f], bvals[f - geom.n_internal] - cells[c]);
            }
            for (v, on) in b.iter_mut().zip(geom.active) {
                if !on {
                    *v = 0.0;
                }
            }
            let [xx, xy, xz, yy, yz, zz] = self.inverse[c];
            [
                xx * b[0] + xy * b[1] + xz * b[2],
                xy * b[0] + yy * b[1] + yz * b[2],
                xz * b[0] + yz * b[1] + zz * b[2],
            ]
        })
    }
}
