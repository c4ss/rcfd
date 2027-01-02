//! F-1651 (ADR 1732 amendment 1): how much of its shape a second-order cell keeps where its edges are curved.
//!
//! At a point let `T = J W^-1`, `W` the Jacobian of the ideal cell (the regular tetrahedron, the cube, the prism over an
//! equilateral triangle as high as its side), and `q = 3 (det T)^(2/3) / |T|^2`: the geometric over the arithmetic mean of the
//! squared singular values of `T`, 1 for a scaled and turned ideal cell and 0 for a flat one. The shape kept is `q` of the
//! cell over `q` of the same cell with straight edges at the same point (A3).

use crate::element::element_for;
use crate::mesh::{ElementKind, SolidMesh};
use rcfd_core::vec3::Vec3;

type M3 = [[f64; 3]; 3];

/// The point of a second-order cell where it keeps the least of its shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvedCell {
    /// Global element index.
    pub element: usize,
    /// The position of the point.
    pub x: Vec3,
    /// `det J` there.
    pub det_j: f64,
    /// The shape kept: 1 for a cell with straight edges, 0 where `det J <= 0`.
    pub shape_kept: f64,
}

/// For each second-order solid cell the worst point of its stiffness and its mass rule: the least shape kept, and among
/// points without a volume the least `det J`.
pub fn worst_points(mesh: &SolidMesh) -> Vec<CurvedCell> {
    let mut out = Vec::new();
    for element in 0..mesh.n_elements() {
        let kind = mesh.element_kind(element);
        if !matches!(kind, ElementKind::Tet10 | ElementKind::Hex20 | ElementKind::Wedge15) {
            continue;
        }
        let x: Vec<Vec3> = mesh.element_nodes(element).iter().map(|&n| mesh.nodes()[n]).collect();
        let mut straight = x.clone();
        for (k, &[a, b]) in kind.edges().iter().enumerate() {
            straight[kind.corners() + k] = std::array::from_fn(|i| 0.5 * (x[a][i] + x[b][i]));
        }
        let ideal = ideal_inverse(kind);
        let of = element_for(kind);
        let mut worst: Option<CurvedCell> = None;
        for rule in [of.stiffness_rule(), of.mass_rule()] {
            for &xi in rule.points() {
                let dn = of.shape_derivatives(xi);
                let j = jacobian(&x, &dn);
                let det_j = det(&j);
                let shape_kept = if det_j > 0.0 {
                    let flat = shape(&jacobian(&straight, &dn), &ideal);
                    // a cell that has no volume here with straight edges either has lost nothing by the curving
                    if flat > 0.0 {
                        shape(&j, &ideal) / flat
                    } else {
                        1.0
                    }
                } else {
                    0.0
                };
                let worse = worst.map_or(true, |w: CurvedCell| {
                    shape_kept < w.shape_kept || (shape_kept == 0.0 && w.shape_kept == 0.0 && det_j < w.det_j)
                });
                if worse {
                    let n = of.shape_functions(xi);
                    let at = std::array::from_fn(|i| n.iter().zip(&x).map(|(n, p)| n * p[i]).sum());
                    worst = Some(CurvedCell {
                        element,
                        x: at,
                        det_j,
                        shape_kept,
                    });
                }
            }
        }
        out.extend(worst);
    }
    out
}

fn jacobian(x: &[Vec3], dn: &[[f64; 3]]) -> M3 {
    let mut j = [[0.0; 3]; 3];
    for (p, d) in x.iter().zip(dn) {
        for r in 0..3 {
            for c in 0..3 {
                j[r][c] += p[r] * d[c];
            }
        }
    }
    j
}

fn det(j: &M3) -> f64 {
    j[0][0] * (j[1][1] * j[2][2] - j[1][2] * j[2][1]) - j[0][1] * (j[1][0] * j[2][2] - j[1][2] * j[2][0])
        + j[0][2] * (j[1][0] * j[2][1] - j[1][1] * j[2][0])
}

/// `W^-1` of the ideal cell of unit side; `W` is upper triangular in the reference axes of every kind.
fn ideal_inverse(kind: ElementKind) -> M3 {
    let (s3, s6) = (3.0f64.sqrt(), 6.0f64.sqrt());
    match kind {
        // edges (1, 0, 0), (1/2, sqrt 3/2, 0), (1/2, sqrt 3/6, sqrt 6/3)
        ElementKind::Tet10 => [
            [1.0, -1.0 / s3, -1.0 / s6],
            [0.0, 2.0 / s3, -1.0 / s6],
            [0.0, 0.0, 3.0 / s6],
        ],
        // the triangle of the tetrahedron, and the axis from -1 to 1
        ElementKind::Wedge15 => [[1.0, -1.0 / s3, 0.0], [0.0, 2.0 / s3, 0.0], [0.0, 0.0, 2.0]],
        _ => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// `q` of the module's head; 0 where `det J <= 0`.
fn shape(j: &M3, ideal_inverse: &M3) -> f64 {
    let t: M3 = std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| j[r][k] * ideal_inverse[k][c]).sum()));
    let d = det(&t);
    if d <= 0.0 {
        return 0.0;
    }
    3.0 * d.powf(2.0 / 3.0) / t.iter().flatten().map(|v| v * v).sum::<f64>()
}
