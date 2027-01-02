//! One interface from a motion to the mesh techniques (F-1065, ADR 1232; ADR 0941 D3).
//!
//! A [`MotionSource`] gives the rigid [`Pose`] of the end of a step from the fluid load of the trial step, starting every
//! trial from the state it accepted last (the restore of a sub-iteration). A [`MeshTechnique`] takes the pose and returns
//! the step data ([`StepData`], run on the flow solver) and the fluid force and moment on the motion's wall patches. The
//! sliding join (annulus and sector, [`SlidingJoin`]) and the rigid and smoothed dynamic mesh ([`MovingMesh`]) implement it;
//! [`Prescribed`] (a constant speed, or an angle and a translation as functions of time) and [`BodyMotion`] (a six-DOF
//! body of F-229) are the sources. [`step_explicit`] is the step of both case drivers. [`SolvedRotation`] (F-1066, ADR
//! 1233) is a rotation of F-1062's solved DOFs as a source: the fluid torque on the join's walls and its connectors.

use crate::ale::{move_mesh_cut, set_follow_conditions, set_rest_conditions, MeshStep};
use crate::bc::{FixedValue, Profile};
use crate::field::VectorField;
use crate::fsi::WallPressure;
use crate::geometry::FvGeometry;
use crate::pimple::sliding_bdf2::{OlderLevel, SlidingHistory};
use crate::pimple::{PimpleSettings, PimpleSolver, StepInfo};
use crate::region_dof::DofSystem;
use crate::sixdof::{patch_force_moment_offset, Body, BodyState, Integrator, Placement, WallLoad, QUAT_IDENTITY};
use crate::sliding::{rotor_wall_conditions, sliding_step, turning_surface_gradients, PartCoupling, SlidingStep};
use crate::sliding_defect::{annulus_defect, sector_defect, InterfaceDefect};
use crate::sliding_periodic::{
    periodic_rotor_wall_conditions, periodic_sliding_step, periodic_sliding_step_coupled, PeriodicSlidingStep,
};
use crate::smoothing::{smooth_displacement_kept, PatchClass, SmoothingMethod, SmoothingPlan, SmoothingResult};
use rcfd_core::vec3::{self, Vec3};
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::{face_pyramids, mat_vec, patch_points, rotation_matrix, worst_cell, EdgeCut};
use rcfd_mesh::non_conformal::{interface_non_orthogonality, CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::sliding_periodic::{PeriodicSlidingInterface, PeriodicSlidingMesh, Periodicity};
use rcfd_mesh::wall_shape::{ShapeGeometry, ShapeKind, WallDistance, WallShapes};
use rcfd_mesh::{Mesh, PatchKind};
use std::sync::{Arc, Mutex};

mod deforming;
pub mod restart;
pub(crate) use deforming::RotorState;
pub use deforming::{DeformingRotorJoin, WallDisplacement};
mod unit_solves;
use unit_solves::UnitSolves;

/// The force of the fluid on a motion's wall patches and its moment about the source's [`MotionSource::moment_point`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FluidLoad {
    /// Force [N].
    pub force: Vec3,
    /// Moment [N m].
    pub moment: Vec3,
}

/// The rotation about a motion's axis at the end of a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    /// Angle [rad].
    pub angle: f64,
    /// Speed [rad/s].
    pub speed: f64,
    /// Acceleration [rad/s^2].
    pub acceleration: f64,
}

/// Where an initial point is at the end of a step, in the two forms the drivers computed before the interface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RigidMap {
    /// `origin + R(axis, angle) (p0 - origin) + translation` (a prescribed motion; a sliding rotor with translation 0).
    AxisAngle {
        /// A point of the axis.
        origin: Vec3,
        /// The axis (right-handed).
        axis: Vec3,
        /// The angle [rad].
        angle: f64,
        /// The translation after the rotation.
        translation: Vec3,
    },
    /// A six-DOF body ([`Body::map_point`]).
    Body(Placement),
}

impl RigidMap {
    /// The position of the initial point `p0`.
    pub fn map_point(&self, p0: Vec3) -> Vec3 {
        match self {
            RigidMap::AxisAngle {
                origin,
                axis,
                angle,
                translation,
            } => {
                let r = rotation_matrix(*axis, *angle);
                vec3::add(vec3::add(*origin, mat_vec(&r, vec3::sub(p0, *origin))), *translation)
            }
            RigidMap::Body(p) => p.map_point(p0),
        }
    }

    /// The point the moment of the fluid load is taken about at this pose: a body's centre of mass, or the moved origin.
    pub fn moment_point(&self) -> Vec3 {
        match self {
            RigidMap::AxisAngle {
                origin, translation, ..
            } => vec3::add(*origin, *translation),
            RigidMap::Body(p) => p.x,
        }
    }
}

/// The pose of a motion at the end of a step: its turn about its axis (`None` for a six-DOF body, whose rotation is not one
/// angle) and the rigid map of the initial points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// The turn about the motion's axis.
    pub turn: Option<Turn>,
    /// The rigid map of the initial points.
    pub map: RigidMap,
}

/// A motion that gives the pose of the end of a step.
pub trait MotionSource {
    /// The point the moment of the fluid load is taken about.
    fn moment_point(&self) -> Vec3;
    /// True when the pose depends on the fluid load (a solved motion); a prescribed source is given a zero load.
    fn needs_load(&self) -> bool;
    /// The pose at the end of the step from `t` to `t + dt` under the fluid load `load`, from the state accepted last.
    fn trial(&mut self, t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String>;
    /// The last trial becomes the state of the end of the step.
    fn accept(&mut self);
    /// The system of solved DOFs at the state accepted last, for the history of a run (F-1072, ADR 1260); `None` for a
    /// source without one.
    fn system(&self) -> Option<&DofSystem> {
        None
    }
    /// The number of equal sectors of the rotor of which the mesh technique carries one: the torque on the whole rotor is
    /// that many times the one on the technique's walls (F-1067, ADR 1274).
    fn sectors(&self) -> f64 {
        1.0
    }
}

/// A function of time.
pub type TimeFn<T> = Box<dyn Fn(f64) -> T + Send + Sync>;

/// A prescribed motion: an angle about `axis` through `origin` and a translation, as functions of time.
pub struct Prescribed {
    origin: Vec3,
    axis: Vec3,
    angle: TimeFn<f64>,
    translation: TimeFn<Vec3>,
    /// The angle and the translation at the time of the mesh that is mapped, when that is not the time 0 of the motion.
    start: Option<(f64, Vec3)>,
    constant_speed: Option<f64>,
    trial_speed: f64,
    accepted_speed: Option<f64>,
}

impl Prescribed {
    /// The angle `angle(t)` and the translation `translation(t)`; the speed of a step is the secant of the angle over it.
    pub fn new(origin: Vec3, axis: Vec3, angle: TimeFn<f64>, translation: TimeFn<Vec3>) -> Prescribed {
        Prescribed {
            origin,
            axis,
            angle,
            translation,
            start: None,
            constant_speed: None,
            trial_speed: 0.0,
            accepted_speed: None,
        }
    }

    /// A constant speed `omega`: the angle `omega t`, the speed `omega`, no acceleration and no translation.
    pub fn constant_speed(origin: Vec3, axis: Vec3, omega: f64) -> Prescribed {
        Prescribed {
            constant_speed: Some(omega),
            ..Prescribed::new(origin, axis, Box::new(move |t| omega * t), Box::new(|_| vec3::ZERO))
        }
    }

    /// From now on the maps are of the points as they stand at the time `t` (F-1509, ADR 1673); `None`: as the motion gives them.
    pub fn start_at(&mut self, t: Option<f64>) {
        self.start = t.map(|t| ((self.angle)(t), (self.translation)(t)));
    }

