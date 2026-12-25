//! Rotating zones (frozen rotors) of the compressible solver, with the absolute velocity as unknown (F-1413, ADR 1531).
//!
//! In a zone that turns with the frame velocity `w = Omega x (r - o)` the balance of `U = (rho, rho u, rho E)` has the flux
//! `F(U).n - (w.n) U` and the momentum source `-Omega x (rho u)` (ADR 1531 DR1). Along a streamline of the zone the rothalpy
//! `H - w.u` is constant ([`crate::mixing_plane::rothalpy`]; Wu 1952, eq. (9)).

use crate::geometry::FvGeometry;
use crate::sources::MrfZone;
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};

/// Largest `|w.S| / (|Omega| r |S|)` of a face at the edge of a zone that does not turn with it: such a face is part of a
/// surface of revolution (the limit of the incompressible MRF zone, ADR 0008).
pub const REVOLUTION_TOLERANCE: f64 = 1e-6;

/// A zone of cells that turns about an axis.
#[derive(Debug, Clone)]
pub struct RotatingZone {
    /// Axis and speed. With `cyclic_seams` the faces of a periodic pair with both cells in the zone turn with it, as inner
    /// faces do (F-1424, ADR 1540 D3).
    pub frame: MrfZone,
    /// The cells of the zone.
    pub cells: Vec<bool>,
}

/// The zones of a solver as its residual needs them.
#[derive(Debug, Clone)]
pub(crate) struct FrameSpeeds {
    /// Normal speed of the frame at every face along the owner's outward normal; 0 outside the zones and at their edge.
    pub(crate) normal: Vec<f64>,
    /// The cells of the zones, each with the angular velocity vector of its zone.
    pub(crate) spin: Vec<(usize, Vec3)>,
}

impl RotatingZone {
    /// The integral of `w.dS` over face `f`, on the triangles that also give its area vector
    /// ([`rcfd_mesh::polygon_geometry`]). `w` is linear and free of divergence, so these values sum to zero over the faces of
    /// a closed cell, also where they are warped (ADR 1531 DR3).
    pub fn frame_flux(&self, geom: &FvGeometry, f: usize) -> f64 {
        let mesh = &geom.mesh;
        let ids = mesh.face_points(f);
        let p = |i: usize| mesh.points()[ids[i % ids.len()]];
        let mid = vec3::scale(
            (0..ids.len()).fold([0.0; 3], |s, i| vec3::add(s, p(i))),
            1.0 / ids.len() as f64,
        );
        let part = |i: usize| {
            let (a, b) = (p(i), p(i + 1));
            let s = vec3::scale(vec3::cross(vec3::sub(b, a), vec3::sub(mid, a)), 0.5);
            let x = vec3::scale(vec3::add(vec3::add(a, b), mid), 1.0 / 3.0);
            vec3::dot(self.frame.frame_velocity(x), s)
        };
        (0..ids.len()).map(part).sum()
    }

    /// Whether the frame flux belongs to face `f`: both cells in the zone, or a boundary face of a zone cell on a patch that
    /// turns with the zone (`turning`, per boundary face). `None` for a face that does not touch the zone.
    fn turns(&self, geom: &FvGeometry, turning: &[bool], f: usize) -> Option<bool> {
        let mesh = &geom.mesh;
        let owner = self.cells[mesh.owner()[f]];
        if geom.empty[f] {
            return None;
        }
        if f >= geom.n_internal {
            return owner.then(|| turning[f - geom.n_internal]);
        }
        let neighbour = self.cells[mesh.neighbour()[f]];
        (owner || neighbour).then_some(owner && neighbour)
    }

    /// `turning` with the faces of the zone's seams added ([`MrfZone::cyclic_seams`]).
    fn with_seams(&self, geom: &FvGeometry, turning: &[bool]) -> Vec<bool> {
        let mut out = turning.to_vec();
        for (f, _) in self.frame.seam_pairs(geom, &self.cells) {
            out[f - geom.n_internal] = true;
        }
        out
    }

