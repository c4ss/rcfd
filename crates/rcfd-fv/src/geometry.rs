//! Derived finite-volume geometry: interpolation weights, cell-to-cell
//! vectors, over-relaxed diffusion coefficients and periodic face maps.

use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{cancel, Error, Result};
use rcfd_linalg::LduAddressing;
use rcfd_mesh::overlap::Spaces;
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::HashMap;
use std::sync::Arc;

/// Mesh plus the face-based quantities used by every discretisation.
#[derive(Debug, Clone)]
pub struct FvGeometry {
    /// Underlying mesh.
    pub mesh: Arc<Mesh>,
    /// Number of internal faces.
    pub n_internal: usize,
    /// Linear interpolation weight of the owner cell, per internal face.
    pub weights: Vec<f64>,
    /// Internal faces: neighbour centre minus owner centre. Boundary faces:
    /// face centre minus owner centre.
    pub delta: Vec<Vec3>,
    /// Over-relaxed diffusion geometry coefficient `|S|^2 / (S . d)` per face
    /// (so that flux = gamma * coeff * (phi_N - phi_P) on internal faces).
    /// Boundary faces: `|S| / dn` with `dn` the normal distance.
    pub lap_coeff: Vec<f64>,
    /// Normal distance from owner centre to the face, per boundary face
    /// (index `f - n_internal`).
    pub dn: Vec<f64>,
    /// Per face: true for faces on `Empty` patches (excluded from all operators).
    pub empty: Vec<bool>,
    /// Directions that are solved (false for the empty direction of 2D meshes).
    pub active: [bool; 3],
    /// Per patch: for periodic patches the global partner face of each local face.
    pub periodic_partner: Vec<Option<Vec<usize>>>,
    /// Per patch: for rotationally periodic patches the matrix that expresses a vector
    /// living at the partner patch in the local frame of this patch (`R^T`, row-major).
    pub periodic_rot: Vec<Option<[[f64; 3]; 3]>>,
    /// Per boundary face (`f - n_internal`): the face belongs to a periodic patch.
    pub coupled_face: Vec<bool>,
    /// Shared matrix addressing.
    pub addressing: Arc<LduAddressing>,
    /// The separate spaces of the mesh, each with a pressure level of its own; `None` = one level for the whole mesh. Set for a
    /// run that changes its mesh, where a gap that shuts parts the flow (F-1509, ADR 1673 amendment 5).
    pub spaces: Option<Arc<Spaces>>,
    /// The fit of the `linear_upwind` gradient over the point neighbours; `None`: over the cells across the faces (ADR 1670).
    pub point_fit: Option<Arc<crate::point_fit::PointFit>>,
}

impl FvGeometry {
    /// Compute the geometry of `mesh`.
    pub fn new(mesh: Arc<Mesh>) -> Result<Self> {
        let n_int = mesh.n_internal_faces();
        let nf = mesh.n_faces();
        let sf = mesh.face_area_vectors();
        let cf = mesh.face_centres();
        let cc = mesh.cell_centres();
        let (own, nei) = (mesh.owner(), mesh.neighbour());
        let mut weights = vec![0.5; n_int];
        let mut delta = vec![[0.0; 3]; nf];
        let mut lap = vec![0.0; nf];
        let mut dn = vec![0.0; nf - n_int];
        for f in 0..n_int {
            cancel::step(f);
            let (o, n) = (own[f], nei[f]);
            delta[f] = vec3::sub(cc[n], cc[o]);
            let d_o = vec3::dot(sf[f], vec3::sub(cf[f], cc[o])).abs();
            let d_n = vec3::dot(sf[f], vec3::sub(cc[n], cf[f])).abs();
            weights[f] = d_n / (d_o + d_n);
            lap[f] = vec3::dot(sf[f], sf[f]) / vec3::dot(sf[f], delta[f]);
        }
        for f in n_int..nf {
            delta[f] = vec3::sub(cf[f], cc[own[f]]);
            let a = vec3::norm(sf[f]);
            dn[f - n_int] = vec3::dot(sf[f], delta[f]).abs() / a;
            lap[f] = a / dn[f - n_int];
        }
        let mut empty = vec![false; nf];
        let mut active = [true; 3];
        for p in mesh.patches() {
            if p.kind == PatchKind::Empty {
                for f in p.faces() {
                    empty[f] = true;
                    let n = vec3::unit(sf[f]);
                    for (d, a) in active.iter_mut().enumerate() {
                        if n[d].abs() > 0.99 {
                            *a = false;
                        }
                    }
                }
            }
        }
        let periodic_partner = mesh
            .patches()
            .iter()
            .map(|p| {
                p.periodic_with
                    .as_ref()
                    .map(|q| periodic_map(&mesh, &p.name, q, p.rotation.as_ref()))
                    .transpose()
            })
            .collect::<Result<Vec<_>>>()?;
        let periodic_rot = mesh
            .patches()
            .iter()
            .map(|p| {
                p.rotation.as_ref().map(|r| {
                    let m = r.matrix();
                    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
                })
            })
            .collect();
        let mut coupled_face = vec![false; nf - n_int];
        for (pi, p) in mesh.patches().iter().enumerate() {
            if periodic_partner[pi].is_some() {
                for f in p.faces() {
                    coupled_face[f - n_int] = true;
                }
            }
        }
        let addressing = Arc::new(LduAddressing {
            n: mesh.n_cells(),
            lower: own[..n_int].to_vec(),
            upper: nei.to_vec(),
        });
        Ok(FvGeometry {
            mesh,
            n_internal: n_int,
            weights,
            delta,
            lap_coeff: lap,
            dn,
            empty,
            active,
            periodic_partner,
            periodic_rot,
            coupled_face,
            addressing,
            spaces: None,
            point_fit: None,
        })
    }