    /// The rigid map at the time `t`.
    pub fn map_at(&self, t: f64) -> RigidMap {
        let (mut angle, mut translation) = ((self.angle)(t), (self.translation)(t));
        if let Some((a, d)) = self.start {
            // M(t) M(t_k)^-1 with M x = o + R (x - o) + d (ADR 1673, amendment 3)
            angle -= a;
            translation = vec3::sub(translation, mat_vec(&rotation_matrix(self.axis, angle), d));
        }
        RigidMap::AxisAngle {
            origin: self.origin,
            axis: self.axis,
            angle,
            translation,
        }
    }

    /// The translation at the time `t`.
    pub fn translation_at(&self, t: f64) -> Vec3 {
        (self.translation)(t)
    }
}

impl MotionSource for Prescribed {
    fn moment_point(&self) -> Vec3 {
        self.origin
    }

    fn needs_load(&self) -> bool {
        false
    }

    fn trial(&mut self, t: f64, dt: f64, _load: FluidLoad) -> Result<Pose, String> {
        let t1 = t + dt;
        let map = self.map_at(t1);
        let RigidMap::AxisAngle { angle, .. } = map else {
            unreachable!("a prescribed map is AxisAngle")
        };
        // the turn of the motion, also where the map starts from a later mesh (F-1509, ADR 1673)
        let angle = self.start.map_or(angle, |_| (self.angle)(t1));
        let (speed, acceleration) = match self.constant_speed {
            Some(omega) => (omega, 0.0),
            None => {
                let s = (angle - (self.angle)(t)) / dt;
                (s, self.accepted_speed.map_or(0.0, |s0| (s - s0) / dt))
            }
        };
        self.trial_speed = speed;
        Ok(Pose {
            turn: Some(Turn {
                angle,
                speed,
                acceleration,
            }),
            map,
        })
    }

    fn accept(&mut self) {
        self.accepted_speed = Some(self.trial_speed);
    }
}

/// A six-DOF body of F-229 as a motion source: each trial advances the accepted state by the fluid load.
pub struct BodyMotion {
    /// The body; its state is that of the last trial.
    pub body: Body,
    integrator: Integrator,
    accepted: BodyState,
}

impl BodyMotion {
    /// The source of `body` (its state accepted) advanced by `integrator`.
    pub fn new(body: Body, integrator: Integrator) -> BodyMotion {
        let accepted = body.state;
        BodyMotion {
            body,
            integrator,
            accepted,
        }
    }
}

impl MotionSource for BodyMotion {
    fn moment_point(&self) -> Vec3 {
        self.accepted.x
    }

    fn needs_load(&self) -> bool {
        true
    }

    fn trial(&mut self, _t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String> {
        self.body.state = self.accepted;
        self.body.advance(dt, self.integrator, (load.force, load.moment))?;
        Ok(Pose {
            turn: None,
            map: RigidMap::Body(self.body.placement()),
        })
    }

    fn accept(&mut self) {
        self.accepted = self.body.state;
    }
}

/// A rotation of F-1062's solved DOFs as a motion source (F-1066, ADR 1233): each trial advances the accepted system by
/// the fluid torque about the DOF's axis, held over the step, and the system's connectors.
pub struct SolvedRotation {
    accepted: DofSystem,
    trial: Option<DofSystem>,
    dof: usize,
    origin: Vec3,
    axis: Vec3,
    angle0: f64,
    integrator: Integrator,
    sectors: f64,
    torque: f64,
    /// The load of the step accepted last, for `state` (F-1336, ADR 1410).
    held: f64,
}

impl SolvedRotation {
    /// The source of the rotation `motion.dof` of `system` (its state accepted, its angle now the reference of the pose).
    /// `sectors` is the number of equal sectors of the rotor of which the mesh technique carries one (1 for a full
    /// rotor): the fluid torque on the rotor is that many times the torque on the technique's walls. Refuses a DOF the
    /// system does not have, a translation and `sectors = 0`, naming the motion and the DOF.
    pub fn new(
        system: DofSystem,
        motion: &str,
        dof: &str,
        integrator: Integrator,
        sectors: usize,
    ) -> Result<SolvedRotation, String> {
        let at = format!("motion '{motion}', DOF '{dof}'");
        let i = system
            .dof_index(motion, dof)
            .ok_or_else(|| format!("{at}: the system has no such DOF"))?;
        let (axis, origin) = system
            .rotation_axis(i)
            .ok_or_else(|| format!("{at}: a solved rotation needs a rotation DOF, this one is a translation"))?;
        if sectors == 0 {
            return Err(format!(
                "{at}: sectors = 0: the number of equal sectors of the rotor is at least 1"
            ));
        }
        Ok(SolvedRotation {
            angle0: system.position(i),
            accepted: system,
            trial: None,
            dof: i,
            origin,
            axis,
            integrator,
            sectors: sectors as f64,
            torque: 0.0,
            held: 0.0,
        })
    }

    /// The system at the state accepted last.
    pub fn system(&self) -> &DofSystem {
        &self.accepted
    }

    /// The fluid torque on the whole rotor about the axis in the last trial [N m].
    pub fn fluid_torque(&self) -> f64 {
        self.torque
    }
}

impl MotionSource for SolvedRotation {
    fn moment_point(&self) -> Vec3 {
        self.origin
    }

    fn needs_load(&self) -> bool {
        true
    }

    fn trial(&mut self, _t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String> {
        let mut sys = self.accepted.clone();
        // the moment is about the origin: `DofSystem::generalized_loads` of a rotation with no arm
        self.torque = self.sectors * vec3::dot(self.axis, load.moment);
        let mut loads = vec![0.0; sys.n_dofs()];
        loads[self.dof] = self.torque;
        sys.advance(dt, self.integrator, &loads)?;
        let angle = sys.position(self.dof) - self.angle0;
        let turn = Turn {
            angle,
            speed: sys.rate(self.dof),
            acceleration: sys.acceleration(self.dof),
        };
        self.trial = Some(sys);
        Ok(Pose {
            turn: Some(turn),
            map: RigidMap::AxisAngle {
                origin: self.origin,
                axis: self.axis,
                angle,
                translation: vec3::ZERO,
            },
        })
    }

    fn accept(&mut self) {
        if let Some(sys) = self.trial.take() {
            self.accepted = sys;
            self.held = self.torque;
        }
    }

    fn system(&self) -> Option<&DofSystem> {
        Some(&self.accepted)
    }

    fn sectors(&self) -> f64 {
        self.sectors
    }
}

/// A translation of F-1062's solved DOFs as a motion source (F-1070, ADR 1258): each trial advances the accepted system by
/// the fluid force along the DOF's axis, held over the step, and the system's connectors. The DOF's position is the
/// coordinate of the reference point along the unit axis `a`: the point is `base + q a`.
pub struct SolvedTranslation {
    accepted: DofSystem,
    trial: Option<DofSystem>,
    dof: usize,
    axis: Vec3,
    base: Vec3,
    x_init: Vec3,
    integrator: Integrator,
    force: f64,
    /// The load of the step accepted last, for `state` (F-1336, ADR 1410).
    held: f64,
}

impl SolvedTranslation {
    /// The source of the translation `motion.dof` of `system` (its state accepted), whose reference point is on the line
    /// along the DOF's axis through `origin`. Refuses a DOF the system does not have and a rotation.
    pub fn new(
        system: DofSystem,
        motion: &str,
        dof: &str,
        origin: Vec3,
        integrator: Integrator,
    ) -> Result<SolvedTranslation, String> {
        let at = format!("motion '{motion}', DOF '{dof}'");
        let i = system
            .dof_index(motion, dof)
            .ok_or_else(|| format!("{at}: the system has no such DOF"))?;
        let axis = system
            .translation_axis(i)
            .ok_or_else(|| format!("{at}: a solved translation needs a translation DOF, this one is a rotation"))?;
        let base = vec3::sub(origin, vec3::scale(axis, vec3::dot(axis, origin)));
        Ok(SolvedTranslation {
            x_init: vec3::add(base, vec3::scale(axis, system.position(i))),
            accepted: system,
            trial: None,
            dof: i,
            axis,
            base,
            integrator,
            force: 0.0,
            held: 0.0,
        })
    }

