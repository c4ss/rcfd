//! Six-degree-of-freedom rigid body (F-229, ADR 0033 D6/D7): equations of motion with constraints, spring/damper and
//! user-force hooks, two time integrators, and the force and moment of the flow on a set of wall patches.
//!
//! State: centre of mass `x`, velocity `v` (world), orientation quaternion `q` (body to world), angular velocity `w`
//! (body frame). Equations: `m v' = F`, `q' = (1/2) q (0, w)`, `I w' = M_b - w x (I w)`. Single-axis rotations
//! (`AboutAxis`, `Hinge`) are carried by the angle `theta` and its rate; the orientation, and for a hinge the position
//! and velocity, are derived from them.

use crate::field::{ScalarField, VectorField};
use crate::geometry::FvGeometry;
use crate::gradient::least_squares;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::Mesh;
use std::collections::HashMap;

/// Unit quaternion `(w, x, y, z)`.
pub type Quat = [f64; 4];

/// The identity rotation.
pub const QUAT_IDENTITY: Quat = [1.0, 0.0, 0.0, 0.0];

/// Hamilton product `a b`.
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

/// Unit quaternion of a rotation by `angle` about `axis` (any non-zero length).
pub fn quat_from_axis_angle(axis: Vec3, angle: f64) -> Quat {
    let n = vec3::norm(axis);
    if n < 1e-300 {
        return QUAT_IDENTITY;
    }
    let (s, c) = (0.5 * angle).sin_cos();
    [c, s * axis[0] / n, s * axis[1] / n, s * axis[2] / n]
}

/// Normalised copy.
pub fn quat_normalize(q: Quat) -> Quat {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    q.map(|x| x / n)
}

/// Rotation matrix (row-major, body to world) of a unit quaternion.
pub fn quat_matrix(q: Quat) -> [[f64; 3]; 3] {
    let [w, x, y, z] = q;
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

fn mat_vec(m: &[[f64; 3]; 3], v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

fn mat_t_vec(m: &[[f64; 3]; 3], v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2])
}

fn mat_inverse(m: &[[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let c = |a: usize, b: usize, c: usize, d: usize| m[a][b] * m[c][d] - m[a][d] * m[c][b];
    let det = m[0][0] * c(1, 1, 2, 2) - m[0][1] * c(1, 0, 2, 2) + m[0][2] * c(1, 0, 2, 1);
    if det.is_nan() || det.abs() <= 1e-300 {
        return None;
    }
    let inv = 1.0 / det;
    Some([
        [c(1, 1, 2, 2) * inv, -c(0, 1, 2, 2) * inv, c(0, 1, 1, 2) * inv],
        [-c(1, 0, 2, 2) * inv, c(0, 0, 2, 2) * inv, -c(0, 0, 1, 2) * inv],
        [c(1, 0, 2, 1) * inv, -c(0, 0, 2, 1) * inv, c(0, 0, 1, 1) * inv],
    ])
}

/// Rotational freedom of a body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rotation {
    /// No rotation.
    Locked,
    /// Free three-dimensional rotation (Euler's equations).
    Free,
    /// Rotation about a world-fixed axis through the centre of mass; the axis must be a principal axis of the body at
    /// the initial orientation.
    AboutAxis {
        /// Axis (any non-zero length).
        axis: Vec3,
    },
    /// Rotation about a fixed axis through the point `point`; the effective inertia is `I_axis + m d^2`.
    Hinge {
        /// Point on the axis.
        point: Vec3,
        /// Axis (any non-zero length).
        axis: Vec3,
    },
}

/// Time integrator of [`Body::advance`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Integrator {
    /// Classical fourth-order Runge-Kutta (all rotation modes), quaternion renormalised after each step.
    Rk4,
    /// Newmark average acceleration (`beta = 1/4`, `gamma = 1/2`) for the translations and the single-axis rotations;
    /// the forces at the new state by fixed-point iteration. Not available for free rotation.
    Newmark,
}

/// Static description of a body.
#[derive(Debug, Clone)]
pub struct BodySpec {
    /// Mass (positive).
    pub mass: f64,
    /// Inertia tensor about the centre of mass in the body frame (symmetric, positive definite).
    pub inertia: [[f64; 3]; 3],
    /// A locked world axis has zero velocity and zero force component.
    pub translation_locked: [bool; 3],
    /// Rotational freedom.
    pub rotation: Rotation,
    /// Gravitational acceleration (zero = no weight).
    pub gravity: Vec3,
    /// Translational spring stiffness per world axis about `rest_position`.
    pub stiffness: [f64; 3],
    /// Translational damping per world axis.
    pub damping: [f64; 3],
    /// Rest position of the springs.
    pub rest_position: Vec3,
    /// Linear drag coefficient, `F = -drag v`.
    pub drag: f64,
    /// Torsional spring stiffness (single-axis rotations), about `rest_angle`.
    pub torsion_stiffness: f64,
    /// Torsional damping (single-axis rotations).
    pub torsion_damping: f64,
    /// Rest angle of the torsional spring.
    pub rest_angle: f64,
}

impl BodySpec {
    /// A body of the given mass and principal moments with every freedom locked, no spring, damper or weight.
    pub fn new(mass: f64, principal: Vec3) -> Self {
        BodySpec {
            mass,
            inertia: [
                [principal[0], 0.0, 0.0],
                [0.0, principal[1], 0.0],
                [0.0, 0.0, principal[2]],
            ],
            translation_locked: [true; 3],
            rotation: Rotation::Locked,
            gravity: vec3::ZERO,
            stiffness: [0.0; 3],
            damping: [0.0; 3],
            rest_position: vec3::ZERO,
            drag: 0.0,
            torsion_stiffness: 0.0,
            torsion_damping: 0.0,
            rest_angle: 0.0,
        }
    }
}

