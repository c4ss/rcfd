//! Gradient schemes (cell/node Green-Gauss, weighted least squares) and
//! slope limiters (Barth-Jespersen, Venkatakrishnan).
//!
//! All schemes take cell values and the boundary face values produced by the
//! field's boundary conditions (`ScalarField::boundary_values`), indexed
//! `face - n_internal`. Faces on empty patches are skipped and the
//! gradient component along the empty direction is zero.

use crate::geometry::FvGeometry;
use crate::ScalarField;
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::{each_entry, map_indexed, run_serial};
use rcfd_mesh::Mesh;

/// The faces of cell `c` in ascending face index, the order in which a loop over all faces adds into `c` (ADR 1131 D1).
/// `Mesh::cell_faces` lists the faces `c` owns, then those of which it is the neighbour, each run ascending; this merges
/// the two runs.
pub(crate) fn faces_ascending(mesh: &Mesh, c: usize) -> impl Iterator<Item = usize> + '_ {
    let cf = mesh.cell_faces(c);
    let split = cf.iter().position(|&f| mesh.owner()[f] != c).unwrap_or(cf.len());
    let (a, b) = cf.split_at(split);
    let (mut i, mut j) = (0, 0);
    std::iter::from_fn(move || {
        let next = match (a.get(i), b.get(j)) {
            (Some(&x), Some(&y)) if x < y => Some((x, true)),
            (Some(&x), None) => Some((x, true)),
            (_, Some(&y)) => Some((y, false)),
            (None, None) => None,
        };
        next.map(|(f, first)| {
            if first {
                i += 1;
            } else {
                j += 1;
            }
            f
        })
    })
}

/// Cell-based Green-Gauss gradient with linear face interpolation.
///
/// `skew_corrections` extra passes add the face-gradient correction
/// `grad_f . (C_f - C_f')` where `C_f'` is the point where the line between
/// the cell centres meets the face plane's interpolation point; this removes
/// the skewness error for smooth fields.
pub fn green_gauss(geom: &FvGeometry, cells: &[f64], bvals: &[f64], skew_corrections: usize) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut grad = gg_pass(geom, cells, bvals, None);
    for _ in 0..skew_corrections {
        let cc = mesh.cell_centres();
        let cf = mesh.face_centres();
        let corr: Vec<f64> = map_indexed(geom.n_internal, |f| {
            let w = geom.weights[f];
            let gf = [0, 1, 2].map(|k| w * grad[own[f]][k] + (1.0 - w) * grad[nei[f]][k]);
            let interp_pt = vec3::add(vec3::scale(cc[own[f]], w), vec3::scale(cc[nei[f]], 1.0 - w));
            vec3::dot(gf, vec3::sub(cf[f], interp_pt))
        });
        grad = gg_pass(geom, cells, bvals, Some(&corr));
    }
    grad
}

fn gg_pass(geom: &FvGeometry, cells: &[f64], bvals: &[f64], corr: Option<&[f64]>) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let sf = mesh.face_area_vectors();
    let face_phi = |f: usize| {
        let w = geom.weights[f];
        let mut phi = w * cells[own[f]] + (1.0 - w) * cells[nei[f]];
        if let Some(c) = corr {
            phi += c[f];
        }
        phi
    };
    if !run_serial(mesh.n_cells()) {
        // ADR 1131 D1: per cell, the terms of its faces in ascending face index, as the face loop below adds them
        let vol = mesh.cell_volumes();
        return map_indexed(mesh.n_cells(), |c| {
            let mut g = [0.0; 3];
            for f in faces_ascending(mesh, c) {
                if f < geom.n_internal {
                    let phi = face_phi(f);
                    vec3::axpy(&mut g, if own[f] == c { phi } else { -phi }, sf[f]);
                } else if !geom.empty[f] {
                    vec3::axpy(&mut g, bvals[f - geom.n_internal], sf[f]);
                }
            }
            vec3::scale(g, 1.0 / vol[c])
        });
    }
    let mut g = vec![[0.0; 3]; mesh.n_cells()];
    for f in 0..geom.n_internal {
        let w = geom.weights[f];
        let mut phi = w * cells[own[f]] + (1.0 - w) * cells[nei[f]];
        if let Some(c) = corr {
            phi += c[f];
        }
        vec3::axpy(&mut g[own[f]], phi, sf[f]);
        vec3::axpy(&mut g[nei[f]], -phi, sf[f]);
    }
    for f in geom.n_internal..mesh.n_faces() {
        if !geom.empty[f] {
            vec3::axpy(&mut g[own[f]], bvals[f - geom.n_internal], sf[f]);
        }
    }
    for (gc, v) in g.iter_mut().zip(mesh.cell_volumes()) {
        *gc = vec3::scale(*gc, 1.0 / v);
    }
    g
}

