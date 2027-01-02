//! Joined ends of a piece: the two faces of a translational periodic pair treated as one inner face cut in two (F-1831, ADR
//! 1887 D5). The operators take the partner's value of the pass before; what they leave out against an inner face is added here:
//! the partner cell as the point of a gradient, the explicit parts of convection and diffusion, and the partner's share in the
//! sums that relaxation and SIMPLEC form.

use crate::convection::ConvScheme;
use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::gradient::{least_squares_partner, limiter_joined, Limiter};
use crate::simple::normalised_residual_csr;
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::{bicgstab, cg, Amg, AmgSettings, CsrMatrix, Ilu0, SolveControl, SolveStats};

/// One side of a pair.
#[derive(Debug, Clone, Copy)]
pub struct SeamFace {
    /// The face and its partner.
    pub f: usize,
    /// The partner face.
    pub g: usize,
    /// Cell of the face.
    pub own: usize,
    /// Cell of the partner face.
    pub other: usize,
    /// Interpolation weight of `own`.
    pub w: f64,
    /// Diffusion coefficient of an inner face between the two cells.
    pub lap: f64,
    /// Whether this is the side that decides for both where the flow is upwind: the face of the lower index.
    pub first: bool,
    /// From the centre of `own` to that of `other`, across the seam.
    d: Vec3,
    /// From the centre of `own` to the face.
    to_face: Vec3,
    /// The face area less its part along `d`.
    k: Vec3,
}

/// Every face of the joined ends, both sides of each pair.
#[derive(Debug, Clone)]
pub struct Seam {
    /// By global face index.
    pub faces: Vec<SeamFace>,
    /// The points of the joined faces that are one point, each pair once.
    pub points: Vec<(usize, usize)>,
    /// Of every boundary face, its place in `faces`.
    place: Vec<Option<u32>>,
}

impl SeamFace {
    /// Whether the cell of the face is upwind for the flux `q` out of it. The two sides agree also where `q` is zero.
    pub fn out(&self, q: f64) -> bool {
        if self.first {
            q >= 0.0
        } else {
            q > 0.0
        }
    }

    /// The linear-upwind value at the face, for a flow out of `own` or into it.
    pub fn upwind_value(&self, out: bool, cells: &[f64], grad: &[Vec3]) -> f64 {
        let (c, to) = if out {
            (self.own, self.to_face)
        } else {
            (self.other, vec3::sub(self.to_face, self.d))
        };
        cells[c] + vec3::dot(grad[c], to)
    }

    /// The upwind cell for the flux `q` out of `own`.
    pub fn upwind(&self, q: f64) -> usize {
        if self.out(q) {
            self.own
        } else {
            self.other
        }
    }
}

impl Seam {
    /// The joined ends of `geom`; `None` without any. Turned pairs are an error.
    pub fn of(geom: &FvGeometry) -> Result<Option<Seam>, String> {
        let mesh = &geom.mesh;
        let (cc, fc, sf) = (mesh.cell_centres(), mesh.face_centres(), mesh.face_area_vectors());
        let mut faces = Vec::new();
        for (pi, p) in mesh.patches().iter().enumerate() {
            let Some(map) = &geom.periodic_partner[pi] else {
                continue;
            };
            if geom.periodic_rot[pi].is_some() {
                return Err(format!(
                    "patch '{}' is joined to its partner by a turn; a gas takes only ends joined by a shift",
                    p.name
                ));
            }
            for (f, &g) in p.faces().zip(map).filter(|(f, _)| !geom.empty[*f]) {
                let (own, other) = (mesh.owner()[f], mesh.owner()[g]);
                let to_face = vec3::sub(fc[f], cc[own]);
                let d = vec3::add(to_face, vec3::sub(cc[other], fc[g]));
                let (s, span) = (sf[f], geom.dn[f - geom.n_internal] + geom.dn[g - geom.n_internal]);
                faces.push(SeamFace {
                    f,
                    g,
                    own,
                    other,
                    w: geom.dn[g - geom.n_internal] / span,
                    lap: vec3::norm(s) / span,
                    first: f < g,
                    d,
                    to_face,
                    k: vec3::sub(s, vec3::scale(d, vec3::dot(s, s) / vec3::dot(s, d))),
                });
            }
        }
        faces.sort_by_key(|e| e.f);
        let at = mesh.points();
        let mut points: Vec<(usize, usize)> = (faces.iter().filter(|e| e.first))
            .flat_map(|e| {
                let across = mesh.face_points(e.g);
                mesh.face_points(e.f).iter().map(move |&p| {
                    let image = vec3::add(at[p], vec3::sub(fc[e.g], fc[e.f]));
                    let far = |q: usize| vec3::norm(vec3::sub(at[q], image));
                    let nearest = across.iter().copied().min_by(|&a, &b| far(a).total_cmp(&far(b)));
                    (p, nearest.unwrap_or(p))
                })
            })
            .collect();
        points.sort_unstable();
        points.dedup();
        let mut place = vec![None; geom.dn.len()];
        for (k, e) in faces.iter().enumerate() {
            place[e.f - geom.n_internal] = Some(k as u32);
        }
        Ok((!faces.is_empty()).then_some(Seam { faces, points, place }))
    }