/// Dynamic state of a body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyState {
    /// Time.
    pub t: f64,
    /// Centre of mass.
    pub x: Vec3,
    /// Velocity of the centre of mass (world).
    pub v: Vec3,
    /// Orientation (body to world).
    pub q: Quat,
    /// Angular velocity in the body frame.
    pub w: Vec3,
    /// Rotation angle about the axis of a single-axis rotation, relative to the initial orientation.
    pub theta: f64,
    /// Rate of `theta`.
    pub theta_dot: f64,
}

impl BodyState {
    /// State at rest at `x` with the identity orientation.
    pub fn at(x: Vec3) -> Self {
        BodyState {
            t: 0.0,
            x,
            v: vec3::ZERO,
            q: QUAT_IDENTITY,
            w: vec3::ZERO,
            theta: 0.0,
            theta_dot: 0.0,
        }
    }
}

/// User force hook: `(state, time) -> (force world, moment about the centre of mass world)`.
pub type ForceHook = Box<dyn Fn(&BodyState, f64) -> (Vec3, Vec3) + Send + Sync>;

/// The initial and current position and orientation of a body (F-1065, ADR 1232).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Initial position.
    pub x_init: Vec3,
    /// Initial orientation.
    pub q_init: Quat,
    /// Current position.
    pub x: Vec3,
    /// Current orientation.
    pub q: Quat,
}

impl Placement {
    /// Where the point that sat at `p0` initially is now: the operations of [`Body::map_point`].
    pub fn map_point(&self, p0: Vec3) -> Vec3 {
        let r0 = quat_matrix(self.q_init);
        let rb = mat_t_vec(&r0, vec3::sub(p0, self.x_init));
        let r = quat_matrix(self.q);
        vec3::add(self.x, mat_vec(&r, rb))
    }
}

/// A rigid body with its equations of motion.
pub struct Body {
    /// Description.
    pub spec: BodySpec,
    /// Current state.
    pub state: BodyState,
    hook: Option<ForceHook>,
    inertia_inv: [[f64; 3]; 3],
    /// Unit axis of a single-axis rotation.
    axis: Vec3,
    /// Inertia about the axis (plus `m d^2` for a hinge).
    inertia_axis: f64,
    /// Initial position and orientation (the reference of the single-axis rotations and of [`Body::map_point`]).
    x_init: Vec3,
    q_init: Quat,
}

impl std::fmt::Debug for Body {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Body")
            .field("spec", &self.spec)
            .field("state", &self.state)
            .finish()
    }
}

#[derive(Clone, Copy)]
struct Deriv {
    x: Vec3,
    v: Vec3,
    q: Quat,
    w: Vec3,
    theta: f64,
    theta_dot: f64,
}

impl Body {
    /// Build a body; fails with a located message for a non-positive mass, a singular inertia, a zero axis or a
    /// non-principal `AboutAxis` axis. Locked translation components of the initial velocity are set to zero.
    pub fn new(spec: BodySpec, mut state: BodyState) -> Result<Body, String> {
        if spec.mass.is_nan() || spec.mass <= 0.0 {
            return Err("six_dof.mass: must be positive".into());
        }
        let inertia_inv = mat_inverse(&spec.inertia).ok_or("six_dof.inertia: singular tensor")?;
        for i in 0..3 {
            for j in 0..3 {
                if (spec.inertia[i][j] - spec.inertia[j][i]).abs() > 1e-12 * (1.0 + spec.inertia[i][i].abs()) {
                    return Err("six_dof.inertia: the tensor must be symmetric".into());
                }
            }
            if spec.inertia[i][i].is_nan() || spec.inertia[i][i] <= 0.0 {
                return Err("six_dof.inertia: the moments must be positive".into());
            }
        }
        state.q = quat_normalize(state.q);
        for k in 0..3 {
            if spec.translation_locked[k] {
                state.v[k] = 0.0;
            }
        }
        let (axis, inertia_axis) = match spec.rotation {
            Rotation::AboutAxis { axis } | Rotation::Hinge { axis, .. } => {
                if vec3::norm(axis) < 1e-12 {
                    return Err("six_dof.axis: the rotation axis must be non-zero".into());
                }
                let a = vec3::unit(axis);
                let r = quat_matrix(state.q);
                // world inertia I_w = R I R^T applied to the axis
                let ia = mat_vec(&r, mat_vec(&spec.inertia, mat_t_vec(&r, a)));
                let iaa = vec3::dot(a, ia);
                if let Rotation::AboutAxis { .. } = spec.rotation {
                    let off = vec3::norm(vec3::sub(ia, vec3::scale(a, iaa)));
                    if off > 1e-9 * iaa.abs().max(1e-300) {
                        return Err("six_dof.axis: the axis is not a principal axis of the body".into());
                    }
                }
                let extra = match spec.rotation {
                    Rotation::Hinge { point, .. } => {
                        let r = vec3::sub(state.x, point);
                        let perp = vec3::sub(r, vec3::scale(a, vec3::dot(r, a)));
                        spec.mass * vec3::dot(perp, perp)
                    }
                    _ => 0.0,
                };
                (a, iaa + extra)
            }
            _ => ([0.0, 0.0, 1.0], 1.0),
        };
        let mut b = Body {
            x_init: state.x,
            q_init: state.q,
            spec,
            state,
            hook: None,
            inertia_inv,
            axis,
            inertia_axis,
        };
        let mut s = b.state;
        b.sync(&mut s);
        b.state = s;
        Ok(b)
    }

