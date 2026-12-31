//! The set-up rule SV323 and the advice after a divergence (F-1649, ADR 1730): in the variable-density solver `linear_upwind`
//! without a limiter makes the inner iterations grow on very flat cells, with a mesh at rest too.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;
use rcfd_core::vec3;
use rcfd_mesh::mesh::Mesh;

/// The key the rule is about.
pub const KEY: &str = "solver.linear_upwind_limiter";
/// Angle [degrees] between the normal of an internal face and the line between its two cell centres from which on the rule
/// warns: the least at which a run of the sweep of ADR 1730 ended early, rounded down.
pub const LEVEL: f64 = 72.0;

/// The steepest internal face of a mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Steepest {
    /// Its angle, degrees.
    pub angle: f64,
    /// Its centre.
    pub position: [f64; 3],
}

impl Steepest {
    /// The steepest internal face of `mesh`, `None` without one.
    pub fn of(mesh: &Mesh) -> Option<Self> {
        let cc = mesh.cell_centres();
        let mut best: Option<Steepest> = None;
        for f in 0..mesh.n_internal_faces() {
            let d = vec3::sub(cc[mesh.neighbour()[f]], cc[mesh.owner()[f]]);
            let s = mesh.face_area_vectors()[f];
            let angle = vec3::norm(vec3::cross(s, d)).atan2(vec3::dot(s, d)).to_degrees();
            if best.is_none_or(|b| angle > b.angle) {
                let position = mesh.face_centres()[f];
                best = Some(Steepest { angle, position });
            }
        }
        best
    }

    /// The steepest face where a gas of variable density runs `linear_upwind` without a limiter over cells this flat. The
    /// caller knows that the solver is the variable-density one.
    pub(crate) fn at_risk(case: &Case, mesh: &Mesh) -> Option<Self> {
        if get_s(case, "solver.convection") != "linear_upwind" || get_s(case, KEY) != "none" {
            return None;
        }
        Steepest::of(mesh).filter(|s| s.angle >= LEVEL)
    }

    fn place(&self) -> String {
        let x = self.position;
        format!(
            "{:.1} degrees between the normal of a face and the line between its two cell centres, at ({:.4e}, {:.4e}, {:.4e})",
            self.angle, x[0], x[1], x[2]
        )
    }

    /// The rule SV323.
    pub(crate) fn rule(&self) -> RuleDiagnostic {
        RuleDiagnostic {
            id: "SV323".into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path: KEY.into(),
            message: format!(
                "the mesh has very flat cells ({}; notice level {LEVEL}), and solver.convection = \"linear_upwind\" runs without a \
                 limiter: with a gas of variable density the iterations can then grow until the run ends as diverged, with a mesh \
                 at rest too. This is a risk, not a prediction: of 46 runs on such cells in ADR 1730, 16 ended early. {WAYS_OUT} (ADR 1730)",
                self.place()
            ),
            fix: None,
        }
    }

    /// What a divergence message says in place of a smaller time step or more relaxation.
    pub(crate) fn advice(&self) -> String {
        format!(
            "the mesh has very flat cells ({}), where solver.convection = \"linear_upwind\" without a limiter makes the \
             iterations grow; a smaller time step or more relaxation does not cure that. {WAYS_OUT} (ADR 1730)",
            self.place()
        )
    }
}

const WAYS_OUT: &str =
    "Set solver.linear_upwind_limiter = \"barth_jespersen\", or solver.convection = \"tvd_minmod\", or \
                        \"upwind\", which is of first order";