    /// The worst `|w.S| / (|Omega| r |S|)` over the faces at the edge of the zone that do not turn with it (interface to
    /// other cells, open patches), with its face. Zero for surfaces of revolution about the axis. A seam face counts with the
    /// sum of the frame fluxes of its pair, which is zero for a pair that turns about the axis of the zone.
    pub fn worst_non_axisymmetry(&self, geom: &FvGeometry, turning_patches: &[bool]) -> (f64, Option<usize>) {
        let turning = self.with_seams(geom, &by_face(geom, turning_patches));
        let mut pair = vec![None; geom.mesh.n_faces()];
        for (f, g) in self.frame.seam_pairs(geom, &self.cells) {
            pair[f] = Some(g);
        }
        let (fc, sf) = (geom.mesh.face_centres(), geom.mesh.face_area_vectors());
        let mut worst = (0.0, None);
        for f in 0..geom.mesh.n_faces() {
            if self.turns(geom, &turning, f) != Some(false) && pair[f].is_none() {
                continue;
            }
            let rel = vec3::sub(fc[f], self.frame.origin);
            let r = vec3::norm(vec3::cross(self.frame.axis, rel));
            let scale = self.frame.omega.abs() * r * vec3::norm(sf[f]);
            if scale > 0.0 {
                let v = (self.frame_flux(geom, f) + pair[f].map_or(0.0, |g| self.frame_flux(geom, g))).abs() / scale;
                if v > worst.0 {
                    worst = (v, Some(f));
                }
            }
        }
        worst
    }
}

/// Per boundary face, whether its patch turns.
fn by_face(geom: &FvGeometry, patches: &[bool]) -> Vec<bool> {
    let mut out = vec![false; geom.mesh.n_faces() - geom.n_internal];
    for (p, &turns) in geom.mesh.patches().iter().zip(patches) {
        for f in p.faces() {
            out[f - geom.n_internal] = turns;
        }
    }
    out
}

impl FrameSpeeds {
    /// Check the zones and find the speed of every face. `turning_patches` says of every mesh patch whether it turns with
    /// the zone behind it (slip walls); the others must be surfaces of revolution there.
    pub(crate) fn new(geom: &FvGeometry, zones: &[RotatingZone], turning_patches: &[bool]) -> Result<Self> {
        let bad = |i: usize, reason: String| {
            Err(Error::InvalidValue {
                path: format!("rotating_zone[{i}]"),
                reason,
            })
        };
        let mesh = &geom.mesh;
        let turning = by_face(geom, turning_patches);
        let mut out = FrameSpeeds {
            normal: vec![0.0; mesh.n_faces()],
            spin: Vec::new(),
        };
        let mut taken = vec![false; mesh.n_cells()];
        for (i, z) in zones.iter().enumerate() {
            if z.cells.len() != mesh.n_cells() || turning_patches.len() != mesh.patches().len() {
                return bad(i, "needs one flag per cell and one per patch".into());
            }
            let axis = vec3::norm(z.frame.axis);
            if !(z.frame.omega.is_finite() && (axis - 1.0).abs() < 1e-9) {
                return bad(i, "needs a finite angular velocity and a unit axis".into());
            }
            let (worst, face) = z.worst_non_axisymmetry(geom, turning_patches);
            if let (true, Some(f)) = (worst > REVOLUTION_TOLERANCE, face) {
                return bad(
                    i,
                    format!("face {f} at the edge of the zone is not part of a surface of revolution about the axis ({worst:.2e}, limit {REVOLUTION_TOLERANCE:e})"),
                );
            }
            let turning = z.with_seams(geom, &turning);
            let spin = vec3::scale(z.frame.axis, z.frame.omega);
            for c in (0..mesh.n_cells()).filter(|&c| z.cells[c]) {
                if std::mem::replace(&mut taken[c], true) {
                    return bad(i, format!("shares cell {c} with another zone"));
                }
                out.spin.push((c, spin));
            }
            for f in 0..mesh.n_faces() {
                if z.turns(geom, &turning, f) == Some(true) {
                    out.normal[f] = z.frame_flux(geom, f) / vec3::norm(mesh.face_area_vectors()[f]);
                }
            }
        }
        Ok(out)
    }
}