/// The gradient that [`linear_upwind`](crate::convection::ConvScheme::LinearUpwind) extrapolates with where the geometry asks for the fit over
/// the point neighbours (ADR 1670 amendment 3); `None`: the scheme takes the gradient of [`least_squares_partner`]. For a component of a
/// vector `turned` is that of [`turned_component`], for a scalar it is empty.
pub fn point_neighbour_gradient(
    geom: &FvGeometry,
    scheme: crate::convection::ConvScheme,
    cells: &[f64],
    bvals: &[f64],
    turned: &[f64],
) -> Option<Vec<Vec3>> {
    let fit = geom.point_fit.as_ref()?;
    (scheme == crate::convection::ConvScheme::LinearUpwind).then(|| fit.gradient(geom, cells, bvals, turned))
}

/// Component `k` of the vectors `at(cell)` in the cells behind turned periodic sides, for [`point_neighbour_gradient`]; empty where there is
/// none (F-1777, ADR 1833).
pub fn turned_component(geom: &FvGeometry, at: impl Fn(usize) -> Vec3 + Sync, k: usize) -> Vec<f64> {
    (geom.point_fit.as_ref()).map_or_else(Vec::new, |fit| fit.turned(geom, at, k))
}

fn solve3(m: [[f64; 3]; 3], b: Vec3) -> Vec3 {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-300 {
        return [0.0; 3];
    }
    let inv = |r: usize, c: usize| -> f64 {
        let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
        let (c1, c2) = ((c + 1) % 3, (c + 2) % 3);
        // cofactor of (c, r) transposed
        m[c1][r1] * m[c2][r2] - m[c1][r2] * m[c2][r1]
    };
    let mut x = [0.0; 3];
    for (r, xr) in x.iter_mut().enumerate() {
        *xr = (0..3).map(|c| inv(r, c) * b[c]).sum::<f64>() / det;
    }
    x
}

/// Solve a symmetric 3x3 system, restricting to the active directions.
pub(crate) fn solve_masked(mut m: [[f64; 3]; 3], b: Vec3, active: [bool; 3]) -> Vec3 {
    let mut b = b;
    for d in 0..3 {
        if !active[d] {
            for k in 0..3 {
                m[d][k] = 0.0;
                m[k][d] = 0.0;
            }
            m[d][d] = 1.0;
            b[d] = 0.0;
        }
    }
    solve3(m, b)
}

/// Inverse-distance weighted least-squares gradient (exact for linear fields
/// on any mesh when the boundary values are exact).
pub fn least_squares(geom: &FvGeometry, cells: &[f64], bvals: &[f64]) -> Vec<Vec3> {
    least_squares_partner(geom, cells, bvals, &[])
}

/// The partner points of the coupled (periodic) boundary faces of `u` for [`least_squares_partner`] (ADR 0077 F-H0): per face
/// `(f - n_internal, (x_f - x_o) + R (x_q - x_g), R values[q])` with o the owner, g the partner face, q its owner and R the rotation of the
/// pair (identity for a translation); in boundary-face order.
pub fn periodic_partner_points(
    geom: &FvGeometry,
    u: &crate::field::VectorField,
    values: &[Vec3],
) -> Vec<(usize, Vec3, Vec3)> {
    let mesh = &geom.mesh;
    let (own, cc, fc) = (mesh.owner(), mesh.cell_centres(), mesh.face_centres());
    let mut out = Vec::new();
    for (pi, p) in mesh.patches().iter().enumerate() {
        let (Some(map), true) = (&geom.periodic_partner[pi], u.bc(pi).is_coupled()) else {
            continue;
        };
        let rot = |v: Vec3| geom.periodic_rot[pi].as_ref().map_or(v, |r| crate::field::rotate(r, v));
        for (local, f) in p.faces().enumerate() {
            let (g, o) = (map[local], own[f]);
            let q = own[g];
            let d = vec3::add(vec3::sub(fc[f], cc[o]), rot(vec3::sub(cc[q], fc[g])));
            out.push((f - geom.n_internal, d, rot(values[q])));
        }
    }
    out.sort_by_key(|e| e.0);
    out
}

