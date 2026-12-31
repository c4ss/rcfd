//! `solver.change_along_wall` (F-1752, ADR 1808): where the momentum equation takes the change of the velocity along a wall from.

use crate::case::{Case, Diagnostic};
use crate::sim::get_s;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;

pub(crate) const KEY: &str = "solver.change_along_wall";

/// Whether the case asks for the wall's own velocity.
pub(crate) fn on(case: &Case) -> bool {
    get_s(case, KEY) == "wall"
}

/// The walls of the case on `geom` when the key is on, none otherwise.
pub(crate) fn walls(case: &Case, geom: &FvGeometry) -> Vec<String> {
    let patches = geom.mesh.patches().iter().filter(|_| on(case));
    let walls = patches.filter(|p| crate::rules::is_wall_patch(case, p));
    walls.map(|p| p.name.clone()).collect()
}

/// The viscous force and its moment about `origin` that the change `along` of the velocity over the offset of each face of `patch`
/// adds to a load without it (ADR 1808 D4), with the kinematic viscosity `nu` of each face.
pub(crate) fn load(
    geom: &FvGeometry,
    patch: &str,
    along: &[Vec3],
    nu: impl Fn(usize) -> f64,
    rho: f64,
    origin: Vec3,
) -> (Vec3, Vec3) {
    let (mut force, mut moment) = (vec3::ZERO, vec3::ZERO);
    let faces = geom.mesh.patch(patch).map(|p| p.faces()).unwrap_or_default();
    for (f, a) in faces.zip(along) {
        let n = geom.normal(f);
        let stress = vec3::add(*a, vec3::scale(n, vec3::dot(n, *a)));
        let df = vec3::scale(stress, rho * nu(f) * vec3::norm(geom.mesh.face_area_vectors()[f]));
        force = vec3::add(force, df);
        let arm = vec3::sub(geom.mesh.face_centres()[f], origin);
        moment = vec3::add(moment, vec3::cross(arm, df));
    }
    (force, moment)
}

pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !on(case) {
        return Vec::new();
    }
    let selected = crate::sim::gradient_selected(case, "momentum");
    let same_term = selected.is_some_and(|o| o.boundary != Default::default());
    let what = if same_term {
        Some("solver.gradient_boundary for the momentum equation, which rules the same term".to_string())
    } else {
        crate::face_velocity_opt::refusal(case)
    };
    let diagnostic = |what| Diagnostic {
        path: KEY.into(),
        line: None,
        message: format!(
            "wall is not available with {what}: it was tried with the steady solver of constant density alone \
             (solver.algorithm = \"simple\" or \"simplec\"; ADR 1808). Leave the key out"
        ),
    };
    what.map(diagnostic).into_iter().collect()
}