    fn point(&self, system: &DofSystem) -> Vec3 {
        vec3::add(self.base, vec3::scale(self.axis, system.position(self.dof)))
    }
}

impl MotionSource for SolvedTranslation {
    fn moment_point(&self) -> Vec3 {
        self.point(&self.accepted)
    }

    fn needs_load(&self) -> bool {
        true
    }

    fn trial(&mut self, _t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String> {
        let mut sys = self.accepted.clone();
        self.force = vec3::dot(self.axis, load.force);
        let mut loads = vec![0.0; sys.n_dofs()];
        loads[self.dof] = self.force;
        sys.advance(dt, self.integrator, &loads)?;
        let x = self.point(&sys);
        self.trial = Some(sys);
        Ok(Pose {
            turn: None,
            map: RigidMap::Body(Placement {
                x_init: self.x_init,
                q_init: QUAT_IDENTITY,
                x,
                q: QUAT_IDENTITY,
            }),
        })
    }

    fn accept(&mut self) {
        if let Some(sys) = self.trial.take() {
            self.accepted = sys;
            self.held = self.force;
        }
    }

    fn system(&self) -> Option<&DofSystem> {
        Some(&self.accepted)
    }
}

/// The state of a solved DOF at the end of the last accepted step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DofState {
    /// Angle [rad] or coordinate along the axis [m].
    pub position: f64,
    /// Its rate.
    pub rate: f64,
    /// Its acceleration.
    pub acceleration: f64,
    /// The mass [kg] or the moment of inertia about the axis [kg m^2].
    pub inertia: f64,
    /// The generalised fluid load held over the step: the torque about the axis [N m] or the force along it [N].
    pub fluid_load: f64,
}

/// A motion source that solves one DOF of a [`DofSystem`].
pub trait SolvedSource: MotionSource {
    /// The state accepted last.
    fn state(&self) -> DofState;
}

fn dof_state(system: &DofSystem, i: usize, fluid_load: f64) -> DofState {
    DofState {
        position: system.position(i),
        rate: system.rate(i),
        acceleration: system.acceleration(i),
        inertia: system.inertia(i),
        fluid_load,
    }
}

impl SolvedSource for SolvedRotation {
    fn state(&self) -> DofState {
        dof_state(&self.accepted, self.dof, self.held)
    }
}

impl SolvedSource for SolvedTranslation {
    fn state(&self) -> DofState {
        dof_state(&self.accepted, self.dof, self.held)
    }
}

/// The data of one flow step on a moved or rebuilt mesh, with the fixed-flux wall gradients of the moving walls.
#[allow(clippy::large_enum_variant)]
pub enum StepData {
    /// The annulus join (`PimpleSolver::step_sliding`).
    Sliding(SlidingStep, Vec<f64>),
    /// The sector join (`PimpleSolver::step_sliding_periodic`).
    PeriodicSliding(PeriodicSlidingStep, Vec<f64>),
    /// The annulus join with BDF2 (`PimpleSolver::step_sliding_bdf2`).
    SlidingBdf2(SlidingStep, Option<OlderLevel>, Vec<f64>),
    /// The sector join with BDF2 (`PimpleSolver::step_sliding_periodic_bdf2`).
    PeriodicSlidingBdf2(PeriodicSlidingStep, Option<OlderLevel>, Vec<f64>),
    /// A moved mesh (`PimpleSolver::step_ale_with_walls`).
    Moved {
        /// The geometry of the moved mesh.
        geom: Arc<FvGeometry>,
        /// The mesh flux of every face.
        mesh_flux: Vec<f64>,
        /// The wall gradients.
        walls: Vec<f64>,
    },
}

impl StepData {
    /// The flow step on this data.
    pub fn run(self, s: &mut PimpleSolver, dt: f64) -> Result<StepInfo, String> {
        match self {
            StepData::Sliding(st, dpdn) => s.step_sliding(dt, st, dpdn),
            StepData::PeriodicSliding(st, dpdn) => s.step_sliding_periodic(dt, st, dpdn),
            StepData::SlidingBdf2(st, older, dpdn) => s.step_sliding_bdf2(dt, st, older, dpdn),
            StepData::PeriodicSlidingBdf2(st, older, dpdn) => s.step_sliding_periodic_bdf2(dt, st, older, dpdn),
            StepData::Moved { geom, mesh_flux, walls } => s.step_ale_with_walls(dt, geom, mesh_flux, walls),
        }
    }
}

/// A way of moving the mesh by a pose.
pub trait MeshTechnique {
    /// The step data from the current mesh to the mesh at `pose`, the moving walls' conditions set on `s.u`; the new mesh
    /// is pending until [`MeshTechnique::accept`]. A second call before it starts again from the current mesh.
    fn step_data(&mut self, s: &mut PimpleSolver, pose: &Pose, dt: f64) -> Result<StepData, String>;
    /// The force and moment of the fluid on the motion's wall patches, the moment about `about`.
    fn load(&self, s: &PimpleSolver, about: Vec3) -> Result<FluidLoad, String>;
    /// The pending mesh becomes the current one.
    fn accept(&mut self);
}

/// One explicit step: the fluid load of the start of the step (when the source needs one), the pose, the step data, the
/// flow step, then both accept.
///
/// A step whose flow has diverged is an error that names the step, its times and the divergence (F-1336, ADR 1410): neither
/// accepts, so the mesh of the technique and the angle of the source stay those of the last good step. The solver is left as
/// the divergence guard left it, with `diverged` set and the fields and the geometry of the failed step to look at, and every
/// further step is the same error. To go on, put back the solver, its `geom` and `u` included, from a copy of your own.
pub fn step_explicit(
    source: &mut dyn MotionSource,
    technique: &mut dyn MeshTechnique,
    s: &mut PimpleSolver,
    dt: f64,
) -> Result<StepInfo, String> {
    s.undiverged()?;
    let load = if source.needs_load() {
        technique.load(s, source.moment_point())?
    } else {
        FluidLoad::default()
    };
    let pose = source.trial(s.time, dt, load)?;
    let info = technique.step_data(s, &pose, dt)?.run(s, dt)?;
    s.undiverged()?;
    source.accept();
    technique.accept();
    Ok(info)
}

/// The radial inlet `velocity r_hat(x_f)` on `patch` at the face centres of `g`, `r_hat` the unit vector of
/// `(x_f, y_f, 0)` (F-1203, ADR 1155 D2: the inlet of ADR 1123's SW, about `+z` through the origin).
pub fn set_radial_inlet(u: &mut VectorField, g: &FvGeometry, patch: &str, velocity: f64) -> Result<(), String> {
    let cf = g.mesh.face_centres();
    let faces = g
        .mesh
        .patch(patch)
        .ok_or_else(|| format!("the radial inlet: the mesh has no patch '{patch}'"))?
        .faces();
    let values = faces
        .map(|k| vec3::scale(vec3::unit([cf[k][0], cf[k][1], 0.0]), velocity))
        .collect();
    u.set_bc(g, patch, Box::new(FixedValue(Profile::PerFace(values))))
        .map_err(|e| e.to_string())
}

/// The two pairs of the sliding join.
pub enum SlidingPair {
    /// The full annulus (F-250, F-303).
    Annulus {
        /// The pair.
        iface: SlidingInterface,
        /// The current joined mesh.
        cur: SlidingMesh,
    },
    /// The sector pair, turned any number of pitches (F-704, F-711); `coupled` at node coincidences (F-730).
    Sector {
        /// The pair.
        iface: PeriodicSlidingInterface,
        /// The current joined mesh.
        cur: PeriodicSlidingMesh,
        /// Coupled at node coincidences.
        coupled: bool,
    },
}

/// What a step of the sliding join records for the monitors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JoinRecord {
    /// The angle the rotor was turned to [rad].
    pub angle: f64,
    /// The GCL residual of the step data.
    pub gcl: f64,
    /// The worst non-orthogonality of the interface faces [deg].
    pub non_orthogonality: f64,
    /// The remapped old flux's residual of a coupled sector step; `None` otherwise.
    pub flux_residual: Option<f64>,
}

enum PendingMesh {
    Annulus(SlidingMesh),
    Sector(PeriodicSlidingMesh),
}

/// The sliding join as a mesh technique: the rotor turned to the pose's angle about the pair's axis.
pub struct SlidingJoin {
    pair: SlidingPair,
    walls: Vec<String>,
    walls_at_rest: bool,
    /// Rotor walls at rest in space beside `walls` (F-1049, ADR 1571).
    resting_walls: Vec<String>,
    /// Stator walls at rest whose surface turns in itself: patch, origin, axis, rate (F-1199, ADR 1154 K).
    turning_walls: Vec<(String, Vec3, Vec3, f64)>,
    /// Walls at rest in space on the motion's shaft, whose surface turns at the pose's speed (F-1224, ADR 1263).
    shaft_walls: Vec<String>,
    /// The radial inlet of the annulus: patch, velocity (F-1203, ADR 1155 D2).
    radial_inlet: Option<(String, f64)>,
    /// The patches `load` sums in place of `walls` (F-1069, ADR 1241).
    load_patches: Option<Vec<String>>,
    rho: f64,
    nu: f64,
    pending: Option<PendingMesh>,
    record: Option<JoinRecord>,
    /// The step before, when the join steps with BDF2 (F-1047, ADR 1286).
    bdf2: Option<SlidingHistory>,
    /// Keep the interface flux and its defect on a step at rest (F-1251, ADR 1292).
    keep_flux: bool,
    /// Carry the interface defect over a turning step (F-1258, ADR 1340).
    carry_defect: bool,
    /// Whether the last step data kept them.
    kept: bool,
    /// The angle of the current mesh once a step was accepted (F-1452, ADR 1591).
    angle: Option<f64>,
}

/// `m` with the cell zone `rotor` of its rotor cells (ADR 0637 D2, ADR 0646 P1).
fn zoned(mesh: &mut Mesh, n: usize) -> Result<(), String> {
    mesh.add_cell_zone("rotor", (0..n).collect()).map_err(|e| e.to_string())
}

/// The faces of the patches `names` take the velocity `speed(f) a x (x_f - o)` of a wall turning about `(o, a)`, `a` a unit
/// vector, its part tangential to the facet.
fn turn_walls(
    u: &mut VectorField,
    g: &FvGeometry,
    names: &[String],
    (origin, axis): (Vec3, Vec3),
    speed: &dyn Fn(usize) -> f64,
) -> Result<(), String> {
    let (sf, cf) = (g.mesh.face_area_vectors(), g.mesh.face_centres());
    for name in names {
        let patch = g
            .mesh
            .patch(name)
            .ok_or_else(|| format!("the sliding join: no patch '{name}'"))?;
        let v = patch
            .faces()
            .map(|f| {
                let nrm = vec3::unit(sf[f]);
                let rigid = vec3::scale(vec3::cross(axis, vec3::sub(cf[f], origin)), speed(f));
                vec3::sub(rigid, vec3::scale(nrm, vec3::dot(rigid, nrm)))
            })
            .collect();
        u.set_bc(g, name, Box::new(FixedValue(Profile::PerFace(v))))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The gradients of `more` beside those of `dpdn`, both `NaN` off their own walls and empty without any.
fn join_gradients(dpdn: &mut Vec<f64>, more: Vec<f64>) {
    if dpdn.is_empty() {
        *dpdn = more;
        return;
    }
    for (a, b) in dpdn.iter_mut().zip(more) {
        if !b.is_nan() {
            *a = b;
        }
    }
}

/// Refuses, by name, the settings with which a sliding step at rest is not the frozen step (ADR 1292 D4).
pub fn keep_interface_flux_available(s: &PimpleSettings) -> Result<(), String> {
    left_out(s).map_or(Ok(()), |what| {
        Err(format!(
            "keeping the interface flux is not available with {what}: the sliding step leaves it out"
        ))
    })
}

/// Refuses the same settings for [`SlidingJoin::set_carry_interface_defect`] (ADR 1340 D7).
pub fn carry_interface_defect_available(s: &PimpleSettings) -> Result<(), String> {
    left_out(s).map_or(Ok(()), |what| {
        Err(format!(
            "carrying the interface defect is not available with {what}: the sliding step leaves it out"
        ))
    })
}

/// The first setting that a sliding step leaves out.
fn left_out(s: &PimpleSettings) -> Option<&'static str> {
    if s.rhie_chow_step_consistent {
        Some("the step-consistent Rhie-Chow form (rhie_chow_step_consistent)")
    } else if s.fractional.is_some() {
        Some("the fractional step")
    } else if s.coupled_ddt_correction {
        Some("coupled_ddt_correction")
    } else {
        None
    }
}

impl SlidingJoin {
    /// The join of `pair` (its current mesh zoned); `walls` are the rotor's wall patches, turning at the pose's speed or at
    /// rest; `rho` and `nu` give the load.
    pub fn new(pair: SlidingPair, walls: Vec<String>, walls_at_rest: bool, rho: f64, nu: f64) -> SlidingJoin {
        SlidingJoin {
            pair,
            walls,
            walls_at_rest,
            resting_walls: Vec::new(),
            turning_walls: Vec::new(),
            shaft_walls: Vec::new(),
            radial_inlet: None,
            load_patches: None,
            rho,
            nu,
            pending: None,
            record: None,
            bdf2: None,
            keep_flux: false,
            carry_defect: false,
            kept: false,
            angle: None,
        }
    }

    /// Keep the old flux and its Rhie-Chow defect on the interface faces in every step in which the rotor does not turn
    /// (F-1251, ADR 1292), so that a rotor at rest is the frozen join; off for a new join. A turning step is unchanged, and so
    /// the first one after a rest drops the defect that the rest has built up: a pressure pulse that a join without the opt-in
    /// does not have, unless [`Self::set_carry_interface_defect`] is on too. The step is refused with the consistent Rhie-Chow form, the fractional step and the coupled ddt
    /// correction, which the sliding step leaves out.
    pub fn set_keep_interface_flux(&mut self, on: bool) {
        self.keep_flux = on;
        self.kept = false;
    }

    /// Whether the step data built last kept the interface flux.
    pub fn kept_interface_flux(&self) -> bool {
        self.kept
    }

    /// Give the new interface faces of every step the old Rhie-Chow defect of the faces they overlap, per area, in the stator's
    /// frame (F-1258, ADR 1340); off for a new join. With [`Self::set_keep_interface_flux`] a rotor that starts after a rest then has
    /// no pressure pulse that grows as `1/dt`; a step at rest that kept its faces is unchanged. With BDF2 the oldest level is
    /// carried too. Refused as `set_keep_interface_flux`, and with deforming rotor walls.
    pub fn set_carry_interface_defect(&mut self, on: bool) {
        self.carry_defect = on;
    }

    /// Step with BDF2 (F-1047, ADR 1286) or, with `false`, with implicit Euler as a new join does; set
    /// `settings.time_scheme` of the solver to match. The first step after the call is an Euler step. The pose's speed must be
    /// that of the end of the step: a constant or a solved one, not the mean speed of a varying [`Prescribed`] angle.
    /// Refused, with the join unchanged: turning walls at rest, shaft walls and a radial inlet, which are not checked with it.
    pub fn set_bdf2(&mut self, on: bool) -> Result<(), String> {
        if on && !(self.turning_walls.is_empty() && self.shaft_walls.is_empty() && self.radial_inlet.is_none()) {
            return Err(
                "BDF2 on the sliding mesh is not available with turning walls at rest, shaft walls or a radial inlet"
                    .into(),
            );
        }
        self.bdf2 = on.then(SlidingHistory::new);
        Ok(())
    }

    /// The join with rotor walls at rest in space (F-1049, ADR 1571): patches with rotor faces, not among the walls of
    /// [`SlidingJoin::new`], that get the conditions of a wall of speed 0 while those turn, and that do not load the motion.
    /// For surfaces of revolution about the pair's axis, as an end wall of the housing beside a disc: the mesh slides along
    /// them, and a surface that is none would move with the mesh. Without the call the join is unchanged.
    pub fn with_resting_walls(mut self, resting_walls: Vec<String>) -> SlidingJoin {
        self.resting_walls = resting_walls;
        self
    }

    /// The join with the turning walls at rest of the annulus (F-1199, ADR 1154 K): each one's pressure gradient
    /// `turning_surface_gradients` on the step's new geometry, after the rotor walls' conditions.
    pub fn with_turning_walls(mut self, turning_walls: Vec<(String, Vec3, Vec3, f64)>) -> SlidingJoin {
        self.turning_walls = turning_walls;
        self
    }

    /// The annulus join with walls on the motion's shaft (F-1224, ADR 1263): patches at rest in space, without rotor
    /// faces, whose surface turns in itself about the pair's axis at the pose's speed (the end of the step), in their
    /// velocity and in their pressure gradient. Name them in [`SlidingJoin::with_load_patches`] for their torque to load
    /// the motion. A sector join refuses its steps with them.
    pub fn with_shaft_walls(mut self, shaft_walls: Vec<String>) -> SlidingJoin {
        self.shaft_walls = shaft_walls;
        self
    }

    /// The join with the radial inlet of the annulus (F-1203, ADR 1155 D2): [`set_radial_inlet`] on the patch at the
    /// step's new face centres, after the step data and before the rotor walls' conditions. `None`: the join unchanged.
    pub fn with_radial_inlet(mut self, radial_inlet: Option<(String, f64)>) -> SlidingJoin {
        self.radial_inlet = radial_inlet;
        self
    }

    /// The join whose fluid load is summed over `patches` in place of the rotor's wall patches (F-1069, ADR 1241: a
    /// motion's `force_patches`). Without the call the join is unchanged.
    pub fn with_load_patches(mut self, patches: Vec<String>) -> SlidingJoin {
        self.load_patches = Some(patches);
        self
    }

    /// The record of the last step data built.
    pub fn record(&self) -> Option<&JoinRecord> {
        self.record.as_ref()
    }

    /// The current joined mesh.
    pub fn mesh(&self) -> &Mesh {
        match &self.pair {
            SlidingPair::Annulus { cur, .. } => &cur.mesh,
            SlidingPair::Sector { cur, .. } => &cur.mesh,
        }
    }

    /// The interface faces of the current joined mesh (the direct faces of a sector).
    pub fn interface_faces(&self) -> &[usize] {
        match &self.pair {
            SlidingPair::Annulus { cur, .. } => &cur.report.interface_faces,
            SlidingPair::Sector { cur, .. } => &cur.report.join.interface_faces,
        }
    }

    /// The wrap pairs of the current joined mesh of a sector; `None` for the annulus.
    pub fn wrap_pairs(&self) -> Option<&[(usize, usize)]> {
        match &self.pair {
            SlidingPair::Annulus { .. } => None,
            SlidingPair::Sector { cur, .. } => Some(&cur.report.wrap_pairs),
        }
    }

    /// The image of the current sector rotor; `None` for the annulus.
    pub fn image(&self) -> Option<i64> {
        match &self.pair {
            SlidingPair::Annulus { .. } => None,
            SlidingPair::Sector { cur, .. } => Some(cur.image),
        }
    }

    /// The pending mesh becomes the current one.
    fn take_pending(&mut self) {
        match (self.pending.take(), &mut self.pair) {
            (Some(PendingMesh::Annulus(new)), SlidingPair::Annulus { cur, .. }) => *cur = new,
            (Some(PendingMesh::Sector(new)), SlidingPair::Sector { cur, .. }) => *cur = new,
            _ => {}
        }
    }

    /// The rotor faces of the wall patches take the velocity of a wall turning at `omega` about the pair's axis on the
    /// current mesh, which `s` must hold (nothing for walls at rest), and so do the shaft walls. For a motion that starts at
    /// a speed other than zero, once before its first step: the load of the start of that step is read from these values
    /// (F-1066, ADR 1233).
    pub fn set_wall_speed(&self, s: &mut PimpleSolver, omega: f64) -> Result<(), String> {
        if self.walls_at_rest && self.shaft_walls.is_empty() {
            return Ok(());
        }
        let frame = match &self.pair {
            SlidingPair::Annulus { iface, .. } => (iface.origin(), iface.axis()),
            SlidingPair::Sector { cur, .. } => match cur.periodicity() {
                Periodicity::Rotation { origin, axis, .. } => (origin, vec3::unit(axis)),
                Periodicity::Translation { .. } => {
                    return Err("set_wall_speed: a planar pair has no rotor walls".into())
                }
            },
        };
        let g = s.geom.clone();
        if g.mesh.n_faces() != self.mesh().n_faces() {
            return Err("set_wall_speed: the solver does not hold the join's current mesh".into());
        }
        if !self.walls_at_rest {
            turn_walls(&mut s.u, &g, &self.walls, frame, &|f| {
                let rotor = match &self.pair {
                    SlidingPair::Annulus { cur, .. } => cur.is_rotor_face(f),
                    SlidingPair::Sector { cur, .. } => cur.is_rotor_face(f),
                };
                if rotor {
                    omega
                } else {
                    0.0
                }
            })?;
        }
        turn_walls(&mut s.u, &g, &self.shaft_walls, frame, &|_| omega)
    }
}

impl MeshTechnique for SlidingJoin {
    fn step_data(&mut self, s: &mut PimpleSolver, pose: &Pose, dt: f64) -> Result<StepData, String> {
        let turn = pose
            .turn
            .ok_or("the sliding join needs a pose with a turn about the pair's axis")?;
        if self.keep_flux {
            keep_interface_flux_available(&s.settings)?;
        }
        if self.carry_defect {
            carry_interface_defect_available(&s.settings)?;
        }
        let wall_omega = if self.walls_at_rest { 0.0 } else { turn.speed };
        let g = s.geom.clone();
        match &self.pair {
            SlidingPair::Annulus { iface, cur } => {
                let theta = turn.angle;
                let mut new = iface.mesh_at(theta).map_err(|e| e.to_string())?;
                new.set_edge_cut(s.settings.edge_cut);
                let n = new.n_rotor_cells();
                zoned(&mut new.mesh, n)?;
                let q = interface_non_orthogonality(
                    &new.mesh,
                    &new.report.interface_faces,
                    CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG,
                )
                .map_err(|e| e.to_string())?;
                if q.exceeds {
                    return Err(format!(
                        "[mesh.sliding] at the rotor angle {theta} rad: {}",
                        q.message()
                    ));
                }
                let st = sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt)?;
                // ADR 1155 D2: the radial inlet at the turned face centres, as ADR 1123's SW sets it
                if let Some((patch, v)) = &self.radial_inlet {
                    set_radial_inlet(&mut s.u, &st.geom, patch, *v)?;
                }
                let gcl = st.gcl_residual;
                let mut st = st;
                self.kept = self.keep_flux && st.keep_interface_flux(&g, &s.phi, &s.u.values);
                // F-1258, ADR 1340: before the history, which holds the defect of the old level
                let carried = if self.carry_defect {
                    let by = InterfaceDefect::annulus(cur, &new);
                    let d = by
                        .carry(&annulus_defect(&g, cur, &s.phi, &s.u.values))
                        .ok_or("the sliding join: the interface faces do not fit the old mesh")?;
                    if !self.kept {
                        by.put(&d, &mut st.old_defect);
                    }
                    Some((by, d))
                } else {
                    None
                };
                let mut older = match &mut self.bdf2 {
                    Some(h) => h.annulus(s, cur, &new, &mut st, PartCoupling::LargestTarget, dt)?,
                    None => None,
                };
                if let (true, Some(h), Some(o)) = (self.kept, &self.bdf2, &mut older) {
                    h.keep_interface_flux(s, o);
                }
                if let (Some((by, d)), Some(h)) = (carried, &mut self.bdf2) {
                    h.carry_defect(&by, d, self.kept, older.as_mut());
                }
                let mut dpdn = if self.walls.is_empty() {
                    Vec::new()
                } else {
                    rotor_wall_conditions(&mut s.u, &st, &g, &new, &self.walls, wall_omega, dt)?
                };
                if !self.resting_walls.is_empty() {
                    let w = &self.resting_walls;
                    join_gradients(&mut dpdn, rotor_wall_conditions(&mut s.u, &st, &g, &new, w, 0.0, dt)?);
                }
                if let Some(o) = &older {
                    o.wall_gradients(&s.u, &st.geom, &self.walls, &mut dpdn)?;
                    o.wall_gradients(&s.u, &st.geom, &self.resting_walls, &mut dpdn)?;
                }
                // ADR 1154 K: the turning walls at rest, on the step's new geometry
                for (name, origin, axis, rate) in &self.turning_walls {
                    turning_surface_gradients(&mut dpdn, &st.geom, std::slice::from_ref(name), *origin, *axis, *rate)?;
                }
                // ADR 1263: the walls on the shaft, at the speed of the end of the step
                if !self.shaft_walls.is_empty() {
                    let (o, a) = (iface.origin(), iface.axis());
                    turn_walls(&mut s.u, &st.geom, &self.shaft_walls, (o, a), &|_| turn.speed)?;
                    turning_surface_gradients(&mut dpdn, &st.geom, &self.shaft_walls, o, a, turn.speed)?;
                }
                self.record = Some(JoinRecord {
                    angle: theta,
                    gcl,
                    non_orthogonality: q.worst_deg,
                    flux_residual: None,
                });
                self.pending = Some(PendingMesh::Annulus(new));
                Ok(match self.bdf2 {
                    Some(_) => StepData::SlidingBdf2(st, older, dpdn),
                    None => StepData::Sliding(st, dpdn),
                })
            }
            SlidingPair::Sector { iface, cur, coupled } => {
                if !self.shaft_walls.is_empty() {
                    return Err("the sliding join: walls on the shaft are for the full annulus (ADR 1263)".into());
                }
                let turned = turn.angle;
                // F-1327, ADR 1398 D3: a motion may turn the sector either way
                let mut new = iface.mesh_turned_either_way(turned).map_err(|e| e.to_string())?;
                new.set_edge_cut(s.settings.edge_cut);
                let n = new.n_rotor_cells();
                zoned(&mut new.mesh, n)?;
                // ADR 1398 D5: at an angle of rounding below a whole pitch every part of the interface is a wrap pair
                let direct = &new.report.join.interface_faces;
                let mut worst_deg = 0.0;
                if !direct.is_empty() {
                    let limit = CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG;
                    let q = interface_non_orthogonality(&new.mesh, direct, limit).map_err(|e| e.to_string())?;
                    if q.exceeds {
                        return Err(format!(
                            "[mesh.sliding] at the turned angle {turned} rad: {}",
                            q.message()
                        ));
                    }
                    worst_deg = q.worst_deg;
                }
                let mut st = if *coupled {
                    periodic_sliding_step_coupled(&s.geom, cur, &new, &s.phi, &s.u.values, dt)?
                } else {
                    periodic_sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt)?
                };
                self.kept = self.keep_flux && st.keep_interface_flux(&g, &s.phi, &s.u.values);
                // F-1258, ADR 1340: before the history, which holds the defect of the old level
                let carried = if self.carry_defect {
                    let by = InterfaceDefect::sector(cur, &new)?;
                    let d = by
                        .carry(&sector_defect(&g, cur, &s.phi, &s.u.values))
                        .ok_or("the sliding join: the interface faces do not fit the old mesh")?;
                    if !self.kept {
                        by.put(&d, &mut st.old_defect);
                    }
                    Some((by, d))
                } else {
                    None
                };
                let mut older = match &mut self.bdf2 {
                    Some(h) => {
                        let rule = if *coupled {
                            PartCoupling::FluxScale
                        } else {
                            PartCoupling::Off
                        };
                        h.sector(s, cur, &new, &mut st, rule, dt)?
                    }
                    None => None,
                };
                if let (true, Some(h), Some(o)) = (self.kept, &self.bdf2, &mut older) {
                    h.keep_interface_flux(s, o);
                }
                if let (Some((by, d)), Some(h)) = (carried, &mut self.bdf2) {
                    h.carry_defect(&by, d, self.kept, older.as_mut());
                }
                let gcl = st.gcl_residual;
                let flux_residual = coupled.then_some(st.flux_residual);
                let mut dpdn = if self.walls.is_empty() {
                    Vec::new()
                } else {
                    periodic_rotor_wall_conditions(&mut s.u, &st, &g, &new, &self.walls, wall_omega, dt)?
                };
                if !self.resting_walls.is_empty() {
                    let w = &self.resting_walls;
                    let more = periodic_rotor_wall_conditions(&mut s.u, &st, &g, &new, w, 0.0, dt)?;
                    join_gradients(&mut dpdn, more);
                }
                if let Some(o) = &older {
                    o.wall_gradients(&s.u, &st.geom, &self.walls, &mut dpdn)?;
                    o.wall_gradients(&s.u, &st.geom, &self.resting_walls, &mut dpdn)?;
                }
                self.record = Some(JoinRecord {
                    angle: turned,
                    gcl,
                    non_orthogonality: worst_deg,
                    flux_residual,
                });
                self.pending = Some(PendingMesh::Sector(new));
                Ok(match self.bdf2 {
                    Some(_) => StepData::PeriodicSlidingBdf2(st, older, dpdn),
                    None => StepData::PeriodicSliding(st, dpdn),
                })
            }
        }
    }

