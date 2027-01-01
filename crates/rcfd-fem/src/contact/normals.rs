//! F-1744 (ADR 1800): the normal of a surface of flat faces as a field without jumps. A face on a round surface leans against
//! it. A contact that presses and slides by the normals of the single faces then rides up on them, and friction holds too much.

use super::*;
use crate::shell3_curvature::least_squares_n;
use std::collections::BTreeSet;

/// Faces that meet at a node under a smaller angle than this belong to one round surface: 30 degrees, its cosine.
const ROUND: f64 = 0.866_025_403_784_438_6;

/// The faces round a node, with their unit normals there.
type Round = BTreeMap<usize, Vec<(usize, Vec3)>>;

/// The normal at each corner of each face: that of the quadratic surface through the node that comes nearest to the nodes
/// round it, or, where it does not follow from them, the mean of the faces. Only faces that lean against this one by less
/// than [`ROUND`] count, so that an edge inside a surface stays an edge.
///
/// The mean alone leans on irregular cells: on a round surface by a tenth of what the faces do, the quadratic one by a
/// hundredth, and with cells of half the size by an eighth of that.
pub(super) fn of(reference: &[Vec3], faces: &[TargetFace]) -> Vec<Vec<Vec3>> {
    let mut round = Round::new();
    for (k, f) in faces.iter().enumerate() {
        for i in 0..f.shape.corners() {
            let n = corner(reference, f, i);
            round.entry(f.nodes[i]).or_default().push((k, n.map(|c| c / norm(n))));
        }
    }
    let of_face = |f: &TargetFace| {
        let at = |i| {
            let n = corner(reference, f, i);
            at_node(reference, faces, &round, f.nodes[i], n.map(|c| c / norm(n)))
        };
        (0..f.shape.corners()).map(at).collect()
    };
    faces.iter().map(of_face).collect()
}

/// The normal of face `f` at its corner `i` with the weight `sin(a) / (|p| |q|)` for a mean, `a` the angle between the edges
/// `p` and `q` there. On a sphere that mean is exact.
fn corner(reference: &[Vec3], f: &TargetFace, i: usize) -> Vec3 {
    let k = f.shape.corners();
    let x = reference[f.nodes[i]];
    let p = sub(reference[f.nodes[(i + 1) % k]], x);
    let q = sub(reference[f.nodes[(i + k - 1) % k]], x);
    cross(p, q).map(|c| c / (dot(p, p) * dot(q, q)))
}

/// The normal at `node` for the face with the normal `own` there.
fn at_node(reference: &[Vec3], faces: &[TargetFace], round: &Round, node: usize, own: Vec3) -> Vec3 {
    let near = |n: usize| round[&n].iter().filter(|(_, m)| dot(*m, own) > ROUND);
    let corners = |k: usize| faces[k].nodes[..faces[k].shape.corners()].iter().copied();
    let mut sum = [0.0; 3];
    for &(k, _) in near(node) {
        let i = corners(k).position(|n| n == node).expect("a face round the node");
        let w = corner(reference, &faces[k], i);
        (0..3).for_each(|c| sum[c] += w[c]);
    }
    let mean = sum.map(|c| c / norm(sum));
    let mut ring: BTreeSet<usize> = near(node).flat_map(|&(k, _)| corners(k)).collect();
    let next: Vec<&(usize, Vec3)> = ring.iter().flat_map(|&n| near(n)).collect();
    let spread = next.iter().map(|(_, m)| dot(*m, mean)).fold(1.0, f64::min);
    if ring.len() < 7 {
        // at the outline: one row more
        ring = next.iter().flat_map(|&&(k, _)| corners(k)).collect();
    }
    ring.remove(&node);
    let fitted = quadratic(reference, node, &ring, mean);
    // it leans no more than the faces up to the next nodes, else the nodes do not lie on a smooth surface
    fitted.filter(|n| dot(*n, mean) >= spread).unwrap_or(mean)
}

/// The normal at `node` of `w = a u + b v + c u^2 + d u v + e v^2`, with `w` along `mean`, nearest to the nodes `ring`, each
/// with the weight of one over its distance.
fn quadratic(reference: &[Vec3], node: usize, ring: &BTreeSet<usize>, mean: Vec3) -> Option<Vec3> {
    let least = (0..3).min_by(|&a, &b| mean[a].abs().total_cmp(&mean[b].abs()))?;
    let mut axis = [0.0; 3];
    axis[least] = 1.0;
    let s = cross(mean, axis);
    let s = s.map(|c| c / norm(s));
    let t = cross(mean, s);
    let to: Vec<Vec3> = ring.iter().map(|&n| sub(reference[n], reference[node])).collect();
    let size = to.iter().map(|d| norm(*d)).fold(0.0, f64::max);
    let row = |d: &Vec3| {
        let (u, v, w) = (dot(*d, s) / size, dot(*d, t) / size, size / norm(*d));
        [u, v, u * u, u * v, v * v].map(|x| w * x)
    };
    let height = |d: &Vec3| dot(*d, mean) / norm(*d);
    let c = least_squares_n(to.iter().map(row).collect(), to.iter().map(height).collect())?;
    let n = [0, 1, 2].map(|k| mean[k] - c[0] * s[k] - c[1] * t[k]);
    Some(n.map(|x| x / norm(n)))
}

/// `kin` with the normal of the round surface at its place on the target, from those `normals` at the corners, in the place of
/// that of the face. The gap stays.
pub(super) fn turned(mut kin: Kin, normals: &[Vec<Vec3>]) -> Kin {
    let Some(at) = kin.index.and_then(|i| normals.get(i)) else {
        return kin;
    };
    let Ok((shape, _)) = face_shape_functions(at.len(), kin.local) else {
        return kin;
    };
    let mut sum = [0.0; 3];
    for (n, w) in at.iter().zip(&shape) {
        (0..3).for_each(|k| sum[k] += w * n[k]);
    }
    let normal = sum.map(|c| c / norm(sum));
    // the face may have its normal the other way round
    let sign = if dot(normal, kin.normal) < 0.0 { -1.0 } else { 1.0 };
    let normal = normal.map(|c| sign * c);
    for g in kin.grad.chunks_exact_mut(3) {
        let share = dot([g[0], g[1], g[2]], kin.normal);
        (0..3).for_each(|k| g[k] = share * normal[k]);
    }
    kin.normal = normal;
    kin
}