    /// The joined face with the boundary index `i`.
    pub fn at(&self, i: usize) -> Option<&SeamFace> {
        self.place[i].map(|k| &self.faces[k as usize])
    }

    /// Gives every joined face the value of the cell across in `bvals`, as an inner face has it for the range of a limiter.
    pub fn cells_across(&self, geom: &FvGeometry, cells: &[f64], bvals: &[f64]) -> Vec<f64> {
        let mut out = bvals.to_vec();
        for e in &self.faces {
            out[e.f - geom.n_internal] = cells[e.other];
        }
        out
    }

    /// Gives both faces of every pair the value between their two cells in `out`, which holds the faces from number `first` on.
    pub fn mean(&self, cells: &[f64], first: usize, out: &mut [f64]) {
        for e in &self.faces {
            out[e.f - first] = e.w * cells[e.own] + (1.0 - e.w) * cells[e.other];
        }
    }

    /// Gives the second face of every pair the flux of the first, turned round.
    pub fn same_flux(&self, flux: &mut [f64]) {
        for e in self.faces.iter().filter(|e| e.f < e.g) {
            flux[e.g] = -flux[e.f];
        }
    }

    /// The least-squares gradient with the partner cell as the point of every joined face.
    pub fn gradient(&self, geom: &FvGeometry, cells: &[f64], bvals: &[f64]) -> Vec<Vec3> {
        let points: Vec<(usize, Vec3, f64)> = (self.faces.iter())
            .map(|e| (e.f - geom.n_internal, e.d, cells[e.other]))
            .collect();
        least_squares_partner(geom, cells, bvals, &points)
    }

