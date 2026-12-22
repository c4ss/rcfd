//! Solved rigid DOFs of a motion with named linear connectors (F-1062, ADR 0948; the model of ADR 0941 D1, D2 and D4).
//!
//! A *motion* holds a set of DOFs, at most one rotation about an axis through an origin and at most one translation along
//! an axis, each with its own inertia (the moment of inertia about the axis, or the mass), and optionally the name of the
//! region it moves (none: a lumped inertia). Named *connectors* act between one DOF and ground or between two DOFs of
//! two motions: a linear spring (translations), a torsional spring (rotations), a damper or a constant load. With
//! `d = q_a - q_b` (`q_b = 0` for ground) a connector's load is `L = -k (d - rest)`, `-c d'` or the constant, acting as
//! `+L` on `a` and `-L` on `b`. The equations `m_i q_i'' = sum_c L_c e_ci + E_i`, with an external load `E_i` per DOF held
//! over the step (explicit coupling, as [`crate::sixdof::Body::advance`]), are integrated by F-229's integrators: RK4,
//! and Newmark's average acceleration solved directly, since every connector is linear. Each connector carries its load
//! and the work it has done, integrated by the integrator's own rule (ADR 0948 D3). Nothing in the solver calls this
//! module yet; it sits beside `Body` of [`crate::sixdof`], which it does not change.
//!
//! F-1063 (ADR 0950) adds, through [`DofSystem::with_connectors`] only, the table, limit and brake connectors and massless
//! DOFs solved by static condensation. A system built without them takes the code path of F-1062 unchanged.
//!
//! F-1064 (ADR 0953) adds controller connectors as a further extra connector: a PI law on a measured position or speed
//! with output limits and clamping anti-windup, or an expression of the measured quantities and `t`.

use crate::sixdof::Integrator;
use rcfd_core::expr::{Compiled, Context, Expr};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::Dimension;

/// The kind of a DOF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DofKind {
    /// The angle about `axis` (any finite non-zero length) through `origin`, right-handed.
    Rotation {
        /// Axis.
        axis: Vec3,
        /// Point on the axis.
        origin: Vec3,
    },
    /// The displacement along `axis` (any finite non-zero length).
    Translation {
        /// Axis.
        axis: Vec3,
    },
}

/// One DOF of a motion.
#[derive(Debug, Clone, PartialEq)]
pub struct DofSpec {
    /// Name, unique in its motion.
    pub name: String,
    /// Rotation or translation.
    pub kind: DofKind,
    /// Moment of inertia about the axis (rotation) or mass (translation); non-negative.
    pub inertia: f64,
    /// Angle or displacement at `t = 0`.
    pub initial_position: f64,
    /// Rate at `t = 0`.
    pub initial_rate: f64,
}

impl DofSpec {
    /// A rotation about `axis` through `origin`, at rest at angle zero.
    pub fn rotation(name: &str, axis: Vec3, origin: Vec3, inertia: f64) -> DofSpec {
        DofSpec {
            name: name.into(),
            kind: DofKind::Rotation { axis, origin },
            inertia,
            initial_position: 0.0,
            initial_rate: 0.0,
        }
    }

    /// A translation along `axis`, at rest at zero.
    pub fn translation(name: &str, axis: Vec3, mass: f64) -> DofSpec {
        DofSpec {
            name: name.into(),
            kind: DofKind::Translation { axis },
            inertia: mass,
            initial_position: 0.0,
            initial_rate: 0.0,
        }
    }

    /// The same DOF with the given initial position and rate.
    pub fn starting(mut self, position: f64, rate: f64) -> DofSpec {
        self.initial_position = position;
        self.initial_rate = rate;
        self
    }
}

/// A motion: a named set of DOFs, moving a region or none.
#[derive(Debug, Clone, PartialEq)]
pub struct MotionSpec {
    /// Name, unique in the system.
    pub name: String,
    /// The region it moves; `None` is a lumped inertia.
    pub region: Option<String>,
    /// At most one rotation and one translation.
    pub dofs: Vec<DofSpec>,
}

/// A DOF named by its motion and its own name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DofRef {
    /// Motion name.
    pub motion: String,
    /// DOF name.
    pub dof: String,
}

impl DofRef {
    /// `motion.dof`.
    pub fn new(motion: &str, dof: &str) -> DofRef {
        DofRef {
            motion: motion.into(),
            dof: dof.into(),
        }
    }
}

/// The law of a connector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConnectorKind {
    /// `L = -stiffness (d - rest)`, between translations.
    LinearSpring {
        /// Stiffness (non-negative).
        stiffness: f64,
        /// Rest value of `d`.
        rest: f64,
    },
    /// `L = -stiffness (d - rest)`, between rotations.
    TorsionalSpring {
        /// Stiffness (non-negative).
        stiffness: f64,
        /// Rest value of `d`.
        rest: f64,
    },
    /// `L = -damping d'`.
    Damper {
        /// Damping (non-negative).
        damping: f64,
    },
    /// `L = value`.
    ConstantLoad {
        /// The force or torque.
        value: f64,
    },
}

/// A named connector between `a` and `b` (`None`: ground).
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectorSpec {
    /// Name, unique in the system.
    pub name: String,
    /// The law.
    pub kind: ConnectorKind,
    /// First DOF.
    pub a: DofRef,
    /// Second DOF, or ground.
    pub b: Option<DofRef>,
}

#[derive(Debug, Clone)]
struct Dof {
    motion: usize,
    name: String,
    rotation: bool,
    axis: Vec3,
    origin: Vec3,
    inertia: f64,
}

#[derive(Debug, Clone)]
struct Connector {
    name: String,
    kind: ConnectorKind,
    a: usize,
    b: Option<usize>,
}

/// Motions and connectors with their state.
#[derive(Debug, Clone)]
pub struct DofSystem {
    motions: Vec<MotionSpec>,
    dofs: Vec<Dof>,
    connectors: Vec<Connector>,
    t: f64,
    q: Vec<f64>,
    v: Vec<f64>,
    acc: Vec<f64>,
    work: Vec<f64>,
    x: Option<Box<Extended>>,
}

fn finite3(v: Vec3) -> bool {
    v.iter().all(|x| x.is_finite())
}

impl DofSystem {
    /// Build the system; every set-up error is refused with a message that names the motion, DOF or connector.
    pub fn new(motions: Vec<MotionSpec>, connectors: Vec<ConnectorSpec>) -> Result<DofSystem, String> {
        Self::build(motions, connectors, false)
    }

    fn build(
        motions: Vec<MotionSpec>,
        connectors: Vec<ConnectorSpec>,
        allow_massless: bool,
    ) -> Result<DofSystem, String> {
        let mut dofs = Vec::new();
        let (mut q, mut v) = (Vec::new(), Vec::new());
        for (mi, m) in motions.iter().enumerate() {
            if m.name.is_empty() {
                return Err("motion: the name is empty".into());
            }
            if motions[..mi].iter().any(|o| o.name == m.name) {
                return Err(format!("motion '{}': the name is used twice", m.name));
            }
            if m.dofs.is_empty() {
                return Err(format!("motion '{}': no DOF", m.name));
            }
            let (mut rotations, mut translations) = (0, 0);
            for (di, d) in m.dofs.iter().enumerate() {
                let at = format!("motion '{}', DOF '{}'", m.name, d.name);
                if d.name.is_empty() {
                    return Err(format!("motion '{}': a DOF name is empty", m.name));
                }
                if m.dofs[..di].iter().any(|o| o.name == d.name) {
                    return Err(format!("{at}: the name is used twice"));
                }
                let (rotation, axis, origin) = match d.kind {
                    DofKind::Rotation { axis, origin } => {
                        rotations += 1;
                        (true, axis, origin)
                    }
                    DofKind::Translation { axis } => {
                        translations += 1;
                        (false, axis, vec3::ZERO)
                    }
                };
                if rotations > 1 || translations > 1 {
                    return Err(format!("{at}: a motion holds at most one rotation and one translation"));
                }
                if !finite3(axis) || vec3::norm(axis) <= 0.0 || !finite3(origin) {
                    return Err(format!(
                        "{at}: the axis must be finite and non-zero and the origin finite"
                    ));
                }
                if !d.inertia.is_finite() || d.inertia < 0.0 {
                    return Err(format!("{at}: the inertia must be finite and non-negative"));
                }
                if !d.initial_position.is_finite() || !d.initial_rate.is_finite() {
                    return Err(format!("{at}: the initial state must be finite"));
                }
                dofs.push(Dof {
                    motion: mi,
                    name: d.name.clone(),
                    rotation,
                    axis: vec3::unit(axis),
                    origin,
                    inertia: d.inertia,
                });
                q.push(d.initial_position);
                v.push(d.initial_rate);
            }
        }
        let find = |c: &str, r: &DofRef| -> Result<usize, String> {
            let mi = motions
                .iter()
                .position(|m| m.name == r.motion)
                .ok_or_else(|| format!("connector '{c}': no motion '{}'", r.motion))?;
            dofs.iter()
                .position(|d| d.motion == mi && d.name == r.dof)
                .ok_or_else(|| format!("connector '{c}': motion '{}' has no DOF '{}'", r.motion, r.dof))
        };
        let mut cons: Vec<Connector> = Vec::new();
        for c in &connectors {
            if c.name.is_empty() {
                return Err("connector: the name is empty".into());
            }
            if cons.iter().any(|o| o.name == c.name) {
                return Err(format!("connector '{}': the name is used twice", c.name));
            }
            let a = find(&c.name, &c.a)?;
            let b = match &c.b {
                Some(r) => Some(find(&c.name, r)?),
                None => None,
            };
            if b == Some(a) {
                return Err(format!("connector '{}': both ends are the same DOF", c.name));
            }
            if let Some(b) = b {
                if dofs[a].rotation != dofs[b].rotation {
                    return Err(format!(
                        "connector '{}': one end is a rotation and the other a translation",
                        c.name
                    ));
                }
            }
            let ok = match c.kind {
                ConnectorKind::LinearSpring { stiffness, rest } => {
                    if dofs[a].rotation {
                        return Err(format!(
                            "connector '{}': a linear spring needs translations (use a torsional spring)",
                            c.name
                        ));
                    }
                    stiffness.is_finite() && stiffness >= 0.0 && rest.is_finite()
                }
                ConnectorKind::TorsionalSpring { stiffness, rest } => {
                    if !dofs[a].rotation {
                        return Err(format!(
                            "connector '{}': a torsional spring needs rotations (use a linear spring)",
                            c.name
                        ));
                    }
                    stiffness.is_finite() && stiffness >= 0.0 && rest.is_finite()
                }
                ConnectorKind::Damper { damping } => damping.is_finite() && damping >= 0.0,
                ConnectorKind::ConstantLoad { value } => value.is_finite(),
            };
            if !ok {
                return Err(format!(
                    "connector '{}': stiffness and damping must be finite and non-negative, the other values finite",
                    c.name
                ));
            }
            cons.push(Connector {
                name: c.name.clone(),
                kind: c.kind,
                a,
                b,
            });
        }
        for (i, d) in dofs.iter().enumerate() {
            if d.inertia == 0.0 {
                let at = format!("motion '{}', DOF '{}'", motions[d.motion].name, d.name);
                if cons.iter().any(|c| c.a == i || c.b == Some(i)) {
                    if allow_massless {
                        continue;
                    }
                    return Err(format!(
                        "{at}: zero inertia: a massless DOF is not supported (give an inertia)"
                    ));
                }
                return Err(format!("{at}: zero inertia and no connector: the DOF floats"));
            }
        }
        let n = dofs.len();
        let mut s = DofSystem {
            motions,
            dofs,
            connectors: cons,
            t: 0.0,
            q,
            v,
            acc: vec![0.0; n],
            work: vec![0.0; connectors.len()],
            x: None,
        };
        let zero = vec![0.0; n];
        s.acc = s.accel(&s.q, &s.v, &zero);
        Ok(s)
    }

