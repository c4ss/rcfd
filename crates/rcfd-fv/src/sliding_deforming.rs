//! Step data of a sliding rotor whose walls deform (F-1043, ADR 1290).
//!
//! A rotor point is at `x(t) = O + R(theta(t)) (X - O + d(X, t))`: the displacement `d` is given in the rotor frame on the
//! points of the deforming walls, [`RotorDeformation`] extends it to the other points of the rotor block with the interface
//! held, and the rotation comes after it. The faces of the rotor then sweep the volume between the composed positions, and
//! the rest of the step is that of [`crate::sliding::sliding_step`]. `motion_mesh::DeformingRotorJoin` puts the parts together.

use crate::field::VectorField;
use crate::geometry::FvGeometry;
use crate::sliding::{sliding_step_swept, wall_conditions, PartCoupling, SlidingStep};
use crate::smoothing::{smooth_displacement, smooth_displacement_rounded, PatchClass, SmoothingMethod};
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::{mat_vec, patch_points, rotation_matrix};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use std::sync::Arc;

/// The rotor block of a sliding pair as an elastic body: its walls take a displacement, the interface does not move, the
/// points between them follow by the smoothing of F-063, always from the reference position.
pub struct RotorDeformation {
    reference: SlidingInterface,
    geom: FvGeometry,
    points: Vec<usize>,
    classes: Vec<PatchClass>,
    method: SmoothingMethod,
    control: SolveControl,
    independent: bool,
}

impl RotorDeformation {
    /// The rotor of `reference` with the deforming wall patches `walls` and the patches `slip` whose points slide in their
    /// plane; the points of every other patch stay. Refuses a patch the rotor does not have and its interface patch.
    pub fn new(
        reference: SlidingInterface,
        walls: &[String],
        slip: &[String],
        method: SmoothingMethod,
        control: SolveControl,
    ) -> Result<RotorDeformation, String> {
        let rotor = reference.rotor();
        let mut classes = vec![PatchClass::Fixed; rotor.patches().len()];
        for (names, class) in [(slip, PatchClass::Slip), (walls, PatchClass::Prescribed)] {
            for name in names {
                let i = rotor
                    .patches()
                    .iter()
                    .position(|p| p.name == *name && name != reference.rotor_patch())
                    .ok_or_else(|| {
                        format!("deforming rotor: '{name}' is not a patch of the rotor off the interface")
                    })?;
                classes[i] = class;
            }
        }
        let mut points: Vec<usize> = walls
            .iter()
            .flat_map(|w| patch_points(rotor, w).unwrap_or_default())
            .collect();
        points.sort_unstable();
        points.dedup();
        let geom = FvGeometry::new(Arc::new(rotor.clone())).map_err(|e| e.to_string())?;
        Ok(RotorDeformation {
            geom,
            points,
            classes,
            method,
            control,
            reference,
            independent: false,
        })
    }

    /// Take the planes of the slip patches so that the smoothing does not depend on where the loops of the faces start
    /// ([`smooth_displacement_rounded`]; F-1309, ADR 1409); off for a new one. It matters where the reference position is
    /// tilted against such a plane.
    pub fn set_independent_of_numbering(&mut self, on: bool) {
        self.independent = on;
    }

    /// Whether [`set_independent_of_numbering`](Self::set_independent_of_numbering) is on.
    pub fn is_independent_of_numbering(&self) -> bool {
        self.independent
    }

    /// The pair with the rotor in its reference position.
    pub fn reference(&self) -> &SlidingInterface {
        &self.reference
    }

