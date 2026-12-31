//! Boundary-condition framework.
//!
//! Every condition is reduced to implicit coefficients per boundary face:
//! `phi_f = a * phi_P + b` and outward normal gradient
//! `dphi/dn = c * phi_P + d`. Operators use `a, b` for convection and
//! `c, d` for diffusion, so a new condition only has to implement [`Bc`].

use rcfd_core::vec3::Vec3;

/// Implicit face coefficients (see module docs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceCoeffs {
    /// Face value = `a * phi_P + b`.
    pub a: f64,
    /// Explicit part of the face value.
    pub b: f64,
    /// Normal gradient = `c * phi_P + d`.
    pub c: f64,
    /// Explicit part of the normal gradient.
    pub d: f64,
}

impl FaceCoeffs {
    /// Coefficients from a face-value law, with the gradient taken as
    /// `(phi_f - phi_P) / dn`.
    pub fn from_value(a: f64, b: f64, dn: f64) -> Self {
        FaceCoeffs {
            a,
            b,
            c: (a - 1.0) / dn,
            d: b / dn,
        }
    }

    /// Face value for a given cell value.
    pub fn value(&self, phi_p: f64) -> f64 {
        self.a * phi_p + self.b
    }

    /// Normal gradient for a given cell value.
    pub fn gradient(&self, phi_p: f64) -> f64 {
        self.c * phi_p + self.d
    }
}

/// Takes a coefficient `a` that is zero but for rounding, below 1e-12, as zero: the bound of `pressure_bc`. On a symmetry plane
/// normal to an axis `a = 1 - n_k^2` is 0 or 1e-16 by the last bit of the face area, which depends on where the loop of the
/// face starts, and `laplacian` treats a face as one of fixed value only where `a` is 0 (ADR 1297, ADR 1353).
pub fn round_fixed_values(bc: &mut [FaceCoeffs]) {
    for c in bc.iter_mut().filter(|c| c.a.abs() < 1e-12) {
        c.a = 0.0;
    }
}

/// Information a condition may use when producing coefficients.
#[derive(Debug, Clone, Copy)]
pub struct BcCtx {
    /// Outward unit normal.
    pub normal: Vec3,
    /// Normal distance from the owner cell centre to the face.
    pub dn: f64,
    /// Index of the face inside its patch.
    pub local_face: usize,
    /// Current (lagged) owner cell value; scalars use component 0.
    pub cell_value: Vec3,
    /// For coupled patches: partner cell value and its normal distance.
    pub partner: Option<(Vec3, f64)>,
    /// True when the field is a vector (affects symmetry handling).
    pub is_vector: bool,
}

/// A boundary condition on one patch.
pub trait Bc: Send + Sync + std::fmt::Debug {
    /// Short type name.
    fn type_name(&self) -> &'static str;
    /// Coefficients for component `comp` (0 for scalars).
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs;
    /// Faces of this condition are excluded from all operators (2D reduction).
    fn is_empty(&self) -> bool {
        false
    }
    /// The condition couples to the periodic partner patch.
    fn is_coupled(&self) -> bool {
        false
    }
    /// The condition for a patch of other faces, whose face `i` takes the data of face `from[i]` (F-1509, ADR 1673); `None`
    /// if the condition holds nothing per face and stays as it is.
    fn on_faces(&self, _from: &[usize]) -> Option<Box<dyn Bc>> {
        None
    }
    /// Clone into a box.
    fn clone_box(&self) -> Box<dyn Bc>;
}

impl Clone for Box<dyn Bc> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

/// Uniform or per-face prescribed values.
#[derive(Debug, Clone, PartialEq)]
pub enum Profile {
    /// One value on every face.
    Uniform(Vec3),
    /// One value per face of the patch.
    PerFace(Vec<Vec3>),
}

impl Profile {
    /// Scalar uniform profile.
    pub fn scalar(v: f64) -> Self {
        Profile::Uniform([v, 0.0, 0.0])
    }

    fn get(&self, i: usize) -> Vec3 {
        match self {
            Profile::Uniform(v) => *v,
            Profile::PerFace(v) => v[i],
        }
    }

