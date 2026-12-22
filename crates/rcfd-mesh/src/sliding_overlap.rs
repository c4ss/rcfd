//! The overlap of the interface faces of two joined meshes of one sliding pair (F-1258, ADR 1340 D1).
//!
//! The stator does not move, so in its frame every interface face, old or new, is a part of one stator face. In the chart (angle
//! about the axis, axial position) a new face is laid over the old ones, and each old face gets the fraction of the new one that it
//! covers. Only old faces at the same stator cell can overlap a new face, so no search is needed.

use crate::mesh::Mesh;
use crate::non_conformal::{clip_polygon, shoelace};
use rcfd_core::vec3::{self, Vec3};
use std::collections::HashMap;
use std::f64::consts::PI;

/// One interface face: its index in the mesh and its stator cell. Of a wrap pair of a sector it is the stator copy.
pub type InterfaceFace = (usize, usize);

/// For every face of `new`, the faces of `old` (positions in the list) that it overlaps, with the fractions of its area; they sum
/// to one, and the list is empty when no old face overlaps it. `axis` is a unit vector.
pub fn overlap_means(
    old: (&Mesh, &[InterfaceFace]),
    new: (&Mesh, &[InterfaceFace]),
    origin: Vec3,
    axis: Vec3,
) -> Vec<Vec<(usize, f64)>> {
    let frame = Frame::new(origin, axis);
    let mut at_cell: HashMap<usize, Vec<usize>> = HashMap::new();
    for (k, &(_, cell)) in old.1.iter().enumerate() {
        at_cell.entry(cell).or_default().push(k);
    }
    new.1
        .iter()
        .map(|&(f, cell)| {
            let start = frame.angle(new.0.points()[new.0.face_points(f)[0]]);
            let face = frame.polygon(new.0, f, start);
            let mut parts: Vec<(usize, f64)> = at_cell
                .get(&cell)
                .into_iter()
                .flatten()
                .map(|&k| {
                    let part = clip_polygon(&face, &frame.polygon(old.0, old.1[k].0, start));
                    (k, if part.len() < 3 { 0.0 } else { shoelace(&part) })
                })
                .filter(|x| x.1 > 0.0)
                .collect();
            let area: f64 = parts.iter().map(|x| x.1).sum();
            parts.iter_mut().for_each(|x| x.1 /= area);
            parts
        })
        .collect()
}

/// Angle and axial position about an axis.
struct Frame {
    origin: Vec3,
    axes: [Vec3; 3],
}

impl Frame {
    fn new(origin: Vec3, axis: Vec3) -> Frame {
        let k = (0..3)
            .min_by(|&a, &b| axis[a].abs().total_cmp(&axis[b].abs()))
            .unwrap_or(0);
        let mut e = vec3::ZERO;
        e[k] = 1.0;
        let e1 = vec3::unit(vec3::cross(axis, e));
        Frame {
            origin,
            axes: [e1, vec3::cross(axis, e1), axis],
        }
    }

    fn angle(&self, p: Vec3) -> f64 {
        let d = vec3::sub(p, self.origin);
        vec3::dot(d, self.axes[1]).atan2(vec3::dot(d, self.axes[0]))
    }

    /// The face `f` counter-clockwise in the chart, its angles from `start` and within half a turn of it.
    fn polygon(&self, m: &Mesh, f: usize, start: f64) -> Vec<[f64; 2]> {
        let mut v: Vec<[f64; 2]> = m
            .face_points(f)
            .iter()
            .map(|&i| {
                let p = m.points()[i];
                let a = self.angle(p) - start;
                let z = vec3::dot(vec3::sub(p, self.origin), self.axes[2]);
                [a - 2.0 * PI * (a / (2.0 * PI)).round(), z]
            })
            .collect();
        if shoelace(&v) < 0.0 {
            v.reverse();
        }
        v
    }
}
