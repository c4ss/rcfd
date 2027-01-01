//! The flow through a cut from the fluxes through the faces (F-1768, ADR 1824). What goes through the piece of plane in a cell
//! also goes out through the faces of the part of the cell behind the plane, so the solver's own balance holds from cut to cut.
//! The velocities of the cells, summed over the same cut, miss that balance by a little.

use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::Mesh;
use std::collections::BTreeSet;

/// A point nearer to the plane than this part of the mesh's size lies after it, so that a face in the plane counts once.
const ON: f64 = 1e-10;

/// The flow along `normal` through the pieces of the plane at `place` in `cells`, from the flux `phi` through each face of
/// `mesh`, positive from the owner out. A flux is taken as spread evenly over its face. The unit is that of `phi`.
pub fn through(mesh: &Mesh, phi: &[f64], (place, normal): (Vec3, Vec3), cells: &[usize]) -> f64 {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in mesh.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let on = ON * vec3::norm(vec3::sub(hi, lo));
    let n = vec3::scale(normal, 1.0 / vec3::norm(normal));
    let height = |p: Vec3| {
        let h = vec3::dot(vec3::sub(p, place), n);
        if h.abs() <= on {
            0.0
        } else {
            h
        }
    };
    let mut all: BTreeSet<usize> = cells.iter().copied().collect();
    for &c in cells {
        for &f in mesh.cell_faces(c) {
            if f < mesh.n_internal_faces() && mesh.face_points(f).iter().all(|p| height(mesh.points()[*p]) == 0.0) {
                all.extend([mesh.owner()[f], mesh.neighbour()[f]]);
            }
        }
    }
    let mut sum = 0.0;
    for c in all {
        let before = height(mesh.cell_centres()[c]) < 0.0;
        for &f in mesh.cell_faces(c) {
            let out = if mesh.owner()[f] == c { phi[f] } else { -phi[f] };
            let share = after(mesh, f, height);
            sum += if before { share * out } else { (share - 1.0) * out };
        }
    }
    sum
}

/// The part of the area of face `f` that lies after the plane, where `height` is not negative.
fn after(mesh: &Mesh, f: usize, height: impl Fn(Vec3) -> f64) -> f64 {
    let corner: Vec<(Vec3, f64)> = mesh
        .face_points(f)
        .iter()
        .map(|p| (mesh.points()[*p], height(mesh.points()[*p])))
        .collect();
    if corner.iter().all(|c| c.1 >= 0.0) {
        return 1.0;
    }
    if corner.iter().all(|c| c.1 <= 0.0) {
        return 0.0;
    }
    let mut part = Vec::with_capacity(corner.len() + 2);
    for (i, &(p, h)) in corner.iter().enumerate() {
        let (q, g) = corner[(i + 1) % corner.len()];
        if h >= 0.0 {
            part.push(p);
        }
        if (h < 0.0) != (g < 0.0) {
            part.push(vec3::add(p, vec3::scale(vec3::sub(q, p), h / (h - g))));
        }
    }
    let mut area = vec3::ZERO;
    for t in part.windows(2).skip(1) {
        let side = |p: Vec3| vec3::sub(p, part[0]);
        area = vec3::add(area, vec3::scale(vec3::cross(side(t[0]), side(t[1])), 0.5));
    }
    let whole = mesh.face_area_vectors()[f];
    vec3::dot(area, whole) / vec3::dot(whole, whole)
}
