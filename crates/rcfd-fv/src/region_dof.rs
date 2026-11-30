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

use crate::sixdof::Integrator;
use rcfd_core::vec3::{self, Vec3};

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
}

fn finite3(v: Vec3) -> bool {
    v.iter().all(|x| x.is_finite())
}

impl DofSystem {
    /// Build the system; every set-up error is refused with a message that names the motion, DOF or connector.
    pub fn new(motions: Vec<MotionSpec>, connectors: Vec<ConnectorSpec>) -> Result<DofSystem, String> {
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
        f.iter().zip(&self.dofs).map(|(f, d)| f / d.inertia).collect()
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
