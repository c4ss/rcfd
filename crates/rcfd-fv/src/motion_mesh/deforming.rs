//! The sliding join of a rotor whose walls deform, as a mesh technique (F-1043, ADR 1290).

use super::{zoned, FluidLoad, JoinRecord, MeshTechnique, PendingMesh, Pose, SlidingJoin, SlidingPair, StepData, Turn};
use crate::ale::{move_mesh_cut, set_follow_conditions, set_rest_conditions};
use crate::ddt::TimeScheme;
use crate::pimple::PimpleSolver;
use crate::sliding_deforming::{deforming_sliding_step, deforming_wall_conditions, RotorDeformation};
use crate::smoothing::SmoothingMethod;
use rcfd_core::vec3::Vec3;
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::{cell_swept_sum, EdgeCut};
use rcfd_mesh::non_conformal::{interface_non_orthogonality, CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::Mesh;

/// The displacement of a wall point in the rotor frame, from its reference position (the rotor at angle 0) and the time.
pub type WallDisplacement = Box<dyn Fn(Vec3, f64) -> Vec3 + Send + Sync>;

/// A [`SlidingJoin`] of the full annulus whose rotor walls also move by a prescribed displacement in the rotor frame. While
/// the displacement is zero its steps are those of the join; a step without turning is a deforming-mesh step.
///
/// Implicit Euler, prescribed rotation, laminar or with a turbulence closure ([`DeformingRotorJoin::set_turbulence_closure`]).
/// Refused by name: a sector or planar pair, BDF2, a turbulence closure without that opt-in or a face viscosity (its wall
/// distance would be stale), the fractional step, a solved rotation (it asks for the fluid load), and a join with turning
/// walls at rest, shaft walls or a radial inlet.
pub struct DeformingRotorJoin {
    join: SlidingJoin,
    rotor: RotorDeformation,
    deforming: Vec<String>,
    displacement: WallDisplacement,
    /// The displaced pair at the state accepted last; `None` at zero displacement.
    current: Option<SlidingInterface>,
    pending: Option<Option<SlidingInterface>>,
    /// The step may run with a turbulence closure (F-1048, ADR 1295 D4).
    closure: bool,
    independent: bool,
    t0: f64,
}

impl DeformingRotorJoin {
    /// `join` with the displacement `displacement` of the points of its walls `deforming`, from the time `t0`. The points of
    /// the patches `slip` slide in their plane, those of the rotor's other patches stay. The solver must start on
    /// [`DeformingRotorJoin::mesh`], which holds the displacement at `t0`.
    pub fn new(
        mut join: SlidingJoin,
        deforming: Vec<String>,
        displacement: WallDisplacement,
        slip: &[String],
        method: SmoothingMethod,
        control: SolveControl,
        t0: f64,
    ) -> Result<DeformingRotorJoin, String> {
        let refuse = |what: &str| Err(format!("deforming rotor walls are not available with {what}"));
        let SlidingPair::Annulus { iface, cur } = &mut join.pair else {
            return refuse(
                "a sector or planar pair: the mesh smoothing does not support rotationally periodic (cyclic) patches \
                 (smoothing.rs:12)",
            );
        };
        if join.bdf2.is_some() {
            return refuse("BDF2");
        }
        if join.carry_defect {
            return refuse("the interface defect carried over a turning step (ADR 1340)");
        }
        if !join.turning_walls.is_empty() {
            return refuse("turning walls at rest");
        }
        if !join.shaft_walls.is_empty() {
            return refuse("shaft walls");
        }
        if join.radial_inlet.is_some() {
            return refuse("a radial inlet");
        }
        if deforming.is_empty() {
            return Err("deforming rotor: no deforming patch is named".into());
        }
        if let Some(name) = deforming.iter().find(|n| !join.walls.contains(n)) {
            return Err(format!(
                "deforming rotor: '{name}' is not one of the join's rotor walls"
            ));
        }
        let rotor = RotorDeformation::new(iface.clone(), &deforming, slip, method, control)?;
        let current = rotor
            .displaced(|x| displacement(x, t0))
            .map_err(|e| format!("deforming rotor at t = {t0} s: {e}"))?;
        if let Some(pair) = &current {
            *cur = turned(pair, cur.angle)?.0;
        }
        Ok(DeformingRotorJoin {
            join,
            rotor,
            deforming,
            displacement,
            current,
            pending: None,
            closure: false,
            independent: false,
            t0,
        })
    }

    /// The join whose rotor is smoothed by [`RotorDeformation::set_independent_of_numbering`] (F-1309, ADR 1409), its start
    /// mesh too: take it before the solver is built on [`DeformingRotorJoin::mesh`].
    pub fn with_independent_smoothing(mut self) -> Result<DeformingRotorJoin, String> {
        self.rotor.set_independent_of_numbering(true);
        let t0 = self.t0;
        self.current = self
            .rotor
            .displaced(|x| (self.displacement)(x, t0))
            .map_err(|e| format!("deforming rotor at t = {t0} s: {e}"))?;
        if let (Some(pair), SlidingPair::Annulus { cur, .. }) = (&self.current, &mut self.join.pair) {
            *cur = turned(pair, cur.angle)?.0;
        }
        Ok(self)
    }

    /// The smoothing of [`with_independent_smoothing`](Self::with_independent_smoothing) from the next step on. Refused, with
    /// the join unchanged, when it is to be switched on while the walls are displaced: the present mesh was smoothed without it.
    pub fn set_independent_smoothing(&mut self, on: bool) -> Result<(), String> {
        if on && !self.rotor.is_independent_of_numbering() && self.current.is_some() {
            return Err("rotor walls that are already displaced".into());
        }
        self.rotor.set_independent_of_numbering(on);
        Ok(())
    }

    /// Let the steps run with a turbulence closure lent by [`PimpleSolver::with_sliding_closure`], which must renew its wall
    /// distance when it is installed, as k-omega SST does (F-1048, ADR 1295 D4). Off for a new join. A face viscosity set on
    /// a solver without a closure stays refused.
    pub fn set_turbulence_closure(&mut self, on: bool) {
        self.closure = on;
    }

    /// The join whose steps do not depend on how the mesh numbers its points and where it starts the loops of its faces, so a
    /// mesh and its import from a file give the same run (F-1044, ADR 1297). In every step that starts or ends displaced the
    /// edges sweep by [`EdgeCut::Mean`] and the solver has [`crate::pimple::PimpleSettings::rounded_symmetry`]; the other steps
    /// are those of the join, without that setting. The smoothing of the rotor has its own switch,
    /// [`with_independent_smoothing`](Self::with_independent_smoothing).
    pub fn independent_of_numbering(mut self) -> DeformingRotorJoin {
        self.independent = true;
        self
    }

    fn edge_cut(&self) -> EdgeCut {
        if self.independent {
            EdgeCut::Mean
        } else {
            EdgeCut::ByNumber
        }
    }

    /// The current joined mesh.
    pub fn mesh(&self) -> &Mesh {
        self.join.mesh()
    }

    /// The interface faces of the current joined mesh.
    pub fn interface_faces(&self) -> &[usize] {
        self.join.interface_faces()
    }

    /// The record of the last step data built.
    pub fn record(&self) -> Option<&JoinRecord> {
        self.join.record()
    }

    /// The step from the solver's mesh to `new`, which has the same faces: the rotor does not turn (ADR 1290 D4). Also the
    /// GCL residual.
    fn moved(&self, s: &mut PimpleSolver, new: &SlidingMesh, dt: f64) -> Result<(StepData, f64), String> {
        let old = s.geom.mesh.clone();
        if new.mesh.n_points() != old.n_points() || new.mesh.n_faces() != old.n_faces() {
            return Err("deforming rotor: the solver does not hold the join's current mesh".into());
        }
        let st = move_mesh_cut(&s.geom, new.mesh.points().to_vec(), dt, self.edge_cut())?;
        let (follow, rest): (Vec<String>, Vec<String>) =
            (self.join.walls.iter().cloned()).partition(|n| !self.join.walls_at_rest && self.deforming.contains(n));
        let mut walls = set_follow_conditions(&mut s.u, &st, &old, &follow, dt)?;
        for (w, r) in walls.iter_mut().zip(set_rest_conditions(&mut s.u, &st, &rest, dt)?) {
            if r.is_finite() {
                *w = r;
            }
        }
        let (v1, v0) = (st.geom.mesh.cell_volumes(), old.cell_volumes());
        let sums = cell_swept_sum(&old, &st.mesh_flux);
        let worst = (0..v1.len()).fold(0.0f64, |a, c| a.max((v1[c] - v0[c] - dt * sums[c]).abs()));
        let gcl = worst * v1.len() as f64 / v1.iter().sum::<f64>();
        Ok((
            StepData::Moved {
                geom: st.geom,
                mesh_flux: st.mesh_flux,
                walls,
            },
            gcl,
        ))
    }
}

/// The state of a [`DeformingRotorJoin`] between two steps (F-1045, ADR 1568 D3).
pub(crate) struct RotorState {
    mesh: SlidingMesh,
    displaced: Option<SlidingInterface>,
    record: Option<JoinRecord>,
}

/// What `cosim::RotorWall` needs of the join (F-1045, ADR 1568).
impl DeformingRotorJoin {
    fn joined(&self) -> &SlidingMesh {
        let SlidingPair::Annulus { cur, .. } = &self.join.pair else {
            unreachable!("checked by `new`")
        };
        cur
    }

    /// The angle of the current joined mesh.
    pub(crate) fn angle(&self) -> f64 {
        self.joined().angle
    }

    /// The pair with the rotor undeformed at angle 0.
    pub(crate) fn reference(&self) -> &SlidingInterface {
        self.rotor.reference()
    }

    /// The deforming patches.
    pub(crate) fn deforming(&self) -> &[String] {
        &self.deforming
    }

    /// Density and kinematic viscosity.
    pub(crate) fn fluid(&self) -> (f64, f64) {
        (self.join.rho, self.join.nu)
    }

    /// The displacement of the steps from now on; the current mesh keeps the one it has.
    pub(crate) fn set_displacement(&mut self, displacement: WallDisplacement) {
        self.displacement = displacement;
    }

    pub(crate) fn state(&self) -> RotorState {
        RotorState {
            mesh: self.joined().clone(),
            displaced: self.current.clone(),
            record: self.join.record,
        }
    }

    /// Back to `state`; a step not accepted is dropped.
    pub(crate) fn set_state(&mut self, state: &RotorState) {
        if let SlidingPair::Annulus { cur, .. } = &mut self.join.pair {
            cur.clone_from(&state.mesh);
        }
        self.current.clone_from(&state.displaced);
        self.join.record = state.record;
        self.join.pending = None;
        self.pending = None;
    }
}

/// `pair` joined at `angle` as [`SlidingJoin`] does, and the worst non-orthogonality of the interface.
fn turned(pair: &SlidingInterface, angle: f64) -> Result<(SlidingMesh, f64), String> {
    let mut new = pair.mesh_at(angle).map_err(|e| e.to_string())?;
    let n = new.n_rotor_cells();
    zoned(&mut new.mesh, n)?;
    let limit = CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG;
    let q = interface_non_orthogonality(&new.mesh, &new.report.interface_faces, limit).map_err(|e| e.to_string())?;
    if q.exceeds {
        return Err(format!("deforming rotor at the angle {angle} rad: {}", q.message()));
    }
    Ok((new, q.worst_deg))
}

/// What the solver may not have (ADR 1290, the combinations); `closure`: a turbulence closure is let through (ADR 1295 D4).
fn check_solver(s: &PimpleSolver, closure: bool) -> Result<(), String> {
    let what = if s.settings.time_scheme != TimeScheme::ImplicitEuler {
        "BDF2 or another time scheme than implicit Euler"
    } else if s.settings.fractional.is_some() {
        "the fractional-step advance"
    } else if !(closure && s.closure.is_some()) && (s.closure.is_some() || s.nu_face.is_some()) {
        "a turbulence model: its wall distance would be that of the walls before they moved"
    } else {
        return Ok(());
    };
    Err(format!("deforming rotor walls are not available with {what}"))
}

impl MeshTechnique for DeformingRotorJoin {
    fn step_data(&mut self, s: &mut PimpleSolver, pose: &Pose, dt: f64) -> Result<StepData, String> {
        self.pending = None;
        self.join.pending = None;
        self.join.kept = false;
        check_solver(s, self.closure)?;
        let Turn { angle, speed, .. } = pose
            .turn
            .ok_or("the sliding join needs a pose with a turn about the pair's axis")?;
        let t1 = s.time + dt;
        let next = self
            .rotor
            .displaced(|x| (self.displacement)(x, t1))
            .map_err(|e| format!("deforming rotor at t = {t1} s: {e}"))?;
        let still = next.is_none() && self.current.is_none();
        if self.independent {
            // ADR 1353 D8: a solver set not to depend on the numbering stays so
            s.settings.rounded_symmetry = !still || s.settings.edge_cut == EdgeCut::Mean;
        }
        if still {
            let data = self.join.step_data(s, pose, dt)?;
            self.pending = Some(None);
            return Ok(data);
        }
        let SlidingPair::Annulus { cur, .. } = &self.join.pair else {
            unreachable!("checked by `new`")
        };
        let reference = self.rotor.reference();
        let (mut new, non_orthogonality) = turned(next.as_ref().unwrap_or(reference), angle)?;
        new.set_edge_cut(self.edge_cut());
        let omega = (!self.join.walls_at_rest).then_some(speed);
        let (data, gcl) = if angle == cur.angle && omega.unwrap_or(0.0) == 0.0 {
            self.moved(s, &new, dt)?
        } else {
            let before = self.current.as_ref().unwrap_or(reference);
            let before = before.mesh_at(angle).map_err(|e| e.to_string())?;
            let g = s.geom.clone();
            let st = deforming_sliding_step(&g, cur, &new, &before, &s.phi, &s.u.values, dt)?;
            let (walls, deforming) = (&self.join.walls, &self.deforming);
            let dpdn = deforming_wall_conditions(&mut s.u, &st, &g, &new, &before, walls, deforming, omega, dt)?;
            let gcl = st.gcl_residual;
            (StepData::Sliding(st, dpdn), gcl)
        };
        self.join.record = Some(JoinRecord {
            angle,
            gcl,
            non_orthogonality,
            flux_residual: None,
        });
        self.join.pending = Some(PendingMesh::Annulus(new));
        self.pending = Some(next);
        Ok(data)
    }

    /// Refused: a solved rotation is not available with deforming walls.
    fn load(&self, _s: &PimpleSolver, _about: Vec3) -> Result<FluidLoad, String> {
        Err(
            "deforming rotor walls are not available with a solved rotation (the fluid load of a deforming wall)"
                .into(),
        )
    }

    fn accept(&mut self) {
        self.join.accept();
        if let Some(next) = self.pending.take() {
            self.current = next;
        }
    }
}