    /// Both explicit parts below: of the convection with the gradient `used`, of the diffusion with `grad`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_explicit(
        &self,
        b: &mut [f64],
        flux: &[f64],
        gamma: &[f64],
        cells: &[f64],
        scheme: ConvScheme,
        used: Option<&[Vec3]>,
        grad: Option<&[Vec3]>,
    ) {
        self.add_convection(b, flux, cells, scheme, used);
        if let Some(grad) = grad {
            self.add_diffusion(b, gamma, grad);
        }
    }

    /// Makes the explicit part of [`crate::convection::convection`] at the joined faces that of an inner face, where the scheme is
    /// linear upwind with the gradient `grad`. The other schemes keep what that operator gives a periodic face.
    pub fn add_convection(
        &self,
        b: &mut [f64],
        flux: &[f64],
        cells: &[f64],
        scheme: ConvScheme,
        grad: Option<&[Vec3]>,
    ) {
        let (ConvScheme::LinearUpwind, Some(grad)) = (scheme, grad) else {
            return;
        };
        for e in &self.faces {
            // the operator has taken the value between the two cells
            let central = e.w * cells[e.own] + (1.0 - e.w) * cells[e.other];
            b[e.own] -= flux[e.f] * (e.upwind_value(e.out(flux[e.f]), cells, grad) - central);
        }
    }

    /// The part of the diffusion across slanted cells.
    pub fn add_diffusion(&self, b: &mut [f64], gamma: &[f64], grad: &[Vec3]) {
        for e in &self.faces {
            let at = [0, 1, 2].map(|i| e.w * grad[e.own][i] + (1.0 - e.w) * grad[e.other][i]);
            b[e.own] += gamma[e.f] * vec3::dot(e.k, at);
        }
    }

    /// The matrix entry that the partner cell of every joined face would have: convection with `flux` and diffusion with `gamma`.
    pub fn links(&self, flux: &[f64], gamma: &[f64]) -> Vec<f64> {
        (self.faces.iter())
            .map(|e| flux[e.f].min(0.0) - gamma[e.f] * e.lap)
            .collect()
    }

    /// Adds the size of the entries `links` to the sums `off` over the rest of each row.
    pub fn add_off(&self, off: &mut [f64], links: &[f64]) {
        for (e, l) in self.faces.iter().zip(links) {
            off[e.own] += l.abs();
        }
    }

    /// Raises each diagonal to the sum over its row with the entries `links` counted, where it is smaller, and takes the rise off again
    /// with the values `old`. [`FvMatrix::relax`] after it does what it does where no cell lies across a seam.
    pub fn dominate(&self, m: &mut FvMatrix, old: &[f64], links: &[f64]) {
        let mut off = m.a.off_diag_abs_sum();
        self.add_off(&mut off, links);
        for (c, off) in off.into_iter().enumerate() {
            let rise = (off - m.a.diag[c]).max(0.0);
            m.b[c] += rise * old[c];
            m.a.diag[c] += rise;
        }
    }

    /// The matrix of `m` with the entries `links`, and the entries of its right-hand side without the partner values `old`.
    pub fn implicit(&self, m: &FvMatrix, links: &[f64], old: &[f64]) -> (CsrMatrix, Vec<f64>) {
        let extras: Vec<(usize, usize, f64)> = (self.faces.iter().zip(links))
            .map(|(e, &l)| (e.own, e.other, l))
            .collect();
        let mut b = m.b.clone();
        for (e, l) in self.faces.iter().zip(links) {
            b[e.own] += l * old[e.other];
        }
        (m.a.to_csr_with(&extras), b)
    }

    /// [`crate::simple::normalised_residual`] with the partner cells in the matrix.
    pub fn residual(&self, m: &FvMatrix, links: &[f64], x: &[f64]) -> f64 {
        let (a, b) = self.implicit(m, links, x);
        normalised_residual_csr(&a, &b, x)
    }

    /// Solves `m`, whose right-hand side holds the partner values of `x`, with the partner cells in the matrix. With the values of the
    /// pass before, heat and momentum would go along a short piece once per pass and no faster, whatever the relaxation.
    pub fn solve(&self, m: &FvMatrix, links: &[f64], x: &mut [f64], ctl: &SolveControl) -> SolveStats {
        let (a, b) = self.implicit(m, links, x);
        or_the_start(&a, &b, x, |x| bicgstab(&a, &b, x, &Ilu0::new(&a), ctl))
    }

    /// Solves `m` with the partner cells in the matrix for a change `x`, whose right-hand side knows no partner value.
    pub fn solve_change(&self, m: &FvMatrix, links: &[f64], x: &mut [f64], ctl: &SolveControl) -> SolveStats {
        let a = self.implicit(m, links, x).0;
        or_the_start(&a, &m.b, x, |x| {
            if m.a.is_symmetric() {
                cg(&a, &m.b, x, &Amg::new(&a, AmgSettings::default()), ctl)
            } else {
                bicgstab(&a, &m.b, x, &Ilu0::new(&a), ctl)
            }
        })
    }

    /// Largest sum of the fluxes of a pair over the largest flux through the joined faces.
    pub fn flux_gap(&self, flux: &[f64]) -> f64 {
        let most = self.faces.iter().fold(1e-300, |m: f64, e| m.max(flux[e.f].abs()));
        (self.faces.iter())
            .map(|e| (flux[e.f] + flux[e.g]).abs() / most)
            .fold(0.0, f64::max)
    }
}

/// Runs `solve`, and puts the start back where it ended without meeting a tolerance and its residual did not fall. From a settled state
/// only rounding is left to solve, and the steps can lead away from it by orders of magnitude. The residual is formed anew from `x`, as
/// that of the solver is an estimate. A start without a finite residual is not kept: what is wrong has to show.
fn or_the_start(a: &CsrMatrix, b: &[f64], x: &mut [f64], solve: impl FnOnce(&mut [f64]) -> SolveStats) -> SolveStats {
    let start = x.to_vec();
    let mut stats = solve(x);
    if !stats.converged && stats.initial_residual.is_finite() {
        let mut r = vec![0.0; b.len()];
        a.matvec(x, &mut r);
        let end = r.iter().zip(b).map(|(r, b)| (b - r) * (b - r)).sum::<f64>().sqrt();
        if end.is_nan() || end >= stats.initial_residual {
            x.copy_from_slice(&start);
            stats.final_residual = stats.initial_residual;
        }
    }
    stats
}