    /// Install the user force hook (added to every force evaluation).
    pub fn set_hook(&mut self, hook: ForceHook) {
        self.hook = Some(hook);
    }

    /// Rotation matrix (body to world) of the current orientation.
    pub fn rotation_matrix(&self) -> [[f64; 3]; 3] {
        quat_matrix(self.state.q)
    }

    /// Current position of the point that was at `p0` in the initial state and is rigidly attached to the body.
    pub fn map_point(&self, p0: Vec3) -> Vec3 {
        let r0 = quat_matrix(self.q_init);
        let rb = mat_t_vec(&r0, vec3::sub(p0, self.x_init));
        let r = quat_matrix(self.state.q);
        vec3::add(self.state.x, mat_vec(&r, rb))
    }

    /// The rigid map of the current state as a value (F-1065, ADR 1232): [`Placement::map_point`] is [`Body::map_point`].
    pub fn placement(&self) -> Placement {
        Placement {
            x_init: self.x_init,
            q_init: self.q_init,
            x: self.state.x,
            q: self.state.q,
        }
    }

    /// Angular momentum about the centre of mass in the world frame.
    pub fn angular_momentum_world(&self) -> Vec3 {
        let r = quat_matrix(self.state.q);
        mat_vec(&r, mat_vec(&self.spec.inertia, self.state.w))
    }

    /// Rotational plus translational kinetic energy.
    pub fn kinetic_energy(&self) -> f64 {
        let iw = mat_vec(&self.spec.inertia, self.state.w);
        0.5 * self.spec.mass * vec3::dot(self.state.v, self.state.v) + 0.5 * vec3::dot(self.state.w, iw)
    }

    /// Recompute the quantities derived from the angle of a single-axis rotation.
    fn sync(&self, s: &mut BodyState) {
        match self.spec.rotation {
            Rotation::AboutAxis { .. } | Rotation::Hinge { .. } => {
                let qt = quat_from_axis_angle(self.axis, s.theta);
                s.q = quat_normalize(quat_mul(qt, self.q_init));
                let r = quat_matrix(s.q);
                s.w = mat_t_vec(&r, vec3::scale(self.axis, s.theta_dot));
                if let Rotation::Hinge { point, .. } = self.spec.rotation {
                    let rot = quat_matrix(qt);
                    let rel = mat_vec(&rot, vec3::sub(self.x_init, point));
                    s.x = vec3::add(point, rel);
                    s.v = vec3::scale(vec3::cross(self.axis, rel), s.theta_dot);
                }
            }
            _ => {}
        }
    }

    /// Force and moment (world, about the centre of mass) without the fluid.
    fn applied(&self, s: &BodyState, fluid: (Vec3, Vec3)) -> (Vec3, Vec3) {
        let sp = &self.spec;
        let mut f = vec3::add(vec3::scale(sp.gravity, sp.mass), fluid.0);
        for k in 0..3 {
            f[k] -= sp.stiffness[k] * (s.x[k] - sp.rest_position[k]) + (sp.damping[k] + sp.drag) * s.v[k];
        }
        let mut m = fluid.1;
        if let Some(h) = &self.hook {
            let (hf, hm) = h(s, s.t);
            f = vec3::add(f, hf);
            m = vec3::add(m, hm);
        }
        if matches!(sp.rotation, Rotation::AboutAxis { .. } | Rotation::Hinge { .. }) {
            let tau = -sp.torsion_stiffness * (s.theta - sp.rest_angle) - sp.torsion_damping * s.theta_dot;
            m = vec3::add(m, vec3::scale(self.axis, tau));
        }
        (f, m)
    }

    /// Accelerations: `(a, w_dot, theta_ddot)`.
    fn accel(&self, s: &BodyState, fluid: (Vec3, Vec3)) -> (Vec3, Vec3, f64) {
        let (f, m) = self.applied(s, fluid);
        let mut a = vec3::scale(f, 1.0 / self.spec.mass);
        for k in 0..3 {
            if self.spec.translation_locked[k] {
                a[k] = 0.0;
            }
        }
        match self.spec.rotation {
            Rotation::Locked => (a, vec3::ZERO, 0.0),
            Rotation::Free => {
                let r = quat_matrix(s.q);
                let mb = mat_t_vec(&r, m);
                let iw = mat_vec(&self.spec.inertia, s.w);
                let rhs = vec3::sub(mb, vec3::cross(s.w, iw));
                (a, mat_vec(&self.inertia_inv, rhs), 0.0)
            }
            Rotation::AboutAxis { .. } => (a, vec3::ZERO, vec3::dot(self.axis, m) / self.inertia_axis),
            Rotation::Hinge { point, .. } => {
                let r = vec3::sub(s.x, point);
                let ma = vec3::dot(self.axis, vec3::add(m, vec3::cross(r, f)));
                (vec3::ZERO, vec3::ZERO, ma / self.inertia_axis)
            }
        }
    }

    fn deriv(&self, s: &BodyState, fluid: (Vec3, Vec3)) -> Deriv {
        let (a, wd, thdd) = self.accel(s, fluid);
        let half_w = quat_mul(s.q, [0.0, s.w[0], s.w[1], s.w[2]]).map(|x| 0.5 * x);
        Deriv {
            x: s.v,
            v: a,
            q: half_w,
            w: wd,
            theta: s.theta_dot,
            theta_dot: thdd,
        }
    }