    /// This geometry with its separate spaces, if it has more than one.
    pub fn with_spaces(mut self) -> Self {
        let spaces = Spaces::new(&self.mesh);
        self.spaces = (spaces.count() > 1).then(|| Arc::new(spaces));
        self
    }

    /// This geometry with the `linear_upwind` gradient fitted over the point neighbours (F-1570, ADR 1670 amendment 3).
    pub fn with_point_fit(mut self) -> Self {
        self.point_fit = Some(Arc::new(crate::point_fit::PointFit::new(&self)));
        self
    }

    /// The geometry of `mesh`, which takes the place of this one's in a run: with the fit over the point neighbours, formed from the
    /// new cells, if this one has it. `same_cells`: `mesh` is this mesh with its points moved, so its neighbours and
    /// its separate spaces stay.
    pub fn followed_by(&self, mesh: Arc<Mesh>, same_cells: bool) -> Result<Self> {
        let mut next = Self::new(mesh)?;
        if same_cells {
            next.spaces = self.spaces.clone();
        }
        next.point_fit = match &self.point_fit {
            Some(fit) if same_cells => Some(Arc::new(fit.moved(&next))),
            Some(_) => return Ok(next.with_point_fit()),
            None => None,
        };
        Ok(next)
    }

    /// An error if `next`, which takes the place of this geometry in a run, does not keep its fit of the `linear_upwind` gradient.
    pub(crate) fn same_fit(&self, next: &Self) -> std::result::Result<(), String> {
        if self.point_fit.is_some() == next.point_fit.is_some() {
            Ok(())
        } else {
            Err("the new mesh does not keep the choice of solver.linear_upwind_gradient (ADR 1670)".into())
        }
    }

    /// Number of cells.
    pub fn n_cells(&self) -> usize {
        self.mesh.n_cells()
    }

    /// Unit normal of a face.
    pub fn normal(&self, f: usize) -> Vec3 {
        vec3::unit(self.mesh.face_area_vectors()[f])
    }

    /// Faces of all non-empty boundary patches with their patch index.
    pub fn boundary_faces(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.mesh
            .patches()
            .iter()
            .enumerate()
            .flat_map(|(pi, p)| p.faces().map(move |f| (pi, f)))
            .filter(|&(_, f)| !self.empty[f])
    }

    /// The flow through every periodic pair of patches by the face flux `phi` (F-1850, ADR 1906), in the order of its first patch.
    pub fn joined_flows(&self, phi: &[f64]) -> Vec<JoinedFlow> {
        let patches = self.mesh.patches();
        let mut out = Vec::new();
        for (i, p) in patches.iter().enumerate() {
            let Some(&across) = self.periodic_partner[i].as_ref().and_then(|map| map.first()) else {
                continue;
            };
            let Some(j) = patches.iter().position(|q| q.faces().contains(&across)) else {
                continue;
            };
            if j < i {
                continue;
            }
            let both = p.faces().chain(patches[j].faces().filter(|_| j != i));
            let (mut net, mut through) = (0.0, 0.0);
            for f in both.filter(|&f| !self.empty[f]) {
                net += phi[f];
                through += 0.5 * phi[f].abs();
            }
            out.push(JoinedFlow {
                patches: [i, j],
                net,
                through,
            });
        }
        out
    }

