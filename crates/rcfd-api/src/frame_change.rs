//! A plane between a turning passage and a resting room (F-1484, ADR 1612): `sources.<name>.frame_change = true` on a
//! `rotating_frame` source whose zone ends inside the mesh. The faces between the zone and the rest become the two patches
//! `<name>_frame` and `<name>_room` ([`cut`]), a coupled pair whose velocity condition changes the frame
//! ([`rcfd_fv::FrameChange`]). Such a zone without the key is refused ([`open_edges`]). A case without the key keeps its
//! data, text, hash and mesh.

use crate::case::{Case, Diagnostic};
use crate::frame_motion::{default, motion_of};
use crate::sim::{get_b, get_f, get_s, get_v};
use crate::sources::{names, zone_cells};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::{FrameChange, FvGeometry, VectorField};
use rcfd_mesh::mesh::{MeshTopology, Patch, PatchKind, Zone};
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// How far a face may lean from the plane across the axis: `|S . a| >= (1 - LEAN) |S|`.
const LEAN: f64 = 1e-10;

fn diag(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

fn point(x: Vec3) -> String {
    format!("({:.6e}, {:.6e}, {:.6e})", x[0], x[1], x[2])
}

/// The sources with `frame_change = true`.
fn changing(case: &Case) -> Vec<String> {
    let on = |n: &String| get_b(case, &format!("sources.{n}.frame_change"));
    names(case).into_iter().filter(on).collect()
}

/// Whether the source is a frame or an `mrf` zone.
fn turns(case: &Case, n: &str) -> bool {
    matches!(
        get_s(case, &format!("sources.{n}.type")).as_str(),
        "rotating_frame" | "mrf"
    )
}

/// Angular velocity vector and origin of a frame; a frame that a motion turns has a speed of 1 here.
fn frame(case: &Case, n: &str) -> (Vec3, Vec3) {
    let p = |k: &str| format!("sources.{n}.{k}");
    if let Some((axis, origin)) = crate::motions::axis_and_origin(case, &motion_of(case, n)) {
        return (vec3::unit(axis), origin);
    }
    let axis = vec3::unit(get_v(case, &p("rotation_axis"), [0.0, 0.0, 1.0]));
    let omega = get_f(case, &p("angular_velocity"));
    (vec3::scale(axis, omega), get_v(case, &p("rotation_origin"), [0.0; 3]))
}

/// Settings checks of the key (no mesh needed, ADR 1612 D5).
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in changing(case) {
        let p = |k: &str| format!("sources.{n}.{k}");
        let key = p("frame_change");
        if get_s(case, &p("type")) != "rotating_frame" {
            out.push(diag(key, "frame_change is for type = \"rotating_frame\"; remove it"));
            continue;
        }
        if !matches!(get_s(case, &p("zone")).as_str(), "box" | "cell_zone") {
            out.push(diag(
                &key,
                "frame_change needs a zone that ends inside the mesh: zone = \"box\" or \"cell_zone\"",
            ));
        }
        if !motion_of(case, &n).is_empty() {
            out.push(diag(
                &key,
                "frame_change is not available with a motion; give the frame an angular_velocity",
            ));
        }
        if let Some(m) = names(case).iter().find(|m| **m != n && turns(case, m)) {
            out.push(diag(
                &key,
                format!("frame_change is not available with a second frame or mrf zone ('{m}')"),
            ));
        }
        let alg = get_s(case, "solver.algorithm");
        if !matches!(alg.as_str(), "simple" | "simplec") {
            out.push(diag(
                "solver.algorithm",
                format!("frame_change (sources.{n}) is available with simple and simplec, not with \"{alg}\""),
            ));
        }
        if crate::turb::enabled(case) {
            let model = get_s(case, "turbulence.model");
            out.push(diag(
                "turbulence.model",
                format!(
                    "frame_change (sources.{n}) is available for laminar flow only, not with \"{model}\": with k_omega_sst the cut itself changed the flow, even with the frame at rest, for a reason not yet known, and no other model has been checked (ADR 1612). Set turbulence.model = \"laminar\", or remove frame_change and let the zone cover the whole mesh"
                ),
            ));
        }
        let any = |table: &str| !case.tree.names(table).unwrap_or_default().is_empty();
        for (on, path) in [
            (get_b(case, "energy.enabled"), "energy.enabled"),
            (crate::vd::enabled(case), "fluid.density"),
            (crate::vof::enabled(case), "multiphase"),
            (crate::phase_change::enabled(case), "phase_change"),
            (any("scalars"), "scalars"),
            (any("species"), "species"),
            (crate::chemistry::enabled(case), "chemistry"),
            (crate::particles::enabled(case), "particles"),
            (any("solids"), "solids"),
            (crate::electric::enabled(case), "electric.enabled"),
            (crate::radiation::enabled(case), "radiation.model"),
            (crate::lumped::enabled(case), "components"),
            (crate::rheology::enabled(case), "rheology.model"),
            (crate::properties::enabled(case), "properties"),
            (any("udf"), "udf"),
            (crate::mixing_run::enabled(case), "mixing_plane.enabled"),
            (crate::dynmesh::enabled(case), "dynamic_mesh.enabled"),
            (crate::sim::has_mesh_sliding(case), "mesh.sliding"),
            (crate::sim::has_mesh_overset(case), "mesh.overset"),
            (crate::sim::has_mesh_adapt(case), "mesh.adapt"),
            (crate::cosim_case::present(case), "cosim"),
            (get_b(case, "solver.frozen_flow"), "solver.frozen_flow"),
        ] {
            if on {
                out.push(diag(path, format!("not available with frame_change (sources.{n})")));
            }
        }
        for path in [
            "solver.periodic_gradient",
            "solver.periodic_partner",
            "solver.periodic_scheme",
            "solver.viscous_stress",
            crate::turb::PERIODIC_SEAM_KEY,
        ] {
            if !default(case, path) {
                out.push(diag(
                    path,
                    format!("frame_change (sources.{n}) needs the default: this setting was not made for a pair that changes the frame"),
                ));
            }
        }
    }
    out
}

