//! The state that a sliding join carries from one step to the next, for a restart file (F-1452, ADR 1591).
//!
//! The joined mesh is not among it: [`SlidingJoin::mesh_for_restart`] builds it again from the angle, by the calls of a step. Every
//! array is checked before [`SlidingJoin::resume`] changes anything.

use super::{zoned, PendingMesh, SlidingJoin, SlidingPair};
use crate::bc::{FixedValue, Profile};
use crate::geometry::FvGeometry;
use crate::pimple::sliding_bdf2::SlidingHistory;
use crate::pimple::PimpleSolver;
use rcfd_core::vec3::Vec3;
use std::sync::Arc;

/// Named arrays.
pub type JoinState = Vec<(String, Vec<f64>)>;

const ANGLE: &str = "angle";
const WALLS: &str = "wall_velocity";

/// The joined mesh at the angle of a restart file, built and not yet taken.
pub struct RestartMesh {
    mesh: PendingMesh,
    geom: Arc<FvGeometry>,
    angle: f64,
}

impl RestartMesh {
    /// Its geometry, with the cell zone `rotor`.
    pub fn geom(&self) -> &Arc<FvGeometry> {
        &self.geom
    }
}

/// The array `name`, of the length `len`.
pub(crate) fn array<'a>(state: &'a [(String, Vec<f64>)], name: &str, len: usize) -> Result<&'a [f64], String> {
    let v = find(state, name).ok_or_else(|| format!("the state of the sliding mesh has no '{name}'"))?;
    if v.len() != len {
        return Err(format!("the sliding mesh's '{name}' has {} values, not {len}", v.len()));
    }
    Ok(v)
}

pub(crate) fn find<'a>(state: &'a [(String, Vec<f64>)], name: &str) -> Option<&'a [f64]> {
    state.iter().find(|x| x.0 == name).map(|x| x.1.as_slice())
}

/// The angle in a state: `None` for one from before the first step.
pub fn restart_angle(state: &[(String, Vec<f64>)]) -> Result<Option<f64>, String> {
    match find(state, ANGLE) {
        Some([]) => Ok(None),
        Some([a]) if a.is_finite() => Ok(Some(*a)),
        _ => Err("the state of the sliding mesh has no angle".into()),
    }
}

impl SlidingJoin {
    /// The patches whose velocity every step sets anew; a wall at rest too, whose normal part is the mesh flux's rounding.
    fn renewed_patches(&self) -> impl Iterator<Item = &String> {
        (self.walls.iter())
            .chain(&self.resting_walls)
            .chain(self.radial_inlet.iter().map(|x| &x.0))
    }

    /// The faces of these patches on `g`, as positions among the boundary faces.
    fn renewed_faces(&self, g: &FvGeometry) -> Result<Vec<usize>, String> {
        let mut out = Vec::new();
        for name in self.renewed_patches() {
            let p = (g.mesh.patch(name)).ok_or_else(|| format!("the sliding join: no patch '{name}'"))?;
            out.extend(p.faces().map(|f| f - g.n_internal));
        }
        Ok(out)
    }

    /// What the next step reads from the last one and the solver's own state does not hold; `s` must hold the join's current
    /// mesh. Before the first step the angle is empty and nothing else is there.
    pub fn restart_state(&self, s: &PimpleSolver) -> Result<JoinState, String> {
        let Some(angle) = self.angle else {
            return Ok(vec![(ANGLE.into(), Vec::new())]);
        };
        let ub = s.u.boundary_values(&s.geom);
        let walls = self.renewed_faces(&s.geom)?.iter().flat_map(|&i| ub[i]).collect();
        let mut out = vec![(ANGLE.into(), vec![angle]), (WALLS.into(), walls)];
        if let Some(h) = &self.bdf2 {
            h.put_state(&mut out);
        }
        s.put_seam_state(&mut out);
        Ok(out)
    }

    /// The joined mesh at `angle`, by the calls of a step; the join is unchanged.
    pub fn mesh_for_restart(&self, s: &PimpleSolver, angle: f64) -> Result<RestartMesh, String> {
        let mesh = match &self.pair {
            SlidingPair::Annulus { iface, .. } => {
                let mut new = iface.mesh_at(angle).map_err(|e| e.to_string())?;
                new.set_edge_cut(s.settings.edge_cut);
                let n = new.n_rotor_cells();
                zoned(&mut new.mesh, n)?;
                PendingMesh::Annulus(new)
            }
            SlidingPair::Sector { iface, .. } => {
                let mut new = iface.mesh_turned_either_way(angle).map_err(|e| e.to_string())?;
                new.set_edge_cut(s.settings.edge_cut);
                let n = new.n_rotor_cells();
                zoned(&mut new.mesh, n)?;
                PendingMesh::Sector(new)
            }
        };
        let joined = match &mesh {
            PendingMesh::Annulus(m) => &m.mesh,
            PendingMesh::Sector(m) => &m.mesh,
        };
        let geom = s.geom.followed_by(Arc::new(joined.clone()), false);
        let geom = Arc::new(geom.map_err(|e| e.to_string())?);
        Ok(RestartMesh { mesh, geom, angle })
    }

    /// Take `at` and the state of [`restart_state`](Self::restart_state) on it, and give `s` the mesh, the wall velocities and the seam
    /// defects; the fields and their levels are the caller's to restore afterwards ([`PimpleSolver::restore`]). `step_no` is the step
    /// count of those fields. An error changes nothing.
    pub fn resume(
        &mut self,
        s: &mut PimpleSolver,
        at: RestartMesh,
        state: &[(String, Vec<f64>)],
        step_no: usize,
    ) -> Result<(), String> {
        let g = at.geom;
        let faces = self.renewed_faces(&g)?;
        let resting: usize = (self.resting_walls.iter())
            .filter_map(|n| g.mesh.patch(n))
            .map(|p| p.size)
            .sum();
        if resting > 0 && find(state, WALLS).is_some_and(|v| v.len() == 3 * (faces.len() - resting)) {
            return Err(format!(
                "the file does not hold the velocity of the walls in mesh.sliding.resting_walls ({}); it is of an earlier version",
                self.resting_walls.join(", ")
            ));
        }
        let walls = array(state, WALLS, 3 * faces.len())?;
        let listed = match &at.mesh {
            PendingMesh::Annulus(m) => m.report.interface_faces.len(),
            PendingMesh::Sector(m) => m.report.join.interface_faces.len() + m.report.wrap_pairs.len(),
        };
        let bdf2 = match &self.bdf2 {
            Some(_) => Some(SlidingHistory::from_state(state, &g, listed, step_no)?),
            None => None,
        };
        let seam = s.seam_from_state(state)?;
        let mut u = s.u.clone();
        let mut values = walls.chunks_exact(3).map(|v| [v[0], v[1], v[2]]);
        for name in self.renewed_patches() {
            let n = g.mesh.patch(name).map_or(0, |p| p.size);
            let v: Vec<Vec3> = values.by_ref().take(n).collect();
            u.set_bc(&g, name, Box::new(FixedValue(Profile::PerFace(v))))
                .map_err(|e| e.to_string())?;
        }
        s.u = u;
        s.geom = g;
        s.set_seam_state(seam);
        if bdf2.is_some() {
            self.bdf2 = bdf2;
        }
        self.pending = Some(at.mesh);
        self.take_pending();
        self.angle = Some(at.angle);
        Ok(())
    }
}