    /// The profile for a patch whose face `i` takes the value of face `from[i]`.
    fn on_faces(&self, from: &[usize]) -> Profile {
        match self {
            Profile::Uniform(v) => Profile::Uniform(*v),
            Profile::PerFace(v) => Profile::PerFace(from.iter().map(|&i| v[i]).collect()),
        }
    }
}

/// Tangential part `u - (u . S_f / |S_f|^2) S_f` of the wall velocity of every face (ADR 0072): the face flux `u . S_f` of the
/// result vanishes to round-off. The wall flux of a fixed-velocity face is `u_b . S_f`, so a wall that is a surface of revolution
/// moving in itself, but is represented by flat or warped facets, carries a flux through every facet whose normal is not exactly
/// perpendicular to its velocity; the projection restores the impermeability of the true wall. Valid only for a wall that is
/// invariant under its own motion (a surface of revolution rotating about its axis, a plane translating in itself); it is wrong
/// for a wall whose normal motion is real. Returns the projected velocities and the largest removed normal fraction
/// `|u . n| / |u|` (0 for a zero velocity). `u` and `sf` are given per face, in the same order.
pub fn tangential_projection(u: &[Vec3], sf: &[Vec3]) -> (Vec<Vec3>, f64) {
    let mut worst: f64 = 0.0;
    let out = u
        .iter()
        .zip(sf)
        .map(|(v, s)| {
            let s2 = s[0] * s[0] + s[1] * s[1] + s[2] * s[2];
            if s2.is_nan() || s2 <= 0.0 {
                return *v;
            }
            let un = v[0] * s[0] + v[1] * s[1] + v[2] * s[2];
            let mag = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if mag > 0.0 {
                worst = worst.max(un.abs() / (mag * s2.sqrt()));
            }
            let a = un / s2;
            [v[0] - a * s[0], v[1] - a * s[1], v[2] - a * s[2]]
        })
        .collect();
    (out, worst)
}

/// Dirichlet condition.
#[derive(Debug, Clone)]
pub struct FixedValue(pub Profile);

impl FixedValue {
    /// Uniform scalar value.
    pub fn scalar(v: f64) -> Self {
        FixedValue(Profile::scalar(v))
    }
    /// Uniform vector value.
    pub fn vector(v: Vec3) -> Self {
        FixedValue(Profile::Uniform(v))
    }
}

impl Bc for FixedValue {
    fn type_name(&self) -> &'static str {
        "fixedValue"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        FaceCoeffs::from_value(0.0, self.0.get(ctx.local_face)[comp], ctx.dn)
    }
    fn on_faces(&self, from: &[usize]) -> Option<Box<dyn Bc>> {
        Some(Box::new(FixedValue(self.0.on_faces(from))))
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

/// Homogeneous Neumann condition.
#[derive(Debug, Clone, Copy)]
pub struct ZeroGradient;

impl Bc for ZeroGradient {
    fn type_name(&self) -> &'static str {
        "zeroGradient"
    }
    fn coeffs(&self, _: &BcCtx, _: usize) -> FaceCoeffs {
        FaceCoeffs {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 0.0,
        }
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(*self)
    }
}

/// Prescribed outward normal gradient.
#[derive(Debug, Clone)]
pub struct FixedGradient(pub Profile);

impl Bc for FixedGradient {
    fn type_name(&self) -> &'static str {
        "fixedGradient"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        let g = self.0.get(ctx.local_face)[comp];
        FaceCoeffs {
            a: 1.0,
            b: g * ctx.dn,
            c: 0.0,
            d: g,
        }
    }
    fn on_faces(&self, from: &[usize]) -> Option<Box<dyn Bc>> {
        Some(Box::new(FixedGradient(self.0.on_faces(from))))
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

/// Blend of Dirichlet and Neumann: `phi_f = f * ref + (1-f) (phi_P + grad * dn)`.
/// `fraction = 1` is fixed value, `0` is fixed gradient.
#[derive(Debug, Clone, Copy)]
pub struct Mixed {
    /// Reference value.
    pub value: f64,
    /// Reference normal gradient.
    pub gradient: f64,
    /// Value fraction in `[0, 1]`.
    pub fraction: f64,
}

impl Bc for Mixed {
    fn type_name(&self) -> &'static str {
        "mixed"
    }
    fn coeffs(&self, ctx: &BcCtx, _: usize) -> FaceCoeffs {
        let f = self.fraction;
        FaceCoeffs::from_value(1.0 - f, f * self.value + (1.0 - f) * self.gradient * ctx.dn, ctx.dn)
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(*self)
    }
}

