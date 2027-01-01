//! One smoothing solve for each direction of a prescribed motion (F-1600, ADR 1685).
//!
//! The smoothed displacement is linear in the displacements of the walls while the mesh, the patch classes and the method stay
//! those of the first mesh. Points held on curved walls (F-1593) are put there afterwards, point by point. A law that turns by `a` about the unit axis `k` through `o` and shifts by `T` moves a wall point,
//! `r = p - o`, by `T + sin(a) k x r + 2 sin^2(a/2) k x (k x r)`: a sum of at most five fixed fields.

use super::{MovingMesh, RigidMap};
use crate::smoothing::{smooth_displacement_kept, PatchClass, SmoothingMethod, SmoothingPlan};
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::vecops::map_indexed;
use rcfd_mesh::motion::patch_points;
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// A unit motion of a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Unit {
    /// 1 m along an axis.
    Shift(usize),
    /// `k x r`.
    Turn { origin: Vec3, axis: Vec3 },
    /// `k x (k x r)`.
    Sag { origin: Vec3, axis: Vec3 },
}

impl Unit {
    fn at(&self, p: Vec3) -> Vec3 {
        let turn = |origin, axis| vec3::cross(axis, vec3::sub(p, origin));
        match *self {
            Unit::Shift(k) => [0, 1, 2].map(|i| if i == k { 1.0 } else { 0.0 }),
            Unit::Turn { origin, axis } => turn(origin, axis),
            Unit::Sag { origin, axis } => vec3::cross(axis, turn(origin, axis)),
        }
    }
}

/// The unit motions of `map` with their factors, without those of factor zero.
fn units_of(map: &RigidMap) -> Result<Vec<(Unit, f64)>, String> {
    let RigidMap::AxisAngle {
        origin,
        axis,
        angle,
        translation,
    } = *map
    else {
        return Err("one smoothing solve per motion serves a shift and a turn about a fixed axis, not a body".into());
    };
    let mut out: Vec<(Unit, f64)> = (0..3).map(|k| (Unit::Shift(k), translation[k])).collect();
    let n = vec3::norm(axis);
    if n >= 1e-300 {
        let axis = vec3::scale(axis, 1.0 / n);
        let half = (0.5 * angle).sin();
        out.push((Unit::Turn { origin, axis }, angle.sin()));
        out.push((Unit::Sag { origin, axis }, 2.0 * half * half));
    }
    out.retain(|(_, factor)| *factor != 0.0);
    Ok(out)
}

/// What the fields were solved for.
#[derive(Debug)]
struct SolvedFor {
    mesh: Arc<Mesh>,
    classes: Vec<PatchClass>,
    method: SmoothingMethod,
    tolerances: [f64; 2],
    max_iter: usize,
    independent: bool,
    /// The points of sliding walls are left where the fit puts them, to be put on their shapes later.
    free: bool,
}

impl SolvedFor {
    fn new(tech: &MovingMesh) -> SolvedFor {
        SolvedFor {
            mesh: tech.geom0.mesh.clone(),
            classes: tech.classes.clone(),
            method: tech.method,
            tolerances: [tech.control.tol_abs, tech.control.tol_rel],
            max_iter: tech.control.max_iter,
            independent: tech.independent,
            free: tech.holds(),
        }
    }

    fn is(&self, other: &SolvedFor) -> bool {
        Arc::ptr_eq(&self.mesh, &other.mesh)
            && self.classes == other.classes
            && self.method == other.method
            && self.tolerances == other.tolerances
            && self.max_iter == other.max_iter
            && self.independent == other.independent
            && self.free == other.free
    }
}

/// The displacement of every point for a unit motion of some walls, the other walls held.
#[derive(Debug)]
struct Field {
    walls: Vec<String>,
    unit: Unit,
    displacement: Vec<Vec3>,
    /// What its solve left ([`crate::smoothing::SmoothingResult::unsettled`]).
    unsettled: f64,
}

/// The fields solved so far.
#[derive(Debug, Default)]
pub(super) struct UnitSolves {
    solved_for: Option<SolvedFor>,
    fields: Vec<Field>,
    solved: usize,
}

impl UnitSolves {
    /// The number of solves made.
    pub(super) fn solved(&self) -> usize {
        self.solved
    }

    /// The displacement of every point when each law moves its walls by its map. `prescribed` holds the displacements of the wall
    /// points, which these take as they are.
    pub(super) fn displacement(
        &mut self,
        tech: &MovingMesh,
        laws: &[(Vec<String>, RigidMap)],
        prescribed: &[Vec3],
        plan: &mut Option<SmoothingPlan>,
    ) -> Result<Vec<Vec3>, String> {
        let now = SolvedFor::new(tech);
        if !self.solved_for.as_ref().is_some_and(|s| s.is(&now)) {
            self.fields.clear();
            self.solved_for = Some(now);
        }
        let mut sum = Vec::new();
        for (i, (walls, map)) in laws.iter().enumerate() {
            let before = &laws[..i];
            for (unit, factor) in units_of(map)? {
                sum.push((self.field(tech, before, walls, unit, plan)?, factor));
            }
        }
        let left = self.fields.iter().map(|f| f.unsettled);
        tech.note_unsettled(left.fold(0.0, |most, v| if v > most || v.is_nan() { v } else { most }));
        let plan = SmoothingPlan::of(plan, &tech.geom0, &tech.classes, tech.method);
        let fields = &self.fields;
        Ok(map_indexed(prescribed.len(), |q| {
            if plan.is_prescribed(q) {
                return prescribed[q];
            }
            sum.iter().fold(vec3::ZERO, |d, &(i, factor)| {
                vec3::add(d, vec3::scale(fields[i].displacement[q], factor))
            })
        }))
    }

    /// The number of the field of `unit` for `walls`, solved if it is not there. A point that they share with a wall of the laws
    /// `before` belongs to that one (ADR 1673 amendment 6): the fields are added up.
    fn field(
        &mut self,
        tech: &MovingMesh,
        before: &[(Vec<String>, RigidMap)],
        walls: &[String],
        unit: Unit,
        plan: &mut Option<SmoothingPlan>,
    ) -> Result<usize, String> {
        if let Some(i) = self.fields.iter().position(|f| f.unit == unit && f.walls == walls) {
            return Ok(i);
        }
        let points = tech.mesh0.points();
        let mut prescribed = vec![vec3::ZERO; points.len()];
        for q in walls.iter().filter_map(|n| patch_points(&tech.mesh0, n)).flatten() {
            prescribed[q] = unit.at(points[q]);
        }
        let earlier = before.iter().flat_map(|(w, _)| w);
        for q in earlier.filter_map(|n| patch_points(&tech.mesh0, n)).flatten() {
            prescribed[q] = vec3::ZERO;
        }
        let solved = smooth_displacement_kept(
            &tech.geom0,
            &tech.classes,
            &prescribed,
            tech.method,
            &tech.control,
            tech.independent,
            tech.holds(),
            plan,
        )?;
        self.solved += 1;
        self.fields.push(Field {
            walls: walls.to_vec(),
            unit,
            displacement: solved.displacement,
            unsettled: solved.unsettled,
        });
        Ok(self.fields.len() - 1)
    }
}
