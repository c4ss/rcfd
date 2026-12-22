//! A sliding rotor whose inner points move in the rotor frame (F-1043, ADR 1290 D1, D2).

use super::{bad, SlidingInterface, SlidingMesh};
use crate::motion::{moved_mesh, patch_points};
use rcfd_core::vec3::Vec3;
use rcfd_core::Result;

impl SlidingInterface {
    /// The pair with the rotor's points at `points` (reference position, angle 0) in place of its own. The points of the
    /// interface patch must be where they are, so the pair joins as before. Fails naming the cell when one is inverted.
    pub fn with_rotor_points(&self, points: Vec<Vec3>) -> Result<SlidingInterface> {
        if points.len() != self.rotor.n_points() {
            return bad(format!(
                "sliding interface: {} points for a rotor of {}",
                points.len(),
                self.rotor.n_points()
            ));
        }
        if let Some(p) = points.iter().position(|x| x.iter().any(|v| !v.is_finite())) {
            return bad(format!("sliding interface: rotor point {p} is not finite"));
        }
        for p in patch_points(&self.rotor, &self.rotor_patch).unwrap_or_default() {
            if points[p] != self.rotor.points()[p] {
                return bad(format!(
                    "sliding interface: point {p} of the rotor's interface patch '{}' may not move in the rotor frame",
                    self.rotor_patch
                ));
            }
        }
        Ok(SlidingInterface {
            rotor: moved_mesh(&self.rotor, points)?,
            ..self.clone()
        })
    }

    /// The name of the rotor's interface patch.
    pub fn rotor_patch(&self) -> &str {
        &self.rotor_patch
    }
}

impl SlidingMesh {
    /// [`SlidingMesh::rotor_swept_volumes`] of a rotor that also deformed: `before` is the joined mesh at this mesh's
    /// angle with the rotor's points where they were, in the rotor frame, at the old angle. Fails when the two do not have
    /// the same faces.
    pub fn swept_volumes_from(&self, before: &SlidingMesh, old_angle: f64) -> Result<Vec<f64>> {
        let (a, b) = (&self.mesh, &before.mesh);
        let same = before.angle == self.angle
            && before.n_rotor_cells == self.n_rotor_cells
            && before.interface == self.interface
            && a.n_points() == b.n_points()
            && a.owner() == b.owner()
            && a.neighbour() == b.neighbour()
            && (0..a.n_faces()).all(|f| a.face_points(f) == b.face_points(f));
        if !same {
            return bad("sliding interface: the rotor before the deformation does not join with the same faces");
        }
        self.swept_from_points(b.points(), old_angle)
    }
}