/// Symmetry plane: zero normal gradient for scalars; for vectors the normal
/// component vanishes and tangential components have zero gradient. The
/// cross-component coupling is treated explicitly with the lagged cell value.
#[derive(Debug, Clone, Copy)]
pub struct Symmetry;

impl Bc for Symmetry {
    fn type_name(&self) -> &'static str {
        "symmetry"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        if !ctx.is_vector {
            return ZeroGradient.coeffs(ctx, comp);
        }
        let n = ctx.normal;
        let others: f64 = (0..3).filter(|&j| j != comp).map(|j| n[j] * ctx.cell_value[j]).sum();
        FaceCoeffs::from_value(1.0 - n[comp] * n[comp], -n[comp] * others, ctx.dn)
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(*self)
    }
}

/// Law of the tangential velocity on an impermeable boundary face of [`SlipWall`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlipLaw {
    /// Specified tangential traction: `du_t/dn_out` equals the per-face kinematic stress `tau/mu` of
    /// [`SlipWall::stress`].
    Shear,
    /// Navier slip with slip length `l` relative to the wall velocity: `u_t - u_w,t = l du_t/dn_in`, discretely
    /// `u_f,t = (l u_P,t + dn u_w,t)/(dn + l)`. `l = 0` is no-slip, `l -> infinity` a symmetry plane.
    Navier(f64),
}

/// Impermeable boundary with a tangential law (specified shear, Navier slip, thermocapillary stress once the stress
/// profile is filled in by the caller). The normal velocity component is zero; the cross coupling of the
/// tangential projection is treated explicitly with the lagged cell value, like [`Symmetry`] (ADR 0016).
#[derive(Debug, Clone)]
pub struct SlipWall {
    /// Tangential law.
    pub law: SlipLaw,
    /// Wall velocity per face (its normal part is projected out).
    pub wall_velocity: Profile,
    /// Kinematic outward-normal velocity gradient `tau/mu` per face (used by [`SlipLaw::Shear`]).
    pub stress: Profile,
}

