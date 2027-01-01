//! Where a cell of one mesh looks in another mesh of the same body: at the point with its own distance from the wall (F-1821,
//! ADR 1877 D2).
//!
//! On a curved wall two meshes have different chords, and the gap between them can be many times the first layer. By position alone
//! a cell of the finer mesh then falls into a layer far from its own, or outside the mesh. So each point moves along the gradient of
//! the old mesh's wall distance until the distances agree. On a flat wall it stays where it is.

use crate::interpolate::{InterpMode, Interpolator};
use rcfd_core::vec3::{dot, norm, sub, Vec3};
use rcfd_core::{Error, Result};
use rcfd_mesh::Mesh;

/// Rounds of moving and looking for the nearest cell again. One is exact within the facet of a wall, the others follow a change of
/// the cell.
const ROUNDS: usize = 4;
/// Distances that agree within this part of the distance are equal.
const EQUAL: f64 = 1e-9;
/// Below this slope of the wall distance (between two walls) there is no direction to move in.
const FLAT: f64 = 0.5;

/// Moves the points of `map` to their own wall distance. `of_source` and `of_target` are the distances of the cell centres.
/// Returns the largest move. `map` is one of [`Interpolator::near_first`], whose gradient holds across thin layers.
pub fn by_wall_distance(
    map: &mut Interpolator,
    src: &Mesh,
    tgt: &Mesh,
    of_source: &[f64],
    of_target: &[f64],
) -> Result<f64> {
    if of_source.len() != src.n_cells() || of_target.len() != tgt.n_cells() {
        return Err(Error::Mesh("one wall distance per cell is needed".into()));
    }
    let (sc, slope) = (src.cell_centres(), map.gradient(of_source));
    for _ in 0..ROUNDS {
        map.move_points(|i, s, p| {
            let long = norm(slope[s]);
            if long < FLAT {
                return p;
            }
            // a distance from a wall grows by 1 per metre away from it
            let away = slope[s].map(|x| x / long);
            let missing = of_target[i] - (of_source[s] + dot(away, sub(p, sc[s])));
            if missing.abs() <= EQUAL * of_target[i] {
                return p;
            }
            [0, 1, 2].map(|k| p[k] + missing * away[k])
        });
    }
    let moved = map.points().iter().zip(tgt.cell_centres());
    Ok(moved.map(|(p, c)| norm(sub(*p, *c))).fold(0.0, f64::max))
}

/// Carries a field that grows like `1 / d^2` towards the wall, as omega does: the product with `d^2` is carried, which stays finite
/// and positive.
pub fn inverse_square(map: &Interpolator, values: &[f64], of_source: &[f64], of_target: &[f64]) -> Result<Vec<f64>> {
    let product: Vec<f64> = values.iter().zip(of_source).map(|(v, d)| v * d * d).collect();
    let carried = map.scalar(&product, InterpMode::NonConservative)?;
    Ok(carried.iter().zip(of_target).map(|(v, d)| v / (d * d)).collect())
}

/// The target cells whose point lies beyond a boundary face of its source cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outside {
    /// Their number.
    pub cells: usize,
    /// The largest distance beyond the face.
    pub farthest: f64,
}

/// Counts the points of `map` outside the source mesh.
pub fn outside(map: &Interpolator, src: &Mesh) -> Outside {
    let (centre, area, volume) = (src.face_centres(), src.face_area_vectors(), src.cell_volumes());
    let mut faces: Vec<Vec<(Vec3, Vec3)>> = vec![Vec::new(); src.n_cells()];
    for f in src.n_internal_faces()..src.n_faces() {
        let a = norm(area[f]);
        if a > 0.0 {
            faces[src.owner()[f]].push((centre[f], area[f].map(|x| x / a)));
        }
    }
    let mut out = Outside {
        cells: 0,
        farthest: 0.0,
    };
    for (p, &s) in map.points().iter().zip(map.nearest_cells()) {
        let beyond = faces[s].iter().map(|(c, n)| dot(sub(*p, *c), *n)).fold(0.0, f64::max);
        if beyond > 1e-6 * volume[s].cbrt() {
            out.cells += 1;
            out.farthest = out.farthest.max(beyond);
        }
    }
    out
}