    /// Number of DOFs.
    pub fn n_dofs(&self) -> usize {
        self.dofs.len()
    }

    /// Index of `motion.dof` in the order of the motions and their DOFs (the order of the loads of [`Self::advance`]).
    pub fn dof_index(&self, motion: &str, dof: &str) -> Option<usize> {
        let mi = self.motions.iter().position(|m| m.name == motion)?;
        self.dofs.iter().position(|d| d.motion == mi && d.name == dof)
    }

    /// Index of a connector by name.
    pub fn connector_index(&self, name: &str) -> Option<usize> {
        self.connectors.iter().position(|c| c.name == name)
    }

    /// The region a motion moves (`None` for a lumped inertia or an unknown motion).
    pub fn motion_region(&self, motion: &str) -> Option<&str> {
        self.motions.iter().find(|m| m.name == motion)?.region.as_deref()
    }

    /// Time.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// Angle or displacement of DOF `i`.
    pub fn position(&self, i: usize) -> f64 {
        self.q[i]
    }

    /// Rate of DOF `i`.
    pub fn rate(&self, i: usize) -> f64 {
        self.v[i]
    }

    /// Acceleration of DOF `i` at the current state (with the last step's external loads).
    pub fn acceleration(&self, i: usize) -> f64 {
        self.acc[i]
    }

    /// The unit axis and the origin of DOF `i`; `None` for a translation.
    pub fn rotation_axis(&self, i: usize) -> Option<(Vec3, Vec3)> {
        let d = &self.dofs[i];
        d.rotation.then_some((d.axis, d.origin))
    }

    /// Moment of inertia or mass of DOF `i`.
    pub fn inertia(&self, i: usize) -> f64 {
        self.dofs[i].inertia
    }

    /// The unit axis of DOF `i`; `None` for a rotation.
    pub fn translation_axis(&self, i: usize) -> Option<Vec3> {
        let d = &self.dofs[i];
        (!d.rotation).then_some(d.axis)
    }

    /// `sum m_i q_i'^2 / 2`.
    pub fn kinetic_energy(&self) -> f64 {
        self.dofs
            .iter()
            .zip(&self.v)
            .map(|(d, v)| 0.5 * d.inertia * v * v)
            .sum()
    }

    /// Load of connector `c` at the current state.
    pub fn connector_load(&self, c: usize) -> f64 {
        self.load(c, &self.q, &self.v)
    }

    /// Work done by connector `c` on its DOFs since the start.
    pub fn connector_work(&self, c: usize) -> f64 {
        self.work[c]
    }

    /// `k (d - rest)^2 / 2` of a spring, zero for the other connectors.
    pub fn spring_energy(&self, c: usize) -> f64 {
        match self.connectors[c].kind {
            ConnectorKind::LinearSpring { stiffness, rest } | ConnectorKind::TorsionalSpring { stiffness, rest } => {
                let e = self.rel(c, &self.q) - rest;
                0.5 * stiffness * e * e
            }
            _ => 0.0,
        }
    }

    /// Current position of the point that was at `p0` at the initial pose of `motion`:
    /// `origin + R(axis, theta) (p0 - origin) + s a_t`, positions measured from the initial state.
    pub fn map_point(&self, motion: &str, p0: Vec3) -> Option<Vec3> {
        let mi = self.motions.iter().position(|m| m.name == motion)?;
        let mut p = p0;
        let mut shift = vec3::ZERO;
        for (i, d) in self.dofs.iter().enumerate() {
            if d.motion != mi {
                continue;
            }
            let s = self.q[i]
                - self.motions[mi]
                    .dofs
                    .iter()
                    .find(|x| x.name == d.name)?
                    .initial_position;
            if d.rotation {
                let r = vec3::sub(p, d.origin);
                let (sn, cs) = s.sin_cos();
                let k = d.axis;
                let kr = vec3::dot(k, r);
                let rot = vec3::add(
                    vec3::add(vec3::scale(r, cs), vec3::scale(vec3::cross(k, r), sn)),
                    vec3::scale(k, kr * (1.0 - cs)),
                );
                p = vec3::add(d.origin, rot);
            } else {
                shift = vec3::add(shift, vec3::scale(d.axis, s));
            }
        }
        Some(vec3::add(p, shift))
    }

    /// The generalised loads on the DOFs of `motion` (in their order) of a force `force` and a moment `moment` about the
    /// point `about`: `axis . (moment + (about - origin) x force)` for a rotation, `axis . force` for a translation.
    pub fn generalized_loads(&self, motion: &str, force: Vec3, moment: Vec3, about: Vec3) -> Option<Vec<f64>> {
        let mi = self.motions.iter().position(|m| m.name == motion)?;
        Some(
            self.dofs
                .iter()
                .filter(|d| d.motion == mi)
                .map(|d| {
                    if d.rotation {
                        let mo = vec3::add(moment, vec3::cross(vec3::sub(about, d.origin), force));
                        vec3::dot(d.axis, mo)
                    } else {
                        vec3::dot(d.axis, force)
                    }
                })
                .collect(),
        )
    }

    fn rel(&self, c: usize, x: &[f64]) -> f64 {
        let k = &self.connectors[c];
        match k.b {
            Some(b) => x[k.a] - x[b],
            None => x[k.a],
        }
    }

    fn load(&self, c: usize, q: &[f64], v: &[f64]) -> f64 {
        match self.connectors[c].kind {
            ConnectorKind::LinearSpring { stiffness, rest } | ConnectorKind::TorsionalSpring { stiffness, rest } => {
                -stiffness * (self.rel(c, q) - rest)
            }
            ConnectorKind::Damper { damping } => -damping * self.rel(c, v),
            ConnectorKind::ConstantLoad { value } => value,
        }
    }

    fn forces(&self, q: &[f64], v: &[f64], ext: &[f64]) -> Vec<f64> {
        let mut f = vec![0.0; self.dofs.len()];
        for (c, k) in self.connectors.iter().enumerate() {
            let l = self.load(c, q, v);
            f[k.a] += l;
            if let Some(b) = k.b {
                f[b] -= l;
            }
        }
        for (fi, e) in f.iter_mut().zip(ext) {
            *fi += e;
        }
        f
    }

    fn accel(&self, q: &[f64], v: &[f64], ext: &[f64]) -> Vec<f64> {
        let f = self.forces(q, v, ext);
        // F-1070, ADR 1258: a translation takes the operations of `sixdof::Body` (`f (1/m)`), so the two give the same bits
        f.iter()
            .zip(&self.dofs)
            .map(|(f, d)| {
                if d.rotation {
                    f / d.inertia
                } else {
                    f * (1.0 / d.inertia)
                }
            })
            .collect()
    }

    fn powers(&self, q: &[f64], v: &[f64]) -> Vec<f64> {
        (0..self.connectors.len())
            .map(|c| self.load(c, q, v) * self.rel(c, v))
            .collect()
    }