/// The mesh of the case with the edge of every zone that changes the frame cut into its two patches (ADR 1612 D2, D4);
/// `mesh` itself without the key. The last step of the mesh build.
pub(crate) fn cut(case: &Case, mut mesh: Mesh) -> Result<Mesh, Vec<Diagnostic>> {
    for n in changing(case) {
        mesh = cut_one(case, &n, mesh).map_err(|d| vec![d])?;
    }
    Ok(mesh)
}

fn cut_one(case: &Case, n: &str, mesh: Mesh) -> Result<Mesh, Diagnostic> {
    let at = format!("sources.{n}.zone");
    let settings = case.get(&format!("sources.{n}")).unwrap_or_default();
    // an unknown zone is named with the known ones where the sources are built
    let Some(ids) = crate::rotor_rules::zone_cells(&settings, &mesh) else {
        return Ok(mesh);
    };
    let mut inside = vec![false; mesh.n_cells()];
    for c in ids {
        inside[c] = true;
    }
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let (edge, mut faces): (Vec<usize>, Vec<usize>) = (0..nei.len()).partition(|&f| inside[own[f]] != inside[nei[f]]);
    if edge.is_empty() {
        return Err(diag(
            at,
            "frame_change = true, but the zone does not end inside the mesh: no inner face lies between it and other cells; remove frame_change",
        ));
    }
    let axis = vec3::unit(get_v(case, &format!("sources.{n}.rotation_axis"), [0.0, 0.0, 1.0]));
    let leans = |f: &&usize| {
        let s = mesh.face_area_vectors()[**f];
        vec3::dot(s, axis).abs() < (1.0 - LEAN) * vec3::norm(s)
    };
    let leaning: Vec<&usize> = edge.iter().filter(leans).collect();
    if let Some(&&f) = leaning.first() {
        return Err(diag(
            at,
            format!(
                "frame_change needs a zone that ends at planes across the axis; {} of its {} edge faces are none, the first at {}",
                leaning.len(),
                edge.len(),
                point(mesh.face_centres()[f])
            ),
        ));
    }
    let sides = [format!("{n}_frame"), format!("{n}_room")];
    if let Some(p) = sides.iter().find(|p| mesh.patch(p).is_some()) {
        return Err(diag(
            at,
            format!("the mesh already has a patch '{p}', the name that a side of the cut takes; rename the source"),
        ));
    }

    let n_internal = faces.len();
    let mut patches: Vec<Patch> = Vec::new();
    for p in mesh.patches() {
        patches.push(Patch {
            start: faces.len(),
            ..p.clone()
        });
        faces.extend(p.faces());
    }
    let first_cut = faces.len();
    for (k, name) in sides.iter().enumerate() {
        patches.push(Patch {
            name: name.clone(),
            kind: PatchKind::Cyclic,
            start: faces.len(),
            size: edge.len(),
            periodic_with: Some(sides[1 - k].clone()),
            rotation: None,
        });
        faces.extend(&edge);
    }
    let mut owner = Vec::with_capacity(faces.len());
    let mut face_offsets = vec![0];
    let mut face_points = Vec::new();
    for (i, &f) in faces.iter().enumerate() {
        // the first side of the cut belongs to the cell in the zone, the second to the other
        let zone_side = i < first_cut + edge.len();
        if i >= first_cut && inside[own[f]] != zone_side {
            owner.push(nei[f]);
            face_points.extend(mesh.face_points(f).iter().rev());
        } else {
            owner.push(own[f]);
            face_points.extend(mesh.face_points(f));
        }
        face_offsets.push(face_points.len());
    }
    let mut face = vec![0; mesh.n_faces()];
    for (i, &f) in faces.iter().enumerate().rev() {
        face[f] = i;
    }
    let renumbered = |z: &Zone| {
        let mut ids: Vec<usize> = z.ids.iter().map(|&f| face[f]).collect();
        ids.sort_unstable();
        Zone {
            name: z.name.clone(),
            ids,
        }
    };
    let made = Mesh::from_topology(MeshTopology {
        points: mesh.points().to_vec(),
        face_offsets,
        face_points,
        owner,
        neighbour: faces[..n_internal].iter().map(|&f| nei[f]).collect(),
        patches,
        cell_zones: mesh.cell_zones().to_vec(),
        face_zones: mesh.face_zones().iter().map(renumbered).collect(),
    });
    made.and_then(|mut m| {
        for z in mesh.node_sets() {
            m.add_node_set(&z.name, z.ids.clone())?;
        }
        Ok(m)
    })
    .map_err(|e| diag(at, format!("the edge of the zone cannot be cut: {e}")))
}

