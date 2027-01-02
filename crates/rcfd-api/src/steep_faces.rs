//! The set-up rule SV306 (F-1316, ADR 1393): steady `simplec` with `solver.velocity_correction = "gradient"` can leave its
//! solution on steep faces where the flow of a cell is viscous, or on a mesh that is sheared all over (ADR 0084, ADR 1377).

use crate::residual_growth::STEEP_FACES;
use crate::rules::{RuleDiagnostic, Severity};
use rcfd_core::vec3;
use rcfd_mesh::mesh::Mesh;
use serde_json::json;

/// The key the rule is about.
pub const KEY: &str = "solver.velocity_correction";
/// A steep face with a Reynolds number `U d / nu` below this one is viscous. It lies between the passages that ran away (at
/// most 0.13 on their smallest faces) and the coarse sector that settles (0.61); fitted, then tested on other viscosities.
pub const VISCOUS: f64 = 0.5;
/// Share of steep faces from which on the mesh counts as sheared all over (channel B of ADR 0084; shipped cases: 7 %).
pub const SHARE: f64 = 0.25;

/// The internal faces of [`STEEP_FACES`] degrees or more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SteepFaces {
    /// How many there are, of how many internal faces.
    pub count: usize,
    /// All internal faces.
    pub internal: usize,
    /// How many of the steep ones have a Reynolds number below [`VISCOUS`].
    pub viscous: usize,
    /// Smallest Reynolds number of a steep face; infinite without a speed or a viscosity.
    pub re_min: f64,
    /// Angle of the steepest one, degrees.
    pub angle: f64,
    /// Its centre.
    pub position: [f64; 3],
}

impl SteepFaces {
    /// The steep faces of `mesh` for a flow of the given speed and kinematic viscosity.
    pub fn of(mesh: &Mesh, speed: f64, nu: f64) -> Self {
        Self::above(mesh, speed, nu, STEEP_FACES)
    }

    /// The internal faces of `mesh` of `least` degrees or more, without a flow.
    pub(crate) fn from(mesh: &Mesh, least: f64) -> Self {
        Self::above(mesh, 0.0, 0.0, least)
    }

    fn above(mesh: &Mesh, speed: f64, nu: f64, least: f64) -> Self {
        let n = mesh.n_internal_faces();
        let mut out = SteepFaces {
            count: 0,
            internal: n,
            viscous: 0,
            re_min: f64::INFINITY,
            angle: 0.0,
            position: [0.0; 3],
        };
        let cc = mesh.cell_centres();
        for f in 0..n {
            let d = vec3::sub(cc[mesh.neighbour()[f]], cc[mesh.owner()[f]]);
            let s = mesh.face_area_vectors()[f];
            let cos = vec3::dot(s, d) / (vec3::norm(s) * vec3::norm(d));
            let angle = cos.clamp(-1.0, 1.0).acos().to_degrees();
            if angle.is_nan() || angle < least {
                continue;
            }
            out.count += 1;
            if angle > out.angle {
                (out.angle, out.position) = (angle, mesh.face_centres()[f]);
            }
            if speed > 0.0 && nu > 0.0 {
                let re = speed * vec3::norm(d) / nu;
                out.re_min = out.re_min.min(re);
                out.viscous += usize::from(re < VISCOUS);
            }
        }
        out
    }

    /// True where `simplec` with the gradient correction is at risk.
    pub fn at_risk(&self) -> bool {
        self.viscous > 0 || (self.count > 0 && self.count as f64 >= SHARE * self.internal as f64)
    }

    /// The rule SV306.
    pub fn rule(&self) -> Option<RuleDiagnostic> {
        if !self.at_risk() {
            return None;
        }
        let x = self.position;
        let why = if self.viscous > 0 {
            format!(
                "{} of them lie in cells where the flow is viscous (Reynolds number of the face below {VISCOUS}, smallest {:.2})",
                self.viscous, self.re_min
            )
        } else {
            format!(
                "they are {:.0} % of all",
                100.0 * self.count as f64 / self.internal as f64
            )
        };
        Some(RuleDiagnostic {
            id: "SV306".into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path: KEY.into(),
            message: format!(
                "the mesh has {} internal faces of {STEEP_FACES} degrees non-orthogonality or more, the steepest {:.1} degrees at \
                 ({:.4e}, {:.4e}, {:.4e}), and {why}: there simplec with {KEY} = \"gradient\" can leave its solution, slowly or \
                 within 100 iterations (ADR 0084, ADR 1377). This is a risk, not a prediction. Set {KEY} = \"face_flux\", which \
                 gives the same converged solution",
                self.count, self.angle, x[0], x[1], x[2]
            ),
            fix: Some(json!({"path": KEY, "value": "face_flux"})),
        })
    }
}

/// The closing advice of the steady guard for `simplec` and `simple` with the gradient correction on a mesh with any steep face, in place of
/// lower relaxation factors (ADR 1393, amendment 1).
pub const GUARD_ADVICE: &str = "the mesh has steep faces, where the gradient correction of the velocity can make the pressure \
     swing: set solver.velocity_correction = \"face_flux\" (ADR 0084); a lower solver.alpha_u made this growth faster (ADR 1377); \
     if it still diverges, use a more dissipative convection scheme";

#[cfg(test)]
mod tests {
    use super::*;

    fn faces(count: usize, viscous: usize) -> SteepFaces {
        SteepFaces {
            count,
            internal: 100,
            viscous,
            re_min: 0.2,
            angle: 73.4,
            position: [1.0, 2.0, 3.0],
        }
    }

    #[test]
    fn one_viscous_steep_face_or_a_quarter_of_all_is_a_risk() {
        for (count, viscous, risk) in [(0, 0, false), (24, 0, false), (25, 0, true), (1, 1, true)] {
            assert_eq!(faces(count, viscous).rule().is_some(), risk, "{count} {viscous}");
        }
        let r = faces(24, 3).rule().unwrap();
        assert_eq!((r.id.as_str(), r.path.as_str()), ("SV306", KEY));
        assert_eq!(r.fix, Some(json!({"path": KEY, "value": "face_flux"})));
        for part in [
            "24 internal faces",
            "73.4 degrees",
            "(1.0000e0, 2.0000e0, 3.0000e0)",
            "3 of them",
            "not a prediction",
        ] {
            assert!(r.message.contains(part), "{part}: {}", r.message);
        }
        assert!(faces(25, 0).rule().unwrap().message.contains("25 % of all"));
    }
}
