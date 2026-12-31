//! The sponge layers of the compressible solver in the case file (F-330, ADR 1429 D3): `sponge_form`, `sponge_thickness` and
//! `sponge_reflection` of a boundary put the layer of ADR 0237 in front of that patch.

use crate::case::{Case, Diagnostic};
use crate::comp::{diag, patch_normal, state_of};
use crate::sim::{get_f, get_s};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::Gas;
use rcfd_fv::sponge::{rate_max_for_reflection, Sponge, SpongeForm, SpongeFrame, SpongeLayer};
use rcfd_fv::FvGeometry;

/// Exponent of the profile of the damping rate (ADR 0237 DR5).
const EXPONENT: f64 = 2.0;

/// Largest sine of the angle between two directions that count as one, and largest distance of a face centre from the plane
/// of its patch as a fraction of the patch's size.
const PLANAR: f64 = 1e-6;

fn key(patch: &str, name: &str) -> String {
    format!("boundaries.{patch}.{name}")
}

/// The boundaries with a sponge.
fn sponged(case: &Case, names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|n| get_s(case, &key(n, "sponge_form")) != "none")
        .cloned()
        .collect()
}

/// The checks that need no mesh, for a case of the compressible solver.
pub(crate) fn check(case: &Case, names: &[String], out: &mut Vec<Diagnostic>) {
    for n in names {
        let p = key(n, "sponge_thickness");
        if get_s(case, &key(n, "sponge_form")) == "none" && get_f(case, &p) != 0.0 {
            out.push(diag(
                &p,
                "sponge_thickness needs sponge_form = \"plain\" or \"matched\"",
            ));
        }
    }
    for n in names {
        let p = key(n, "sponge_frame");
        if get_s(case, &key(n, "sponge_form")) == "none" && get_s(case, &p) != "static" {
            out.push(diag(&p, "sponge_frame needs sponge_form = \"plain\" or \"matched\""));
        }
    }
    let on = sponged(case, names);
    for n in &on {
        let form = key(n, "sponge_form");
        let p = key(n, "sponge_thickness");
        let l = get_f(case, &p);
        if !(l.is_finite() && l > 0.0) {
            out.push(diag(
                &p,
                format!("a sponge layer needs a positive thickness [m], got {l}"),
            ));
        }
        let p = key(n, "sponge_reflection");
        let r = get_f(case, &p);
        if !(r > 0.0 && r < 1.0) {
            out.push(diag(&p, format!("sponge_reflection must lie between 0 and 1, got {r}")));
        }
        if get_s(case, "compressible.initial.mode") == "riemann" {
            out.push(diag(
                &form,
                "a sponge layer relaxes to one ambient state, compressible.initial.left: not available with compressible.initial.mode = \"riemann\"",
            ));
        }
        if get_s(case, &form) == "matched" && state_of(case, "left").u != [0.0; 3] {
            out.push(diag(
                &form,
                "the matched layer needs an ambient gas at rest (compressible.initial.left.velocity = 0); use sponge_form = \"plain\"",
            ));
        }
        if get_s(case, &form) != get_s(case, &key(&on[0], "sponge_form")) {
            out.push(diag(
                &form,
                format!("all sponge layers of a case need one form; '{}' has another", on[0]),
            ));
        }
        let p = key(n, "sponge_frame");
        check_frame(
            case,
            &p,
            &form,
            "a sponge layer is not available on a moving mesh (dynamic_mesh) with sponge_frame = \"static\"; sponge_frame = \"mesh\" moves the layer with the mesh",
            out,
        );
        if get_s(case, &p) != get_s(case, &key(&on[0], "sponge_frame")) {
            out.push(diag(
                &p,
                format!("all sponge layers of a case need one frame; '{}' has another", on[0]),
            ));
        }
    }
}

/// The frame `at` of a sponge or a wall on a moving mesh (F-1354, ADR 1432 D2, D3): the default is an error at `owner`, and
/// a mesh that is replaced during the run is one at `at`.
pub(crate) fn check_frame(case: &Case, at: &str, owner: &str, refused: &str, out: &mut Vec<Diagnostic>) {
    if !crate::dynmesh::enabled(case) {
        return;
    }
    let deformation = get_s(case, "dynamic_mesh.deformation");
    if get_s(case, at) == "static" {
        out.push(diag(owner, refused));
    } else if matches!(deformation.as_str(), "layering" | "remeshing") {
        out.push(diag(
            at,
            format!("not available with dynamic_mesh.deformation = \"{deformation}\", which replaces the mesh (ADR 0265 DR7)"),
        ));
    }
}

/// The boundaries whose matched sponge layer turns with the mesh (F-1368, ADR 1452 D2): the prescribed motion has a rotation
/// angle that is not a plain number, and it moves the patch.
pub(crate) fn turning_matched(case: &Case) -> Vec<String> {
    let angle = get_s(case, "dynamic_mesh.rotation_angle_expression");
    let turns = !angle.trim().is_empty() && angle.trim().parse::<f64>().is_err();
    if !(turns && crate::dynmesh::enabled(case) && get_s(case, "solver.algorithm") == "compressible") {
        return Vec::new();
    }
    let moving = crate::dynmesh::strings(case, "dynamic_mesh.moving_patches");
    let deformation = get_s(case, "dynamic_mesh.deformation");
    sponged(case, &case.tree.names("boundaries").unwrap_or_default())
        .into_iter()
        .filter(|n| get_s(case, &key(n, "sponge_form")) == "matched")
        .filter(|n| deformation == "rigid" || (deformation == "smoothing" && moving.contains(n)))
        .collect()
}