    fn offset(&self, s: &BodyState, d: &Deriv, h: f64) -> BodyState {
        let mut o = *s;
        o.t += h;
        o.x = vec3::add(s.x, vec3::scale(d.x, h));
        o.v = vec3::add(s.v, vec3::scale(d.v, h));
        for k in 0..4 {
            o.q[k] = s.q[k] + h * d.q[k];
        }
        o.w = vec3::add(s.w, vec3::scale(d.w, h));
        o.theta = s.theta + h * d.theta;
        o.theta_dot = s.theta_dot + h * d.theta_dot;
        self.sync(&mut o);
        o
    }

    /// Advance by `dt` with the fluid force and moment `fluid` (world frame, moment about the centre of mass) held
    /// constant over the step (explicit loose coupling).
    pub fn advance(&mut self, dt: f64, integrator: Integrator, fluid: (Vec3, Vec3)) -> Result<(), String> {
        match integrator {
            Integrator::Rk4 => {
                let s0 = self.state;
                let k1 = self.deriv(&s0, fluid);
                let s2 = self.offset(&s0, &k1, 0.5 * dt);
                let k2 = self.deriv(&s2, fluid);
                let s3 = self.offset(&s0, &k2, 0.5 * dt);
                let k3 = self.deriv(&s3, fluid);
                let s4 = self.offset(&s0, &k3, dt);
                let k4 = self.deriv(&s4, fluid);
                let mut s = s0;
                s.t += dt;
                let c = dt / 6.0;
                for k in 0..3 {
                    s.x[k] += c * (k1.x[k] + 2.0 * k2.x[k] + 2.0 * k3.x[k] + k4.x[k]);
                    s.v[k] += c * (k1.v[k] + 2.0 * k2.v[k] + 2.0 * k3.v[k] + k4.v[k]);
                    s.w[k] += c * (k1.w[k] + 2.0 * k2.w[k] + 2.0 * k3.w[k] + k4.w[k]);
                }
                for k in 0..4 {
                    s.q[k] += c * (k1.q[k] + 2.0 * k2.q[k] + 2.0 * k3.q[k] + k4.q[k]);
                }
                s.q = quat_normalize(s.q);
                s.theta += c * (k1.theta + 2.0 * k2.theta + 2.0 * k3.theta + k4.theta);
                s.theta_dot += c * (k1.theta_dot + 2.0 * k2.theta_dot + 2.0 * k3.theta_dot + k4.theta_dot);
                for k in 0..3 {
                    if self.spec.translation_locked[k] {
                        s.x[k] = s0.x[k];
                        s.v[k] = 0.0;
                    }
                }
                if self.spec.rotation == Rotation::Locked {
                    s.q = s0.q;
                    s.w = vec3::ZERO;
                }
                self.sync(&mut s);
                self.state = s;
                Ok(())
            }
            Integrator::Newmark => self.newmark(dt, fluid),
        }
    }

    fn newmark(&mut self, dt: f64, fluid: (Vec3, Vec3)) -> Result<(), String> {
        if self.spec.rotation == Rotation::Free {
            return Err(
                "six_dof.integrator: Newmark does not support free three-dimensional rotation (use rk4)".into(),
            );
        }
        let (beta, gamma) = (0.25, 0.5);
        let s0 = self.state;
        let (a0, _, th0) = self.accel(&s0, fluid);
        let hinge = matches!(self.spec.rotation, Rotation::Hinge { .. });
        let single = matches!(self.spec.rotation, Rotation::AboutAxis { .. } | Rotation::Hinge { .. });
        let (mut a1, mut th1) = (a0, th0);
        for _ in 0..100 {
            let mut s = s0;
            s.t += dt;
            for k in 0..3 {
                if hinge || self.spec.translation_locked[k] {
                    continue;
                }
                s.x[k] = s0.x[k] + dt * s0.v[k] + dt * dt * ((0.5 - beta) * a0[k] + beta * a1[k]);
                s.v[k] = s0.v[k] + dt * ((1.0 - gamma) * a0[k] + gamma * a1[k]);
            }
            if single {
                s.theta = s0.theta + dt * s0.theta_dot + dt * dt * ((0.5 - beta) * th0 + beta * th1);
                s.theta_dot = s0.theta_dot + dt * ((1.0 - gamma) * th0 + gamma * th1);
            }
            self.sync(&mut s);
            let (a_new, _, th_new) = self.accel(&s, fluid);
            let scale = a_new.iter().fold(th_new.abs(), |m, v| m.max(v.abs())).max(1e-300);
            let diff = (0..3)
                .map(|k| (a_new[k] - a1[k]).abs())
                .fold((th_new - th1).abs(), f64::max);
            a1 = a_new;
            th1 = th_new;
            if diff <= 1e-14 * scale {
                let mut f = s0;
                f.t += dt;
                for k in 0..3 {
                    if hinge || self.spec.translation_locked[k] {
                        continue;
                    }
                    f.x[k] = s0.x[k] + dt * s0.v[k] + dt * dt * ((0.5 - beta) * a0[k] + beta * a1[k]);
                    f.v[k] = s0.v[k] + dt * ((1.0 - gamma) * a0[k] + gamma * a1[k]);
                }
                if single {
                    f.theta = s0.theta + dt * s0.theta_dot + dt * dt * ((0.5 - beta) * th0 + beta * th1);
                    f.theta_dot = s0.theta_dot + dt * ((1.0 - gamma) * th0 + gamma * th1);
                }
                self.sync(&mut f);
                self.state = f;
                return Ok(());
            }
        }
        Err("six_dof.integrator: the Newmark force iteration did not converge in 100 iterations".into())
    }
}

