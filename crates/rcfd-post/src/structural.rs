//! One-way structural load export: wall pressure (face field) and temperature (cell field) mapped onto a structural mesh and
//! written as a finite-element load deck.
//!
//! * Pressure: [`overlap_weights`] gives conservative overlap weights between two tensor-product surface parametrisations
//!   (`(x, y)` for planes, `(theta, z)` for cylinders; the area element is constant in these parameters), [`map_face_field`]
//!   applies them, [`shell_deck`] writes the element pressures as `PLOAD4` cards on shell elements.
//! * Temperature: the cell field is transferred with [`crate::remap::Remapper`] to the structural volume mesh and recovered at
//!   the structural nodes ([`node_values`], exact for linear fields), written as `TEMP` cards.
//! * [`fluid_force_moment`] and [`deck_force_moment`] give the resultant force and moment about a point for the check of the
//!   transfer.
//!
//! Sign convention (unverified against a solver): shell elements are oriented with their normal pointing TOWARD the
//! fluid side; a positive `PLOAD4` value then presses on the structure along the fluid-outward face normal, i.e. the force is
//! `-p A n_shell`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_io::nastran::{Deck, ElemKind, Element, HeatFlux, Pload4};
use rcfd_mesh::Mesh;

/// Rectangle in parameter space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamRect {
    /// Lower and upper `u`.
    pub u: [f64; 2],
    /// Lower and upper `v`.
    pub v: [f64; 2],
}

fn err<T>(m: String) -> Result<T, String> {
    Err(m)
}

/// Overlap weights `w_ts = |s cap t| / |t|` of source rectangles `s` in target rectangles `t`. `period_u` is the period of the
/// `u` parameter (2 pi for an angle) or `None`. Every target must be covered (weights sum to 1 within `1e-9`).
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn overlap_weights(
    src: &[ParamRect],
    tgt: &[ParamRect],
    period_u: Option<f64>,
) -> Result<Vec<Vec<(usize, f64)>>, String> {
    if src.is_empty() || tgt.is_empty() {
        return err("overlap_weights: empty source or target surface".into());
    }
    let shifts: Vec<f64> = match period_u {
        Some(p) => vec![-p, 0.0, p],
        None => vec![0.0],
    };
    let mut out = Vec::with_capacity(tgt.len());
    for (ti, t) in tgt.iter().enumerate() {
        let area = (t.u[1] - t.u[0]) * (t.v[1] - t.v[0]);
        if !(area > 0.0 && area.is_finite()) {
            return err(format!(
                "overlap_weights: target element {ti} has zero or invalid parameter area"
            ));
        }
        let mut row = Vec::new();
        let mut sum = 0.0;
        for (si, s) in src.iter().enumerate() {
            let ov_v = (t.v[1].min(s.v[1]) - t.v[0].max(s.v[0])).max(0.0);
            if ov_v == 0.0 {
                continue;
            }
            let mut ov_u = 0.0;
            for sh in &shifts {
                ov_u += (t.u[1].min(s.u[1] + sh) - t.u[0].max(s.u[0] + sh)).max(0.0);
            }
            if ov_u > 0.0 {
                let w = ov_u * ov_v / area;
                sum += w;
                row.push((si, w));
            }
        }
        if row.is_empty() {
            return err(format!(
                "overlap_weights: target element {ti} does not intersect the source surface (zero total weight)"
            ));
        }
        if (sum - 1.0).abs() > 1e-9 {
            return err(format!(
                "overlap_weights: target element {ti} is covered only to {sum:.6} by the source surface (weights must sum to 1)"
            ));
        }
        out.push(row);
    }
    Ok(out)
}