/// [`least_squares`] that takes, on the boundary faces listed in `partner` as `(f - n_internal, displacement, value)`, the given point
/// (the partner cell of a periodic face mapped into the owner's frame: displacement from the owner centre and its value) instead of the
/// face centre and the boundary value (ADR 0077 F-H0: exact for linear fields also where the cells are not aligned across the seam).
/// `partner` must be sorted by boundary face; an empty list gives [`least_squares`] bit for bit.
pub fn least_squares_partner(
    geom: &FvGeometry,
    cells: &[f64],
    bvals: &[f64],
    partner: &[(usize, Vec3, f64)],
) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let n = mesh.n_cells();
    if !run_serial(n) {
        // ADR 1131 D2: per cell, the terms of its faces in ascending face index, as the face loops below add them
        let mut entry = vec![
            usize::MAX;
            if partner.is_empty() {
                0
            } else {
                mesh.n_faces() - geom.n_internal
            }
        ];
        for (k, p) in partner.iter().enumerate() {
            if entry[p.0] == usize::MAX {
                entry[p.0] = k;
            }
        }
        return map_indexed(n, |c| {
            let (mut mat, mut rhs) = ([[0.0; 3]; 3], [0.0; 3]);
            let mut add = |dr: Vec3, dphi: f64| {
                let w = 1.0 / vec3::dot(dr, dr);
                for i in 0..3 {
                    for j in 0..3 {
                        mat[i][j] += w * dr[i] * dr[j];
                    }
                    rhs[i] += w * dr[i] * dphi;
                }
            };
            for f in faces_ascending(mesh, c) {
                if f < geom.n_internal {
                    let (o, nb) = (own[f], nei[f]);
                    let d = geom.delta[f];
                    if o == c {
                        add(d, cells[nb] - cells[o]);
                    } else {
                        add(vec3::scale(d, -1.0), cells[o] - cells[nb]);
                    }
                } else if let Some(&(_, d, v)) = entry.get(f - geom.n_internal).and_then(|&k| partner.get(k)) {
                    add(d, v - cells[c]);
                } else if !geom.empty[f] {
                    add(geom.delta[f], bvals[f - geom.n_internal] - cells[c]);
                }
            }
            solve_masked(mat, rhs, geom.active)
        });
    }
    let mut mat = vec![[[0.0; 3]; 3]; n];
    let mut rhs = vec![[0.0; 3]; n];
    let mut add = |c: usize, dr: Vec3, dphi: f64| {
        let w = 1.0 / vec3::dot(dr, dr);
        for i in 0..3 {
            for j in 0..3 {
                mat[c][i][j] += w * dr[i] * dr[j];
            }
            rhs[c][i] += w * dr[i] * dphi;
        }
    };
    for f in 0..geom.n_internal {
        let (o, nb) = (own[f], nei[f]);
        let d = geom.delta[f];
        add(o, d, cells[nb] - cells[o]);
        add(nb, vec3::scale(d, -1.0), cells[o] - cells[nb]);
    }
    let mut next = partner.iter().peekable();
    for f in geom.n_internal..mesh.n_faces() {
        if let Some(&&(_, d, v)) = next.peek().filter(|p| p.0 == f - geom.n_internal) {
            next.next();
            add(own[f], d, v - cells[own[f]]);
        } else if !geom.empty[f] {
            add(own[f], geom.delta[f], bvals[f - geom.n_internal] - cells[own[f]]);
        }
    }
    (0..n).map(|c| solve_masked(mat[c], rhs[c], geom.active)).collect()
}

/// [`least_squares`] in the cells `at` only, one gradient for each of them in their order, with its bits (F-1376, ADR 1467 D3).
pub fn least_squares_at(geom: &FvGeometry, cells: &[f64], bvals: &[f64], at: &[usize]) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut faces = Vec::new();
    at.iter()
        .map(|&c| {
            let (mut mat, mut rhs) = ([[0.0; 3]; 3], [0.0; 3]);
            // the faces in ascending order, in which the loop over the whole mesh adds them
            faces.clear();
            faces.extend_from_slice(mesh.cell_faces(c));
            faces.sort_unstable();
            for &f in &faces {
                let (dr, dphi) = if f >= geom.n_internal {
                    if geom.empty[f] {
                        continue;
                    }
                    (geom.delta[f], bvals[f - geom.n_internal] - cells[c])
                } else if own[f] == c {
                    (geom.delta[f], cells[nei[f]] - cells[c])
                } else {
                    (vec3::scale(geom.delta[f], -1.0), cells[own[f]] - cells[c])
                };
                let w = 1.0 / vec3::dot(dr, dr);
                for i in 0..3 {
                    for j in 0..3 {
                        mat[i][j] += w * dr[i] * dr[j];
                    }
                    rhs[i] += w * dr[i] * dphi;
                }
            }
            solve_masked(mat, rhs, geom.active)
        })
        .collect()
}

/// The weighted least-squares fit of [`least_squares`] applied to given increments instead of the differences of a cell field
/// (ADR 0193 V2-c): `internal[f]` is the increment from the owner to the neighbour of internal face `f`, `boundary[f - n_internal]`
/// the increment from the owner centre to the boundary face centre (faces on empty patches are skipped). With the plain differences
/// `cells[N] - cells[P]` and `bvals[i] - cells[P]` it gives [`least_squares`] bit for bit.
pub fn least_squares_increments(geom: &FvGeometry, internal: &[f64], boundary: &[f64]) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let n = mesh.n_cells();
    let mut mat = vec![[[0.0; 3]; 3]; n];
    let mut rhs = vec![[0.0; 3]; n];
    let mut add = |c: usize, dr: Vec3, dphi: f64| {
        let w = 1.0 / vec3::dot(dr, dr);
        for i in 0..3 {
            for j in 0..3 {
                mat[c][i][j] += w * dr[i] * dr[j];
            }
            rhs[c][i] += w * dr[i] * dphi;
        }
    };
    for f in 0..geom.n_internal {
        let (o, nb) = (own[f], nei[f]);
        let d = geom.delta[f];
        add(o, d, internal[f]);
        add(nb, vec3::scale(d, -1.0), -internal[f]);
    }
    for f in geom.n_internal..mesh.n_faces() {
        if !geom.empty[f] {
            add(own[f], geom.delta[f], boundary[f - geom.n_internal]);
        }
    }
    (0..n).map(|c| solve_masked(mat[c], rhs[c], geom.active)).collect()
}