    /// Advance by `dt` with the external generalised loads `loads` (one per DOF, in the order of [`Self::dof_index`])
    /// held over the step.
    pub fn advance(&mut self, dt: f64, integrator: Integrator, loads: &[f64]) -> Result<(), String> {
        let n = self.dofs.len();
        if loads.len() != n {
            return Err(format!("loads: {} values given for {} DOFs", loads.len(), n));
        }
        if !dt.is_finite() || dt <= 0.0 {
            return Err("dt: must be finite and positive".into());
        }
        if self.x.is_some() {
            return self.advance_x(dt, integrator, loads);
        }
        match integrator {
            Integrator::Rk4 => self.rk4(dt, loads),
            Integrator::Newmark => self.newmark(dt, loads)?,
        }
        self.t += dt;
        self.acc = self.accel(&self.q, &self.v, loads);
        Ok(())
    }

    fn rk4(&mut self, dt: f64, ext: &[f64]) {
        let (q0, v0) = (self.q.clone(), self.v.clone());
        let stage = |q: &[f64], v: &[f64]| (v.to_vec(), self.accel(q, v, ext), self.powers(q, v));
        let off = |x: &[f64], d: &[f64], h: f64| -> Vec<f64> { x.iter().zip(d).map(|(x, d)| x + h * d).collect() };
        let k1 = stage(&q0, &v0);
        let k2 = stage(&off(&q0, &k1.0, 0.5 * dt), &off(&v0, &k1.1, 0.5 * dt));
        let k3 = stage(&off(&q0, &k2.0, 0.5 * dt), &off(&v0, &k2.1, 0.5 * dt));
        let k4 = stage(&off(&q0, &k3.0, dt), &off(&v0, &k3.1, dt));
        let c = dt / 6.0;
        for i in 0..q0.len() {
            self.q[i] += c * (k1.0[i] + 2.0 * k2.0[i] + 2.0 * k3.0[i] + k4.0[i]);
            self.v[i] += c * (k1.1[i] + 2.0 * k2.1[i] + 2.0 * k3.1[i] + k4.1[i]);
        }
        for j in 0..self.work.len() {
            self.work[j] += c * (k1.2[j] + 2.0 * k2.2[j] + 2.0 * k3.2[j] + k4.2[j]);
        }
    }

    fn newmark(&mut self, dt: f64, ext: &[f64]) -> Result<(), String> {
        let n = self.dofs.len();
        let (q0, v0) = (self.q.clone(), self.v.clone());
        let a0 = self.accel(&q0, &v0, ext);
        // K, D and the constant part P of the linear connector loads: F = P - K q - D v.
        let mut kmat = vec![vec![0.0; n]; n];
        let mut dmat = vec![vec![0.0; n]; n];
        let mut p = ext.to_vec();
        for k in &self.connectors {
            let ends: Vec<(usize, f64)> = match k.b {
                Some(b) => vec![(k.a, 1.0), (b, -1.0)],
                None => vec![(k.a, 1.0)],
            };
            let (stiff, damp, cons) = match k.kind {
                ConnectorKind::LinearSpring { stiffness, rest }
                | ConnectorKind::TorsionalSpring { stiffness, rest } => (stiffness, 0.0, stiffness * rest),
                ConnectorKind::Damper { damping } => (0.0, damping, 0.0),
                ConnectorKind::ConstantLoad { value } => (0.0, 0.0, value),
            };
            for &(i, ei) in &ends {
                p[i] += ei * cons;
                for &(j, ej) in &ends {
                    kmat[i][j] += stiff * ei * ej;
                    dmat[i][j] += damp * ei * ej;
                }
            }
        }
        let mut a = vec![vec![0.0; n]; n];
        let mut rhs = p;
        let qp: Vec<f64> = (0..n).map(|i| q0[i] + dt * v0[i] + 0.25 * dt * dt * a0[i]).collect();
        let vp: Vec<f64> = (0..n).map(|i| v0[i] + 0.5 * dt * a0[i]).collect();
        for i in 0..n {
            for j in 0..n {
                a[i][j] = 0.5 * dt * dmat[i][j] + 0.25 * dt * dt * kmat[i][j];
                rhs[i] -= kmat[i][j] * qp[j] + dmat[i][j] * vp[j];
            }
            a[i][i] += self.dofs[i].inertia;
        }
        let a1 = solve(a, rhs).ok_or("region_dof: the Newmark matrix is singular")?;
        let loads0: Vec<f64> = (0..self.connectors.len()).map(|c| self.load(c, &q0, &v0)).collect();
        let d0: Vec<f64> = (0..self.connectors.len()).map(|c| self.rel(c, &q0)).collect();
        for i in 0..n {
            self.q[i] = q0[i] + dt * v0[i] + 0.25 * dt * dt * (a0[i] + a1[i]);
            self.v[i] = v0[i] + 0.5 * dt * (a0[i] + a1[i]);
        }
        for c in 0..self.connectors.len() {
            let l1 = self.load(c, &self.q, &self.v);
            self.work[c] += 0.5 * (loads0[c] + l1) * (self.rel(c, &self.q) - d0[c]);
        }
        Ok(())
    }
}

/// The argument of a table connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Argument {
    /// The relative rate `d'`.
    Speed,
    /// The relative position `d`.
    Position,
    /// The time.
    Time,
}

/// What a table does outside its range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extrapolation {
    /// Refuse the step, naming the connector.
    Refuse,
    /// Hold the end value.
    Hold,
}

/// The quantity a limit bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitOn {
    /// The relative position `d`.
    Position,
    /// The relative rate `d'`.
    Speed,
}

/// What a limit does when its quantity reaches a bound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LimitAction {
    /// Stop: a position bound reverses the relative rate with the restitution; a speed bound holds the rate at the bound.
    Stop {
        /// Restitution in `[0, 1]` (zero for a speed bound).
        restitution: f64,
    },
    /// End the run at the event.
    EndRun,
}

/// When a brake engages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Engage {
    /// When `abs(d')` first reaches this speed.
    AtSpeed(f64),
    /// At this time.
    AtTime(f64),
}

/// The law of an extra connector (F-1063, ADR 0950 D2).
#[derive(Debug, Clone, PartialEq)]
pub enum ExtraKind {
    /// A load by points `[x, y]` against an argument, piecewise linear.
    Table {
        /// The argument.
        against: Argument,
        /// Points, the argument strictly increasing.
        points: Vec<[f64; 2]>,
        /// Outside the range.
        extrapolation: Extrapolation,
    },
    /// An end stop or a speed limit.
    Limit {
        /// Position or speed.
        on: LimitOn,
        /// Lower bound.
        min: Option<f64>,
        /// Upper bound.
        max: Option<f64>,
        /// The action at a bound.
        action: LimitAction,
    },
    /// A friction torque or force with stick and slip.
    Brake {
        /// The friction torque or force (non-negative).
        torque: f64,
        /// When it engages.
        engage: Engage,
    },
    /// A controller (F-1064, ADR 0953).
    Controller(ControlLaw),
}

/// The measured quantity of a PI law.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// The position (angle or displacement) of the measured DOF.
    Position,
    /// The rate of the measured DOF.
    Speed,
}

/// The law of a controller connector (ADR 0953 D2, D3).
#[derive(Debug, Clone, PartialEq)]
pub enum ControlLaw {
    /// `L = kp e + ki z`, `e = setpoint - m`, `z' = e`, clamped to `[min, max]` with the integral frozen while clamped.
    Pi {
        /// The measured DOF.
        measured: DofRef,
        /// Its position or its rate.
        quantity: Measure,
        /// The setpoint.
        setpoint: f64,
        /// Proportional gain.
        kp: f64,
        /// Integral gain.
        ki: f64,
        /// Lower output limit.
        min: Option<f64>,
        /// Upper output limit.
        max: Option<f64>,
    },
    /// `L` = the value of an expression of `t` and `<motion>.<dof>.position`, `<motion>.<dof>.speed` (SI numbers).
    Expression {
        /// The source text.
        source: String,
    },
}

/// A named extra connector between `a` and `b` (`None`: ground).
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraConnectorSpec {
    /// Name, unique over all connectors.
    pub name: String,
    /// The law.
    pub kind: ExtraKind,
    /// First DOF.
    pub a: DofRef,
    /// Second DOF, or ground.
    pub b: Option<DofRef>,
}

/// The kind of a recorded event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// A position stop was reached.
    Stop,
    /// A speed bound was reached and is held.
    SpeedHeld,
    /// A limit ended the run.
    EndRun,
    /// A brake engaged.
    BrakeEngaged,
    /// A slipping brake came to rest and sticks.
    BrakeStick,
    /// A PI controller's output reached a limit (the integral is frozen).
    Saturated,
    /// A PI controller's output left its limit.
    Unsaturated,
}

/// The bounds of a limit connector on the speed and the relative rate it bounds (F-1072, ADR 1260).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedBounds {
    /// The connector.
    pub connector: String,
    /// Lower bound.
    pub min: Option<f64>,
    /// Upper bound.
    pub max: Option<f64>,
    /// The relative rate at the current state.
    pub rate: f64,
}

/// An event of an extra connector.
#[derive(Debug, Clone, PartialEq)]
pub struct DofEvent {
    /// The connector.
    pub connector: String,
    /// Its time.
    pub time: f64,
    /// What happened.
    pub kind: EventKind,
    /// The relative rate before.
    pub rate_before: f64,
    /// The relative rate after.
    pub rate_after: f64,
}

