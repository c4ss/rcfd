//! The pressure slope of a porous zone at an inlet (F-1444, ADR 1582) and at its edges inside the mesh (F-1445, ADR 1588): the key
//! `solver.porous_pressure_gradient` and the set-up rule SV314.

use crate::case::{Case, Diagnostic};
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_s};
use crate::sources::Sources;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::pressure::{pressure_bc, resistance_slopes, PressureBc};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use serde_json::json;

const KEY: &str = "solver.porous_pressure_gradient";
/// The estimated shortfall of the velocity from which on SV314 warns.
const SV314_LEVEL: f64 = 0.05;

pub(crate) fn on(case: &Case) -> bool {
    get_b(case, KEY)
}

/// ADR 1588 D1: the key acts at the edges inside the mesh too.
pub(crate) fn edges(case: &Case) -> rcfd_fv::porous_edge::EdgeRepair {
    if on(case) {
        rcfd_fv::porous_edge::EdgeRepair::Both
    } else {
        rcfd_fv::porous_edge::EdgeRepair::Off
    }
}

/// ADR 1582 D6: the solvers and settings that do not have the slope.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if on(case) {
        refusals(case)
    } else {
        Vec::new()
    }
}

/// What of the case does not go with the key, whether it is on or not.
pub(crate) fn refusals(case: &Case) -> Vec<Diagnostic> {
    let algorithm = get_s(case, "solver.algorithm");
    let mut causes = vec![
        (
            !matches!(algorithm.as_str(), "simple" | "simplec" | "piso" | "pimple"),
            format!("solver.algorithm = \"{algorithm}\""),
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "solver.time_advance = \"fractional_step\"".into(),
        ),
        (
            crate::vd::enabled(case),
            "the variable-density solver (fluid.density)".into(),
        ),
        (crate::vof::enabled(case), "the VOF solver (multiphase.enabled)".into()),
        (
            crate::sim::has_mesh_overset(case),
            "overset meshes ([mesh.overset])".into(),
        ),
        (
            crate::sim::has_mesh_adapt(case),
            "an adapted mesh ([mesh.adapt])".into(),
        ),
        (
            crate::sim::has_mesh_sliding(case),
            "a sliding mesh ([mesh.sliding])".into(),
        ),
        (
            crate::dynmesh::enabled(case),
            "a deforming mesh ([dynamic_mesh])".into(),
        ),
        (
            crate::cosim_case::present(case),
            "a co-simulation participant ([cosim])".into(),
        ),
        (crate::lumped::enabled(case), "lumped components ([components])".into()),
        (
            crate::mixing_run::enabled(case),
            "a mixing plane ([mixing_plane])".into(),
        ),
        (
            get_s(case, "solver.pressure_interpolation") == "body_force_weighted",
            "solver.pressure_interpolation = \"body_force_weighted\"".into(),
        ),
        (
            get_b(case, "solver.consistent_correctors.enabled"),
            "solver.consistent_correctors.enabled = true".into(),
        ),
        (
            get_b(case, "solver.rhie_chow.step_consistent"),
            "solver.rhie_chow.step_consistent = true".into(),
        ),
    ];
    for name in crate::sources::names(case) {
        let kind = get_s(case, &format!("sources.{name}.type"));
        causes.push((
            !matches!(kind.as_str(), "porous" | "mrf"),
            format!("a source of type {kind} (sources.{name}), which sets the wall pressure in its own way"),
        ));
    }
    causes
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, what)| Diagnostic {
            path: KEY.into(),
            line: None,
            message: format!("not available with {what} (ADR 1582)"),
        })
        .collect()
}

/// Add the slopes of the porous zones at the velocity `u` to the pressure conditions of the faces of prescribed velocity.
pub(crate) fn add_slopes(geom: &FvGeometry, sources: &Sources, u: &VectorField, bc: &mut PressureBc) {
    let mut drag = vec![0.0; geom.n_cells()];
    sources.porous_drag(&u.values, &mut drag);
    let slopes = resistance_slopes(geom, &drag, &u.boundary_values(geom), None, bc);
    rcfd_fv::pressure::add_slopes(geom, &slopes, bc);
}

/// The face, of prescribed velocity or at the edge of a porous zone, whose cell the zone slows most without the key.
#[derive(Debug, Clone, PartialEq)]
pub struct SlowInlet {
    /// The estimated shortfall of the velocity in the cell, `(P/2)/(1+P)`.
    pub share: f64,
    /// `P = K h / U`.
    pub p: f64,
    /// The patch of the face; `None` at an edge inside the mesh.
    pub patch: Option<String>,
    /// The centre of the face.
    pub position: Vec3,
}

