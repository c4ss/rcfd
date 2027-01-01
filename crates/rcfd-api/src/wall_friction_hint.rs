//! The set-up hint SV327 (F-1751, ADR 1807): a report shows friction on a wall whose cells stand aside of their faces, as tetrahedra
//! do, and by default it is then not the friction that the momentum equation applies.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::get_s;
use crate::wall_opts::{wall_cell_offset, wall_stress};
use rcfd_core::vec3;
use rcfd_fv::sixdof::WallStress;
use rcfd_mesh::mesh::Mesh;

/// The mean of `|way along the wall| / height` of the wall cells from which the hint is given: about 1 on tetrahedra, 0 on bricks and
/// prisms that stand upright.
const ASIDE: f64 = 0.25;

/// How far the cells of `patch` stand aside of their faces: the way from face centre to cell centre along the wall over the one
/// across it, averaged over the area.
fn aside(mesh: &Mesh, patch: &str) -> Option<f64> {
    let (mut sum, mut area) = (0.0, 0.0);
    for f in mesh.patch(patch)?.faces() {
        let s = mesh.face_area_vectors()[f];
        let size = vec3::norm(s);
        let way = vec3::sub(mesh.face_centres()[f], mesh.cell_centres()[mesh.owner()[f]]);
        let across = vec3::dot(way, s) / size;
        let along = (vec3::dot(way, way) - across * across).max(0.0).sqrt();
        if across > 0.0 {
            sum += size * along / across;
            area += size;
        }
    }
    (area > 0.0).then(|| sum / area)
}

/// Whether the report `name` shows friction, and of which patch.
fn friction_on(case: &Case, name: &str) -> Option<String> {
    let of = |key: &str| get_s(case, &format!("reports.{name}.{key}"));
    let shows = matches!(of("type").as_str(), "force" | "force_coefficient") && of("component") != "pressure";
    // a moment report gives the whole moment whatever its component
    (shows || of("type") == "moment").then(|| of("patch"))
}

pub(crate) fn rule(case: &Case, mesh: &Mesh) -> Option<RuleDiagnostic> {
    let set = wall_stress(case) == WallStress::WallVelocity && wall_cell_offset(case);
    // the cases that refuse one of the keys
    let refused = crate::comp::enabled(case)
        || crate::vof::enabled(case)
        || crate::vd::enabled(case)
        || crate::sim::has_mesh_overset(case)
        || crate::sim::gradient_selected(case, "momentum")
            .is_some_and(|o| o.boundary == rcfd_fv::diffusion::BoundaryGradient::Dropped);
    if set || refused {
        return None;
    }
    let mut patches: Vec<String> = Vec::new();
    let mut reports = Vec::new();
    for name in case.tree.names("reports").unwrap_or_default() {
        let Some(patch) = friction_on(case, &name) else {
            continue;
        };
        let wall = mesh.patch(&patch).is_some_and(|p| crate::rules::is_wall_patch(case, p));
        if wall && (patches.contains(&patch) || aside(mesh, &patch).is_some_and(|a| a >= ASIDE)) {
            reports.push(name);
            if !patches.contains(&patch) {
                patches.push(patch);
            }
        }
    }
    (!reports.is_empty()).then(|| RuleDiagnostic {
        id: "SV327".into(),
        severity: Severity::Info,
        category: "output".into(),
        path: "solver.wall_loads".into(),
        message: format!(
            "the cells at the wall {} do not stand straight above their faces, as with tetrahedra. The friction in {} is then not \
             the one that the flow feels: in a straight channel of tetrahedra it came out 1 percent too high in laminar flow and 15 \
             percent with a wall function (ADR 1807). To report the friction that the momentum equation applies, write \
             solver.wall_loads = {{ stress = \"wall_velocity\", cell_offset = \"corrected\" }}. With solver.convection = \
             \"linear_upwind\" the flow stays the same; with a scheme without a gradient, such as \"upwind\", the second key \
             adds a part that the momentum equation leaves out, and the flow changes",
            patches.join(", "),
            reports.iter().map(|r| format!("reports.{r}")).collect::<Vec<_>>().join(", ")
        ),
        fix: None,
    })
}