#[derive(Debug, Clone)]
struct Extra {
    name: String,
    kind: ExtraKind,
    a: usize,
    b: Option<usize>,
    /// The measured DOF of a PI controller (0 otherwise).
    measured: usize,
    /// The compiled expression of an expression controller.
    compiled: Option<Compiled>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hold {
    Free,
    Max,
    Min,
    Stuck,
}

#[derive(Debug, Clone, Copy)]
struct XState {
    engaged: bool,
    hold: Hold,
    slip: f64,
    /// The mode of a PI controller: `Free`, `Max` or `Min` (ADR 0953 D2).
    mode: Hold,
}

#[derive(Debug, Clone)]
struct Extended {
    extras: Vec<Extra>,
    xs: Vec<XState>,
    xwork: Vec<f64>,
    mset: Vec<usize>,
    events: Vec<DofEvent>,
    ended: Option<usize>,
    ext_last: Vec<f64>,
    /// The integral state of each PI controller (zero for the other extra connectors).
    z: Vec<f64>,
}

struct Trial {
    q: Vec<f64>,
    v: Vec<f64>,
    work: Vec<f64>,
    xwork: Vec<f64>,
    z: Vec<f64>,
}

enum Ev {
    Bound(usize, Hold),
    Engage(usize),
    Stick(usize),
    Mode(usize),
}

type Matrices = (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<f64>);

fn interp(p: &[[f64; 2]], x: f64) -> f64 {
    let n = p.len();
    if x <= p[0][0] {
        return p[0][1];
    }
    if x >= p[n - 1][0] {
        return p[n - 1][1];
    }
    let j = p.partition_point(|r| r[0] <= x) - 1;
    let ([x0, y0], [x1, y1]) = (p[j], p[j + 1]);
    y0 + (x - x0) * (y1 - y0) / (x1 - x0)
}

fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

fn sub_matrix(k: &[Vec<f64>], m: &[usize]) -> Vec<Vec<f64>> {
    m.iter().map(|&i| m.iter().map(|&j| k[i][j]).collect()).collect()
}

impl DofSystem {
    /// Build a system with extra connectors (tables, limits, brakes) and, with `allow_massless`, massless DOFs solved by
    /// static condensation (F-1063, ADR 0950). With no extra connector and `allow_massless == false` this is [`Self::new`].
    /// Every set-up error is refused with a message that names the connector, or the motion and the DOF.
    pub fn with_connectors(
        motions: Vec<MotionSpec>,
        connectors: Vec<ConnectorSpec>,
        extras: Vec<ExtraConnectorSpec>,
        allow_massless: bool,
    ) -> Result<DofSystem, String> {
        if extras.is_empty() && !allow_massless {
            return Self::new(motions, connectors);
        }
        let mut s = Self::build(motions, connectors, allow_massless)?;
        let n = s.dofs.len();
        let at = |s: &DofSystem, i: usize| {
            format!(
                "motion '{}', DOF '{}'",
                s.motions[s.dofs[i].motion].name, s.dofs[i].name
            )
        };
        let mset: Vec<usize> = (0..n).filter(|&i| s.dofs[i].inertia == 0.0).collect();
        for c in &s.connectors {
            if let ConnectorKind::Damper { .. } = c.kind {
                for i in std::iter::once(c.a).chain(c.b) {
                    if mset.contains(&i) {
                        return Err(format!(
                            "connector '{}': a damper on the massless DOF ({}) is not supported (static condensation \
                             covers springs and constant loads)",
                            c.name,
                            at(&s, i)
                        ));
                    }
                }
            }
        }
        let mut list: Vec<Extra> = Vec::new();
        let mut states = Vec::new();
        for c in &extras {
            let nm = &c.name;
            if nm.is_empty() {
                return Err("connector: the name is empty".into());
            }
            if s.connectors.iter().any(|o| &o.name == nm) || list.iter().any(|o| &o.name == nm) {
                return Err(format!("connector '{nm}': the name is used twice"));
            }
            let find = |r: &DofRef| -> Result<usize, String> {
                let mi = s
                    .motions
                    .iter()
                    .position(|m| m.name == r.motion)
                    .ok_or_else(|| format!("connector '{nm}': no motion '{}'", r.motion))?;
                (0..n)
                    .find(|&i| s.dofs[i].motion == mi && s.dofs[i].name == r.dof)
                    .ok_or_else(|| format!("connector '{nm}': motion '{}' has no DOF '{}'", r.motion, r.dof))
            };
            let a = find(&c.a)?;
            let b = match &c.b {
                Some(r) => Some(find(r)?),
                None => None,
            };
            if b == Some(a) {
                return Err(format!("connector '{nm}': both ends are the same DOF"));
            }
            if let Some(b) = b {
                if s.dofs[a].rotation != s.dofs[b].rotation {
                    return Err(format!(
                        "connector '{nm}': one end is a rotation and the other a translation"
                    ));
                }
            }
            for i in std::iter::once(a).chain(b) {
                if mset.contains(&i) {
                    return Err(format!(
                        "connector '{nm}': an end is the massless DOF ({}); a table, limit or brake needs an inertia",
                        at(&s, i)
                    ));
                }
            }
            let rel = |x: &[f64]| match b {
                Some(b) => x[a] - x[b],
                None => x[a],
            };
            let (d0, r0) = (rel(&s.q), rel(&s.v));
            let mut st = XState {
                engaged: false,
                hold: Hold::Free,
                slip: 0.0,
                mode: Hold::Free,
            };
            let (mut measured, mut compiled) = (0, None);
            match &c.kind {
                ExtraKind::Table {
                    against,
                    points,
                    extrapolation,
                } => {
                    if points.len() < 2 {
                        return Err(format!("connector '{nm}': a table needs at least two points"));
                    }
                    if points.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
                        return Err(format!("connector '{nm}': a table value is not finite"));
                    }
                    if points.windows(2).any(|w| w[1][0] <= w[0][0]) {
                        return Err(format!(
                            "connector '{nm}': the argument column is not strictly increasing (non-monotone)"
                        ));
                    }
                    let x0 = match against {
                        Argument::Speed => r0,
                        Argument::Position => d0,
                        Argument::Time => s.t,
                    };
                    let (lo, hi) = (points[0][0], points[points.len() - 1][0]);
                    if *extrapolation == Extrapolation::Refuse && (x0 < lo || x0 > hi) {
                        return Err(format!(
                            "connector '{nm}': the initial argument {x0} is outside the table's range [{lo}, {hi}] \
                             (extrapolation refuse)"
                        ));
                    }
                }
                ExtraKind::Limit { on, min, max, action } => {
                    if min.is_none() && max.is_none() {
                        return Err(format!("connector '{nm}': a limit needs a bound"));
                    }
                    if min.iter().chain(max.iter()).any(|x| !x.is_finite()) {
                        return Err(format!("connector '{nm}': a bound is not finite"));
                    }
                    if let (Some(lo), Some(hi)) = (min, max) {
                        if lo > hi {
                            return Err(format!("connector '{nm}': min is above max"));
                        }
                    }
                    if let LimitAction::Stop { restitution } = action {
                        if !(0.0..=1.0).contains(restitution) {
                            return Err(format!("connector '{nm}': the restitution must lie in [0, 1]"));
                        }
                        if *on == LimitOn::Speed && *restitution != 0.0 {
                            return Err(format!("connector '{nm}': a speed limit takes no restitution"));
                        }
                    }
                    let g = if *on == LimitOn::Position { d0 } else { r0 };
                    if min.is_some_and(|lo| g < lo) || max.is_some_and(|hi| g > hi) {
                        return Err(format!("connector '{nm}': the initial state {g} is beyond a bound"));
                    }
                }
                ExtraKind::Brake { torque, engage } => {
                    if !torque.is_finite() || *torque < 0.0 {
                        return Err(format!("connector '{nm}': the torque must be finite and non-negative"));
                    }
                    let (start, ok) = match engage {
                        Engage::AtSpeed(w) => (r0.abs() >= *w, w.is_finite() && *w >= 0.0),
                        Engage::AtTime(te) => (*te <= s.t, te.is_finite()),
                    };
                    if !ok {
                        return Err(format!(
                            "connector '{nm}': the engagement speed must be finite and non-negative, the time finite"
                        ));
                    }
                    st.engaged = start;
                }
                ExtraKind::Controller(ControlLaw::Pi {
                    measured: m,
                    setpoint,
                    kp,
                    ki,
                    min,
                    max,
                    ..
                }) => {
                    measured = find(m)?;
                    if !setpoint.is_finite() || !kp.is_finite() || !ki.is_finite() {
                        return Err(format!("connector '{nm}': the setpoint and the gains must be finite"));
                    }
                    if min.iter().chain(max.iter()).any(|x| !x.is_finite()) {
                        return Err(format!("connector '{nm}': an output limit is not finite"));
                    }
                    if let (Some(lo), Some(hi)) = (min, max) {
                        if lo > hi {
                            return Err(format!("connector '{nm}': the output limit min is above max"));
                        }
                    }
                }
                ExtraKind::Controller(ControlLaw::Expression { source }) => {
                    let e = Expr::parse(source).map_err(|e| {
                        format!("connector '{nm}': the expression: {}\n{}", e.message, e.render(source))
                    })?;
                    let mut ctx = Context::new();
                    ctx.add_var("t", Dimension::NONE);
                    for d in &s.dofs {
                        let mn = &s.motions[d.motion].name;
                        ctx.add_var(&format!("{mn}.{}.position", d.name), Dimension::NONE);
                        ctx.add_var(&format!("{mn}.{}.speed", d.name), Dimension::NONE);
                    }
                    let cx = e.compile(&ctx).map_err(|e| {
                        format!("connector '{nm}': the expression: {}\n{}", e.message, e.render(source))
                    })?;
                    if cx.dimension() != Dimension::NONE {
                        return Err(format!(
                            "connector '{nm}': the expression's value has the dimension {}; give a plain number in SI \
                             units",
                            cx.dimension()
                        ));
                    }
                    compiled = Some(cx);
                }
            }
            list.push(Extra {
                name: nm.clone(),
                kind: c.kind.clone(),
                a,
                b,
                measured,
                compiled,
            });
            states.push(st);
        }
        // Massless DOFs: each needs a spring path to ground or to a DOF with inertia (MO001 of ADR 0941).
        if !mset.is_empty() {
            let (kmat, _, _) = s.assemble(&vec![0.0; n]);
            let floats = |i: usize| {
                format!(
                    "{}: zero inertia and no spring to ground or to a DOF with inertia: the DOF floats",
                    at(&s, i)
                )
            };
            if let Some(&i) = mset.iter().find(|&&i| kmat[i][i] == 0.0) {
                return Err(floats(i));
            }
            if solve(sub_matrix(&kmat, &mset), vec![0.0; mset.len()]).is_none() {
                return Err(floats(mset[0]));
            }
        }
        let nx = list.len();
        s.x = Some(Box::new(Extended {
            extras: list,
            xs: states.iter().map(|st| XState { engaged: false, ..*st }).collect(),
            xwork: vec![0.0; nx],
            mset,
            events: Vec::new(),
            ended: None,
            ext_last: vec![0.0; n],
            z: vec![0.0; nx],
        }));
        let zero = vec![0.0; n];
        let (mut q, mut v) = (s.q.clone(), s.v.clone());
        s.condense(&mut q, &mut v, &zero)?;
        s.q = q;
        s.v = v;
        for (k, st) in states.iter().enumerate() {
            if st.engaged {
                s.engage(k);
            }
        }
        // The initial mode of each PI controller (ADR 0953 D2).
        for k in 0..nx {
            if let ExtraKind::Controller(ControlLaw::Pi { min, max, .. }) = s.xt().extras[k].kind {
                let u = s.unclamped(k, &s.q, &s.v, 0.0);
                let mode = if max.is_some_and(|hi| u > hi) {
                    Hold::Max
                } else if min.is_some_and(|lo| u < lo) {
                    Hold::Min
                } else {
                    Hold::Free
                };
                if mode != Hold::Free {
                    s.xt_mut().xs[k].mode = mode;
                    let d = s.xrel(k, &s.v);
                    s.record(k, EventKind::Saturated, d);
                }
            }
        }
        s.revise(&zero)?;
        let (mut q, mut v) = (s.q.clone(), s.v.clone());
        let z = s.xt().z.clone();
        s.acc = s.eval(s.t, &mut q, &mut v, &z, &zero, true)?.0;
        Ok(s)
    }