    /// The periodic face pairs (F-295, ADR 0205 D5): every face of every periodic patch in exactly one pair `f < g`, each the
    /// other's partner, with the weight `w = dn_g / (dn_f + dn_g)` of the owner of `f`. An error when the partner maps are not
    /// a pairing: a face whose partner lies on a patch without a map, or whose partner's partner is not the face.
    pub fn periodic_pairs(&self) -> Result<Vec<PeriodicPair>> {
        let mesh = &self.mesh;
        let n_int = self.n_internal;
        // partner of every periodic boundary face (index f - n_internal)
        let mut partner = vec![usize::MAX; mesh.n_faces() - n_int];
        for (pi, p) in mesh.patches().iter().enumerate() {
            if let Some(map) = &self.periodic_partner[pi] {
                for (local, f) in p.faces().enumerate() {
                    partner[f - n_int] = map[local];
                }
            }
        }
        let mut pairs = Vec::new();
        for (i, &g) in partner.iter().enumerate() {
            if g == usize::MAX {
                continue;
            }
            let f = n_int + i;
            let back = if g >= n_int && g != f {
                partner[g - n_int]
            } else {
                usize::MAX
            };
            if back != f {
                return Err(Error::Mesh(format!(
                    "the periodic faces are not paired: the partner of face {f} is face {g}, whose partner is {}",
                    if back == usize::MAX {
                        "not set".to_string()
                    } else {
                        format!("face {back}")
                    }
                )));
            }
            if f < g {
                let (dn_f, dn_g) = (self.dn[f - n_int], self.dn[g - n_int]);
                pairs.push(PeriodicPair {
                    f,
                    g,
                    w: dn_g / (dn_f + dn_g),
                });
            }
        }
        Ok(pairs)
    }
}

/// The flow through one periodic pair of patches ([`FvGeometry::joined_flows`]), in the unit of the flux.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JoinedFlow {
    /// Indices of the two patches, the lower one first.
    pub patches: [usize; 2],
    /// Sum of the flux out of both patches; zero where what leaves by one comes in by the other.
    pub net: f64,
    /// Half the sum of its size over the faces of both.
    pub through: f64,
}

/// One pair of periodic faces (F-295, ADR 0205): `f < g`, each the other's partner; `w = dn_g / (dn_f + dn_g)` is the linear
/// interpolation weight of the owner of `f` across the seam (the weight of the periodic condition's face value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeriodicPair {
    /// The face of the lower global index.
    pub f: usize,
    /// Its partner face.
    pub g: usize,
    /// Weight of the owner of `f`.
    pub w: f64,
}

/// Match each face of `patch` to the face of `partner` obtained by a pure
/// translation, or by the patch rotation when one is given. Matching is
/// geometric, so it does not depend on face ordering.
fn periodic_map(
    mesh: &Mesh,
    patch: &str,
    partner: &str,
    rotation: Option<&rcfd_mesh::PeriodicRotation>,
) -> Result<Vec<usize>> {
    let p = mesh.patch(patch).ok_or_else(|| Error::PathNotFound(patch.into()))?;
    let q = mesh.patch(partner).ok_or_else(|| Error::PathNotFound(partner.into()))?;
    if p.size != q.size {
        return Err(Error::Mesh(format!(
            "periodic patches {patch}/{partner} differ in face count"
        )));
    }
    let cf = mesh.face_centres();
    let mean = |r: std::ops::Range<usize>| {
        let mut m = [0.0; 3];
        let n = r.len() as f64;
        for f in r {
            vec3::axpy(&mut m, 1.0 / n, cf[f]);
        }
        m
    };
    let shift = if rotation.is_some() {
        [0.0; 3]
    } else {
        vec3::sub(mean(q.faces()), mean(p.faces()))
    };
    let scale = (vec3::norm(shift)).max(1e-30);
    let tol = 1e-6 * scale.max(mesh.total_volume().cbrt());
    let target = |f: usize| match rotation {
        Some(r) => r.apply_point(cf[f]),
        None => vec3::add(cf[f], shift),
    };
    let targets: Vec<Vec3> = p.faces().map(target).collect();
    let mut used = vec![false; q.size];
    let mut out = Vec::with_capacity(p.size);
    for found in nearest_within(&targets, &cf[q.faces()], tol) {
        match found {
            Some(i) if !used[i] => {
                used[i] = true;
                out.push(q.start + i);
            }
            _ => {
                return Err(Error::Mesh(format!(
                    "periodic patches {patch}/{partner} are not matched by the periodic transform"
                )))
            }
        }
    }
    Ok(out)
}

