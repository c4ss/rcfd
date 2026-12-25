//! The set-up rule SV313 (F-1419, ADR 1539): steady `simplec` keeps a false flow beside walls that a body force pushes against.
//! The pressure equation needs the wall gradient `r f_n`, `r = rAU/rAtU < 1`, and the cell gradient of `linear` takes the same one.

use crate::rules::{RuleDiagnostic, Severity};
use rcfd_core::vec3;
use rcfd_fv::pressure_interp::PressureInterpolation;
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSolver};
use serde_json::json;

/// The key the rule is about.
pub const KEY: &str = "solver.pressure_interpolation";
/// The estimated false speed over the largest speed from which on the rule warns; that of SV305 (ADR 1385).
pub const SV313_LEVEL: f64 = 0.01;

/// The estimate of [`crate::sim::Simulation::wall_push`].
#[derive(Debug, Clone, PartialEq)]
pub struct WallPush {
    /// The estimated false speed (m/s) of the worst cell.
    pub speed: f64,
    /// What it is compared with (m/s): the largest speed, or `sqrt(|f_n| L)` where all is at rest.
    pub reference: f64,
    /// The flow is at rest.
    pub at_rest: bool,
    /// The patch of the worst face.
    pub patch: String,
    /// The centre of that face.
    pub position: [f64; 3],
    /// The setting of this case that refuses `body_force_weighted`.
    pub refused_by: Option<&'static str>,
}

impl WallPush {
    /// The estimate for the state of `s` with the body force `body` (the driver of `s` is added). `None` where the solver has
    /// no such error or no face of prescribed normal velocity feels the force.
    pub fn of(s: &SimpleSolver, body: Option<&BodyForce>) -> Option<Self> {
        if s.settings.coupling != Coupling::Simplec
            || s.wall_pressure_trapezoid
            || s.pressure_interpolation == PressureInterpolation::BodyForceWeighted
            || (body.is_none() && s.driver.is_none())
        {
            return None;
        }
        let (g, m) = (&s.geom, &s.geom.mesh);
        let (own, sf, n_int) = (m.owner(), m.face_area_vectors(), g.n_internal);
        let pbc = rcfd_fv::pressure::pressure_bc(g, &s.u, &s.p);
        let coeffs = [0, 1, 2].map(|k| s.u.boundary_coeffs(g, k));
        let active: Vec<usize> = (0..3).filter(|&k| g.active[k]).collect();
        // the force along the normal of face `f`, times its area
        let push = |f: usize| {
            body.map_or(0.0, |b| b.face[f])
                + s.driver.as_ref().map_or(0.0, |d| d.accel * vec3::dot(d.dir, sf[f]))
        };
        let mut worst: Option<(f64, usize, f64)> = None;
        for i in 0..pbc.coeffs.len() {
            let f = n_int + i;
            if g.empty[f] || !pbc.fixed_u[i] || pbc.coupled[i].is_some() {
                continue;
            }
            let c = own[f];
            // the unrelaxed diagonal of the momentum equation and the sum of its neighbour coefficients
            let mut diag = s.sink.as_ref().map_or(0.0, |k| k[c] * m.cell_volumes()[c]);
            let mut h1 = 0.0;
            for &e in m.cell_faces(c) {
                if g.empty[e] {
                    continue;
                }
                let nu = s.nu_face.as_ref().map_or(s.settings.nu, |v| v[e]);
                let flux = s.phi[e] - s.conv_flux_offset.as_ref().map_or(0.0, |o| o[e]);
                let out = if own[e] == c { flux } else { -flux };
                diag += out.max(0.0);
                if e < n_int {
                    diag += nu * g.lap_coeff[e];
                    h1 += nu * g.lap_coeff[e] + (-out).max(0.0);
                } else {
                    let grad: f64 = active.iter().map(|&k| -coeffs[k][e - n_int].c).sum();
                    diag += nu * vec3::norm(sf[e]) * grad / active.len() as f64;
                }
            }
            let r = 1.0 - s.settings.alpha_u * h1 / diag;
            let speed = g.dn[i] * push(f).abs() * (1.0 - r) / (diag - h1).max(1e-3 * diag);
            if speed > worst.map_or(0.0, |w| w.0) {
                worst = Some((speed, f, push(f).abs() / vec3::norm(sf[f])));
            }
        }
        let (speed, face, force) = worst?;
        let ub = s.u.boundary_values(g);
        let largest = s.u.values.iter().chain(&ub).map(|v| vec3::norm(*v)).fold(0.0, f64::max);
        let at_rest = largest == 0.0;
        let reference = if at_rest {
            let extent = |k: usize| {
                let (lo, hi) = m.face_centres().iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x[k]), hi.max(x[k]))
                });
                hi - lo
            };
            (force * active.iter().map(|&k| extent(k)).fold(0.0, f64::max)).sqrt()
        } else {
            largest
        };
        Some(WallPush {
            speed,
            reference,
            at_rest,
            patch: m.patch_of_face(face).map_or_else(String::new, |p| p.name.clone()),
            position: m.face_centres()[face],
            refused_by: None,
        })
    }

    /// The rule SV313.
    pub fn rule(&self) -> Option<RuleDiagnostic> {
        let share = self.speed / self.reference;
        if share.is_nan() || share < SV313_LEVEL {
            return None;
        }
        let x = self.position;
        let against = if self.at_rest {
            "of the speed the force could give the fluid (the flow is at rest)"
        } else {
            "of the largest speed"
        };
        let remedy = match self.refused_by {
            None => format!(
                "Set {KEY} = \"body_force_weighted\", with which a fluid at rest stays at rest"
            ),
            Some(by) => format!(
                "{KEY} = \"body_force_weighted\", which removes it, is refused with {by}; solver.algorithm = \"simple\" does not have it"
            ),
        };
        Some(RuleDiagnostic {
            id: "SV313".into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path: KEY.into(),
            message: format!(
                "the body force pushes against patch {} and similar faces, and simplec with {KEY} = \"linear\" or \"skew_corrected\" \
                 then keeps a false flow in the cells beside them: about {:.1e} m/s at ({:.4e}, {:.4e}, {:.4e}), {:.1} % {against} (an \
                 estimate; warning level {} %, ADR 1539). More iterations do not remove it; it falls with the square of the cell \
                 size. {remedy}",
                self.patch,
                self.speed,
                x[0],
                x[1],
                x[2],
                100.0 * share,
                100.0 * SV313_LEVEL
            ),
            fix: self
                .refused_by
                .is_none()
                .then(|| json!({"path": KEY, "value": "body_force_weighted"})),
        })
    }
}
