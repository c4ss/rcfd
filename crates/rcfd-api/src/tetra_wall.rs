//! The set-up rule SV330 (F-1792, ADR 1848): a wall function that acts on tetrahedra, or on a single layer of cells with tetrahedra
//! behind it, makes the speed of the flow itself wrong. A warning from the mesh and the start state; nothing is solved.

use crate::case::Case;
use crate::rules::{RuleDiagnostic, Severity};
use crate::sim::{get_b, get_f, get_s};
use rcfd_core::vec3;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::mesh::Mesh;

/// The share of a wall's area from which its cells count.
const SHARE: f64 = 0.25;
/// y+ from which the wall function acts: where the viscous and the logarithmic law meet.
const ACTS: f64 = 11.5;
/// The largest speed over the friction speed, for the estimate of y+.
const SPEED_RATIO: f64 = 20.0;

/// What stands at a wall face.
#[derive(Clone, Copy, PartialEq)]
enum Cells {
    /// A tetrahedron.
    Tetrahedra,
    /// Another cell, with a tetrahedron behind it.
    OneLayer,
}

/// The tetrahedra near the wall face `f`, if there are any in its cell or right behind it.
fn at_face(mesh: &Mesh, f: usize) -> Option<Cells> {
    let tetrahedron = |c: usize| mesh.cell_faces(c).len() == 4;
    let (c, s) = (mesh.owner()[f], mesh.face_area_vectors());
    if tetrahedron(c) {
        return Some(Cells::Tetrahedra);
    }
    // the face of the cell that lies most opposite to the wall: its outward normal against that of the wall
    let facing = |g: usize| {
        let out = if mesh.owner()[g] == c { 1.0 } else { -1.0 };
        out * vec3::dot(s[g], s[f]) / vec3::norm(s[g])
    };
    let faces = mesh.cell_faces(c).iter().copied();
    let opposite = faces.min_by(|&a, &b| facing(a).total_cmp(&facing(b)))?;
    if opposite >= mesh.n_internal_faces() {
        return None;
    }
    let (o, n) = (mesh.owner()[opposite], mesh.neighbour()[opposite]);
    tetrahedron(if o == c { n } else { o }).then_some(Cells::OneLayer)
}

/// Whether the turbulence model of the case puts a wall function on its walls.
fn wall_function(case: &Case) -> bool {
    let is = |key: &str, value: &str| get_s(case, key) == value;
    match get_s(case, "turbulence.model").as_str() {
        "k_omega_sst" => is("turbulence.wall_omega", "automatic"),
        "k_epsilon" => !is("turbulence.wall_function", "enhanced"),
        "spalart_allmaras" => !is("turbulence.sa.wall_mode", "resolved"),
        _ => false,
    }
}

pub(crate) fn rule(case: &Case, geom: &FvGeometry, u: &VectorField) -> Option<RuleDiagnostic> {
    if !wall_function(case)
        || get_b(case, "solver.frozen_flow")
        || get_s(case, "solver.convection") != "linear_upwind"
        || crate::upwind_gradient_opt::refusal(case).is_some()
    {
        return None;
    }
    let (mesh, nu) = (&geom.mesh, get_f(case, "physics.nu"));
    let bounds = u.boundary_values(geom);
    let speed = (u.values.iter().chain(&bounds)).fold(0.0, |m: f64, v| m.max(vec3::norm(*v)));
    // the walls of each kind, and the smallest y+ among them
    let found = |kind: Cells| {
        let (mut names, mut least) = (Vec::new(), f64::INFINITY);
        for patch in mesh.patches().iter().filter(|p| crate::rules::is_wall_patch(case, p)) {
            let (mut all, mut area, mut height) = (0.0, 0.0, 0.0);
            for f in patch.faces() {
                let a = mesh.face_area(f);
                all += a;
                if at_face(mesh, f) == Some(kind) {
                    area += a;
                    height += a * geom.dn[f - geom.n_internal];
                }
            }
            let y_plus = speed * (height / area) / (SPEED_RATIO * nu);
            // false for a wall without such cells, where y+ is no number
            if area >= SHARE * all && y_plus >= ACTS {
                names.push(patch.name.clone());
                least = least.min(y_plus);
            }
        }
        (!names.is_empty()).then(|| (names.join(", "), least))
    };
    let key = crate::upwind_gradient_opt::KEY;
    let set = crate::upwind_gradient_opt::on(case);
    let lead = "and the wall function acts there";
    let wrong = "so the speed of the flow itself can be wrong. In a straight test channel the mean speed came out";
    let message = if let Some((walls, y)) = found(Cells::Tetrahedra) {
        let without = if set {
            ""
        } else {
            ", and without that key no run was sound"
        };
        format!(
            "the cells at the wall {walls} are tetrahedra {lead} (y+ about {y:.0}), {wrong} 10 to 28 percent too high with {key} = \
             \"point_neighbours\"{without}. Put layers of prisms on the wall from y+ 1: there it was within 1 percent. A single layer \
             at y+ 30 to 60 is not enough (10 to 17 percent) (ADR 1848)"
        )
    } else {
        let (walls, y) = found(Cells::OneLayer)?;
        let without = if set { "" } else { "; without that key it was not tried" };
        format!(
            "one layer of cells lies between the wall {walls} and tetrahedra, {lead} (y+ about {y:.0}), {wrong} 10 to 17 percent too \
             high with {key} = \"point_neighbours\"{without}. Put more layers on the wall, from y+ 1: there it was within 1 percent \
             (ADR 1848)"
        )
    };
    Some(RuleDiagnostic {
        id: "SV330".into(),
        severity: Severity::Warning,
        category: "solver".into(),
        path: "turbulence.model".into(),
        message,
        fix: None,
    })
}
