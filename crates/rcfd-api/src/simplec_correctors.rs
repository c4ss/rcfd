//! Steady `simplec` with `solver.non_orthogonal_correctors` on slanted cells needs `solver.simplec_non_orthogonal_compensation`
//! (ADR 0050). The set-up rule SV341 and the message at the divergence say so (F-1853, ADR 1909).

use crate::rules::{RuleDiagnostic, Severity};
use crate::steep_faces::SteepFaces;
use rcfd_fv::simple::{Coupling, SimpleSolver};
use serde_json::json;

pub(crate) const KEY: &str = "solver.simplec_non_orthogonal_compensation";

/// The smallest angle at which a run was unstable, degrees (sheared boxes, ADR 0084; leaning bricks grew from 20, ADR 1909).
const SLANTED: f64 = 15.0;

/// The slanted faces of a run with correctors that lacks the key.
pub(crate) fn lacking(s: &SimpleSolver) -> Option<SteepFaces> {
    let x = &s.settings;
    if x.coupling != Coupling::Simplec || x.non_orth_correctors == 0 || x.simplec_non_orth_compensation {
        return None;
    }
    Some(SteepFaces::from(&s.geom.mesh, SLANTED)).filter(|f| f.count > 0)
}

/// D2: the rule SV341.
pub(crate) fn rule(f: &SteepFaces) -> RuleDiagnostic {
    let x = f.position;
    RuleDiagnostic {
        id: "SV341".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: KEY.into(),
        message: format!(
            "simplec with solver.non_orthogonal_correctors above 0 and without {KEY} can diverge on slanted cells: {} of {} internal \
             faces have {SLANTED} degrees non-orthogonality or more, the steepest {:.1} degrees at ({:.4e}, {:.4e}, {:.4e}). This is a \
             risk, not a prediction. Set {KEY} = true (ADR 0050, ADR 1909)",
            f.count, f.internal, f.angle, x[0], x[1], x[2]
        ),
        fix: Some(json!({"path": KEY, "value": true})),
    }
}

/// D1: what the message at the divergence says.
pub(crate) fn hint(f: &SteepFaces) -> String {
    format!(
        "; hint: this SIMPLEC case has solver.non_orthogonal_correctors above 0 on slanted cells (up to {:.0} degrees) and {KEY} is false, \
         which makes such runs diverge; set {KEY} = true (ADR 0050, ADR 1909)",
        f.angle
    )
}