/// Where the viscous load of a wall takes the velocity gradient along the wall from (F-1246, ADR 1305; F-1271, ADR 1313).
/// It enters loads and reports only; the flow equations are the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallStress {
    /// The gradient of the wall cell, the default.
    #[default]
    OwnerCell,
    /// The wall's own velocity: [`wall_tilt`] of the wall faces' velocities, or in `cosim::FlowWall` the velocity of the wall
    /// points over the last step ([`patch_face_forces_wall_velocity`]). For a curved wall that moves along itself.
    WallVelocity,
}

/// The part along the wall of `(grad u)^T n` on every face of `patch`, from the velocities of the wall faces alone (F-1271, ADR
/// 1313 D1). `ub` is the velocity of every boundary face (index `f - n_internal`). For a tangent `e` of the face it is `n . (e .
/// grad) u`. The vector `q` of a face `f` lies in its plane and is the least-squares solution of
///
/// ```text
/// q . (x_k - x_f) = n_f . (u_k - u_f)
/// ```
///
/// over the faces `k` of the patch that share a point with `f`, with the weights `1/|x_k - x_f|^2`. For a rigid motion `v0 + w x r`
/// the solution is `n x w` exactly, whatever the shape of the wall; for a wall at rest or in translation, and for a plane wall
/// that moves along itself, it is zero exactly. In a direction without neighbours (a mesh one cell deep) `q` has no
/// component.
pub fn wall_tilt(geom: &FvGeometry, patch: &str, ub: &[Vec3]) -> Result<Vec<Vec3>, String> {
    let mesh = &geom.mesh;
    if ub.len() != mesh.n_boundary_faces() {
        return Err(format!(
            "wall_tilt: {} velocities for {} boundary faces",
            ub.len(),
            mesh.n_boundary_faces()
        ));
    }
    let faces = mesh.patch(patch).ok_or_else(|| format!("no patch '{patch}'"))?.faces();
    let mut at_point: HashMap<usize, Vec<usize>> = HashMap::new();
    for f in faces.clone() {
        for &p in mesh.face_points(f) {
            at_point.entry(p).or_default().push(f);
        }
    }
    let centres = mesh.face_centres();
    let mut near = Vec::new();
    Ok(faces
        .map(|f| {
            near.clear();
            for p in mesh.face_points(f) {
                near.extend(at_point[p].iter().copied().filter(|k| *k != f));
            }
            near.sort_unstable();
            near.dedup();
            let n = vec3::unit(mesh.face_area_vectors()[f]);
            // two tangents
            let least = (0..3).min_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs())).unwrap_or(0);
            let mut e = vec3::ZERO;
            e[least] = 1.0;
            let t1 = vec3::unit(vec3::cross(n, e));
            let t2 = vec3::cross(n, t1);
            let (mut a, mut b, mut c, mut r1, mut r2) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for &k in &near {
                let d = vec3::sub(centres[k], centres[f]);
                let w = 1.0 / vec3::dot(d, d).max(1e-300);
                let (x, y) = (vec3::dot(d, t1), vec3::dot(d, t2));
                let g = vec3::dot(n, vec3::sub(ub[k - geom.n_internal], ub[f - geom.n_internal]));
                a += w * x * x;
                b += w * x * y;
                c += w * y * y;
                r1 += w * x * g;
                r2 += w * y * g;
            }
            let (trace, det) = (a + c, a * c - b * b);
            let (q1, q2) = if trace <= 0.0 {
                (0.0, 0.0)
            } else if det > 1e-10 * trace * trace {
                ((c * r1 - b * r2) / det, (a * r2 - b * r1) / det)
            } else {
                // all neighbours on one line: the least-norm solution
                (r1 / trace, r2 / trace)
            };
            vec3::add(vec3::scale(t1, q1), vec3::scale(t2, q2))
        })
        .collect())
}

/// What [`patch_force_moment_with`] evaluates a wall load with.
#[derive(Debug, Clone, Copy)]
pub struct WallLoad<'a> {
    /// Density.
    pub rho: f64,
    /// Kinematic viscosity.
    pub nu: f64,
    /// The viscosity of every face of the mesh in place of `nu` ([`patch_force_moment_face_viscosity`]).
    pub nu_face: Option<&'a [f64]>,
    /// The prescribed pressure gradients of the wall ([`patch_force_moment_wall_gradient`]).
    pub wall_dpdn: Option<&'a [f64]>,
    /// Where the gradient along the wall comes from.
    pub wall_stress: WallStress,
}

/// [`patch_force_moment`] with any combination of the choices in `load`. With [`WallStress::OwnerCell`] it is that function, or
/// [`patch_force_moment_face_viscosity`] or [`patch_force_moment_wall_gradient`], bit for bit.
pub fn patch_force_moment_with(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    load: &WallLoad,
    patches: &[String],
    x_ref: Vec3,
) -> Result<(Vec3, Vec3), String> {
    patch_force_moment_offset(geom, u, p, load, patches, x_ref, false)
}