    fn load(&self, s: &PimpleSolver, about: Vec3) -> Result<FluidLoad, String> {
        let patches = self.load_patches.as_ref().unwrap_or(&self.walls);
        let load = WallLoad {
            rho: self.rho,
            nu: self.nu,
            // ADR 1273 D7: the face viscosity of the momentum equation under a turbulence model
            nu_face: s.nu_face.as_deref(),
            wall_dpdn: None,
            wall_stress: s.settings.wall_stress,
        };
        let (force, moment) =
            patch_force_moment_offset(&s.geom, &s.u, &s.p, &load, patches, about, s.settings.wall_cell_offset)?;
        Ok(FluidLoad { force, moment })
    }

    fn accept(&mut self) {
        self.take_pending();
        self.angle = self.record.map(|r| r.angle);
        if let Some(h) = &mut self.bdf2 {
            h.accept();
        }
    }
}

/// A mesh whose walls have motions of their own ends its run when a pyramid of a cell is down to this share of its first size
/// (F-1554, ADR 1662): above 0, where the cell turns over, and low enough for an even squeeze to a hundredth.
pub const WORST_CELL_LIMIT: f64 = 0.01;

/// The worst cell of a stretched mesh (F-1554, ADR 1662).
#[derive(Debug, Clone, PartialEq)]
pub struct WorstCell {
    /// Its number.
    pub cell: usize,
    /// Its smallest pyramid over a face, as a share of the same one in the first mesh.
    pub ratio: f64,
    /// Its centre.
    pub position: Vec3,
    /// The moving patch nearest to it.
    pub wall: String,
}

/// The rigid and smoothed dynamic mesh as a mesh technique (F-063, F-290; ADR 0033 D4, D5): the initial mesh mapped by the
/// pose, or its moving patches mapped and the rest smoothed, the following and resting walls' conditions, the force on the
/// force patches with the wall pressure of F-358 and the face viscosity of the solver when one is set (F-1260).
pub struct MovingMesh {
    /// The initial mesh.
    pub mesh0: Mesh,
    /// Its geometry (the stiffness of the smoothing).
    pub geom0: FvGeometry,
    /// Rigid (true) or smoothed.
    pub rigid: bool,
    /// The patches moved by the map.
    pub moving: Vec<String>,
    /// The patches whose velocity follows the mesh.
    pub follow: Vec<String>,
    /// The walls at rest on the moving mesh.
    pub rest: Vec<String>,
    /// The patch classes of the smoothing.
    pub classes: Vec<PatchClass>,
    /// The smoothing's stiffness.
    pub method: SmoothingMethod,
    /// The smoothing's solver control.
    pub control: SolveControl,
    /// The patches of the fluid load.
    pub force_patches: Vec<String>,
    /// Density [kg/m^3].
    pub rho: f64,
    /// Kinematic viscosity [m^2/s].
    pub nu: f64,
    /// The wall pressure of the load (F-358).
    pub wall_pressure: WallPressure,
    /// The fixed-flux pressure gradient of the walls of the last accepted step (empty before the first).
    pub wall_dpdn: Vec<f64>,
    pending_dpdn: Option<Vec<f64>>,
    /// The smoothing does not depend on the numbering (ADR 1353 D5).
    independent: bool,
    /// What the smoothing keeps between calls (F-1594, ADR 1679 D2).
    plan: Mutex<Option<SmoothingPlan>>,
    /// Moving patches that another map than the pose moves, with that map (F-1554, ADR 1662).
    pub own: Vec<(Vec<String>, RigidMap)>,
    /// The worst cell of the last points, once [`MovingMesh::watch_cells`] is called.
    pub worst: Option<WorstCell>,
    /// The last mesh was refused for its worst cell (F-1686, ADR 1770).
    pub refused: bool,
    /// The pyramids of the initial mesh when its cells are watched.
    first: Option<Vec<[f64; 2]>>,
    /// The displacements of unit motions, with one solve for each in a run (F-1600, ADR 1685); `None` = a solve each step.
    units: Option<Mutex<UnitSolves>>,
    /// What the last smoothing solve left ([`crate::smoothing::SmoothingResult::unsettled`]).
    unsettled: Mutex<f64>,
    /// The shapes of the walls that points slide along (F-1593, ADR 1678); the distance of the points from them is measured.
    shapes: Option<WallShapes>,
    /// The shapes that the case names.
    named: Vec<(String, ShapeKind, Option<ShapeGeometry>)>,
    /// The sliding points are put back on those shapes.
    pub hold: bool,
    /// The sliding point that is farthest off its wall in the last points.
    pub wall_distance: Option<WallDistance>,
    /// The point of the rim of a moving patch that is farthest off the wall beside it.
    pub rim_distance: Option<WallDistance>,
}

impl MovingMesh {
    /// The technique of a mesh `mesh0` (its geometry `geom0`); the wall gradients start empty.
    pub fn new(
        mesh0: Mesh,
        geom0: FvGeometry,
        rigid: bool,
        moving: Vec<String>,
        follow: Vec<String>,
        rest: Vec<String>,
        classes: Vec<PatchClass>,
        method: SmoothingMethod,
        control: SolveControl,
        force_patches: Vec<String>,
        rho: f64,
        nu: f64,
        wall_pressure: WallPressure,
    ) -> MovingMesh {
        MovingMesh {
            mesh0,
            geom0,
            rigid,
            moving,
            follow,
            rest,
            classes,
            method,
            control,
            force_patches,
            rho,
            nu,
            wall_pressure,
            wall_dpdn: Vec::new(),
            pending_dpdn: None,
            independent: false,
            plan: Mutex::new(None),
            own: Vec::new(),
            worst: None,
            refused: false,
            first: None,
            units: None,
            unsettled: Mutex::new(0.0),
            shapes: None,
            named: Vec::new(),
            hold: false,
            wall_distance: None,
            rim_distance: None,
        }
    }

