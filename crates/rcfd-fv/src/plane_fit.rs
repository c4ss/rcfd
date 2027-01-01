//! The value of a symmetry plane at the centre of its face (F-1762, ADR 1818; opt-in).
//!
//! A symmetry plane gives its face the value of the cell, which holds at the foot point `x_P + dn n` of the cell centre on the plane.
//! On tetrahedra the centre of the face lies aside of it by `e = x_f - x_P - dn n`. The change over that way is `G e` with a
//! least-squares gradient `G` of the cell in which the plane counts with its foot point, so that the value of the face never enters
//! the gradient it is made from. That is a fixed sum over the neighbours of the cell:
//!
//! ```text
//! phi_f = phi_P + sum_j w_j (phi_j - phi_P),    sum_j |w_j| <= 1
//! ```
//!
//! The bound keeps the face no further from its cell than the furthest neighbour. Without it, slivers at layers that turn a corner
//! multiply the differences by some ten (ADR 1818 D4).

use crate::bc::Bc;
use crate::geometry::FvGeometry;
use crate::gradient::solve_masked;
use rcfd_core::vec3::{self, Vec3};

/// Where the other value of a [`Term`] comes from.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Place {
    /// A cell across an internal face.
    Cell(usize),
    /// A boundary face: its patch, its place in the patch and its index in the mesh.
    Face(usize, usize, usize),
}

/// One neighbour of the sum.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Term {
    pub(crate) from: Place,
    pub(crate) w: f64,
}

/// One face on a symmetry plane.
#[derive(Debug, Clone)]
pub(crate) struct PlaneFace {
    /// Index `f - n_internal`.
    pub(crate) i: usize,
    /// The cell of the face.
    pub(crate) cell: usize,
    pub(crate) normal: Vec3,
    pub(crate) terms: Vec<Term>,
    /// Sum of the absolute weights before the bound.
    sum: f64,
}

/// The faces of the symmetry planes of one field, with the weights of their sums.
#[derive(Debug, Clone)]
pub struct PlaneFit {
    pub(crate) faces: Vec<PlaneFace>,
}

/// The conditions whose value holds at the foot point and not at the centre of the face.
fn at_the_foot(bc: &dyn Bc) -> bool {
    matches!(
        bc.type_name(),
        "symmetry" | "zeroGradient" | "fixedGradient" | "shear" | "partialSlip"
    )
}

impl PlaneFit {
    /// The sums for the patches `planes` of a field with the conditions `bcs`.
    pub(crate) fn new(geom: &FvGeometry, bcs: &[Box<dyn Bc>], planes: &[usize]) -> PlaneFit {
        let mesh = &geom.mesh;
        let (own, nei, nb) = (mesh.owner(), mesh.neighbour(), geom.n_internal);
        let mut place = vec![(0, 0); mesh.n_boundary_faces()];
        for (pi, p) in mesh.patches().iter().enumerate() {
            for (local, f) in p.faces().enumerate() {
                place[f - nb] = (pi, local);
            }
        }
        let foot = |f: usize| vec3::scale(geom.normal(f), geom.dn[f - nb]);
        let of = planes.iter().flat_map(|&pi| mesh.patches()[pi].faces());
        let faces = of.filter(|&f| !geom.empty[f]).map(|f| {
            let c = own[f];
            let aside = vec3::sub(geom.delta[f], foot(f));
            let mut mat = [[0.0; 3]; 3];
            let mut rows: Vec<(usize, Place, Vec3)> = Vec::new();
            for &g in mesh.cell_faces(c).iter().filter(|&&g| !geom.empty[g]) {
                let (from, d) = if g >= nb {
                    let (pi, local) = place[g - nb];
                    let d = if at_the_foot(bcs[pi].as_ref()) {
                        foot(g)
                    } else {
                        geom.delta[g]
                    };
                    (Place::Face(pi, local, g), d)
                } else if own[g] == c {
                    (Place::Cell(nei[g]), geom.delta[g])
                } else {
                    (Place::Cell(own[g]), vec3::scale(geom.delta[g], -1.0))
                };
                let w = 1.0 / vec3::dot(d, d);
                for i in 0..3 {
                    for j in 0..3 {
                        mat[i][j] += w * d[i] * d[j];
                    }
                }
                rows.push((g, from, vec3::scale(d, w)));
            }
            let along = solve_masked(mat, aside, geom.active);
            // the face's own plane changes the normal part only, which the face does not have
            let others = rows.iter().filter(|r| r.0 != f);
            let mut terms: Vec<Term> = others
                .map(|&(_, from, d)| Term {
                    from,
                    w: vec3::dot(along, d),
                })
                .collect();
            let sum: f64 = terms.iter().map(|t| t.w.abs()).sum();
            if !sum.is_finite() {
                terms.clear();
            } else if sum > 1.0 {
                terms.iter_mut().for_each(|t| t.w /= sum);
            }
            PlaneFace {
                i: f - nb,
                cell: c,
                normal: geom.normal(f),
                terms,
                sum,
            }
        });
        PlaneFit { faces: faces.collect() }
    }

    /// Per face of the planes, its index `f - n_internal` and the sum of the absolute weights before the bound: above 1 the bound
    /// acts, and a linear change is not exact there.
    pub fn sums(&self) -> impl Iterator<Item = (usize, f64)> + '_ {
        self.faces.iter().map(|f| (f.i, f.sum))
    }
}
