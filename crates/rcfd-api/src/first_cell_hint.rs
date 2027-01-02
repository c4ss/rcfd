//! The hint SV336 (F-1822, ADR 1878 D2), given on the state at the end of a run: the first cells of `k_omega_sst` lie in the viscous
//! layer, but not low enough for the friction that the equations of the model have.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;
use rcfd_core::vec3;
use rcfd_mesh::mesh::Mesh;

/// The area means of y+ (of the cell centre) for which the hint is given.
const BAND: std::ops::RangeInclusive<f64> = 0.5..=5.0;

/// With `turbulence.second_cell_omega = "viscous"` the hint is given from this y+ on, where the loss comes back (F-1844, ADR 1900).
const BAND_WITH_KEY: std::ops::RangeInclusive<f64> = 1.1..=5.0;

/// `y_plus`: one value per wall face, patch after patch in the order of `walls`.
pub(crate) fn rule(case: &Case, mesh: &Mesh, walls: &[String], y_plus: &[f64]) -> Option<RuleDiagnostic> {
    if get_s(case, "turbulence.model") != "k_omega_sst" {
        return None;
    }
    let keyed = get_s(case, crate::wall_opts::SECOND_KEY) == "viscous";
    let band = if keyed { BAND_WITH_KEY } else { BAND };
    let mut values = y_plus.iter();
    let mut found = Vec::new();
    for patch in walls.iter().filter_map(|w| mesh.patch(w)) {
        let (mut sum, mut area) = (0.0, 0.0);
        for (f, y) in patch.faces().zip(values.by_ref()) {
            let size = vec3::norm(mesh.face_area_vectors()[f]);
            sum += size * y;
            area += size;
        }
        let mean = sum / area;
        if band.contains(&mean) {
            found.push(format!("{} (y+ {mean:.2})", patch.name));
        }
    }
    (!found.is_empty()).then(|| RuleDiagnostic {
        id: "SV336".into(),
        severity: Severity::Info,
        category: "turbulence".into(),
        path: "turbulence.model".into(),
        message: format!(
            "the centres of the first cells lie in the viscous layer, but not close to the wall: {}, mean over the wall. With \
             k_omega_sst friction and heat are then likely too low: against a mesh with the centre at y+ 0.05 the friction was 3.5 to \
             7 percent low with the centre near y+ 0.5 and 5 to 9 percent near y+ 1, on a flat plate, in a channel and in a pipe \
             (ADR 1878). y+ here is that of the centre, half the height of the cell. Thinner first cells raise both, and up to y+ 1.2 \
             turbulence.second_cell_omega = \"viscous\" left 1 to 4 percent of that loss (ADR 1900, steady runs, smooth walls); see \"Height of \
             the first cell\" in the case schema for what to expect",
            found.join(", ")
        ),
        fix: None,
    })
}