    /// Measure the worst cell of every mesh to come, and refuse a mesh in which it is down to [`WORST_CELL_LIMIT`].
    pub fn watch_cells(&mut self) {
        self.first = Some(face_pyramids(&self.mesh0, self.mesh0.points()));
    }

    /// Find the shapes of the walls that points of the first mesh slide along (F-1593, ADR 1678), with those that the case names,
    /// and measure from now on how far the points are off; with [`MovingMesh::hold`] they are put back. A mesh that takes the
    /// place of the first one needs the call again. An error names the patch and what is wrong with its named shape.
    pub fn watch_walls(
        &mut self,
        named: Vec<(String, ShapeKind, Option<ShapeGeometry>)>,
    ) -> Result<(), (String, String)> {
        let mesh = &self.mesh0;
        let mut held = vec![false; mesh.n_points()];
        let mut walls = Vec::new();
        for (p, c) in mesh.patches().iter().zip(&self.classes) {
            if matches!(p.kind, PatchKind::Empty | PatchKind::Cyclic) {
                continue;
            }
            if *c == PatchClass::Slip {
                let wall = named.iter().find(|(n, ..)| *n == p.name).cloned();
                walls.push(wall.unwrap_or((p.name.clone(), ShapeKind::Auto, None)));
            } else {
                p.faces()
                    .flat_map(|f| mesh.face_points(f))
                    .for_each(|&q| held[q] = true);
            }
        }
        self.shapes = Some(WallShapes::new(mesh, &walls, &held, &self.moving)?);
        self.named = named;
        Ok(())
    }