/// Node interpolation stencil with Holmes-Connell pseudo-Laplacian weights.
///
/// Each node value is a weighted mean of the surrounding cell values and
/// boundary-face values; the weights reproduce linear fields exactly.
#[derive(Debug, Clone)]
pub struct NodeStencil {
    /// Per node: `(source, weight)` with source `< n_cells` a cell and
    /// otherwise `n_cells + boundary_face_index`.
    pub entries: Vec<Vec<(usize, f64)>>,
}

impl NodeStencil {
    /// Build the stencil for every mesh point.
    pub fn new(geom: &FvGeometry) -> Self {
        let mesh = &geom.mesh;
        let np = mesh.n_points();
        let nc = mesh.n_cells();
        let mut src: Vec<Vec<usize>> = vec![Vec::new(); np];
        for f in 0..mesh.n_faces() {
            for &p in mesh.face_points(f) {
                src[p].push(mesh.owner()[f]);
                if f < geom.n_internal {
                    src[p].push(mesh.neighbour()[f]);
                } else {
                    src[p].push(nc + f - geom.n_internal);
                }
            }
        }
        let pos = |s: usize| -> Vec3 {
            if s < nc {
                mesh.cell_centres()[s]
            } else {
                mesh.face_centres()[geom.n_internal + s - nc]
            }
        };
        let entries = src
            .into_iter()
            .enumerate()
            .map(|(p, mut s)| {
                s.sort_unstable();
                s.dedup();
                let x = mesh.points()[p];
                let dr: Vec<Vec3> = s.iter().map(|&i| vec3::sub(pos(i), x)).collect();
                let mut r = [0.0; 3];
                let mut ii = [[0.0; 3]; 3];
                for d in &dr {
                    for a in 0..3 {
                        r[a] += d[a];
                        for b in 0..3 {
                            ii[a][b] += d[a] * d[b];
                        }
                    }
                }
                let lam = solve_masked(ii, r, geom.active);
                let mut w: Vec<f64> = dr.iter().map(|d| 1.0 - vec3::dot(lam, *d)).collect();
                let sum: f64 = w.iter().sum();
                if sum <= 1e-12 {
                    // fall back to inverse-distance weights (not exact for linear fields)
                    w = dr.iter().map(|d| 1.0 / vec3::norm(*d).max(1e-300)).collect();
                }
                let sum: f64 = w.iter().sum();
                s.into_iter().zip(w).map(|(i, wi)| (i, wi / sum)).collect()
            })
            .collect();
        NodeStencil { entries }
    }

    /// Interpolate cell and boundary values to the nodes.
    pub fn interpolate(&self, geom: &FvGeometry, cells: &[f64], bvals: &[f64]) -> Vec<f64> {
        let nc = geom.n_cells();
        self.entries
            .iter()
            .map(|e| {
                e.iter()
                    .map(|&(i, w)| w * if i < nc { cells[i] } else { bvals[i - nc] })
                    .sum()
            })
            .collect()
    }
}

/// Node-based Green-Gauss gradient: face integrals use the mesh's triangle-fan
/// decomposition with Holmes-Connell node values, so linear fields are
/// reproduced exactly on distorted meshes with planar faces.
pub fn node_green_gauss(geom: &FvGeometry, stencil: &NodeStencil, cells: &[f64], bvals: &[f64]) -> Vec<Vec3> {
    let mesh = &geom.mesh;
    let nv = stencil.interpolate(geom, cells, bvals);
    let pts = mesh.points();
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut g = vec![[0.0; 3]; mesh.n_cells()];
    for f in 0..mesh.n_faces() {
        if geom.empty[f] {
            continue;
        }
        let ids = mesh.face_points(f);
        let flux: Vec3 = if f >= geom.n_internal {
            vec3::scale(mesh.face_area_vectors()[f], bvals[f - geom.n_internal])
        } else {
            let k = ids.len() as f64;
            let mut c = [0.0; 3];
            let mut pc = 0.0;
            for &i in ids {
                vec3::axpy(&mut c, 1.0 / k, pts[i]);
                pc += nv[i] / k;
            }
            let mut acc = [0.0; 3];
            for j in 0..ids.len() {
                let (a, b) = (ids[j], ids[(j + 1) % ids.len()]);
                let st = vec3::scale(vec3::cross(vec3::sub(pts[a], c), vec3::sub(pts[b], c)), 0.5);
                vec3::axpy(&mut acc, (nv[a] + nv[b] + pc) / 3.0, st);
            }
            acc
        };
        vec3::axpy(&mut g[own[f]], 1.0, flux);
        if f < geom.n_internal {
            vec3::axpy(&mut g[nei[f]], -1.0, flux);
        }
    }
    for (gc, v) in g.iter_mut().zip(mesh.cell_volumes()) {
        *gc = vec3::scale(*gc, 1.0 / v);
    }
    g
}