/// [`patch_force_moment_with`], and with `cell_offset` the normal derivative of the velocity without the change along the wall that
/// the one-sided difference holds on a skewed wall cell ([`wall_offset`](crate::wall_offset); F-1447, ADR 1583).
pub fn patch_force_moment_offset(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    load: &WallLoad,
    patches: &[String],
    x_ref: Vec3,
    cell_offset: bool,
) -> Result<(Vec3, Vec3), String> {
    let (n_faces, n_boundary) = (geom.mesh.n_faces(), geom.mesh.n_boundary_faces());
    for (len, want, what) in [
        (load.nu_face.map(<[f64]>::len), n_faces, "face viscosities for"),
        (
            load.wall_dpdn.map(<[f64]>::len),
            n_boundary,
            "wall gradients for boundary",
        ),
    ] {
        if let Some(len) = len.filter(|l| *l != want) {
            return Err(format!("patch_force_moment_with: {len} {what} faces, {want} needed"));
        }
    }
    let nu = |f: usize| load.nu_face.map_or(load.nu, |v| v[f]);
    let (mut force, mut moment) = (vec3::ZERO, vec3::ZERO);
    face_loads_offset(
        geom,
        load.wall_stress,
        u,
        p,
        load.rho,
        &nu,
        patches,
        load.wall_dpdn,
        None,
        cell_offset,
        &mut |_, fc, df| {
            force = vec3::add(force, df);
            moment = vec3::add(moment, vec3::cross(vec3::sub(fc, x_ref), df));
        },
    )?;
    Ok((force, moment))
}

/// Force and moment of the flow on the body for the wall patches `patches` (ADR 0033 D6):
/// `F = rho sum_f [p_f S_f - nu ((grad u)_f + (grad u)_f^T) . S_f]`, `M = sum_f (fc_f - x_ref) x dF_f`, where `S_f` are
/// the outward (from the fluid) area vectors, `p` is the kinematic pressure and `u` the velocity of the fluid. The
/// boundary velocity gradient replaces the normal derivative of the cell gradient by the one-sided difference
/// `(u_b - u_c)/dn`; the face pressure is the cell value extrapolated with the cell gradient.
pub fn patch_force_moment(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: f64,
    patches: &[String],
    x_ref: Vec3,
) -> Result<(Vec3, Vec3), String> {
    force_moment(geom, u, p, rho, &|_| nu, patches, x_ref, None)
}

/// [`patch_force_moment`] with the viscosity `nu_face` of every face of the mesh in the viscous part (F-1046, ADR 1273 D7: the
/// face viscosity of the momentum equation under a turbulence model). Fails for a vector of another length.
pub fn patch_force_moment_face_viscosity(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu_face: &[f64],
    patches: &[String],
    x_ref: Vec3,
) -> Result<(Vec3, Vec3), String> {
    if nu_face.len() != geom.mesh.n_faces() {
        return Err(format!(
            "patch_force_moment_face_viscosity: {} face viscosities for {} faces",
            nu_face.len(),
            geom.mesh.n_faces()
        ));
    }
    force_moment(geom, u, p, rho, &|f| nu_face[f], patches, x_ref, None)
}

/// [`patch_force_moment`] with the wall pressure of the fixed-flux faces taken from their prescribed pressure gradient
/// (F-351, ADR 0252; opt-in, nothing in the library calls it). `wall_dpdn` is the vector of `ale::set_follow_conditions` for
/// the flow step that produced `p`: the outward-normal gradient `g = -n . (u_b,new - u_b,old)/dt` per boundary face (index
/// `f - n_internal`), `NaN` where none is prescribed. On a face with a finite entry
///
/// ```text
/// p_f = p_c + (grad p)_c . d + (g - (grad p)_c . n)(d . n),     d = x_f - x_c,
/// ```
///
/// the Taylor expansion to the wall with the normal part of the cell gradient replaced by the prescribed one; it is
/// `p_c + dn g`, the wall value the step's pressure equation used, where the cell centre lies on the face normal (error
/// `p_nn dn^2/2`). The default extrapolation is first order there, because the cell gradient sees the stored wall value of
/// the pressure field and not the prescribed gradient: on a column of `N` cells accelerated by a piston its force is low by
/// `1/(4N)`. The other faces and the viscous part are those of [`patch_force_moment`]. Fails for a vector that does not have
/// one entry per boundary face.
#[allow(clippy::too_many_arguments)]
pub fn patch_force_moment_wall_gradient(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: f64,
    patches: &[String],
    x_ref: Vec3,
    wall_dpdn: &[f64],
) -> Result<(Vec3, Vec3), String> {
    if wall_dpdn.len() != geom.mesh.n_boundary_faces() {
        return Err(format!(
            "patch_force_moment_wall_gradient: {} wall gradients for {} boundary faces",
            wall_dpdn.len(),
            geom.mesh.n_boundary_faces()
        ));
    }
    force_moment(geom, u, p, rho, &|_| nu, patches, x_ref, Some(wall_dpdn))
}

/// The load of the flow on every wall face of `patches`, in the order of the patches and of their faces (F-139, ADR 0256;
/// opt-in, nothing in the library calls it but `cosim`): the terms that [`patch_force_moment`] sums, `rho [p_f S_f - nu
/// ((grad u)_f + (grad u)_f^T) . S_f]`, zero on an empty face. With `wall_dpdn` the wall pressure is that of
/// [`patch_force_moment_wall_gradient`]. Fails for a vector that does not have one entry per boundary face.
pub fn patch_face_forces(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: f64,
    patches: &[String],
    wall_dpdn: Option<&[f64]>,
) -> Result<Vec<Vec3>, String> {
    if let Some(w) = wall_dpdn {
        if w.len() != geom.mesh.n_boundary_faces() {
            return Err(format!(
                "patch_face_forces: {} wall gradients for {} boundary faces",
                w.len(),
                geom.mesh.n_boundary_faces()
            ));
        }
    }
    let mut n = 0;
    for name in patches {
        n += geom.mesh.patch(name).ok_or_else(|| format!("no patch '{name}'"))?.size;
    }
    let mut out = vec![vec3::ZERO; n];
    let cell = WallStress::OwnerCell;
    face_loads(
        geom,
        cell,
        u,
        p,
        rho,
        &|_| nu,
        patches,
        wall_dpdn,
        None,
        &mut |k, _, df| out[k] = df,
    )?;
    Ok(out)
}