    /// Go on from another mesh with the same patches (F-1509, ADR 1673): the wall gradients, the worst cell and the
    /// shapes of the walls start anew (F-1593, ADR 1678 amendment 2). An error names the patch whose named shape does not fit it.
    pub fn start_from(&mut self, geom: FvGeometry) -> Result<(), (String, String)> {
        self.mesh0 = (*geom.mesh).clone();
        self.geom0 = geom;
        self.wall_dpdn = Vec::new();
        self.pending_dpdn = None;
        self.worst = None;
        self.wall_distance = None;
        self.rim_distance = None;
        if self.first.is_some() {
            self.watch_cells();
        }
        if self.shapes.is_some() {
            self.watch_walls(self.named.clone())?;
        }
        Ok(())
    }

    /// The worst cell of the initial mesh with its points at `points`; `first`, the pyramids of the initial mesh.
    pub fn squeeze(&self, first: &[[f64; 2]], points: &[Vec3]) -> WorstCell {
        let mesh = &self.mesh0;
        let (cell, ratio) = worst_cell(mesh, first, &face_pyramids(mesh, points));
        let mean = |ids: &[usize]| {
            let sum = ids.iter().fold(vec3::ZERO, |s, &q| vec3::add(s, points[q]));
            vec3::scale(sum, 1.0 / ids.len() as f64)
        };
        let corners: Vec<usize> = mesh
            .cell_faces(cell)
            .iter()
            .flat_map(|&f| mesh.face_points(f))
            .copied()
            .collect();
        let position = mean(&corners);
        let mut wall = (f64::INFINITY, "");
        for p in mesh.patches().iter().filter(|p| self.moving.contains(&p.name)) {
            for f in p.faces() {
                let far = vec3::norm(vec3::sub(mean(mesh.face_points(f)), position));
                if far < wall.0 {
                    wall = (far, &p.name);
                }
            }
        }
        WorstCell {
            cell,
            ratio,
            position,
            wall: wall.1.to_string(),
        }
    }

