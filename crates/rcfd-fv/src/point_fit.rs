//! The least-squares gradient of `linear_upwind` over all cells that share a point with a cell
//! (`solver.linear_upwind_gradient = "point_neighbours"`, F-1570, ADR 1670 amendment 3). On tetrahedra the fit to the four cells
//! across the faces lets waves of the convection grow (Haider, Croisille, Courbet, Numer. Math. 113 (2009), Sec. 4.5).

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

/// The point neighbours of every cell and the inverse matrix of its fit.
#[derive(Debug, Clone)]
pub struct PointFit {
    near: Arc<Neighbours>,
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
            near,
            inverse: Vec::new(),
        };
        fit.inverse = map_indexed(mesh.n_cells(), |c| {
            let x = mesh.cell_centres();
            let mut s = Sums::default();
            for &o in fit.of(c) {
                s.add(vec3::sub(x[o as usize], x[c]), 0.0);
            }
            for f in faces_ascending(mesh, c) {
                if f >= geom.n_internal && !geom.empty[f] {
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
        size_of_val(&self.near.start[..]) + size_of_val(&self.near.cells[..]) + size_of_val(&self.inverse[..])
    }

    /// The gradient of `cells` with the boundary values `bvals`; `partner` as in [`crate::gradient::least_squares_partner`].
    /// Each cell sums its own terms in a fixed order: the bits do not depend on the number of threads.
    pub fn gradient(
        &self,
        geom: &FvGeometry,
        cells: &[f64],
        bvals: &[f64],
        partner: &[(usize, Vec3, f64)],
    ) -> Vec<Vec3> {
        let mesh = &geom.mesh;
        let x = mesh.cell_centres();
        map_indexed(mesh.n_cells(), |c| {
            let at_partner = |f: usize| {
                let k = partner.binary_search_by_key(&(f - geom.n_internal), |p| p.0).ok()?;
                Some((partner[k].1, partner[k].2))
            };
            let boundary = || faces_ascending(mesh, c).filter(|&f| f >= geom.n_internal);
            if !partner.is_empty() && boundary().any(|f| at_partner(f).is_some()) {
                // the partner cell stands elsewhere than the face the stored matrix was formed with
                let mut s = Sums::default();
                for &o in self.of(c) {
                    let o = o as usize;
                    s.add(vec3::sub(x[o], x[c]), cells[o] - cells[c]);
                }
                for f in boundary() {
                    if let Some((d, v)) = at_partner(f) {
                        s.add(d, v - cells[c]);
                    } else if !geom.empty[f] {
                        s.add(geom.delta[f], bvals[f - geom.n_internal] - cells[c]);
                    }
                }
                return solve_masked(s.mat, s.rhs, geom.active);
            }
            let mut b = [0.0; 3];
            let mut add = |d: Vec3, dphi: f64| vec3::axpy(&mut b, dphi / vec3::dot(d, d), d);
            for &o in self.of(c) {
                let o = o as usize;
                add(vec3::sub(x[o], x[c]), cells[o] - cells[c]);
            }
            for f in boundary() {
                if !geom.empty[f] {
                    add(geom.delta[f], bvals[f - geom.n_internal] - cells[c]);
                }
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