/// [`patch_face_forces`] with the tangential part of the transposed velocity gradient taken from the wall's own velocity
/// (F-1246, ADR 1305; opt-in, `cosim::WallStress::WallVelocity`). `point_velocity` is the velocity of every point of the
/// mesh; only the points of `patches` are read. The gradient on a wall face is `G + (du/dn) n`, `G` the
/// [`surface_gradient`] of the wall velocity instead of the tangential part of the owner cell's gradient; the pressure and
/// the normal derivative are those of [`patch_face_forces`].
///
/// Why: along a wall that moves along itself `n . d_t u` is minus the speed over the radius of curvature. It belongs at the
/// wall; the owner cell gives it half a cell inside the fluid, an error of first order in the wall cell. On a face of a wall
/// that is at rest or translates the wall gives exactly zero. Fails for a vector of another length.
#[allow(clippy::too_many_arguments)]
pub fn patch_face_forces_wall_velocity(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: f64,
    patches: &[String],
    wall_dpdn: Option<&[f64]>,
    point_velocity: &[Vec3],
) -> Result<Vec<Vec3>, String> {
    let mesh = &geom.mesh;
    if point_velocity.len() != mesh.n_points() {
        return Err(format!(
            "patch_face_forces_wall_velocity: {} point velocities for {} points",
            point_velocity.len(),
            mesh.n_points()
        ));
    }
    if wall_dpdn.is_some_and(|w| w.len() != mesh.n_boundary_faces()) {
        return Err("patch_face_forces_wall_velocity: one wall gradient per boundary face is needed".into());
    }
    let mut out = Vec::new();
    for name in patches {
        let n = mesh.patch(name).ok_or_else(|| format!("no patch '{name}'"))?.size;
        out.resize(out.len() + n, vec3::ZERO);
    }
    face_loads(
        geom,
        WallStress::WallVelocity,
        u,
        p,
        rho,
        &|_| nu,
        patches,
        wall_dpdn,
        Some(point_velocity),
        &mut |k, _, df| out[k] = df,
    )?;
    Ok(out)
}

/// The load of the flow on every wall face of `patches` as [`patch_face_forces`], or with `point_velocity` as
/// [`patch_face_forces_wall_velocity`], with the normal derivative of the velocity corrected for the offset of the wall cell's
/// centre ([`wall_offset`](crate::wall_offset); F-1447, ADR 1583). The vectors have the lengths those functions ask for.
#[allow(clippy::too_many_arguments)]
pub fn patch_face_forces_offset(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: f64,
    patches: &[String],
    wall_dpdn: Option<&[f64]>,
    point_velocity: Option<&[Vec3]>,
) -> Result<Vec<Vec3>, String> {
    let mesh = &geom.mesh;
    if point_velocity.is_some_and(|v| v.len() != mesh.n_points()) {
        return Err("patch_face_forces_offset: one velocity per point is needed".into());
    }
    if wall_dpdn.is_some_and(|w| w.len() != mesh.n_boundary_faces()) {
        return Err("patch_face_forces_offset: one wall gradient per boundary face is needed".into());
    }
    let mut out = Vec::new();
    for name in patches {
        let n = mesh.patch(name).ok_or_else(|| format!("no patch '{name}'"))?.size;
        out.resize(out.len() + n, vec3::ZERO);
    }
    let stress = match point_velocity {
        Some(_) => WallStress::WallVelocity,
        None => WallStress::OwnerCell,
    };
    let visit = &mut |k: usize, _: Vec3, df: Vec3| out[k] = df;
    face_loads_offset(
        geom,
        stress,
        u,
        p,
        rho,
        &|_| nu,
        patches,
        wall_dpdn,
        point_velocity,
        true,
        visit,
    )?;
    Ok(out)
}

/// Tangential gradient `G[i][j] = d v_i / d x_j` on face `f` of a velocity given at the points of the mesh, by Gauss's
/// theorem in the plane of the face: `G = 1/|S| sum_edges v_mid (e x n)`, `e` the edge in the order of the face's points
/// and `n` the unit normal. `G n = 0`; exact for a velocity linear in the position on a plane face, so for every rigid motion.
pub fn surface_gradient(mesh: &Mesh, f: usize, point_velocity: &[Vec3]) -> [[f64; 3]; 3] {
    let s = mesh.face_area_vectors()[f];
    let area = vec3::norm(s).max(1e-300);
    let n = vec3::scale(s, 1.0 / area);
    let ids = mesh.face_points(f);
    let mut g = [[0.0; 3]; 3];
    // relative to the first point, so that a translation gives exactly zero
    let v0 = point_velocity[ids[0]];
    for (k, &a) in ids.iter().enumerate() {
        let b = ids[(k + 1) % ids.len()];
        let out = vec3::cross(vec3::sub(mesh.points()[b], mesh.points()[a]), n);
        let (va, vb) = (point_velocity[a], point_velocity[b]);
        for i in 0..3 {
            let mid = 0.5 * ((va[i] - v0[i]) + (vb[i] - v0[i]));
            for j in 0..3 {
                g[i][j] += mid * out[j] / area;
            }
        }
    }
    g
}