/// [`turning_matched`] for the walls with motions of their own (F-1554, ADR 1662).
pub(crate) fn turning_matched_walls(case: &Case) -> Vec<String> {
    if !(crate::dynmesh::enabled(case) && get_s(case, "solver.algorithm") == "compressible") {
        return Vec::new();
    }
    let mut turning = Vec::new();
    for n in crate::dynmesh::wall_motions(case) {
        let at = format!("{}.{n}", crate::dynmesh::WALL_MOTIONS);
        let angle = get_s(case, &format!("{at}.rotation_angle_expression"));
        if !angle.trim().is_empty() && angle.trim().parse::<f64>().is_err() {
            turning.extend(crate::dynmesh::strings(case, &format!("{at}.patches")));
        }
    }
    sponged(case, &case.tree.names("boundaries").unwrap_or_default())
        .into_iter()
        .filter(|n| get_s(case, &key(n, "sponge_form")) == "matched" && turning.contains(n))
        .collect()
}

/// The frame of the sponge layers of the case.
pub(crate) fn frame(case: &Case, names: &[String]) -> SpongeFrame {
    let frame = sponged(case, names)
        .first()
        .map(|n| get_s(case, &key(n, "sponge_frame")));
    match frame.as_deref() {
        Some("mesh") => SpongeFrame::AttachedToMesh,
        Some("mesh_lab_memory") => SpongeFrame::AttachedWithLabMemory,
        _ => SpongeFrame::StaticMesh,
    }
}

/// The sponge of the case on its mesh; `None` without one.
pub(crate) fn build(case: &Case, geom: &FvGeometry, gas: Gas) -> Result<Option<Sponge>, Vec<Diagnostic>> {
    let names: Vec<String> = sponged(case, &case.tree.names("boundaries").unwrap_or_default())
        .into_iter()
        // unknown patch names are reported by the caller of `CompState::new`
        .filter(|n| geom.mesh.patches().iter().any(|p| p.name == *n))
        .collect();
    let reference = state_of(case, "left");
    let mut rate = vec![0.0f64; geom.n_cells()];
    let mut first: Option<Vec3> = None;
    let mut matched = false;
    for n in &names {
        let form = key(n, "sponge_form");
        let thickness = get_f(case, &key(n, "sponge_thickness"));
        let (normal, on_plane) = plane_of(geom, n).map_err(|e| vec![diag(&form, e)])?;
        matched = get_s(case, &form) == "matched";
        match first {
            Some(m) if matched && vec3::norm(vec3::cross(m, normal)) > PLANAR => {
                return Err(vec![diag(
                    &form,
                    format!(
                        "matched layers need parallel patches; '{n}' is not parallel to '{}' (sponge_form = \"plain\" is not limited)",
                        names[0]
                    ),
                )]);
            }
            Some(_) => {}
            None => first = Some(normal),
        }
        let at = |e: rcfd_core::Error| vec![diag(&key(n, "sponge_thickness"), e.to_string())];
        let layer = SpongeLayer {
            origin: vec3::sub(on_plane, vec3::scale(normal, thickness)),
            normal,
            thickness,
            rate_max: rate_max_for_reflection(
                thickness,
                reference.sound_speed(gas),
                get_f(case, &key(n, "sponge_reflection")),
                EXPONENT,
            )
            .map_err(at)?,
            exponent: EXPONENT,
        };
        let r = layer.rates(geom).map_err(at)?;
        if r.iter().all(|&r| r == 0.0) {
            return Err(vec![diag(
                &key(n, "sponge_thickness"),
                format!("the sponge layer of {thickness} m holds no cell centre; it needs about 20 cells"),
            )]);
        }
        for (a, b) in rate.iter_mut().zip(&r) {
            *a = a.max(*b);
        }
        if rate.iter().all(|&r| r > 0.0) {
            return Err(vec![diag(
                &key(n, "sponge_thickness"),
                format!("the sponge layer of {thickness} m leaves no cell of the mesh outside the layers"),
            )]);
        }
    }
    Ok(first.map(|normal| Sponge {
        reference,
        rate,
        form: if matched {
            SpongeForm::Matched { normal }
        } else {
            SpongeForm::Plain
        },
    }))
}

/// The unit normal of a planar patch, outward, and a point on it.
fn plane_of(geom: &FvGeometry, patch: &str) -> Result<(Vec3, Vec3), String> {
    let mesh = &geom.mesh;
    let (sf, cf) = (mesh.face_area_vectors(), mesh.face_centres());
    let n = patch_normal(geom, patch);
    let faces: Vec<usize> = mesh
        .patches()
        .iter()
        .find(|p| p.name == patch)
        .map(|p| p.faces().collect())
        .unwrap_or_default();
    let Some(&f0) = faces.first() else {
        return Err(format!("the patch '{patch}' has no faces"));
    };
    let size = faces
        .iter()
        .map(|&f| vec3::norm(vec3::sub(cf[f], cf[f0])).max(vec3::norm(sf[f]).sqrt()))
        .fold(0.0, f64::max);
    let flat = faces.iter().all(|&f| {
        let u = vec3::unit(sf[f]);
        vec3::dot(u, n) > 0.0
            && vec3::norm(vec3::cross(u, n)) <= PLANAR
            && vec3::dot(vec3::sub(cf[f], cf[f0]), n).abs() <= PLANAR * size
    });
    if flat {
        Ok((n, cf[f0]))
    } else {
        Err(format!("a sponge layer needs a planar patch; '{patch}' is not planar"))
    }
}