impl Bc for SlipWall {
    fn type_name(&self) -> &'static str {
        match self.law {
            SlipLaw::Shear => "shear",
            SlipLaw::Navier(_) => "partialSlip",
        }
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        if !ctx.is_vector {
            return ZeroGradient.coeffs(ctx, comp);
        }
        let n = ctx.normal;
        let tangential = |v: Vec3| {
            let vn = n[0] * v[0] + n[1] * v[1] + n[2] * v[2];
            [v[0] - n[0] * vn, v[1] - n[1] * vn, v[2] - n[2] * vn]
        };
        let (kappa, g) = match self.law {
            SlipLaw::Shear => {
                let t = tangential(self.stress.get(ctx.local_face));
                (1.0, [ctx.dn * t[0], ctx.dn * t[1], ctx.dn * t[2]])
            }
            SlipLaw::Navier(l) => {
                let w = tangential(self.wall_velocity.get(ctx.local_face));
                let k = l / (ctx.dn + l);
                let f = ctx.dn / (ctx.dn + l);
                (k, [f * w[0], f * w[1], f * w[2]])
            }
        };
        let others: f64 = (0..3).filter(|&j| j != comp).map(|j| n[j] * ctx.cell_value[j]).sum();
        FaceCoeffs::from_value(
            kappa * (1.0 - n[comp] * n[comp]),
            -kappa * n[comp] * others + g[comp],
            ctx.dn,
        )
    }
    fn on_faces(&self, from: &[usize]) -> Option<Box<dyn Bc>> {
        Some(Box::new(SlipWall {
            law: self.law,
            wall_velocity: self.wall_velocity.on_faces(from),
            stress: self.stress.on_faces(from),
        }))
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

/// Velocity condition with a prescribed flow direction (ADR 0022): the face-normal flux component is zero
/// gradient, the direction of the face velocity is `dir` (the face normal when `None`) and a tangential velocity `t`
/// (swirl) is added: `u_f = e (n.u_P)/(n.e) + t`. With `dir = None` this is `u_f = n (n.u_P)`, the usual
/// "backflow normal to the boundary" condition. The cross coupling uses the lagged cell value, like [`Symmetry`].
#[derive(Debug, Clone)]
pub struct Directed {
    /// Flow direction (any non-zero length); `None` = the face normal.
    pub dir: Option<Vec3>,
    /// Tangential velocity per face (its normal part must vanish).
    pub tangential: Profile,
}

impl Bc for Directed {
    fn type_name(&self) -> &'static str {
        "directed"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        if !ctx.is_vector {
            return ZeroGradient.coeffs(ctx, comp);
        }
        let n = ctx.normal;
        let e = self.dir.map_or(n, rcfd_core::vec3::unit);
        let nd = n[0] * e[0] + n[1] * e[1] + n[2] * e[2];
        let t = self.tangential.get(ctx.local_face);
        let others: f64 = (0..3).filter(|&j| j != comp).map(|j| n[j] * ctx.cell_value[j]).sum();
        FaceCoeffs::from_value(e[comp] * n[comp] / nd, e[comp] * others / nd + t[comp], ctx.dn)
    }
    fn on_faces(&self, from: &[usize]) -> Option<Box<dyn Bc>> {
        Some(Box::new(Directed {
            dir: self.dir,
            tangential: self.tangential.on_faces(from),
        }))
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

/// Per-face choice between two conditions (ADR 0022: backflow handling). `mask[local_face]` true selects `on`.
#[derive(Debug, Clone)]
pub struct Switched {
    /// One flag per face of the patch.
    pub mask: Vec<bool>,
    /// Condition on flagged faces.
    pub on: Box<dyn Bc>,
    /// Condition on the other faces.
    pub off: Box<dyn Bc>,
}

impl Bc for Switched {
    fn type_name(&self) -> &'static str {
        "switched"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        if self.mask[ctx.local_face] {
            self.on.coeffs(ctx, comp)
        } else {
            self.off.coeffs(ctx, comp)
        }
    }
    fn on_faces(&self, from: &[usize]) -> Option<Box<dyn Bc>> {
        let part = |b: &dyn Bc| b.on_faces(from).unwrap_or_else(|| b.clone_box());
        Some(Box::new(Switched {
            mask: from.iter().map(|&i| self.mask[i]).collect(),
            on: part(self.on.as_ref()),
            off: part(self.off.as_ref()),
        }))
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

/// Patch removed from the discretisation (2D reduction).
#[derive(Debug, Clone, Copy)]
pub struct Empty;

impl Bc for Empty {
    fn type_name(&self) -> &'static str {
        "empty"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        ZeroGradient.coeffs(ctx, comp)
    }
    fn is_empty(&self) -> bool {
        true
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(*self)
    }
}

/// Far-field condition that switches on the flow direction relative to a
/// reference velocity `u_ref`: where `n . u_ref < 0` (inflow) the face is
/// fixed to `value` when `fixed_on_inflow` and zero-gradient otherwise;
/// on outflow faces the roles swap. Use `fixed_on_inflow = true` for the
/// velocity and `false` for the pressure of a free-stream boundary.
#[derive(Debug, Clone, Copy)]
pub struct Freestream {
    /// Reference (free-stream) velocity defining inflow and outflow.
    pub u_ref: Vec3,
    /// Prescribed value (vector for velocity, first component for scalars).
    pub value: Vec3,
    /// Fix the value on inflow faces (true) or on outflow faces (false).
    pub fixed_on_inflow: bool,
}

impl Bc for Freestream {
    fn type_name(&self) -> &'static str {
        "freestream"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        let inflow =
            ctx.normal[0] * self.u_ref[0] + ctx.normal[1] * self.u_ref[1] + ctx.normal[2] * self.u_ref[2] < 0.0;
        if inflow == self.fixed_on_inflow {
            FaceCoeffs::from_value(0.0, self.value[comp], ctx.dn)
        } else {
            FaceCoeffs::from_value(1.0, 0.0, ctx.dn)
        }
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(*self)
    }
}

/// Translational periodicity. The face value is the distance-weighted mean
/// of the owner and partner cell values; the partner value is lagged
/// (taken from the current field), so steady problems converge through the
/// outer iterations.
#[derive(Debug, Clone, Copy)]
pub struct Periodic;

impl Bc for Periodic {
    fn type_name(&self) -> &'static str {
        "periodic"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        let (q, dnq) = ctx.partner.expect("periodic condition needs a partner value");
        let span = ctx.dn + dnq;
        let w = dnq / span;
        FaceCoeffs {
            a: w,
            b: (1.0 - w) * q[comp],
            c: -1.0 / span,
            d: q[comp] / span,
        }
    }
    fn is_coupled(&self) -> bool {
        true
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(*self)
    }
}

