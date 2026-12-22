//! The Rhie-Chow defect of a sliding interface carried over a turning step (F-1258, ADR 1340).
//!
//! A sliding step gives its new interface faces no old defect `phi - (u)_f . S`. Over the face area the defect is a normal velocity on
//! the cylinder; [`InterfaceDefect`] holds it in the stator's frame and gives each new face the mean over the old faces it
//! overlaps. The old flux, its projection and the mesh flux are not touched.
//!
//! The values are in the order of [`InterfaceDefect::faces`] and, on a sector, the wrap pairs after them; the solver has no old defect
//! on a wrap pair, so the value of a pair serves only the direct faces that later lie over it.

use crate::convection::face_flux;
use crate::geometry::FvGeometry;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::motion::mat_vec;
use rcfd_mesh::sliding::SlidingMesh;
use rcfd_mesh::sliding_overlap::{overlap_means, InterfaceFace};
use rcfd_mesh::sliding_periodic::{PeriodicSlidingMesh, Periodicity};
use rcfd_mesh::Mesh;

/// How the defect of the interface faces of one joined mesh goes to those of the next.
#[derive(Debug, Clone)]
pub struct InterfaceDefect {
    /// Per new face, the old faces it overlaps and their fractions.
    means: Vec<Vec<(usize, f64)>>,
    old_area: Vec<f64>,
    new_area: Vec<f64>,
    /// The direct interface faces of the new mesh.
    faces: Vec<usize>,
}

/// The direct faces, then the stator copies of the wrap pairs, each with its stator cell.
fn listed(m: &Mesh, faces: &[usize], pairs: &[(usize, usize)]) -> Vec<InterfaceFace> {
    let direct = faces.iter().map(|&f| (f, m.neighbour()[f]));
    direct.chain(pairs.iter().map(|&(_, f)| (f, m.owner()[f]))).collect()
}

impl InterfaceDefect {
    /// From `old` to `new` of a full annulus.
    pub fn annulus(old: &SlidingMesh, new: &SlidingMesh) -> InterfaceDefect {
        let [a, b] = [old, new].map(|m| listed(&m.mesh, &m.report.interface_faces, &[]));
        Self::between((&old.mesh, &a), (&new.mesh, &b), new.origin(), new.axis(), b.len())
    }

    /// From `old` to `new` of a sector, over a re-imaging step too. A planar pair is refused.
    pub fn sector(old: &PeriodicSlidingMesh, new: &PeriodicSlidingMesh) -> Result<InterfaceDefect, String> {
        let Periodicity::Rotation { origin, axis, .. } = new.periodicity() else {
            return Err("carrying the interface defect is not available with the planar slider".into());
        };
        let [a, b] = [old, new].map(|m| listed(&m.mesh, &m.report.join.interface_faces, &m.report.wrap_pairs));
        let direct = new.report.join.interface_faces.len();
        Ok(Self::between(
            (&old.mesh, &a),
            (&new.mesh, &b),
            origin,
            vec3::unit(axis),
            direct,
        ))
    }

    fn between(
        old: (&Mesh, &[InterfaceFace]),
        new: (&Mesh, &[InterfaceFace]),
        origin: Vec3,
        axis: Vec3,
        direct: usize,
    ) -> InterfaceDefect {
        let area = |(m, l): (&Mesh, &[InterfaceFace])| l.iter().map(|x| m.face_area(x.0)).collect();
        InterfaceDefect {
            means: overlap_means(old, new, origin, axis),
            old_area: area(old),
            new_area: area(new),
            faces: new.1[..direct].iter().map(|x| x.0).collect(),
        }
    }

    /// The direct interface faces of the new mesh.
    pub fn faces(&self) -> &[usize] {
        &self.faces
    }

    /// Per new face, the positions of the old faces it overlaps and the fractions of its area.
    pub fn means(&self) -> &[Vec<(usize, f64)>] {
        &self.means
    }

    /// The defects of the new faces from those of the old ones; `None` when `old` is not one value per old face.
    pub fn carry(&self, old: &[f64]) -> Option<Vec<f64>> {
        (old.len() == self.old_area.len()).then(|| {
            self.means
                .iter()
                .zip(&self.new_area)
                .map(|(parts, area)| area * parts.iter().map(|&(k, w)| w * (old[k] / self.old_area[k])).sum::<f64>())
                .collect()
        })
    }

    /// Writes the values `carried` of the direct faces into the defect of the internal faces.
    pub fn put(&self, carried: &[f64], defect: &mut [f64]) {
        for (&f, x) in self.faces.iter().zip(carried) {
            defect[f] = *x;
        }
    }
}

/// The defect of the interface faces of the annulus that `g` holds.
pub fn annulus_defect(g: &FvGeometry, m: &SlidingMesh, phi: &[f64], u: &[Vec3]) -> Vec<f64> {
    direct_defect(g, &m.report.interface_faces, phi, u)
}

fn direct_defect(g: &FvGeometry, faces: &[usize], phi: &[f64], u: &[Vec3]) -> Vec<f64> {
    let interp = face_flux(g, u, &vec![vec3::ZERO; g.mesh.n_boundary_faces()]);
    faces.iter().map(|&f| phi[f] - interp[f]).collect()
}

/// The defect of the direct faces of the sector that `g` holds, then of its wrap pairs, positive out of the rotor.
pub fn sector_defect(g: &FvGeometry, m: &PeriodicSlidingMesh, phi: &[f64], u: &[Vec3]) -> Vec<f64> {
    let mut d = direct_defect(g, &m.report.join.interface_faces, phi, u);
    let (own, sf, ni) = (g.mesh.owner(), g.mesh.face_area_vectors(), g.n_internal);
    let turn = m.wrap_rotation();
    d.extend(m.report.wrap_pairs.iter().map(|&(a, b)| {
        let (da, db) = (g.dn[a - ni], g.dn[b - ni]);
        let w = db / (da + db);
        let ub = turn.as_ref().map_or(u[own[b]], |r| mat_vec(r, u[own[b]]));
        let uf = vec3::add(vec3::scale(u[own[a]], w), vec3::scale(ub, 1.0 - w));
        phi[a] - vec3::dot(uf, sf[a])
    }));
    d
}