/// [`crate::gradient::limiter`], on a piece with joined ends with the cells across in the range of a cell.
pub fn limiter(geom: &FvGeometry, cells: &[f64], bvals: &[f64], grad: &[Vec3], kind: Limiter) -> Vec<f64> {
    match Seam::of(geom) {
        Ok(Some(seam)) => {
            let across = seam.cells_across(geom, cells, bvals);
            limiter_joined(geom, cells, &across, grad, kind, &seam.points)
        }
        _ => crate::gradient::limiter(geom, cells, bvals, grad, kind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convection::convection;
    use crate::diffusion::laplacian;
    use crate::pressure::divergence;
    use rcfd_mesh::gen::{box_2d_graded, Grading};
    use std::sync::Arc;

    /// ADR 1887, amendment 6: a solve that ends worse than it began leaves the start, and one that began with what is no number does not
    /// hide it.
    #[test]
    fn a_solve_that_ends_worse_leaves_the_start() {
        let a = CsrMatrix::from_triplets(2, vec![(0, 0, 2.0), (1, 1, 4.0)]);
        let b = [2.0, 4.0];
        let told = |initial, converged| SolveStats {
            iterations: 1,
            initial_residual: initial,
            final_residual: 1e-9, // what the steps believe
            converged,
        };
        let end = |start: [f64; 2], to: [f64; 2], stats: SolveStats| {
            let mut x = start;
            let stats = or_the_start(&a, &b, &mut x, |x| {
                x.copy_from_slice(&to);
                stats
            });
            (x, stats.final_residual)
        };
        // residuals: 0.2 from the start 1.1, 2 from 2.0, 0.02 from 1.01
        let start = [1.1, 1.0];
        assert_eq!(end(start, [2.0, 1.0], told(0.2, false)), (start, 0.2));
        assert_eq!(end(start, [f64::NAN, 1.0], told(0.2, false)), (start, 0.2));
        assert_eq!(end(start, [1.01, 1.0], told(0.2, false)), ([1.01, 1.0], 1e-9));
        assert!(end(start, [f64::NAN, 1.0], told(f64::NAN, false)).0[0].is_nan());
    }

    /// On a piece with joined ends the operators give the same in every column, which an inner face and a joined one both bound.
    #[test]
    fn a_joined_face_acts_as_an_inner_one() {
        let (nx, ny) = (6, 5);
        let uniform = [Grading::Uniform, Grading::Uniform];
        let g = FvGeometry::new(Arc::new(box_2d_graded(nx, ny, 1.0, 1.0, uniform, true, false).unwrap())).unwrap();
        let seam = Seam::of(&g).unwrap().unwrap();
        assert_eq!(seam.faces.len(), 2 * ny);
        let cc = g.mesh.cell_centres();
        let h = 1.0 / nx as f64;
        // a wave along the piece, once as it is and once shifted by one column: the results shift along
        let apply = |shift: f64| -> Vec<f64> {
            let wave = |x: [f64; 3]| (std::f64::consts::TAU * (x[0] - shift)).sin() + x[1];
            let field = crate::ScalarField::from_fn("q", &g, wave);
            let (cells, bv) = (field.values.clone(), field.boundary_values(&g));
            let bc = field.boundary_coeffs(&g);
            let flux: Vec<f64> = g.mesh.face_area_vectors().iter().map(|s| 0.7 * s[0]).collect();
            let gamma = vec![0.01; g.mesh.n_faces()];
            let grad = seam.gradient(&g, &cells, &bv);
            let mut m = convection(&g, &flux, &cells, &bc, ConvScheme::LinearUpwind, Some(&grad));
            m.add(&laplacian(&g, &gamma, &bc, Some(&grad)));
            seam.add_convection(&mut m.b, &flux, &cells, ConvScheme::LinearUpwind, Some(&grad));
            seam.add_diffusion(&mut m.b, &gamma, &grad);
            assert!(divergence(&g, &flux).iter().all(|d| d.abs() < 1e-14));
            m.residual(&cells)
        };
        let (a, b) = (apply(0.0), apply(h));
        for (c, x) in cc.iter().enumerate() {
            let to = [(x[0] + h) % 1.0, x[1]];
            let at = cc
                .iter()
                .position(|y| (y[0] - to[0]).abs() < 1e-9 && (y[1] - to[1]).abs() < 1e-9);
            let d = (a[c] - b[at.unwrap()]).abs();
            assert!(d < 1e-13, "cell {c}: {d:e}");
        }
    }
}