/// Apply overlap weights to a source face field.
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn map_face_field(weights: &[Vec<(usize, f64)>], src: &[f64]) -> Result<Vec<f64>, String> {
    if src.iter().any(|v| !v.is_finite()) {
        return err("map_face_field: the source pressure field contains a non-finite value".into());
    }
    let mut out = Vec::with_capacity(weights.len());
    for (i, row) in weights.iter().enumerate() {
        // Shifted average: the normalised weights sum to 1 only up to rounding, so averaging p directly turns a uniform field
        // into p(1 + O(n eps)). Averaging the differences to a reference value returns a uniform field exactly.
        let mut reference = 0.0;
        let mut s = 0.0;
        for (k, &(j, w)) in row.iter().enumerate() {
            let v = *src.get(j).ok_or_else(|| {
                format!(
                    "map_face_field: target element {i} refers to source face {j}, the field has {} values",
                    src.len()
                )
            })?;
            if k == 0 {
                reference = v;
            }
            s += w * (v - reference);
        }
        out.push(reference + s);
    }
    Ok(out)
}

fn patch_faces(mesh: &Mesh, patch: &str, field_len: usize) -> Result<std::ops::Range<usize>, String> {
    let p = mesh.patch(patch).ok_or_else(|| format!("unknown patch '{patch}'"))?;
    if p.size != field_len {
        return Err(format!(
            "patch '{patch}' has {} faces, the pressure array has {field_len} values",
            p.size
        ));
    }
    Ok(p.faces())
}

/// A structural shell surface: nodes, quads (normal toward the fluid) and the parameter rectangle of each quad.
#[derive(Debug, Clone)]
pub struct ShellSurface {
    /// Node coordinates.
    pub nodes: Vec<Vec3>,
    /// Quad connectivity (0-based node indices).
    pub quads: Vec<[usize; 4]>,
    /// Parameter rectangles.
    pub rects: Vec<ParamRect>,
}

/// Area vector (normal by node order) and centroid of a quad.
fn quad_geom(p: &[Vec3; 4]) -> (Vec3, Vec3) {
    let a = vec3::scale(vec3::cross(vec3::sub(p[2], p[0]), vec3::sub(p[3], p[1])), 0.5);
    // centroid: area weighted centroids of the two triangles (0,1,2) and (0,2,3)
    let tri = |a: Vec3, b: Vec3, c: Vec3| {
        let ar = 0.5 * vec3::norm(vec3::cross(vec3::sub(b, a), vec3::sub(c, a)));
        (ar, vec3::scale(vec3::add(vec3::add(a, b), c), 1.0 / 3.0))
    };
    let (a1, c1) = tri(p[0], p[1], p[2]);
    let (a2, c2) = tri(p[0], p[2], p[3]);
    let w = a1 + a2;
    let c = if w > 0.0 {
        vec3::scale(vec3::add(vec3::scale(c1, a1), vec3::scale(c2, a2)), 1.0 / w)
    } else {
        c1
    };
    (a, c)
}

/// Build the shell load deck: grids from 1, quads from 1, one `PLOAD4` per element in load set `sid`.
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn shell_deck(surface: &ShellSurface, pressure: &[f64], sid: i64) -> Result<Deck, String> {
    if pressure.len() != surface.quads.len() {
        return Err(format!(
            "shell_deck: {} element pressures for {} elements",
            pressure.len(),
            surface.quads.len()
        ));
    }
    let mut d = Deck::default();
    for (i, x) in surface.nodes.iter().enumerate() {
        d.grids.push((i as i64 + 1, *x));
    }
    for (k, q) in surface.quads.iter().enumerate() {
        let (a, _) = quad_geom(&[
            surface.nodes[q[0]],
            surface.nodes[q[1]],
            surface.nodes[q[2]],
            surface.nodes[q[3]],
        ]);
        if vec3::norm(a) <= 0.0 {
            return Err(format!("shell_deck: element {} has zero area", k + 1));
        }
        d.elements.push(Element {
            kind: ElemKind::Quad4,
            id: k as i64 + 1,
            pid: 1,
            nodes: q.iter().map(|&n| n as i64 + 1).collect(),
        });
        d.pload4.push(Pload4 {
            sid,
            eid: k as i64 + 1,
            p: [pressure[k], f64::NAN, f64::NAN, f64::NAN],
        });
    }
    Ok(d)
}