/// Slope limiter families.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Limiter {
    /// Barth-Jespersen (strictly monotone, non-differentiable).
    BarthJespersen,
    /// Barth-Jespersen with the range over every cell and given boundary value that touches a point of the cell (ADR 1730). On
    /// triangles and tetrahedra the range across faces cuts a linear field; this one does not.
    BarthJespersenPoints,
    /// Venkatakrishnan with the smoothing constant `k`.
    Venkatakrishnan(f64),
    /// Venkatakrishnan with `eps = k R`, R = max - min of the limited field over the cells (ADR 0115): eps has the field's units and is
    /// the same on every member of a mesh family. A library diagnostic without a case key: it did not converge the FAN-01 empty passage.
    VenkatakrishnanRange(f64),
}

/// Widen `lo` and `hi` of each cell to the values around its points: the cells that touch them and the boundary faces there.
fn range_around_points(
    geom: &FvGeometry,
    cells: &[f64],
    bvals: &[f64],
    same: &[(usize, usize)],
    lo: &mut [f64],
    hi: &mut [f64],
) {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut around = vec![(f64::INFINITY, f64::NEG_INFINITY); mesh.n_points()];
    let faces = || (0..mesh.n_faces()).filter(|&f| !geom.empty[f]);
    for f in faces() {
        let (a, b) = match f.checked_sub(geom.n_internal) {
            Some(i) => (cells[own[f]], bvals[i]),
            None => (cells[own[f]], cells[nei[f]]),
        };
        for &p in mesh.face_points(f) {
            around[p] = (around[p].0.min(a).min(b), around[p].1.max(a).max(b));
        }
    }
    // a point on the edge of two or three pairs of joined ends has all its images after that many passes
    for &(p, q) in same.iter().chain(same).chain(same) {
        let (a, b) = (around[p], around[q]);
        let both = (a.0.min(b.0), a.1.max(b.1));
        (around[p], around[q]) = (both, both);
    }
    for f in faces() {
        for c in std::iter::once(own[f]).chain((f < geom.n_internal).then(|| nei[f])) {
            for &p in mesh.face_points(f) {
                lo[c] = lo[c].min(around[p].0);
                hi[c] = hi[c].max(around[p].1);
            }
        }
    }
}

/// Compute per-cell limiter values in `[0, 1]` for gradient `grad`.
pub fn limiter(geom: &FvGeometry, cells: &[f64], bvals: &[f64], grad: &[Vec3], kind: Limiter) -> Vec<f64> {
    limiter_joined(geom, cells, bvals, grad, kind, &[])
}

/// [`limiter`] on a mesh where the two points of each pair in `same` are one point, on joined ends (ADR 1887); `bvals` then has
/// the value of the cell across there.
pub fn limiter_joined(
    geom: &FvGeometry,
    cells: &[f64],
    bvals: &[f64],
    grad: &[Vec3],
    kind: Limiter,
    same: &[(usize, usize)],
) -> Vec<f64> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let n = mesh.n_cells();
    let serial = run_serial(n);
    let mut lo = cells.to_vec();
    let mut hi = cells.to_vec();
    if !serial {
        // F-1185 (ADR 1473 D2): by cell, its faces in the order in which the loops below meet them
        let far = |c: usize| {
            let internal = move |f: usize| if own[f] == c { nei[f] } else { own[f] };
            let faces = faces_ascending(mesh, c).filter(|&f| !geom.empty[f]);
            faces.map(move |f| match f.checked_sub(geom.n_internal) {
                Some(b) => bvals[b],
                None => cells[internal(f)],
            })
        };
        each_entry(&mut lo, |c, lo| *lo = far(c).fold(*lo, f64::min));
        each_entry(&mut hi, |c, hi| *hi = far(c).fold(*hi, f64::max));
    }
    for f in if serial { 0..geom.n_internal } else { 0..0 } {
        let (o, nb) = (own[f], nei[f]);
        lo[o] = lo[o].min(cells[nb]);
        hi[o] = hi[o].max(cells[nb]);
        lo[nb] = lo[nb].min(cells[o]);
        hi[nb] = hi[nb].max(cells[o]);
    }
    for f in if serial { geom.n_internal..mesh.n_faces() } else { 0..0 } {
        if !geom.empty[f] {
            let (o, v) = (own[f], bvals[f - geom.n_internal]);
            lo[o] = lo[o].min(v);
            hi[o] = hi[o].max(v);
        }
    }
    if kind == Limiter::BarthJespersenPoints {
        range_around_points(geom, cells, bvals, same, &mut lo, &mut hi);
    }
    let cc = mesh.cell_centres();
    let cf = mesh.face_centres();
    let eps2_range = match kind {
        Limiter::VenkatakrishnanRange(k) => {
            let range = cells.iter().fold(f64::NEG_INFINITY, |a, &v| a.max(v))
                - cells.iter().fold(f64::INFINITY, |a, &v| a.min(v));
            (k * range).powi(2)
        }
        _ => 0.0,
    };
    // the bound of face `f` on the factor of cell `c`
    let bound = |c: usize, f: usize| {
        let d = vec3::dot(grad[c], vec3::sub(cf[f], cc[c]));
        let (dmax, dmin) = (hi[c] - cells[c], lo[c] - cells[c]);
        let r = match kind {
            Limiter::BarthJespersen | Limiter::BarthJespersenPoints => {
                if d > 1e-300 {
                    (dmax / d).min(1.0)
                } else if d < -1e-300 {
                    (dmin / d).min(1.0)
                } else {
                    1.0
                }
            }
            Limiter::Venkatakrishnan(_) | Limiter::VenkatakrishnanRange(_) => {
                let eps2 = match kind {
                    Limiter::Venkatakrishnan(k) => (k * mesh.cell_volumes()[c].cbrt()).powi(3),
                    _ => eps2_range,
                };
                let dm = if d >= 0.0 { dmax } else { dmin };
                // smooth function: (dm^2 + eps^2) d + 2 d^2 dm over dm^2 + 2 d^2 + dm d + eps^2, divided by d
                if d.abs() < 1e-300 {
                    1.0
                } else {
                    let num = (dm * dm + eps2) * d + 2.0 * d * d * dm;
                    let den = dm * dm + 2.0 * d * d + dm * d + eps2;
                    (num / den / d).min(1.0)
                }
            }
        };
        r.max(0.0)
    };
    if !serial {
        return map_indexed(n, |c| {
            let faces = faces_ascending(mesh, c).filter(|&f| !geom.empty[f]);
            faces.fold(1.0f64, |psi, f| psi.min(bound(c, f)))
        });
    }
    let mut psi = vec![1.0f64; n];
    let mut update = |c: usize, f: usize| psi[c] = psi[c].min(bound(c, f));
    for f in 0..geom.n_internal {
        update(own[f], f);
        update(nei[f], f);
    }
    for f in geom.n_internal..mesh.n_faces() {
        if !geom.empty[f] {
            update(own[f], f);
        }
    }
    psi
}