#[allow(clippy::too_many_arguments)]
fn force_moment(
    geom: &FvGeometry,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: &dyn Fn(usize) -> f64,
    patches: &[String],
    x_ref: Vec3,
    wall_dpdn: Option<&[f64]>,
) -> Result<(Vec3, Vec3), String> {
    let (mut force, mut moment) = (vec3::ZERO, vec3::ZERO);
    let cell = WallStress::OwnerCell;
    face_loads(geom, cell, u, p, rho, nu, patches, wall_dpdn, None, &mut |_, fc, df| {
        force = vec3::add(force, df);
        moment = vec3::add(moment, vec3::cross(vec3::sub(fc, x_ref), df));
    })?;
    Ok((force, moment))
}

/// The loop of [`force_moment`] over the wall faces: `visit(k, face centre, load)` for every face that is not empty, `k` the
/// position of the face in the list of all faces of `patches`. With `point_velocity` the tangential part of the velocity
/// gradient is that of the wall ([`patch_face_forces_wall_velocity`]), and without it and with `wall_stress` [`WallStress::WallVelocity`]
/// that of [`wall_tilt`].
#[allow(clippy::too_many_arguments)]
fn face_loads(
    geom: &FvGeometry,
    wall_stress: WallStress,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: &dyn Fn(usize) -> f64,
    patches: &[String],
    wall_dpdn: Option<&[f64]>,
    point_velocity: Option<&[Vec3]>,
    visit: &mut dyn FnMut(usize, Vec3, Vec3),
) -> Result<(), String> {
    face_loads_offset(
        geom,
        wall_stress,
        u,
        p,
        rho,
        nu,
        patches,
        wall_dpdn,
        point_velocity,
        false,
        visit,
    )
}

/// [`face_loads`], and with `cell_offset` the slope of [`patch_force_moment_offset`].
#[allow(clippy::too_many_arguments)]
fn face_loads_offset(
    geom: &FvGeometry,
    wall_stress: WallStress,
    u: &VectorField,
    p: &ScalarField,
    rho: f64,
    nu: &dyn Fn(usize) -> f64,
    patches: &[String],
    wall_dpdn: Option<&[f64]>,
    point_velocity: Option<&[Vec3]>,
    cell_offset: bool,
    visit: &mut dyn FnMut(usize, Vec3, Vec3),
) -> Result<(), String> {
    let mesh = &geom.mesh;
    let n_int = geom.n_internal;
    let ub = u.boundary_values(geom);
    let pb = p.boundary_values(geom);
    let grad_u: Vec<Vec<Vec3>> = (0..3)
        .map(|k| {
            let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
            let bv: Vec<f64> = ub.iter().map(|v| v[k]).collect();
            least_squares(geom, &cells, &bv)
        })
        .collect();
    let grad_p = least_squares(geom, &p.values, &pb);
    let mut k = 0;
    for name in patches {
        let patch = mesh.patch(name).ok_or_else(|| format!("no patch '{name}'"))?;
        let tilt = match (wall_stress, point_velocity) {
            (WallStress::WallVelocity, None) => Some(wall_tilt(geom, name, &ub)?),
            _ => None,
        };
        let along = cell_offset.then(|| crate::wall_offset::slopes(geom, u, patch.faces()));
        for f in patch.faces() {
            k += 1;
            if geom.empty[f] {
                continue;
            }
            let c = mesh.owner()[f];
            let s = mesh.face_area_vectors()[f];
            let area = vec3::norm(s);
            let n = vec3::scale(s, 1.0 / area.max(1e-300));
            let fc = mesh.face_centres()[f];
            let dn = geom.dn[f - n_int];
            let d = vec3::sub(fc, mesh.cell_centres()[c]);
            let mut pf = p.values[c] + vec3::dot(grad_p[c], d);
            if let Some(g) = wall_dpdn.map(|w| w[f - n_int]).filter(|g| g.is_finite()) {
                pf += (g - vec3::dot(grad_p[c], n)) * vec3::dot(d, n);
            }
            let slope_of = |i: usize| {
                let slope = (ub[f - n_int][i] - u.values[c][i]) / dn;
                along.as_ref().map_or(slope, |a| slope - a[f - patch.start][i])
            };
            // G[i][j] = d u_i / d x_j at the face
            let mut g = [[0.0; 3]; 3];
            for i in 0..3 {
                let gc = grad_u[i][c];
                let corr = slope_of(i) - vec3::dot(gc, n);
                for j in 0..3 {
                    g[i][j] = gc[j] + corr * n[j];
                }
            }
            if let Some(v) = point_velocity {
                g = surface_gradient(mesh, f, v);
                for i in 0..3 {
                    let slope = slope_of(i);
                    for j in 0..3 {
                        g[i][j] += slope * n[j];
                    }
                }
            }
            if let Some(tilt) = &tilt {
                let q = tilt[f - patch.start];
                for i in 0..3 {
                    let slope = slope_of(i);
                    for j in 0..3 {
                        g[i][j] = n[i] * q[j] + slope * n[j];
                    }
                }
            }
            let mut df = vec3::scale(s, pf);
            for i in 0..3 {
                let tij: f64 = (0..3).map(|j| (g[i][j] + g[j][i]) * s[j]).sum();
                df[i] -= nu(f) * tij;
            }
            let df = vec3::scale(df, rho);
            visit(k - 1, fc, df);
        }
    }
    Ok(())
}
