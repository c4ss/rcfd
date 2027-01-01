//! Slopes of a cell field where the cells across the faces cannot carry them (F-1740, ADR 1796). At an edge of a body a
//! tetrahedron has two or three such cells, which can lie in one plane with it: a fit to them divides by rounding. These cells
//! are fitted to all cells that share a point with them, and get no slope in a direction that those do not carry either.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::symmetric_eigen;
use rcfd_fv::point_fit::neighbours;
use rcfd_mesh::Mesh;

/// The least spread of the cells around a cell that carries a slope: the least over the largest of the main values of
/// `sum d d^T / |d|^2`, `d` the way to each of them.
pub const SPREAD: f64 = 0.01;

/// The main values of the cells `around` cell `c` and their directions (columns).
fn main_values(mesh: &Mesh, c: usize, around: &[usize]) -> ([f64; 3], [[f64; 3]; 3]) {
    let centre = mesh.cell_centres();
    let mut m = [[0.0; 3]; 3];
    for &o in around {
        let d = vec3::sub(centre[o], centre[c]);
        let w = 1.0 / vec3::dot(d, d);
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += w * d[i] * d[j];
            }
        }
    }
    symmetric_eigen(m)
}

/// The slope in cell `c` from the cells around it, as a sum of `weight (value there - value in c)`.
#[derive(Debug, Clone)]
pub struct Fit {
    /// The cell.
    pub cell: usize,
    /// The cells around it with their weights.
    pub weights: Vec<(usize, Vec3)>,
}

impl Fit {
    fn new(mesh: &Mesh, c: usize) -> Fit {
        let around: Vec<usize> = neighbours(mesh, c).into_iter().map(|o| o as usize).collect();
        let (value, way) = main_values(mesh, c, &around);
        let most = value.iter().copied().fold(0.0, f64::max);
        let carried = |k: &usize| value[*k] > 0.0 && value[*k] >= SPREAD * most;
        let centre = mesh.cell_centres();
        let weight = |o: usize| {
            let d = vec3::sub(centre[o], centre[c]);
            let mut w = vec3::ZERO;
            for k in (0..3).filter(carried) {
                let e = [way[0][k], way[1][k], way[2][k]];
                w = vec3::add(w, vec3::scale(e, vec3::dot(e, d) / (vec3::dot(d, d) * value[k])));
            }
            w
        };
        Fit {
            cell: c,
            weights: around.iter().map(|&o| (o, weight(o))).collect(),
        }
    }

    /// The slope of the field `values`.
    pub fn slope(&self, values: &[f64]) -> Vec3 {
        let own = values[self.cell];
        self.weights
            .iter()
            .fold(vec3::ZERO, |g, (o, w)| vec3::add(g, vec3::scale(*w, values[*o] - own)))
    }
}

/// The fits of the cells of `mesh` whose face neighbours are spread less than [`SPREAD`], in the order of the cells. An axis in
/// which all cell centres are at one place, as in a mesh of one layer, does not count.
pub fn poorly_surrounded(mesh: &Mesh) -> Vec<Fit> {
    let centre = mesh.cell_centres();
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in centre {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    let size = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
    let flat = [0, 1, 2].map(|k| hi[k] - lo[k] <= 1e-9 * size);
    let poor = |c: &usize| {
        // the value of a flat axis stays in its place, since nothing couples it to the others
        let (value, _) = main_values(mesh, *c, &mesh.cell_neighbours(*c));
        let live = || (0..3).filter(|&k| !flat[k]).map(|k| value[k]);
        live().fold(f64::INFINITY, f64::min) < SPREAD * live().fold(0.0, f64::max)
    };
    (0..mesh.n_cells()).filter(poor).map(|c| Fit::new(mesh, c)).collect()
}