/// The velocity condition of a plane between two frames of reference (F-1484, ADR 1612 D3): a [`Periodic`] pair whose
/// partner value is first brought into the frame of the reader.
#[derive(Debug, Clone)]
pub struct FrameChange {
    /// What is added to the velocity of the partner cell, per face of the patch.
    pub shift: std::sync::Arc<Vec<Vec3>>,
}

impl Bc for FrameChange {
    fn type_name(&self) -> &'static str {
        "frameChange"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        let (mut q, dn) = ctx.partner.expect("a frame change needs a partner value");
        q[comp] += self.shift[ctx.local_face][comp];
        let partner = Some((q, dn));
        Periodic.coeffs(&BcCtx { partner, ..*ctx }, comp)
    }
    fn is_coupled(&self) -> bool {
        true
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> BcCtx {
        BcCtx {
            normal: [1.0, 0.0, 0.0],
            dn: 0.1,
            local_face: 1,
            cell_value: [2.0, 3.0, 0.0],
            partner: None,
            is_vector: false,
        }
    }

    #[test]
    fn fixed_value() {
        let c = FixedValue(Profile::PerFace(vec![[1.0, 0.0, 0.0], [5.0, 0.0, 0.0]])).coeffs(&ctx(), 0);
        assert_eq!(c.value(2.0), 5.0);
        assert!((c.gradient(2.0) - (5.0 - 2.0) / 0.1).abs() < 1e-12);
    }

    #[test]
    fn zero_and_fixed_gradient() {
        let z = ZeroGradient.coeffs(&ctx(), 0);
        assert_eq!((z.value(2.0), z.gradient(2.0)), (2.0, 0.0));
        let g = FixedGradient(Profile::scalar(4.0)).coeffs(&ctx(), 0);
        assert!((g.value(2.0) - 2.4).abs() < 1e-12);
        assert_eq!(g.gradient(2.0), 4.0);
    }

    #[test]
    fn mixed_limits_and_consistency() {
        let m = |f| {
            Mixed {
                value: 7.0,
                gradient: 3.0,
                fraction: f,
            }
            .coeffs(&ctx(), 0)
        };
        assert!((m(1.0).value(2.0) - 7.0).abs() < 1e-12);
        assert!((m(0.0).value(2.0) - (2.0 + 3.0 * 0.1)).abs() < 1e-12);
        let h = m(0.5);
        // gradient is consistent with the face value
        assert!((h.gradient(2.0) - (h.value(2.0) - 2.0) / 0.1).abs() < 1e-12);
    }

    #[test]
    fn symmetry_scalar_and_vector() {
        let s = Symmetry.coeffs(&ctx(), 0);
        assert_eq!(s.value(2.0), 2.0);
        // vector: u = (2,3,0), n = x -> face velocity (0,3,0)
        let v = BcCtx {
            is_vector: true,
            ..ctx()
        };
        let fx = Symmetry.coeffs(&v, 0);
        let fy = Symmetry.coeffs(&v, 1);
        assert!((fx.value(2.0)).abs() < 1e-12);
        assert!((fy.value(3.0) - 3.0).abs() < 1e-12);
        // oblique normal: face value must be tangential
        let n = [0.6, 0.8, 0.0];
        let o = BcCtx {
            normal: n,
            is_vector: true,
            ..ctx()
        };
        let u = o.cell_value;
        let uf: Vec<f64> = (0..3).map(|k| Symmetry.coeffs(&o, k).value(u[k])).collect();
        assert!((uf[0] * n[0] + uf[1] * n[1]).abs() < 1e-12);
    }

    #[test]
    fn periodic_and_empty() {
        let c = BcCtx {
            partner: Some(([6.0, 0.0, 0.0], 0.3)),
            ..ctx()
        };
        let p = Periodic.coeffs(&c, 0);
        // weights 0.3/0.4 for owner, 0.1/0.4 for partner
        assert!((p.value(2.0) - (0.75 * 2.0 + 0.25 * 6.0)).abs() < 1e-12);
        assert!((p.gradient(2.0) - (6.0 - 2.0) / 0.4).abs() < 1e-12);
        assert!(Periodic.is_coupled() && Empty.is_empty() && !ZeroGradient.is_empty());
    }

    #[test]
    fn custom_condition_via_trait() {
        #[derive(Debug, Clone)]
        struct Robin;
        impl Bc for Robin {
            fn type_name(&self) -> &'static str {
                "robin"
            }
            fn coeffs(&self, ctx: &BcCtx, _: usize) -> FaceCoeffs {
                FaceCoeffs::from_value(0.25, 1.0, ctx.dn)
            }
            fn clone_box(&self) -> Box<dyn Bc> {
                Box::new(self.clone())
            }
        }
        let b: Box<dyn Bc> = Box::new(Robin);
        let b2 = b.clone();
        assert_eq!(b2.coeffs(&ctx(), 0).value(4.0), 2.0);
    }

    fn vctx(normal: Vec3, u: Vec3) -> BcCtx {
        BcCtx {
            normal,
            dn: 0.1,
            local_face: 0,
            cell_value: u,
            partner: None,
            is_vector: true,
        }
    }

    fn face_u(bc: &dyn Bc, c: &BcCtx) -> Vec3 {
        [0, 1, 2].map(|k| bc.coeffs(c, k).value(c.cell_value[k]))
    }

    #[test]
    fn slip_wall_laws() {
        // oblique normal, so the cross coupling is exercised
        let s = 1.0 / 2.0_f64.sqrt();
        let c = vctx([s, s, 0.0], [1.0, 0.5, 0.2]);
        let w = Profile::Uniform([-0.3, 0.3, 0.7]); // normal part (0) removed by the projection
        let slip = |l: f64| SlipWall {
            law: SlipLaw::Navier(l),
            wall_velocity: w.clone(),
            stress: Profile::Uniform([0.0; 3]),
        };
        // no normal velocity for any law
        for l in [0.0, 0.3, 1e9] {
            let u = face_u(&slip(l), &c);
            assert!((u[0] * s + u[1] * s).abs() < 1e-12, "{l}: {u:?}");
        }
        // l = 0 is the wall velocity, l -> infinity the symmetry plane
        let u0 = face_u(&slip(0.0), &c);
        assert!(
            [0, 1, 2].iter().all(|&k| (u0[k] - [-0.3, 0.3, 0.7][k]).abs() < 1e-12),
            "{u0:?}"
        );
        let (ui, us) = (face_u(&slip(1e12), &c), face_u(&Symmetry, &c));
        assert!([0, 1, 2].iter().all(|&k| (ui[k] - us[k]).abs() < 1e-9), "{ui:?} {us:?}");
        // shear: tangential face value u_t + dn * tau_t/mu, tangential traction only
        let sh = SlipWall {
            law: SlipLaw::Shear,
            wall_velocity: Profile::Uniform([0.0; 3]),
            stress: Profile::Uniform([2.0, -2.0, 5.0]),
        };
        let u = face_u(&sh, &c);
        let un = u[0] * s + u[1] * s;
        assert!(un.abs() < 1e-12);
        // z component: u_z + dn * 5
        assert!((u[2] - (0.2 + 0.1 * 5.0)).abs() < 1e-12);
    }
}