fn solve3(m: [[f64; 3]; 3], b: Vec3) -> Option<Vec3> {
    let det = |a: [[f64; 3]; 3]| {
        a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
    };
    let d = det(m);
    let scale = m.iter().flatten().fold(0.0f64, |s, v| s.max(v.abs()));
    if d.abs() <= 1e-12 * scale * scale * scale {
        return None;
    }
    let mut x = [0.0; 3];
    for (k, xk) in x.iter_mut().enumerate() {
        let mut a = m;
        for i in 0..3 {
            a[i][k] = b[i];
        }
        *xk = det(a) / d;
    }
    Some(x)
}

/// Values at the nodes of `mesh` from cell values: mean over the cells around a node of `T_c + g_c . (x_node - x_c)`, `g_c` the
/// least-squares gradient over the face neighbours (exact for linear fields, boundary nodes included; a cell without a full-rank
/// stencil uses a zero gradient).
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn node_values(mesh: &Mesh, cells: &[f64]) -> Result<Vec<f64>, String> {
    if cells.len() != mesh.n_cells() {
        return Err(format!(
            "node_values: {} cell values for {} cells",
            cells.len(),
            mesh.n_cells()
        ));
    }
    if cells.iter().any(|v| !v.is_finite()) {
        return Err("node_values: non-finite cell value".into());
    }
    let cc = mesh.cell_centres();
    let mut grad = vec![[0.0; 3]; mesh.n_cells()];
    for (c, g) in grad.iter_mut().enumerate() {
        let (mut a, mut b) = ([[0.0; 3]; 3], [0.0; 3]);
        for nb in mesh.cell_neighbours(c) {
            let d = vec3::sub(cc[nb], cc[c]);
            let w = 1.0 / vec3::dot(d, d);
            for i in 0..3 {
                for j in 0..3 {
                    a[i][j] += w * d[i] * d[j];
                }
                b[i] += w * d[i] * (cells[nb] - cells[c]);
            }
        }
        if let Some(x) = solve3(a, b) {
            *g = x;
        }
    }
    let mut sum = vec![0.0; mesh.n_points()];
    let mut cnt = vec![0usize; mesh.n_points()];
    for c in 0..mesh.n_cells() {
        let mut pts: Vec<usize> = mesh
            .cell_faces(c)
            .iter()
            .flat_map(|&f| mesh.face_points(f).iter().copied())
            .collect();
        pts.sort_unstable();
        pts.dedup();
        for n in pts {
            let x = mesh.points()[n];
            sum[n] += cells[c] + vec3::dot(grad[c], vec3::sub(x, cc[c]));
            cnt[n] += 1;
        }
    }
    Ok(sum
        .iter()
        .zip(&cnt)
        .map(|(s, &n)| if n > 0 { s / n as f64 } else { f64::NAN })
        .collect())
}

/// Deck with the nodes of a structural volume mesh and one `TEMP` set (no elements).
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn temperature_deck(structure: &Mesh, node_t: &[f64], sid: i64) -> Result<Deck, String> {
    if node_t.len() != structure.n_points() {
        return Err(format!(
            "temperature_deck: {} nodal values for {} nodes",
            node_t.len(),
            structure.n_points()
        ));
    }
    let mut d = Deck::default();
    for (i, x) in structure.points().iter().enumerate() {
        d.grids.push((i as i64 + 1, *x));
        d.temps.push((sid, i as i64 + 1, node_t[i]));
    }
    Ok(d)
}

// ---------------------------------------------------------------------------------------------------------------------------
// Heat-rate loads: wall heat flux of the fluid mapped onto shell elements and written as `RCFDQ` cards.
// ---------------------------------------------------------------------------------------------------------------------------

/// Heat flux leaving the fluid through each face of `patch` [W/m^2], `q_f = -k dT/dn` with `dT/dn` the outward normal gradient
/// from the temperature boundary condition: the per-face form of [`crate::integrals::conductive_heat_flow`] (which is
/// `sum q_f |S_f|`). Positive values heat the structure.
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn wall_heat_flux(
    geom: &rcfd_fv::FvGeometry,
    patch: &str,
    t: &rcfd_fv::ScalarField,
    k: f64,
) -> Result<Vec<f64>, String> {
    let p = geom
        .mesh
        .patch(patch)
        .ok_or_else(|| format!("unknown patch '{patch}'"))?;
    if !k.is_finite() {
        return Err("wall_heat_flux: non-finite conductivity".into());
    }
    let coeffs = t.boundary_coeffs(geom);
    let own = geom.mesh.owner();
    Ok(p.faces()
        .map(|f| -k * coeffs[f - geom.n_internal].gradient(t.values[own[f]]))
        .collect())
}