    fn xt(&self) -> &Extended {
        self.x.as_ref().expect("an extended system")
    }

    fn xt_mut(&mut self) -> &mut Extended {
        self.x.as_mut().expect("an extended system")
    }

    fn xs(&self, k: usize) -> XState {
        self.xt().xs[k]
    }

    /// The integral state `z` of extra connector `c` if it is a PI controller (ADR 0953 D2).
    pub fn controller_integral(&self, c: usize) -> Option<f64> {
        let x = self.x.as_ref()?;
        match x.extras.get(c)?.kind {
            ExtraKind::Controller(ControlLaw::Pi { .. }) => Some(x.z[c]),
            _ => None,
        }
    }

    /// The measured value `m` of PI controller `k`.
    fn measured(&self, k: usize, q: &[f64], v: &[f64]) -> f64 {
        let c = &self.xt().extras[k];
        match c.kind {
            ExtraKind::Controller(ControlLaw::Pi {
                quantity: Measure::Position,
                ..
            }) => q[c.measured],
            _ => v[c.measured],
        }
    }

    /// The unclamped output `u = kp e + ki z` of PI controller `k` (zero for another connector).
    fn unclamped(&self, k: usize, q: &[f64], v: &[f64], z: f64) -> f64 {
        match self.xt().extras[k].kind {
            ExtraKind::Controller(ControlLaw::Pi { setpoint, kp, ki, .. }) => {
                kp * (setpoint - self.measured(k, q, v)) + ki * z
            }
            _ => 0.0,
        }
    }

    /// The rates `z'` of the integral states: `e` for a free PI controller, zero otherwise (ADR 0953 D2).
    fn zdot(&self, q: &[f64], v: &[f64]) -> Vec<f64> {
        let x = self.xt();
        (0..x.extras.len())
            .map(|k| match x.extras[k].kind {
                ExtraKind::Controller(ControlLaw::Pi { setpoint, .. }) if x.xs[k].mode == Hold::Free => {
                    setpoint - self.measured(k, q, v)
                }
                _ => 0.0,
            })
            .collect()
    }

    fn has_pi(&self) -> bool {
        self.xt()
            .extras
            .iter()
            .any(|c| matches!(c.kind, ExtraKind::Controller(ControlLaw::Pi { .. })))
    }

    /// Index of an extra connector by name.
    pub fn extra_index(&self, name: &str) -> Option<usize> {
        self.x.as_ref()?.extras.iter().position(|c| c.name == name)
    }

    /// The same state evaluated under the external generalised loads `loads`: its accelerations and constraint loads are
    /// those of the start of a step under them (F-1072, ADR 1260).
    pub fn at_loads(&self, loads: &[f64]) -> Result<DofSystem, String> {
        if loads.len() != self.dofs.len() {
            return Err(format!(
                "loads: {} values given for {} DOFs",
                loads.len(),
                self.dofs.len()
            ));
        }
        let mut s = self.clone();
        if s.x.is_none() {
            s.acc = s.accel(&s.q, &s.v, loads);
            return Ok(s);
        }
        s.xt_mut().ext_last = loads.to_vec();
        s.revise(loads)?;
        let (mut q, mut v) = (s.q.clone(), s.v.clone());
        let z = s.xt().z.clone();
        s.acc = s.eval(s.t, &mut q, &mut v, &z, loads, true)?.0;
        Ok(s)
    }

    /// The load on DOF `i` of every connector attached to it, by name: `+L` on its first end, `-L` on its second (the
    /// linear connectors, then the extra ones; F-1072, ADR 1260).
    pub fn loads_on(&self, i: usize) -> Vec<(String, f64)> {
        let on = |a: usize, b: Option<usize>, load: f64| match (a == i, b == Some(i)) {
            (true, _) => Some(load),
            (_, true) => Some(-load),
            _ => None,
        };
        let linear = self
            .connectors
            .iter()
            .enumerate()
            .filter_map(|(c, k)| Some((k.name.clone(), on(k.a, k.b, self.connector_load(c))?)));
        let extra = self.x.iter().flat_map(|x| x.extras.iter().enumerate());
        let extra = extra.filter_map(|(c, k)| Some((k.name.clone(), on(k.a, k.b, self.extra_load(c))?)));
        linear.chain(extra).collect()
    }

    /// The limit connectors on the speed attached to DOF `i` (F-1072, ADR 1260).
    pub fn speed_bounds(&self, i: usize) -> Vec<SpeedBounds> {
        let extras = self.x.iter().flat_map(|x| x.extras.iter().enumerate());
        extras
            .filter(|(_, c)| c.a == i || c.b == Some(i))
            .filter_map(|(k, c)| match c.kind {
                ExtraKind::Limit {
                    on: LimitOn::Speed,
                    min,
                    max,
                    ..
                } => Some(SpeedBounds {
                    connector: c.name.clone(),
                    min,
                    max,
                    rate: self.xrel(k, &self.v),
                }),
                _ => None,
            })
            .collect()
    }

    /// The rates that every table connector against speed between DOF `i` and ground covers (the common part of their
    /// ranges); `None` without such a table (F-1072, ADR 1260).
    pub fn speed_table_range(&self, i: usize) -> Option<(f64, f64)> {
        let extras = self.x.iter().flat_map(|x| &x.extras);
        extras
            .filter(|c| c.a == i && c.b.is_none())
            .filter_map(|c| match &c.kind {
                ExtraKind::Table {
                    against: Argument::Speed,
                    points,
                    ..
                } => Some((points.first()?[0], points.last()?[0])),
                _ => None,
            })
            .reduce(|p, q| (p.0.max(q.0), p.1.min(q.1)))
    }

    /// Load of extra connector `c` at the current state (a constraint's load included), with the last step's external
    /// loads.
    pub fn extra_load(&self, c: usize) -> f64 {
        let (mut q, mut v) = (self.q.clone(), self.v.clone());
        let ext = self.xt().ext_last.clone();
        let z = self.xt().z.clone();
        self.eval(self.t, &mut q, &mut v, &z, &ext, true)
            .map(|r| r.1[c])
            .unwrap_or(f64::NAN)
    }

    /// Work done by extra connector `c` since the start.
    pub fn extra_work(&self, c: usize) -> f64 {
        self.xt().xwork[c]
    }

    /// The events recorded so far (empty for a system without extra connectors).
    pub fn events(&self) -> &[DofEvent] {
        match &self.x {
            Some(x) => &x.events,
            None => &[],
        }
    }

    /// The event that ended the run, if a limit with `EndRun` was reached.
    pub fn run_ended(&self) -> Option<&DofEvent> {
        let x = self.x.as_ref()?;
        x.ended.map(|e| &x.events[e])
    }

    fn ends(&self, k: usize) -> Vec<(usize, f64)> {
        let x = &self.xt().extras[k];
        match x.b {
            Some(b) => vec![(x.a, 1.0), (b, -1.0)],
            None => vec![(x.a, 1.0)],
        }
    }

    fn xrel(&self, k: usize, x: &[f64]) -> f64 {
        let c = &self.xt().extras[k];
        match c.b {
            Some(b) => x[c.a] - x[b],
            None => x[c.a],
        }
    }