/// Gradient of a [`ScalarField`] with the chosen scheme.
pub fn field_gradient(geom: &FvGeometry, field: &ScalarField, scheme: Scheme) -> Vec<Vec3> {
    let b = field.boundary_values(geom);
    match scheme {
        Scheme::GreenGauss(k) => green_gauss(geom, &field.values, &b, k),
        Scheme::LeastSquares => least_squares(geom, &field.values, &b),
        Scheme::NodeGreenGauss => node_green_gauss(geom, &NodeStencil::new(geom), &field.values, &b),
    }
}

/// Gradient scheme selector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scheme {
    /// Cell Green-Gauss with the given number of skewness corrections.
    GreenGauss(usize),
    /// Weighted least squares.
    LeastSquares,
    /// Node-based Green-Gauss.
    NodeGreenGauss,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bc::{FixedValue, Profile};
    use rcfd_mesh::gen::{box_mesh, warp, Grading};
    use std::sync::Arc;

    /// A genuinely distorted mesh with planar faces: trapezoidal compression
    /// plus shear, with graded spacing.
    fn distorted(n: usize) -> Arc<rcfd_mesh::Mesh> {
        let m = box_mesh(
            [n, n, n],
            [1.0, 1.0, 1.0],
            [Grading::Expansion(2.0), Grading::Uniform, Grading::Uniform],
        )
        .unwrap();
        let w = warp(&m, |p| {
            let y = p[1] * (1.0 + 0.4 * p[0]);
            [p[0] + 0.15 * y + 0.1 * p[2], y, p[2]]
        })
        .unwrap();
        Arc::new(w)
    }

    /// Field with exact linear values on all boundary faces.
    fn linear_field(geom: &FvGeometry, f: impl Fn(Vec3) -> f64 + Copy) -> ScalarField {
        let mut s = ScalarField::from_fn("phi", geom, f);
        for p in geom.mesh.patches().iter() {
            let vals = p
                .faces()
                .map(|face| [f(geom.mesh.face_centres()[face]), 0.0, 0.0])
                .collect();
            s.set_bc(geom, &p.name, Box::new(FixedValue(Profile::PerFace(vals))))
                .unwrap();
        }
        s
    }

    fn max_err(g: &[Vec3], exact: Vec3) -> f64 {
        g.iter().map(|v| vec3::norm(vec3::sub(*v, exact))).fold(0.0, f64::max)
    }

    #[test]
    fn least_squares_and_node_gg_exact_on_distorted_mesh() {
        let geom = FvGeometry::new(distorted(5)).unwrap();
        let lin = |p: Vec3| 1.5 + 2.0 * p[0] - 3.0 * p[1] + 0.7 * p[2];
        let phi = linear_field(&geom, lin);
        let exact = [2.0, -3.0, 0.7];
        let ls = field_gradient(&geom, &phi, Scheme::LeastSquares);
        assert!(max_err(&ls, exact) < 1e-11, "LS {}", max_err(&ls, exact));
        let ng = field_gradient(&geom, &phi, Scheme::NodeGreenGauss);
        assert!(max_err(&ng, exact) < 1e-10, "node GG {}", max_err(&ng, exact));
    }

    #[test]
    fn cell_green_gauss_exact_only_without_skewness() {
        // orthogonal graded mesh: linear weights are exact -> GG exact
        let m = Arc::new(
            box_mesh(
                [4, 4, 4],
                [1.0; 3],
                [Grading::Expansion(3.0), Grading::Symmetric(2.0), Grading::Uniform],
            )
            .unwrap(),
        );
        let geom = FvGeometry::new(m).unwrap();
        let lin = |p: Vec3| 1.0 + 2.0 * p[0] - 3.0 * p[1] + 0.5 * p[2];
        let phi = linear_field(&geom, lin);
        let g = field_gradient(&geom, &phi, Scheme::GreenGauss(0));
        assert!(
            max_err(&g, [2.0, -3.0, 0.5]) < 1e-11,
            "{}",
            max_err(&g, [2.0, -3.0, 0.5])
        );

        // distorted mesh: uncorrected GG is NOT exact, skewness correction removes the error
        let geom = FvGeometry::new(distorted(5)).unwrap();
        let phi = linear_field(&geom, lin);
        let raw = max_err(&field_gradient(&geom, &phi, Scheme::GreenGauss(0)), [2.0, -3.0, 0.5]);
        assert!(raw > 1e-3, "expected visible skewness error, got {raw}");
        let mut prev = raw;
        for k in [2usize, 6, 20] {
            let e = max_err(&field_gradient(&geom, &phi, Scheme::GreenGauss(k)), [2.0, -3.0, 0.5]);
            assert!(
                e < prev || e < 1e-10,
                "corrections must reduce the error: {e} vs {prev}"
            );
            prev = e;
        }
        assert!(prev < raw * 1e-3, "after corrections {prev} vs raw {raw}");
    }

    fn l2_gradient_error(n: usize, scheme: Scheme) -> f64 {
        let m = box_mesh([n, n, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
        let m = warp(&m, |p| {
            let a = 0.05;
            let s = (std::f64::consts::PI * p[0]).sin() * (std::f64::consts::PI * p[1]).sin();
            [p[0] + a * s, p[1] + a * s, p[2]]
        })
        .unwrap();
        let geom = FvGeometry::new(Arc::new(m)).unwrap();
        let f = |p: Vec3| (2.0 * p[0]).sin() * (1.0 + p[1]).cos();
        let phi = linear_field(&geom, f);
        let g = field_gradient(&geom, &phi, scheme);
        let cc = geom.mesh.cell_centres();
        let vol = geom.mesh.cell_volumes();
        let mut e2 = 0.0;
        let mut tot = 0.0;
        for c in 0..g.len() {
            let ex = [
                2.0 * (2.0 * cc[c][0]).cos() * (1.0 + cc[c][1]).cos(),
                -(2.0 * cc[c][0]).sin() * (1.0 + cc[c][1]).sin(),
                0.0,
            ];
            let d = vec3::sub(g[c], [ex[0], ex[1], g[c][2]]);
            e2 += vec3::dot(d, d) * vol[c];
            tot += vol[c];
        }
        (e2 / tot).sqrt()
    }

    #[test]
    fn gradient_convergence_order_on_smoothly_warped_meshes() {
        // Global L2 order is ~1.5, not 2: cells next to the boundary have one-sided
        // stencils (first-order local error) and their share of the volume shrinks like h.
        for (name, scheme, min_order) in [
            ("least squares", Scheme::LeastSquares, 1.3),
            ("node GG", Scheme::NodeGreenGauss, 1.3),
            ("cell GG + 3 corrections", Scheme::GreenGauss(3), 1.3),
        ] {
            let e: Vec<f64> = [8usize, 16, 32].iter().map(|&n| l2_gradient_error(n, scheme)).collect();
            let orders: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).log2()).collect();
            println!("{name}: errors {e:?} orders {orders:?}");
            assert!(orders.iter().all(|&o| o > min_order), "{name}: {orders:?}");
        }
    }

    #[test]
    fn two_d_mesh_has_zero_out_of_plane_gradient() {
        let m = Arc::new(rcfd_mesh::gen::cavity_2d(6, 1.0).unwrap());
        let geom = FvGeometry::new(m).unwrap();
        let phi = ScalarField::from_fn("p", &geom, |p| 3.0 * p[0] + p[1]);
        for scheme in [Scheme::GreenGauss(0), Scheme::LeastSquares, Scheme::NodeGreenGauss] {
            let g = field_gradient(&geom, &phi, scheme);
            assert!(g.iter().all(|v| v[2].abs() < 1e-14), "{scheme:?}");
            // interior cells see the exact linear gradient (zero-gradient BCs distort only wall cells)
            let c = 2 + 6 * 3;
            assert!(
                (g[c][0] - 3.0).abs() < 1e-12 && (g[c][1] - 1.0).abs() < 1e-12,
                "{scheme:?} {:?}",
                g[c]
            );
        }
    }

    #[test]
    fn limiters_bound_reconstruction() {
        let m = Arc::new(box_mesh([40, 1, 1], [1.0, 0.1, 0.1], [Grading::Uniform; 3]).unwrap());
        let geom = FvGeometry::new(m).unwrap();
        // step profile
        let phi = ScalarField::from_fn("s", &geom, |p| if p[0] < 0.5 { 1.0 } else { 0.0 });
        let b = phi.boundary_values(&geom);
        let grad = least_squares(&geom, &phi.values, &b);
        for kind in [Limiter::BarthJespersen, Limiter::Venkatakrishnan(5.0)] {
            let psi = limiter(&geom, &phi.values, &b, &grad, kind);
            assert!(psi.iter().all(|&p| (0.0..=1.0).contains(&p)));
            // reconstructed face values stay inside the local extrema (BJ strictly, VK approximately)
            let cc = geom.mesh.cell_centres();
            let cf = geom.mesh.face_centres();
            for f in 0..geom.n_internal {
                for c in [geom.mesh.owner()[f], geom.mesh.neighbour()[f]] {
                    let v = phi.values[c] + psi[c] * vec3::dot(grad[c], vec3::sub(cf[f], cc[c]));
                    let tol = if kind == Limiter::BarthJespersen { 1e-12 } else { 0.08 };
                    assert!(v >= -tol && v <= 1.0 + tol, "{kind:?} overshoot {v}");
                }
            }
            // limiter acts at the step, not in the flat regions
            assert!(psi[5] == 1.0 || psi[5] > 0.99);
        }
        // a linear field in the interior is left untouched
        let lin = ScalarField::from_fn("l", &geom, |p| 2.0 * p[0]);
        let b = lin.boundary_values(&geom);
        let grad = least_squares(&geom, &lin.values, &b);
        let psi = limiter(&geom, &lin.values, &b, &grad, Limiter::BarthJespersen);
        assert!(psi[5..35].iter().all(|&p| (p - 1.0).abs() < 1e-12));
    }

    /// ADR 0115 P1 (step profile: psi in [0, 1], face values in [-0.08, 1.08], psi > 0.99 at cell 5) and P2 (psi = 1 within 1e-12 in the
    /// interior for a linear field, psi = 1 for a constant field) of the range-scaled Venkatakrishnan limiter at every registered k.
    #[test]
    fn w45a_range_venkatakrishnan_p1_p2() {
        let m = Arc::new(box_mesh([40, 1, 1], [1.0, 0.1, 0.1], [Grading::Uniform; 3]).unwrap());
        let geom = FvGeometry::new(m).unwrap();
        let (cc, cf) = (geom.mesh.cell_centres(), geom.mesh.face_centres());
        let step = ScalarField::from_fn("s", &geom, |p| if p[0] < 0.5 { 1.0 } else { 0.0 });
        let lin = ScalarField::from_fn("l", &geom, |p| 2.0 * p[0]);
        let cst = ScalarField::from_fn("c", &geom, |_| 3.0);
        for k in [0.002, 0.01, 0.05] {
            let kind = Limiter::VenkatakrishnanRange(k);
            let psi_of = |f: &ScalarField| {
                let b = f.boundary_values(&geom);
                let g = least_squares(&geom, &f.values, &b);
                (limiter(&geom, &f.values, &b, &g, kind), g)
            };
            let (psi, grad) = psi_of(&step);
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for f in 0..geom.n_internal {
                for c in [geom.mesh.owner()[f], geom.mesh.neighbour()[f]] {
                    let v = step.values[c] + psi[c] * vec3::dot(grad[c], vec3::sub(cf[f], cc[c]));
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
            let (psi_lin, _) = psi_of(&lin);
            let lin_dev = psi_lin[5..35].iter().map(|p| (p - 1.0).abs()).fold(0.0, f64::max);
            let (psi_cst, _) = psi_of(&cst);
            println!(
                "W45A P1/P2 k {k}: step psi in [{:.4}, {:.4}], face values [{lo:.4}, {hi:.4}], psi[5] {}; linear max |psi - 1| {lin_dev:.2e}",
                psi.iter().cloned().fold(f64::INFINITY, f64::min),
                psi.iter().cloned().fold(0.0, f64::max),
                psi[5]
            );
            assert!(
                psi.iter().all(|&p| (0.0..=1.0).contains(&p)),
                "P1 k {k}: psi outside [0, 1]"
            );
            assert!(lo >= -0.08 && hi <= 1.08, "P1 k {k}: face values [{lo}, {hi}]");
            assert!(psi[5] > 0.99, "P1 k {k}: psi[5] {}", psi[5]);
            assert!(lin_dev < 1e-12, "P2 k {k}: linear field {lin_dev}");
            assert!(psi_cst.iter().all(|&p| p == 1.0), "P2 k {k}: constant field");
        }
    }
}