    /// [`MovingMesh::points`], with the measure of [`MovingMesh::watch_cells`] and
    /// [`MovingMesh::watch_walls`].
    pub fn watched_points(&mut self, map: &RigidMap) -> Result<Vec<Vec3>, String> {
        if self.shapes.as_ref().is_some_and(|s| !s.belongs_to(&self.mesh0)) {
            return Err("the shapes of the walls belong to another mesh: call watch_walls again".into());
        }
        let points = self.points(map)?;
        self.wall_distance = self.shapes.as_ref().and_then(|s| s.measure(&points));
        self.rim_distance = self.shapes.as_ref().and_then(|s| s.measure_rims(&points));
        let Some(first) = &self.first else {
            return Ok(points);
        };
        let worst = self.squeeze(first, &points);
        self.refused = worst.ratio <= WORST_CELL_LIMIT;
        if self.refused {
            let WorstCell {
                cell,
                ratio,
                position: [x, y, z],
                wall,
            } = worst;
            return Err(format!(
                "cell {cell} at ({x:.4e}, {y:.4e}, {z:.4e}), next to the moving wall '{wall}', is down to {ratio:.3e} of its first \
                 size (the limit is {WORST_CELL_LIMIT}). The run ends here, before the cell turns over, and keeps the mesh of the \
                 step before. Let the walls move less far, or start from a mesh with more room between them"
            ));
        }
        self.worst = Some(worst);
        Ok(points)
    }

