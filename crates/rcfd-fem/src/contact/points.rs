//! The points at which a contact on second-order faces is summed (F-1667, ADR 1749).
//!
//! The nine points of the load rule of a triangle are those of a square with one side pressed into a corner, so they lie
//! closer to that corner. Where the faces of the two bodies do not match, the gap has a kink inside a face, and the pressure at
//! single nodes then depends on which corner comes first. The 12 points here treat the three corners alike.

use crate::error::Result;
use crate::loads::face_rule;

/// The sets of three points, `(t, t)` and its images under an exchange of the corners, with their weight.
const THREE: [[f64; 2]; 2] = [
    [0.24928674517089852, 0.05839313786319935],
    [0.06308901449150467, 0.025422453185105165],
];
/// The set of six, `(p, q)` and its images, with their weight. All seven numbers are solved from the integrals of the
/// monomials up to degree 6 over the triangle.
const SIX: [f64; 3] = [0.05314504984480889, 0.3103524510337936, 0.041425537809181075];

/// The points of a contactor face with `n_nodes` nodes and their weights on the reference face: the load rule, or with
/// `symmetric` on a triangle 12 points that treat the corners alike, exact up to degree 6. The points of a quadrilateral do so
/// already.
pub fn rule(n_nodes: usize, symmetric: bool) -> Result<Vec<([f64; 2], f64)>> {
    if !(symmetric && n_nodes == 6) {
        return face_rule(n_nodes);
    }
    let mut out = Vec::with_capacity(12);
    for [t, w] in THREE {
        out.extend([[t, t], [1.0 - 2.0 * t, t], [t, 1.0 - 2.0 * t]].map(|at| (at, w)));
    }
    let [p, q, w] = SIX;
    let r = 1.0 - p - q;
    out.extend([[p, q], [q, p], [p, r], [r, p], [q, r], [r, q]].map(|at| (at, w)));
    Ok(out)
}