/// Give the cut patches their velocity condition (ADR 1612 D3).
pub(crate) fn set_velocity(case: &Case, geom: &FvGeometry, u: &mut VectorField) {
    for n in changing(case) {
        let (omega, origin) = frame(case, &n);
        // read from the zone the velocity becomes relative, read from the room absolute
        for (side, sign) in [("frame", -1.0), ("room", 1.0)] {
            let name = format!("{n}_{side}");
            let Some(pi) = geom.mesh.patches().iter().position(|p| p.name == name) else {
                continue;
            };
            let Some(partner) = &geom.periodic_partner[pi] else {
                continue;
            };
            let shift = partner.iter().map(|&g| {
                let x = geom.mesh.cell_centres()[geom.mesh.owner()[g]];
                vec3::scale(vec3::cross(omega, vec3::sub(x, origin)), sign)
            });
            let shift = Arc::new(shift.collect());
            u.set_bc(geom, &name, Box::new(FrameChange { shift }))
                .expect("the patch was just found");
        }
    }
}

/// The `rotating_frame` zones that end inside the mesh with nothing to change the frame of the velocity there (ADR 1612,
/// amendment 1): the relative velocity of one side would pass as the absolute one of the other. Not one of them: a zone
/// whose edge is made of boundary patches, a frame at rest, two zones of one frame, an edge at a solid, a frozen flow.
pub(crate) fn open_edges(
    case: &Case,
    geom: &FvGeometry,
    fields: Option<&crate::registers::InitialFields>,
) -> Vec<Diagnostic> {
    let frames = |n: &String| get_s(case, &format!("sources.{n}.type")) == "rotating_frame";
    let frames: Vec<String> = names(case).into_iter().filter(frames).collect();
    if frames.is_empty() || get_b(case, "solver.frozen_flow") {
        return Vec::new();
    }
    let mesh = &geom.mesh;
    // per cell the frame's velocity W x x - M, summed over the frames
    let mut of_cell = vec![[[0.0; 3]; 2]; mesh.n_cells()];
    let mut zones = Vec::new();
    for n in &frames {
        // a zone that cannot be built is refused with the sources
        let Ok(zone) = zone_cells(case, &format!("sources.{n}"), geom, fields) else {
            continue;
        };
        let (omega, origin) = frame(case, n);
        let moment = vec3::cross(omega, origin);
        for (v, _) in of_cell.iter_mut().zip(&zone).filter(|(_, z)| **z) {
            *v = [vec3::add(v[0], omega), vec3::add(v[1], moment)];
        }
        zones.push((n, zone));
    }
    let mut solid = vec![false; mesh.n_cells()];
    for s in crate::cht::solid_names(case) {
        for (a, b) in zone_cells(case, &format!("solids.{s}"), geom, None)
            .iter()
            .flatten()
            .zip(&mut solid)
        {
            *b |= *a;
        }
    }
    let changed: Vec<String> = changing(case).iter().map(|n| format!("{n}_frame")).collect();
    let own = mesh.owner();
    let inner = mesh.neighbour().iter().enumerate().map(|(f, &c)| (f, own[f], c));
    let coupled = mesh.patches().iter().zip(&geom.periodic_partner).flat_map(|(p, map)| {
        let map = map.as_deref().unwrap_or_default();
        let ours = changed
            .iter()
            .any(|n| p.name == *n || p.periodic_with.as_ref() == Some(n));
        let map = if ours { &[] } else { map };
        p.faces().zip(map).map(|(f, &g)| (f, own[f], own[g]))
    });
    let mut open: Vec<(usize, usize, usize)> = Vec::new();
    for (f, a, b) in inner.chain(coupled) {
        if of_cell[a] == of_cell[b] || solid[a] || solid[b] {
            continue;
        }
        let x = mesh.face_centres()[f];
        let v = [a, b].map(|c| vec3::sub(vec3::cross(of_cell[c][0], x), of_cell[c][1]));
        if vec3::norm(vec3::sub(v[0], v[1])) > 1e-12 * (vec3::norm(v[0]) + vec3::norm(v[1])) {
            open.push((f, a, b));
        }
    }
    let mut out = Vec::new();
    for (n, zone) in zones {
        let at: Vec<usize> = open.iter().filter(|o| zone[o.1] != zone[o.2]).map(|o| o.0).collect();
        if let Some(&f) = at.first() {
            out.push(diag(
                format!("sources.{n}.zone"),
                format!(
                    "the rotating frame ends inside the mesh, at {} faces, the first at {}: the velocity is relative in the zone and absolute beside it, and nothing changes it from one to the other, so the flow across would be wrong. Set sources.{n}.frame_change = true if the zone ends at planes across the axis (simple and simplec, laminar), or let the zone cover the whole mesh (ADR 1612)",
                    at.len(),
                    point(mesh.face_centres()[f])
                ),
            ));
        }
    }
    out
}