impl SlowInlet {
    /// The estimate; `None` where no face of prescribed velocity has a porous zone behind it.
    pub(crate) fn of(geom: &FvGeometry, sources: &Sources, u: &VectorField, p: &ScalarField) -> Option<Self> {
        let (mesh, n_int) = (&geom.mesh, geom.n_internal);
        let ub = u.boundary_values(geom);
        // the resistance of each such cell at the prescribed speed
        let bc = pressure_bc(geom, u, p);
        let mut at = u.values.clone();
        for i in (0..ub.len()).filter(|&i| bc.fixed_u[i] && !geom.empty[n_int + i]) {
            at[mesh.owner()[n_int + i]] = ub[i];
        }
        let mut drag = vec![0.0; geom.n_cells()];
        sources.porous_drag(&at, &mut drag);
        let number = |(i, slope): (usize, f64)| {
            let through = vec3::dot(ub[i], geom.normal(n_int + i));
            (i, slope.abs() * 2.0 * geom.dn[i] / through.powi(2))
        };
        let slopes = resistance_slopes(geom, &drag, &ub, None, &bc);
        // a wall that turns has a velocity along the normal of a flat face that is only the mesh's
        let through =
            |&(i, _): &(usize, f64)| vec3::dot(ub[i], geom.normal(n_int + i)).abs() > 1e-3 * vec3::norm(ub[i]);
        let inlets = slopes
            .into_iter()
            .filter(through)
            .map(number)
            .map(|(i, p)| (n_int + i, p, 1.0));
        // ADR 1588 D7: a step of the resistance inside the mesh, `h` twice the way from the face to the centre on the side of
        // the greater resistance; the part of the speed that passes the face counts
        let edges = (0..n_int).filter_map(|f| {
            let (o, n) = (mesh.owner()[f], mesh.neighbour()[f]);
            let step = drag[n] - drag[o];
            if step == 0.0 || geom.empty[f] {
                return None;
            }
            let (w, normal) = (geom.weights[f], geom.normal(f));
            let v = vec3::add(vec3::scale(at[o], w), vec3::scale(at[n], 1.0 - w));
            let passing = vec3::dot(v, normal).abs() / vec3::norm(v);
            let side = if step > 0.0 { w } else { 1.0 - w };
            let h = 2.0 * side * vec3::dot(geom.delta[f], normal).abs();
            (passing > 1e-3).then(|| (f, step.abs() * h / vec3::dot(v, normal).abs(), passing))
        });
        let share = |p: f64, passing: f64| passing * 0.5 * p / (1.0 + p);
        let (f, p, passing) = inlets
            .chain(edges)
            .max_by(|a, b| share(a.1, a.2).total_cmp(&share(b.1, b.2)))?;
        Some(SlowInlet {
            share: share(p, passing),
            p,
            patch: (f >= n_int).then(|| mesh.patch_of_face(f).map_or_else(String::new, |p| p.name.clone())),
            position: mesh.face_centres()[f],
        })
    }

    /// The rule SV314.
    pub fn rule(&self) -> Option<RuleDiagnostic> {
        if self.share.is_nan() || self.share <= SV314_LEVEL {
            return None;
        }
        let x = self.position;
        let place = match &self.patch {
            Some(patch) => format!(
                "a porous zone begins at patch {patch}, where the velocity is prescribed, and the cells beside it"
            ),
            None => {
                "the resistance changes from cell to cell at the edge of a porous zone, and the cells on both sides"
                    .into()
            }
        };
        let slow = if self.patch.is_some() {
            "too slow"
        } else {
            "too slow or too fast"
        };
        Some(RuleDiagnostic {
            id: "SV314".into(),
            severity: Severity::Warning,
            category: "solver".into(),
            path: KEY.into(),
            message: format!(
                "{place} then come out about {:.0} % {slow}, worst at ({:.4e}, {:.4e}, {:.4e}) (an estimate from K h / U = {:.3}; warning level {:.0} %, ADR \
                 1582). The flow rate is right. A finer mesh helps only once K h / U is well below 1. Set {KEY} = true, with \
                 simplec also solver.simplec_boundary_compensation = true",
                100.0 * self.share,
                x[0],
                x[1],
                x[2],
                self.p,
                100.0 * SV314_LEVEL
            ),
            fix: Some(json!({"path": KEY, "value": true})),
        })
    }
}