    /// The pair with the rotor's walls displaced by `d(X)`, in the rotor frame at angle 0; `None` when `d` is zero at every
    /// wall point. Refuses, naming the point or the cell, a displacement that is not finite, one out of the plane of a 2-D
    /// mesh, one that moves the interface and one that inverts a cell.
    pub fn displaced(&self, d: impl Fn(Vec3) -> Vec3) -> Result<Option<SlidingInterface>, String> {
        let x0 = self.reference.rotor().points();
        let mut wall = vec![vec3::ZERO; x0.len()];
        for &p in &self.points {
            let v = d(x0[p]);
            if v.iter().any(|x| !x.is_finite()) {
                return Err(format!("the displacement of rotor point {p} is not finite"));
            }
            if (0..3).any(|k| v[k] != 0.0 && !self.geom.active[k]) {
                return Err(format!(
                    "the displacement of rotor point {p} leaves the plane of the 2-D mesh"
                ));
            }
            wall[p] = v;
        }
        if wall.iter().all(|v| *v == vec3::ZERO) {
            return Ok(None);
        }
        let smooth = if self.independent {
            smooth_displacement_rounded
        } else {
            smooth_displacement
        };
        let all = smooth(&self.geom, &self.classes, &wall, self.method, &self.control)?.settled(self.method)?;
        let points = x0.iter().zip(&all.displacement).map(|(x, d)| vec3::add(*x, *d));
        self.reference
            .with_rotor_points(points.collect())
            .map(Some)
            .map_err(|e| e.to_string())
    }
}

/// [`crate::sliding::sliding_step`] for a rotor that deforms while it turns: `before` is the joined mesh at the angle of
/// `new` with the displacement of the start of the step. With `before` equal to `new` it is `sliding_step`, bit for bit.
pub fn deforming_sliding_step(
    old_geom: &FvGeometry,
    old: &SlidingMesh,
    new: &SlidingMesh,
    before: &SlidingMesh,
    phi_old: &[f64],
    u_old: &[Vec3],
    dt: f64,
) -> Result<SlidingStep, String> {
    let swept = || new.swept_volumes_from(before, old.angle).map_err(|e| e.to_string());
    let rule = PartCoupling::LargestTarget;
    sliding_step_swept(old_geom, old, new, phi_old, u_old, dt, rule, swept)
}

/// [`crate::sliding::rotor_wall_conditions`] on a rotor that deforms (ADR 1290 D5). The walls `walls` turn at `omega_w`, or
/// are at rest (`None`); the normal velocity carries the mesh flux. On a turning wall the faces of the patches `deforming`
/// also have the tangential velocity of the displacement, the mean over the step. On a wall at rest, in a step that moves
/// the walls in the rotor frame, the old velocity in the pressure gradient is turned with the face, because the fluid there
/// does not go round with it.
#[allow(clippy::too_many_arguments)]
pub fn deforming_wall_conditions(
    u: &mut VectorField,
    step: &SlidingStep,
    old_geom: &FvGeometry,
    new: &SlidingMesh,
    before: &SlidingMesh,
    walls: &[String],
    deforming: &[String],
    omega_w: Option<f64>,
    dt: f64,
) -> Result<Vec<f64>, String> {
    let g = &step.geom;
    let (cf, cb) = (g.mesh.face_centres(), before.mesh.face_centres());
    if cb.len() != cf.len() {
        return Err("deforming_wall_conditions: the meshes do not have the same faces".into());
    }
    let mut moved = vec![vec3::ZERO; g.mesh.n_boundary_faces()];
    for name in deforming {
        let patch = g.mesh.patch(name);
        for f in patch
            .ok_or_else(|| format!("deforming_wall_conditions: no patch '{name}'"))?
            .faces()
        {
            moved[f - g.n_internal] = vec3::scale(vec3::sub(cf[f], cb[f]), 1.0 / dt);
        }
    }
    let deforms = moved.iter().any(|v| *v != vec3::ZERO);
    let turn = rotation_matrix(step.axis, step.angle - step.old_angle);
    let surface = |f: usize| {
        let w = if new.is_rotor_face(f) {
            omega_w.unwrap_or(0.0)
        } else {
            0.0
        };
        let rigid = vec3::scale(vec3::cross(step.axis, vec3::sub(cf[f], step.origin)), w);
        let v = moved[f - g.n_internal];
        if omega_w.is_some() && v != vec3::ZERO {
            vec3::add(rigid, v)
        } else {
            rigid
        }
    };
    let old = |f: usize, v: Vec3| {
        if omega_w.is_none() && deforms && new.is_rotor_face(f) {
            mat_vec(&turn, v)
        } else {
            v
        }
    };
    wall_conditions(u, step, old_geom, new, walls, dt, surface, old)
}