/// For each target the index of the nearest of `points`, of equal distances the first, or `None` if none is within `tol`
/// (F-1549, ADR 1655).
pub fn nearest_within(targets: &[Vec3], points: &[Vec3], tol: f64) -> Vec<Option<usize>> {
    // cubes so wide, also against the rounding of `x / width`, that a point within `tol` is at most one cube away
    let largest = points.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
    let width = (2.0 * tol).max(largest * 2f64.powi(-40));
    let cube = |p: Vec3| p.map(|x| (x / width).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (i, p) in points.iter().enumerate() {
        grid.entry(cube(*p)).or_default().push(i);
    }
    let nearest = |t: &Vec3| {
        let c = cube(*t);
        let mut best: Option<(f64, usize)> = None;
        let reach = -1..=1i64;
        for x in reach.clone() {
            for y in reach.clone() {
                for z in reach.clone() {
                    let near = [c[0].saturating_add(x), c[1].saturating_add(y), c[2].saturating_add(z)];
                    for &i in grid.get(&near).into_iter().flatten() {
                        let d = vec3::norm(vec3::sub(points[i], *t));
                        if d <= tol && best.map_or(true, |(e, j)| d < e || (d == e && i < j)) {
                            best = Some((d, i));
                        }
                    }
                }
            }
        }
        best.map(|b| b.1)
    };
    targets.iter().map(nearest).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_mesh::gen::{box_mesh, cavity_2d, Grading};

    #[test]
    fn weights_and_coefficients_on_stretched_mesh() {
        let m = Arc::new(
            box_mesh(
                [4, 3, 2],
                [1.0, 1.0, 1.0],
                [Grading::Expansion(3.0), Grading::Uniform, Grading::Uniform],
            )
            .unwrap(),
        );
        let g = FvGeometry::new(m.clone()).unwrap();
        assert!(g.weights.iter().all(|&w| w > 0.0 && w < 1.0));
        // orthogonal mesh: lap_coeff = |S| / |d|
        for f in 0..g.n_internal {
            let expect = m.face_area(f) / vec3::norm(g.delta[f]);
            assert!((g.lap_coeff[f] - expect).abs() < 1e-12 * expect);
        }
        // boundary normal distance on a unit-width uniform direction: half a cell
        assert!(g.dn.iter().all(|&d| d > 0.0));
        assert!(g.active == [true; 3]);
    }

    #[test]
    fn empty_direction_detected_in_2d() {
        let m = Arc::new(cavity_2d(4, 1.0).unwrap());
        let g = FvGeometry::new(m).unwrap();
        assert_eq!(g.active, [true, true, false]);
        assert_eq!(g.empty.iter().filter(|&&e| e).count(), 2 * 16);
        assert_eq!(g.boundary_faces().count(), 4 * 4);
    }

    #[test]
    fn periodic_map_is_geometric_and_bijective() {
        let mut m = box_mesh([3, 2, 1], [3.0, 2.0, 1.0], [Grading::Uniform; 3]).unwrap();
        let names: Vec<String> = m.patches().iter().map(|p| p.name.clone()).collect();
        assert!(names.len() >= 6, "{names:?}");
        let lo = names
            .iter()
            .find(|n| n.contains("x") && (n.contains("min") || n.contains("0") || n.contains("left")))
            .cloned();
        let _ = lo;
        // find the two patches whose face normals point -x and +x
        let mut minus = None;
        let mut plus = None;
        for p in m.patches() {
            let n = vec3::unit(m.face_area_vectors()[p.start]);
            if n[0] < -0.9 {
                minus = Some(p.name.clone());
            }
            if n[0] > 0.9 {
                plus = Some(p.name.clone());
            }
        }
        let (a, b) = (minus.unwrap(), plus.unwrap());
        m.set_periodic(&a, &b).unwrap();
        m.set_periodic(&b, &a).unwrap();
        let g = FvGeometry::new(Arc::new(m)).unwrap();
        let pi = g.mesh.patches().iter().position(|p| p.name == a).unwrap();
        let map = g.periodic_partner[pi].as_ref().unwrap();
        for (i, &partner) in map.iter().enumerate() {
            let f = g.mesh.patches()[pi].start + i;
            let (cf, cp) = (g.mesh.face_centres()[f], g.mesh.face_centres()[partner]);
            assert!(
                (cp[0] - cf[0] - 3.0).abs() < 1e-12 && (cp[1] - cf[1]).abs() < 1e-12 && (cp[2] - cf[2]).abs() < 1e-12
            );
        }
    }
}