    /// `K`, `D` and `P` of the linear connectors, `P` with the external loads (as in the Newmark solve of F-1062).
    fn assemble(&self, ext: &[f64]) -> Matrices {
        let n = self.dofs.len();
        let mut kmat = vec![vec![0.0; n]; n];
        let mut dmat = vec![vec![0.0; n]; n];
        let mut p = ext.to_vec();
        for k in &self.connectors {
            let ends: Vec<(usize, f64)> = match k.b {
                Some(b) => vec![(k.a, 1.0), (b, -1.0)],
                None => vec![(k.a, 1.0)],
            };
            let (stiff, damp, cons) = match k.kind {
                ConnectorKind::LinearSpring { stiffness, rest }
                | ConnectorKind::TorsionalSpring { stiffness, rest } => (stiffness, 0.0, stiffness * rest),
                ConnectorKind::Damper { damping } => (0.0, damping, 0.0),
                ConnectorKind::ConstantLoad { value } => (0.0, 0.0, value),
            };
            for &(i, ei) in &ends {
                p[i] += ei * cons;
                for &(j, ej) in &ends {
                    kmat[i][j] += stiff * ei * ej;
                    dmat[i][j] += damp * ei * ej;
                }
            }
        }
        (kmat, dmat, p)
    }

    /// Static condensation (ADR 0950 D5): the massless positions and rates from the others.
    fn condense(&self, q: &mut [f64], v: &mut [f64], ext: &[f64]) -> Result<(), String> {
        let m = &self.xt().mset;
        if m.is_empty() {
            return Ok(());
        }
        let (kmat, _, p) = self.assemble(ext);
        let off =
            |x: &[f64], i: usize| -> f64 { (0..x.len()).filter(|j| !m.contains(j)).map(|j| kmat[i][j] * x[j]).sum() };
        let rq: Vec<f64> = m.iter().map(|&i| p[i] - off(q, i)).collect();
        let rv: Vec<f64> = m.iter().map(|&i| -off(v, i)).collect();
        let sq = solve(sub_matrix(&kmat, m), rq).ok_or("region_dof: the massless stiffness is singular")?;
        let sv = solve(sub_matrix(&kmat, m), rv).ok_or("region_dof: the massless stiffness is singular")?;
        for (n, &i) in m.iter().enumerate() {
            q[i] = sq[n];
            v[i] = sv[n];
        }
        Ok(())
    }

    /// The loads of the extra connectors without the constraints; a table out of range with `Refuse` is an error.
    fn xfree(&self, t: f64, q: &[f64], v: &[f64], z: &[f64]) -> Result<Vec<f64>, String> {
        let x = self.xt();
        let mut out = Vec::with_capacity(x.extras.len());
        for (k, c) in x.extras.iter().enumerate() {
            let l = match &c.kind {
                ExtraKind::Table {
                    against,
                    points,
                    extrapolation,
                } => {
                    let arg = match against {
                        Argument::Speed => self.xrel(k, v),
                        Argument::Position => self.xrel(k, q),
                        Argument::Time => t,
                    };
                    let (lo, hi) = (points[0][0], points[points.len() - 1][0]);
                    if *extrapolation == Extrapolation::Refuse && !(arg >= lo && arg <= hi) {
                        return Err(format!(
                            "connector '{}': the argument {arg} is outside the table's range [{lo}, {hi}] \
                             (extrapolation refuse)",
                            c.name
                        ));
                    }
                    interp(points, arg)
                }
                ExtraKind::Limit { .. } => 0.0,
                ExtraKind::Brake { torque, .. } => {
                    let s = x.xs[k];
                    if s.engaged && s.hold != Hold::Stuck {
                        // The slip direction is held over the step (ADR 0950, Amendment 1).
                        -torque * s.slip
                    } else {
                        0.0
                    }
                }
                ExtraKind::Controller(ControlLaw::Pi { min, max, .. }) => match x.xs[k].mode {
                    Hold::Max => max.unwrap_or(0.0),
                    Hold::Min => min.unwrap_or(0.0),
                    _ => self.unclamped(k, q, v, z[k]),
                },
                ExtraKind::Controller(ControlLaw::Expression { .. }) => {
                    let mut slots = Vec::with_capacity(1 + 2 * q.len());
                    slots.push(t);
                    for i in 0..q.len() {
                        slots.push(q[i]);
                        slots.push(v[i]);
                    }
                    let l = c.compiled.as_ref().map_or(f64::NAN, |e| e.eval(&slots));
                    if !l.is_finite() {
                        return Err(format!(
                            "connector '{}': the expression's value {l} is not finite at t = {t}",
                            c.name
                        ));
                    }
                    l
                }
            };
            out.push(l);
        }
        Ok(out)
    }

    fn active(&self) -> Vec<usize> {
        let x = self.xt();
        (0..x.extras.len()).filter(|&k| x.xs[k].hold != Hold::Free).collect()
    }

    /// The unclamped constraint loads that make the relative accelerations of `active` zero, from the free accelerations.
    fn lambdas(&self, a: &[f64], active: &[usize]) -> Result<Vec<f64>, String> {
        let ends: Vec<Vec<(usize, f64)>> = active.iter().map(|&k| self.ends(k)).collect();
        let r: Vec<f64> = ends
            .iter()
            .map(|e| -e.iter().map(|&(i, s)| s * a[i]).sum::<f64>())
            .collect();
        let mat: Vec<Vec<f64>> = ends
            .iter()
            .map(|ek| {
                ends.iter()
                    .map(|el| {
                        let mut s = 0.0;
                        for &(i, ei) in ek {
                            for &(j, ej) in el {
                                if i == j {
                                    s += ei * ej / self.dofs[i].inertia;
                                }
                            }
                        }
                        s
                    })
                    .collect()
            })
            .collect();
        solve(mat, r).ok_or_else(|| {
            let names: Vec<&str> = active.iter().map(|&k| self.xt().extras[k].name.as_str()).collect();
            format!("connectors {names:?}: the held constraints are dependent")
        })
    }

    fn clamp(&self, k: usize, l: f64) -> f64 {
        match (self.xs(k).hold, &self.xt().extras[k].kind) {
            (Hold::Max, _) => l.min(0.0),
            (Hold::Min, _) => l.max(0.0),
            (Hold::Stuck, ExtraKind::Brake { torque, .. }) => l.clamp(-torque, *torque),
            _ => l,
        }
    }

    /// Accelerations and the extra connectors' loads at a state, completed by the condensation; with `held`, the
    /// constraints of ADR 0950 D3 are applied.
    fn eval(
        &self,
        t: f64,
        q: &mut [f64],
        v: &mut [f64],
        z: &[f64],
        ext: &[f64],
        held: bool,
    ) -> Result<(Vec<f64>, Vec<f64>), String> {
        self.condense(q, v, ext)?;
        let mut f = self.forces(q, v, ext);
        let mut xl = self.xfree(t, q, v, z)?;
        for (k, c) in self.xt().extras.iter().enumerate() {
            f[c.a] += xl[k];
            if let Some(b) = c.b {
                f[b] -= xl[k];
            }
        }
        let mut a: Vec<f64> = f
            .iter()
            .zip(&self.dofs)
            .map(|(f, d)| if d.inertia > 0.0 { f / d.inertia } else { 0.0 })
            .collect();
        let active = self.active();
        if held && !active.is_empty() {
            let lam = self.lambdas(&a, &active)?;
            for (j, &k) in active.iter().enumerate() {
                let l = self.clamp(k, lam[j]);
                xl[k] += l;
                for (i, e) in self.ends(k) {
                    a[i] += l * e / self.dofs[i].inertia;
                }
            }
        }
        let m = &self.xt().mset;
        if !m.is_empty() {
            let (kmat, _, _) = self.assemble(ext);
            let r: Vec<f64> = m
                .iter()
                .map(|&i| {
                    -(0..a.len())
                        .filter(|j| !m.contains(j))
                        .map(|j| kmat[i][j] * a[j])
                        .sum::<f64>()
                })
                .collect();
            let am = solve(sub_matrix(&kmat, m), r).ok_or("region_dof: the massless stiffness is singular")?;
            for (n, &i) in m.iter().enumerate() {
                a[i] = am[n];
            }
        }
        Ok((a, xl))
    }

    /// Revise the held constraints at a step's start (ADR 0950 D3).
    fn revise(&mut self, ext: &[f64]) -> Result<(), String> {
        // A slipping brake takes its direction for the step from its rate at the step's start (ADR 0950, Amendment 1).
        for k in 0..self.xt().extras.len() {
            let d = self.xrel(k, &self.v);
            let st = &mut self.xt_mut().xs[k];
            if st.engaged && st.hold != Hold::Stuck && d != 0.0 {
                st.slip = sign(d);
            }
        }
        loop {
            let active = self.active();
            if active.is_empty() {
                return Ok(());
            }
            let (mut q, mut v) = (self.q.clone(), self.v.clone());
            let z = self.xt().z.clone();
            let (a, _) = self.eval(self.t, &mut q, &mut v, &z, ext, false)?;
            let lam = self.lambdas(&a, &active)?;
            let mut worst: Option<(usize, f64, f64)> = None;
            for (j, &k) in active.iter().enumerate() {
                let l = lam[j];
                let viol = match (self.xs(k).hold, &self.xt().extras[k].kind) {
                    (Hold::Max, _) => l,
                    (Hold::Min, _) => -l,
                    (Hold::Stuck, ExtraKind::Brake { torque, .. }) => l.abs() - torque,
                    _ => 0.0,
                };
                if viol > 0.0 && worst.map_or(true, |w| viol > w.1) {
                    worst = Some((k, viol, l));
                }
            }
            match worst {
                None => return Ok(()),
                Some((k, _, l)) => {
                    let st = &mut self.xt_mut().xs[k];
                    if st.hold == Hold::Stuck {
                        st.slip = -sign(l);
                    }
                    st.hold = Hold::Free;
                }
            }
        }
    }