    /// Smooth by [`smooth_displacement_rounded`], so that the points do not depend on how the mesh is numbered (F-1268, ADR
    /// 1353); off for a new technique. The flow step needs [`PimpleSettings::set_independent_of_numbering`] beside it.
    pub fn set_independent_of_numbering(&mut self, on: bool) {
        self.independent = on;
    }

    /// Solve the smoothing once for each direction of the motion and add the solutions up at every pose, instead of a solve at
    /// every pose (F-1600, ADR 1685); off for a new technique. The points agree to the tolerance of the solve, those on the moving
    /// walls to the bit. A body's map is refused.
    pub fn set_one_solve_per_motion(&mut self, on: bool) {
        self.units = on.then(Mutex::default);
    }

    /// How many unit motions have been solved since [`MovingMesh::set_one_solve_per_motion`].
    pub fn unit_solves(&self) -> usize {
        let units = self.units.as_ref();
        units.map_or(0, |u| u.lock().unwrap_or_else(|e| e.into_inner()).solved())
    }

    /// 0 when the displacement of the last points was solved to its aim. Else the solve ended before the cells stand still, and one
    /// more sweep would still move a cell by this share of the largest displacement of a wall (F-1688, ADR 1772).
    pub fn unsettled(&self) -> f64 {
        *self.unsettled.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn note_unsettled(&self, left: f64) {
        *self.unsettled.lock().unwrap_or_else(|e| e.into_inner()) = left;
    }

    fn noted(&self, solved: SmoothingResult) -> SmoothingResult {
        self.note_unsettled(solved.unsettled);
        solved
    }

    /// Whether the points of sliding walls are put on the shapes of the walls.
    fn holds(&self) -> bool {
        self.hold && self.shapes.is_some()
    }

    /// The walls that move by one law, with its map: those of `map`, then those with a motion of their own (F-1554, ADR 1662).
    fn laws(&self, map: &RigidMap) -> Vec<(Vec<String>, RigidMap)> {
        let of_map = |n: &&String| !self.own.iter().any(|(p, _)| p.contains(n));
        let mut laws = vec![(self.moving.iter().filter(of_map).cloned().collect(), *map)];
        laws.extend(self.own.iter().cloned());
        laws.retain(|(walls, _): &(Vec<String>, _)| !walls.is_empty());
        laws
    }

    /// The points of the mesh at `map`: the initial points mapped (rigid), or the initial points plus the smoothed
    /// displacement with the moving patches' points mapped.
    pub fn points(&self, map: &RigidMap) -> Result<Vec<Vec3>, String> {
        let p0 = self.mesh0.points();
        Ok(if self.rigid {
            p0.iter().map(|&p| map.map_point(p)).collect()
        } else {
            let mut presc = vec![vec3::ZERO; p0.len()];
            for n in &self.moving {
                // F-1554, ADR 1662: a wall with a motion of its own
                let map = self.own.iter().find(|(p, _)| p.contains(n)).map_or(map, |(_, m)| m);
                for q in patch_points(&self.mesh0, n).unwrap_or_default() {
                    presc[q] = vec3::sub(map.map_point(p0[q]), p0[q]);
                }
            }
            // F-1594 (ADR 1679 D2): what does not depend on the displacements is kept from the last call
            let mut plan = self.plan.lock().unwrap_or_else(|e| e.into_inner());
            // F-1593, ADR 1678: the wall points slide on the shape of their wall
            let shapes = self.shapes.as_ref().filter(|_| self.holds());
            let displacement = if let Some(units) = &self.units {
                let mut units = units.lock().unwrap_or_else(|e| e.into_inner());
                units.displacement(self, &self.laws(map), &presc, &mut plan)?
            } else {
                smooth_displacement_kept(
                    &self.geom0,
                    &self.classes,
                    &presc,
                    self.method,
                    &self.control,
                    self.independent,
                    shapes.is_some(),
                    &mut plan,
                )
                .map(|solved| self.noted(solved))?
                .displacement
            };
            let mut points: Vec<Vec3> = p0.iter().zip(&displacement).map(|(p, dd)| vec3::add(*p, *dd)).collect();
            if let Some(shapes) = shapes {
                shapes.hold(p0, &mut points, self.geom0.active);
            }
            points
        })
    }

    /// Move `geom` to `points` during a step of size `dt` and set the velocity conditions of the following and resting walls
    /// on `u`: the moved mesh and the fixed-flux gradient `-n . a` of those walls (`NaN` on other faces).
    pub fn moved(
        &self,
        geom: &FvGeometry,
        u: &mut VectorField,
        points: Vec<Vec3>,
        dt: f64,
        cut: EdgeCut,
    ) -> Result<(MeshStep, Vec<f64>), String> {
        let st = move_mesh_cut(geom, points, dt, cut)?;
        let old = &geom.mesh;
        let mut walls = set_follow_conditions(u, &st, old, &self.follow, dt)?;
        if !self.rest.is_empty() {
            // ADR 0183 P-B: walls at rest (disjoint from the following patches)
            let rest = set_rest_conditions(u, &st, &self.rest, dt)?;
            for (w, r) in walls.iter_mut().zip(rest) {
                if r.is_finite() {
                    *w = r;
                }
            }
        }
        Ok((st, walls))
    }
}

impl MeshTechnique for MovingMesh {
    fn step_data(&mut self, s: &mut PimpleSolver, pose: &Pose, dt: f64) -> Result<StepData, String> {
        let points = self.watched_points(&pose.map)?;
        let (st, walls) = self.moved(&s.geom, &mut s.u, points, dt, s.settings.edge_cut)?;
        // ADR 0269 D2: kept for the force of the next step
        self.pending_dpdn = Some(walls.clone());
        Ok(StepData::Moved {
            geom: st.geom,
            mesh_flux: st.mesh_flux,
            walls,
        })
    }

    fn load(&self, s: &PimpleSolver, about: Vec3) -> Result<FluidLoad, String> {
        // ADR 0269 D2: the corrected wall pressure with the vector of the last step (none on the first)
        let corrected = self.wall_pressure == WallPressure::PrescribedGradient && !self.wall_dpdn.is_empty();
        let load = WallLoad {
            rho: self.rho,
            nu: self.nu,
            // F-1260, ADR 1351: the face viscosity of the momentum equation when one is set, as the sliding join
            nu_face: s.nu_face.as_deref(),
            wall_dpdn: corrected.then_some(self.wall_dpdn.as_slice()),
            wall_stress: s.settings.wall_stress,
        };
        // F-1655, ADR 1736: the gradients that the last step used, where it changed them
        let load = WallLoad {
            wall_dpdn: load.wall_dpdn.map(|w| s.retimed_walls().unwrap_or(w)),
            ..load
        };
        let (force, moment) = patch_force_moment_offset(
            &s.geom,
            &s.u,
            &s.p,
            &load,
            &self.force_patches,
            about,
            s.settings.wall_cell_offset,
        )?;
        Ok(FluidLoad { force, moment })
    }

    fn accept(&mut self) {
        if let Some(w) = self.pending_dpdn.take() {
            self.wall_dpdn = w;
        }
    }
}