/// Heat rate `sum q_f |S_f|` [W] of a face heat flux on a patch of the fluid mesh.
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn fluid_heat_rate(mesh: &Mesh, patch: &str, q: &[f64]) -> Result<f64, String> {
    let faces = patch_faces(mesh, patch, q.len())?;
    if q.iter().any(|v| !v.is_finite()) {
        return Err("fluid_heat_rate: the heat flux contains a non-finite value".into());
    }
    Ok(faces.zip(q).map(|(f, v)| v * mesh.face_area(f)).sum())
}

fn param_area(r: &ParamRect) -> f64 {
    (r.u[1] - r.u[0]) * (r.v[1] - r.v[0])
}

/// Conservative mapping of a face heat flux: the heat rate `q_s A_s` of each source face is split over the
/// targets in the proportion `|s cap t| / |s| = w_ts |t| / |s|` (`w_ts` the target-normalised weights of [`overlap_weights`]),
/// and `q_t = Q_t / A_t`. The total heat rate is conserved when the target surface covers every source face.
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn map_heat_flux_conservative(
    weights: &[Vec<(usize, f64)>],
    src_rects: &[ParamRect],
    src_areas: &[f64],
    tgt_rects: &[ParamRect],
    tgt_areas: &[f64],
    q: &[f64],
) -> Result<Vec<f64>, String> {
    if src_rects.len() != q.len() || src_areas.len() != q.len() {
        return Err(format!(
            "map_heat_flux_conservative: {} source rectangles, {} source areas, {} heat-flux values",
            src_rects.len(),
            src_areas.len(),
            q.len()
        ));
    }
    if tgt_rects.len() != weights.len() || tgt_areas.len() != weights.len() {
        return Err(format!(
            "map_heat_flux_conservative: {} weight rows, {} target rectangles, {} target areas",
            weights.len(),
            tgt_rects.len(),
            tgt_areas.len()
        ));
    }
    if q.iter().any(|v| !v.is_finite()) {
        return Err("map_heat_flux_conservative: the source heat flux contains a non-finite value".into());
    }
    let mut out = Vec::with_capacity(weights.len());
    for (t, row) in weights.iter().enumerate() {
        let at = tgt_areas[t];
        if !(at > 0.0 && at.is_finite()) {
            return Err(format!(
                "map_heat_flux_conservative: target element {t} has zero or invalid area"
            ));
        }
        let pt = param_area(&tgt_rects[t]);
        let mut qt = 0.0;
        for &(s, w) in row {
            let ps =
                param_area(src_rects.get(s).ok_or_else(|| {
                    format!("map_heat_flux_conservative: target element {t} refers to source face {s}")
                })?);
            if ps.is_nan() || ps <= 0.0 {
                return Err(format!(
                    "map_heat_flux_conservative: source face {s} has zero parameter area"
                ));
            }
            qt += w * (pt / ps) * q[s] * src_areas[s];
        }
        out.push(qt / at);
    }
    Ok(out)
}

/// `RCFDQ` heat-flux loads of set `sid` for the elements of a shell surface (element ids from 1, as [`shell_deck`]).
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn shell_heat_flux(surface: &ShellSurface, q: &[f64], sid: i64) -> Result<Vec<HeatFlux>, String> {
    if q.len() != surface.quads.len() {
        return Err(format!(
            "shell_heat_flux: {} element heat fluxes for {} elements",
            q.len(),
            surface.quads.len()
        ));
    }
    Ok(q.iter()
        .enumerate()
        .map(|(k, &v)| HeatFlux {
            sid,
            eid: k as i64 + 1,
            q: v,
        })
        .collect())
}