    fn trial(&self, h: f64, integ: Integrator, ext: &[f64]) -> Result<Trial, String> {
        match integ {
            Integrator::Rk4 => self.trial_rk4(h, ext),
            Integrator::Newmark => self.trial_newmark(h, ext),
        }
    }

    fn trial_rk4(&self, h: f64, ext: &[f64]) -> Result<Trial, String> {
        type Stage = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>);
        let t0 = self.t;
        let (q0, v0, z0) = (self.q.clone(), self.v.clone(), self.xt().z.clone());
        let stage = |q: &[f64], v: &[f64], z: &[f64], t: f64| -> Result<Stage, String> {
            let (mut q, mut v) = (q.to_vec(), v.to_vec());
            let (a, xl) = self.eval(t, &mut q, &mut v, z, ext, true)?;
            let pw = self.powers(&q, &v);
            let xp: Vec<f64> = (0..xl.len()).map(|k| xl[k] * self.xrel(k, &v)).collect();
            let dz = self.zdot(&q, &v);
            Ok((v, a, pw, xp, dz))
        };
        let off = |x: &[f64], d: &[f64], h: f64| -> Vec<f64> { x.iter().zip(d).map(|(x, d)| x + h * d).collect() };
        let k1 = stage(&q0, &v0, &z0, t0)?;
        let k2 = stage(
            &off(&q0, &k1.0, 0.5 * h),
            &off(&v0, &k1.1, 0.5 * h),
            &off(&z0, &k1.4, 0.5 * h),
            t0 + 0.5 * h,
        )?;
        let k3 = stage(
            &off(&q0, &k2.0, 0.5 * h),
            &off(&v0, &k2.1, 0.5 * h),
            &off(&z0, &k2.4, 0.5 * h),
            t0 + 0.5 * h,
        )?;
        let k4 = stage(&off(&q0, &k3.0, h), &off(&v0, &k3.1, h), &off(&z0, &k3.4, h), t0 + h)?;
        let c = h / 6.0;
        let (mut q, mut v) = (q0.clone(), v0.clone());
        for i in 0..q0.len() {
            q[i] += c * (k1.0[i] + 2.0 * k2.0[i] + 2.0 * k3.0[i] + k4.0[i]);
            v[i] += c * (k1.1[i] + 2.0 * k2.1[i] + 2.0 * k3.1[i] + k4.1[i]);
        }
        self.condense(&mut q, &mut v, ext)?;
        let mut work = self.work.clone();
        for (j, w) in work.iter_mut().enumerate() {
            *w += c * (k1.2[j] + 2.0 * k2.2[j] + 2.0 * k3.2[j] + k4.2[j]);
        }
        let mut xwork = self.xt().xwork.clone();
        for (j, w) in xwork.iter_mut().enumerate() {
            *w += c * (k1.3[j] + 2.0 * k2.3[j] + 2.0 * k3.3[j] + k4.3[j]);
        }
        let mut z = z0;
        for (j, x) in z.iter_mut().enumerate() {
            *x += c * (k1.4[j] + 2.0 * k2.4[j] + 2.0 * k3.4[j] + k4.4[j]);
        }
        Ok(Trial { q, v, work, xwork, z })
    }

    fn trial_newmark(&self, h: f64, ext: &[f64]) -> Result<Trial, String> {
        let n = self.dofs.len();
        let (mut q0, mut v0) = (self.q.clone(), self.v.clone());
        let z0 = self.xt().z.clone();
        let (a0, xl0) = self.eval(self.t, &mut q0, &mut v0, &z0, ext, true)?;
        let (pi, dz0) = (self.has_pi(), self.zdot(&q0, &v0));
        let mut z1 = z0.clone();
        let (kmat, dmat, p) = self.assemble(ext);
        let mut a = vec![vec![0.0; n]; n];
        let qp: Vec<f64> = (0..n).map(|i| q0[i] + h * v0[i] + 0.25 * h * h * a0[i]).collect();
        let vp: Vec<f64> = (0..n).map(|i| v0[i] + 0.5 * h * a0[i]).collect();
        for i in 0..n {
            for j in 0..n {
                a[i][j] = 0.5 * h * dmat[i][j] + 0.25 * h * h * kmat[i][j];
            }
            a[i][i] += self.dofs[i].inertia;
        }
        let loads0: Vec<f64> = (0..self.connectors.len()).map(|c| self.load(c, &q0, &v0)).collect();
        let d0: Vec<f64> = (0..self.connectors.len()).map(|c| self.rel(c, &q0)).collect();
        let xd0: Vec<f64> = (0..xl0.len()).map(|k| self.xrel(k, &q0)).collect();
        let mut guess = xl0.clone();
        for _ in 0..100 {
            let mut rhs = p.clone();
            for (k, c) in self.xt().extras.iter().enumerate() {
                rhs[c.a] += guess[k];
                if let Some(b) = c.b {
                    rhs[b] -= guess[k];
                }
            }
            for i in 0..n {
                for j in 0..n {
                    rhs[i] -= kmat[i][j] * qp[j] + dmat[i][j] * vp[j];
                }
            }
            let a1 = solve(a.clone(), rhs).ok_or("region_dof: the Newmark matrix is singular")?;
            let mut q: Vec<f64> = (0..n)
                .map(|i| q0[i] + h * v0[i] + 0.25 * h * h * (a0[i] + a1[i]))
                .collect();
            let mut v: Vec<f64> = (0..n).map(|i| v0[i] + 0.5 * h * (a0[i] + a1[i])).collect();
            if pi {
                // The trapezoidal rule on the integral states (ADR 0953 D2).
                self.condense(&mut q, &mut v, ext)?;
                let dz1 = self.zdot(&q, &v);
                z1 = (0..z0.len()).map(|k| z0[k] + 0.5 * h * (dz0[k] + dz1[k])).collect();
            }
            let (_, xl1) = self.eval(self.t + h, &mut q, &mut v, &z1, ext, true)?;
            let diff = xl1.iter().zip(&guess).map(|(x, g)| (x - g).abs()).fold(0.0, f64::max);
            let scale = 1.0 + xl1.iter().map(|x| x.abs()).fold(0.0, f64::max);
            guess = xl1;
            if diff <= 1e-14 * scale {
                let mut work = self.work.clone();
                for (c, w) in work.iter_mut().enumerate() {
                    let l1 = self.load(c, &q, &v);
                    *w += 0.5 * (loads0[c] + l1) * (self.rel(c, &q) - d0[c]);
                }
                let mut xwork = self.xt().xwork.clone();
                for (k, w) in xwork.iter_mut().enumerate() {
                    *w += 0.5 * (xl0[k] + guess[k]) * (self.xrel(k, &q) - xd0[k]);
                }
                return Ok(Trial {
                    q,
                    v,
                    work,
                    xwork,
                    z: z1,
                });
            }
        }
        Err(
            "region_dof: the Newmark iteration for the table, limit and brake loads did not converge in 100 passes"
                .into(),
        )
    }

    fn accept(&mut self, tr: Trial, h: f64) {
        self.q = tr.q;
        self.v = tr.v;
        self.work = tr.work;
        self.xt_mut().xwork = tr.xwork;
        self.xt_mut().z = tr.z;
        self.t += h;
    }

    /// Whether event `e` has happened by the end of trial `tr` (from the current start).
    fn crossed(&self, e: &Ev, tr: &Trial) -> bool {
        match *e {
            Ev::Bound(k, side) => {
                let (on, lo, hi) = match &self.xt().extras[k].kind {
                    ExtraKind::Limit { on, min, max, .. } => (*on, *min, *max),
                    _ => return false,
                };
                let g = if on == LimitOn::Position {
                    self.xrel(k, &tr.q)
                } else {
                    self.xrel(k, &tr.v)
                };
                match side {
                    Hold::Max => g > hi.unwrap_or(f64::INFINITY),
                    _ => g < lo.unwrap_or(f64::NEG_INFINITY),
                }
            }
            Ev::Engage(k) => match &self.xt().extras[k].kind {
                ExtraKind::Brake {
                    engage: Engage::AtSpeed(w),
                    ..
                } => self.xrel(k, &tr.v).abs() >= *w,
                _ => false,
            },
            Ev::Stick(k) => {
                let d0 = self.xrel(k, &self.v);
                let s = if d0 != 0.0 { sign(d0) } else { self.xs(k).slip };
                s * self.xrel(k, &tr.v) <= 0.0
            }
            Ev::Mode(k) => {
                let (lo, hi) = match self.xt().extras[k].kind {
                    ExtraKind::Controller(ControlLaw::Pi { min, max, .. }) => (min, max),
                    _ => return false,
                };
                let u = self.unclamped(k, &tr.q, &tr.v, tr.z[k]);
                match self.xs(k).mode {
                    Hold::Max => u < hi.unwrap_or(f64::INFINITY),
                    Hold::Min => u > lo.unwrap_or(f64::NEG_INFINITY),
                    _ => u > hi.unwrap_or(f64::INFINITY) || u < lo.unwrap_or(f64::NEG_INFINITY),
                }
            }
        }
    }

    /// The earliest event of a trial of length `h`: its length and the event (ADR 0950 D4).
    fn first_event(&self, tr: &Trial, h: f64, integ: Integrator, ext: &[f64]) -> Result<Option<(f64, Ev)>, String> {
        let mut cands: Vec<Ev> = Vec::new();
        let mut best: Option<(f64, Ev)> = None;
        for (k, c) in self.xt().extras.iter().enumerate() {
            let st = self.xs(k);
            match &c.kind {
                ExtraKind::Limit { min, max, .. } => {
                    if max.is_some() && st.hold != Hold::Max {
                        cands.push(Ev::Bound(k, Hold::Max));
                    }
                    if min.is_some() && st.hold != Hold::Min {
                        cands.push(Ev::Bound(k, Hold::Min));
                    }
                }
                ExtraKind::Brake { engage, .. } => {
                    if !st.engaged {
                        match engage {
                            Engage::AtTime(te) => {
                                let he = te - self.t;
                                if he > 0.0 && he <= h && best.as_ref().map_or(true, |x| he < x.0) {
                                    best = Some((he, Ev::Engage(k)));
                                }
                            }
                            Engage::AtSpeed(_) => cands.push(Ev::Engage(k)),
                        }
                    } else if st.hold != Hold::Stuck {
                        cands.push(Ev::Stick(k));
                    }
                }
                ExtraKind::Table { .. } => {}
                ExtraKind::Controller(ControlLaw::Pi { min, max, .. }) => {
                    if min.is_some() || max.is_some() {
                        cands.push(Ev::Mode(k));
                    }
                }
                ExtraKind::Controller(ControlLaw::Expression { .. }) => {}
            }
        }
        for e in cands {
            if !self.crossed(&e, tr) {
                continue;
            }
            let (mut lo, mut hi) = (0.0, h);
            while hi - lo > 4.0 * f64::EPSILON * h {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                if self.crossed(&e, &self.trial(mid, integ, ext)?) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            if best.as_ref().map_or(true, |b| hi < b.0) {
                best = Some((hi, e));
            }
        }
        Ok(best)
    }

    fn record(&mut self, k: usize, kind: EventKind, before: f64) {
        let after = self.xrel(k, &self.v);
        let (name, t) = (self.xt().extras[k].name.clone(), self.t);
        self.xt_mut().events.push(DofEvent {
            connector: name,
            time: t,
            kind,
            rate_before: before,
            rate_after: after,
        });
    }

    /// Change the relative rate of extra connector `k` to `target` by an impulse that keeps the pair's momentum.
    fn impulse(&mut self, k: usize, target: f64) {
        let ends = self.ends(k);
        let inv: f64 = ends.iter().map(|&(i, e)| e * e / self.dofs[i].inertia).sum();
        let j = (target - self.xrel(k, &self.v)) / inv;
        for (i, e) in ends {
            self.v[i] += j * e / self.dofs[i].inertia;
        }
    }

    fn engage(&mut self, k: usize) {
        let d = self.xrel(k, &self.v);
        let st = &mut self.xt_mut().xs[k];
        st.engaged = true;
        if d == 0.0 {
            st.hold = Hold::Stuck;
        } else {
            st.slip = sign(d);
        }
        self.record(k, EventKind::BrakeEngaged, d);
    }

    fn apply(&mut self, e: Ev, dt: f64, ext: &[f64]) -> Result<(), String> {
        match e {
            Ev::Engage(k) => self.engage(k),
            Ev::Stick(k) => {
                let before = self.xrel(k, &self.v);
                self.impulse(k, 0.0);
                self.xt_mut().xs[k].hold = Hold::Stuck;
                self.record(k, EventKind::BrakeStick, before);
            }
            Ev::Bound(k, side) => {
                let (on, bound, action) = match &self.xt().extras[k].kind {
                    ExtraKind::Limit { on, min, max, action } => (
                        *on,
                        if side == Hold::Max {
                            max.unwrap_or(0.0)
                        } else {
                            min.unwrap_or(0.0)
                        },
                        *action,
                    ),
                    _ => return Err("region_dof: a bound event of a connector that is not a limit".into()),
                };
                let before = self.xrel(k, &self.v);
                match (action, on) {
                    (LimitAction::EndRun, _) => {
                        self.record(k, EventKind::EndRun, before);
                        let n = self.xt().events.len() - 1;
                        self.xt_mut().ended = Some(n);
                    }
                    (LimitAction::Stop { .. }, LimitOn::Speed) => {
                        self.impulse(k, bound);
                        self.xt_mut().xs[k].hold = side;
                        self.record(k, EventKind::SpeedHeld, before);
                    }
                    (LimitAction::Stop { restitution }, LimitOn::Position) => {
                        let (a, b) = (self.xt().extras[k].a, self.xt().extras[k].b);
                        self.q[a] = bound + b.map_or(0.0, |b| self.q[b]);
                        self.impulse(k, -restitution * before);
                        let (mut q, mut v) = (self.q.clone(), self.v.clone());
                        let z = self.xt().z.clone();
                        let (af, _) = self.eval(self.t, &mut q, &mut v, &z, ext, true)?;
                        let r: f64 = self.ends(k).iter().map(|&(i, s)| s * af[i]).sum();
                        let into = if side == Hold::Max { r > 0.0 } else { r < 0.0 };
                        if into && self.xrel(k, &self.v).abs() <= r.abs() * dt {
                            self.impulse(k, 0.0);
                            self.xt_mut().xs[k].hold = side;
                        }
                        self.record(k, EventKind::Stop, before);
                    }
                }
            }
            Ev::Mode(k) => {
                let before = self.xrel(k, &self.v);
                let hi = match self.xt().extras[k].kind {
                    ExtraKind::Controller(ControlLaw::Pi { max, .. }) => max,
                    _ => return Err("region_dof: a mode event of a connector that is not a PI controller".into()),
                };
                if self.xs(k).mode == Hold::Free {
                    let u = self.unclamped(k, &self.q, &self.v, self.xt().z[k]);
                    let mode = if hi.is_some_and(|hi| u > hi) {
                        Hold::Max
                    } else {
                        Hold::Min
                    };
                    self.xt_mut().xs[k].mode = mode;
                    self.record(k, EventKind::Saturated, before);
                } else {
                    self.xt_mut().xs[k].mode = Hold::Free;
                    self.record(k, EventKind::Unsaturated, before);
                }
            }
        }
        let (mut q, mut v) = (self.q.clone(), self.v.clone());
        self.condense(&mut q, &mut v, ext)?;
        self.q = q;
        self.v = v;
        Ok(())
    }

    fn advance_x(&mut self, dt: f64, integ: Integrator, loads: &[f64]) -> Result<(), String> {
        if let Some(e) = self.run_ended() {
            return Err(format!(
                "connector '{}': the run ended at t = {} (end_run); no further step",
                e.connector, e.time
            ));
        }
        let saved = self.clone();
        let r = self.advance_events(dt, integ, loads);
        if r.is_err() {
            *self = saved;
        }
        r
    }

    fn advance_events(&mut self, dt: f64, integ: Integrator, loads: &[f64]) -> Result<(), String> {
        let t_end = self.t + dt;
        self.xt_mut().ext_last = loads.to_vec();
        let mut left = dt;
        let mut count = 0usize;
        // A time engagement that the previous step ended on.
        for k in 0..self.xt().extras.len() {
            if let ExtraKind::Brake {
                engage: Engage::AtTime(te),
                ..
            } = self.xt().extras[k].kind
            {
                if !self.xs(k).engaged && te <= self.t {
                    self.engage(k);
                }
            }
        }
        loop {
            self.revise(loads)?;
            if left <= 0.0 {
                self.t = t_end;
                break;
            }
            let tr = self.trial(left, integ, loads)?;
            match self.first_event(&tr, left, integ, loads)? {
                None => {
                    self.accept(tr, left);
                    self.t = t_end;
                    break;
                }
                Some((h, e)) => {
                    let tr = if h == left { tr } else { self.trial(h, integ, loads)? };
                    self.accept(tr, h);
                    self.apply(e, dt, loads)?;
                    count += 1;
                    if count > 1000 {
                        return Err("region_dof: more than 1000 events in one step".into());
                    }
                    if self.run_ended().is_some() {
                        break;
                    }
                    left -= h;
                }
            }
        }
        let (mut q, mut v) = (self.q.clone(), self.v.clone());
        let z = self.xt().z.clone();
        self.acc = self.eval(self.t, &mut q, &mut v, &z, loads, true)?.0;
        Ok(())
    }
}

/// Gaussian elimination with partial pivoting; `None` for a singular matrix.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?;
        if a[p][k] == 0.0 || !a[p][k].is_finite() {
            return None;
        }
        a.swap(k, p);
        b.swap(k, p);
        for i in k + 1..n {
            let f = a[i][k] / a[k][k];
            if f != 0.0 {
                for j in k..n {
                    a[i][j] -= f * a[k][j];
                }
                b[i] -= f * b[k];
            }
        }
    }
    let mut x = vec![0.0; n];
    for k in (0..n).rev() {
        let s: f64 = (k + 1..n).map(|j| a[k][j] * x[j]).sum();
        x[k] = (b[k] - s) / a[k][k];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_small_system() {
        let x = solve(vec![vec![0.0, 2.0], vec![3.0, 1.0]], vec![4.0, 5.0]).unwrap();
        assert!((x[0] - 1.0).abs() < 1e-15 && (x[1] - 2.0).abs() < 1e-15);
        assert!(solve(vec![vec![1.0, 2.0], vec![2.0, 4.0]], vec![1.0, 1.0]).is_none());
    }
}
