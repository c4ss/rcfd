//! Interface pairs of a mesh file or recipe from the case (F-1030, ADR 1111): the optional named table
//! `mesh.interfaces.<name>` {rotor_zone, rotor_patch, stator_patch, origin, axis} splits a mesh of two disconnected blocks
//! into the rotor block (the cells of `rotor_zone`) and the stator block, and joins `rotor_patch` to `stator_patch` through
//! the frozen cylindrical join of `annulus_3d_cylindrical_interface` (`join_non_conformal_cylindrical`, F-126, ADR 0109),
//! with the 70-degree pre-flight of ADR 0112. It acts after `mesh.scale` and `mesh.periodic_pairs`, before
//! `[mesh.transform]`.
//!
//! Each block keeps the mesh's order of its cells, internal faces, points and patches, so a file holding the generator's
//! two blocks one after the other splits into those blocks and the join runs the generator's operations (D3). A case
//! without the table keeps its data, text, hash and mesh (the table is optional), and a generator's mesh is never touched
//! (the key is refused on a generator, D2).

use crate::case::{Case, Diagnostic};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::non_conformal as nc;
use rcfd_mesh::{Mesh, Patch, PatchKind, Zone};
use serde_json::Value;

/// Path of the table.
pub const TABLE: &str = "mesh.interfaces";

/// The optional named table `mesh.interfaces` (absent from a case that does not write it).
pub fn schema() -> Schema {
    Schema::named(
        Schema::object()
            .doc("A rotor-stator interface pair of the mesh file (F-1030, ADR 1111)")
            .field(
                "rotor_zone",
                Schema::string("").doc("The cell zone of the rotor block; every other cell is the stator block"),
            )
            .field("rotor_patch", Schema::string("").doc("The rotor block's interface patch"))
            .field("stator_patch", Schema::string("").doc("The stator block's interface patch"))
            .field(
                "origin",
                Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
                    .unit("m")
                    .doc("A point [x, y, z] of the interface cylinder's axis, in m; empty = the origin"),
            )
            .field(
                "axis",
                Schema::list(Schema::float(0.0))
                    .doc("Direction [x, y, z] of the interface cylinder's axis, any length but zero (required)"),
            ),
    )
    .optional()
    .doc("Interface pairs of a mesh file or recipe (mesh.source = file; F-1030, ADR 1111): each entry splits the mesh into the rotor block (the cells of rotor_zone) and the stator block, two blocks that share no node, and joins rotor_patch to stator_patch on a cylinder about axis through origin by the frozen non-conformal join of annulus_3d_cylindrical_interface, refused when an interface face is more than 70 deg non-orthogonal (ADR 0112); after mesh.scale and mesh.periodic_pairs, before mesh.transform. Absent = the mesh as read")
}

fn diag(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

fn text(case: &Case, path: &str) -> String {
    case.get(path)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// The list at `path`: `None` when it is not a list of finite numbers.
fn list(case: &Case, path: &str) -> Option<Vec<f64>> {
    let v = case.get(path).ok()?;
    let a = v.as_array()?;
    let x: Vec<f64> = a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
    (x.len() == a.len()).then_some(x)
}

fn vec_of(x: Option<Vec<f64>>) -> Vec3 {
    match x.as_deref() {
        Some([a, b, c]) => [*a, *b, *c],
        _ => [0.0; 3],
    }
}

/// The names of the entries, in name order.
pub fn names(case: &Case) -> Vec<String> {
    case.tree.names(TABLE).unwrap_or_default()
}

/// Settings checks of the table (no mesh needed, D2), located at the entry or its field.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let file = text(case, "mesh.source") == "file";
    for n in &names(case) {
        let at = format!("{TABLE}.{n}");
        let p = |f: &str| format!("{at}.{f}");
        if !file {
            out.push(diag(
                &at,
                "an interface pair is made for a mesh file or recipe (mesh.source = \"file\"); a generator joins its own blocks",
            ));
        }
        for (key, what) in [
            ("rotor_zone", "the cell zone of the rotor block"),
            ("rotor_patch", "the rotor block's interface patch"),
            ("stator_patch", "the stator block's interface patch"),
        ] {
            if text(case, &p(key)).is_empty() {
                out.push(diag(p(key), format!("name {what}")));
            }
        }
        let rp = text(case, &p("rotor_patch"));
        if !rp.is_empty() && rp == text(case, &p("stator_patch")) {
            out.push(diag(
                p("stator_patch"),
                format!("stator_patch is rotor_patch ('{rp}'); the pair needs two patches"),
            ));
        }
        if !list(case, &p("axis")).is_some_and(|x| x.len() == 3 && x.iter().any(|c| *c != 0.0)) {
            out.push(diag(
                p("axis"),
                "the interface needs axis = [x, y, z], three finite numbers not all zero",
            ));
        }
        if !list(case, &p("origin")).is_some_and(|x| x.is_empty() || x.len() == 3) {
            out.push(diag(
                p("origin"),
                "expected 3 finite numbers [x, y, z] (or an empty list for the origin)",
            ));
        }
    }
    out
}

/// One block of the split (D3 step 5): the cells with `rotor[c] == keep`, with their internal faces, points, boundary
/// faces by patch and cell zones in the mesh's order; no face zones, no periodic data.
fn block(mesh: &Mesh, rotor: &[bool], keep: bool) -> rcfd_core::Result<Mesh> {
    let mut cell = vec![usize::MAX; rotor.len()];
    let mut n = 0;
    for (c, r) in rotor.iter().enumerate() {
        if *r == keep {
            cell[c] = n;
            n += 1;
        }
    }
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    // after the shared-node check both cells of an internal face are in one block
    let mut faces: Vec<usize> = (0..nei.len()).filter(|&f| rotor[own[f]] == keep).collect();
    let n_internal = faces.len();
    let mut patches = Vec::new();
    for pt in mesh.patches() {
        let start = faces.len();
        faces.extend(pt.faces().filter(|&f| rotor[own[f]] == keep));
        if faces.len() > start {
            patches.push(Patch {
                name: pt.name.clone(),
                kind: pt.kind.clone(),
                start,
                size: faces.len() - start,
                periodic_with: None,
                rotation: None,
            });
        }
    }
    let mut used = vec![false; mesh.n_points()];
    for &f in &faces {
        for &q in mesh.face_points(f) {
            used[q] = true;
        }
    }
    let mut point = vec![usize::MAX; used.len()];
    let mut points = Vec::new();
    for (q, u) in used.iter().enumerate() {
        if *u {
            point[q] = points.len();
            points.push(mesh.points()[q]);
        }
    }
    let mut face_offsets = vec![0];
    let mut face_points = Vec::new();
    for &f in &faces {
        face_points.extend(mesh.face_points(f).iter().map(|&q| point[q]));
        face_offsets.push(face_points.len());
    }
    let cell_zones = mesh
        .cell_zones()
        .iter()
        .filter_map(|z| {
            let ids: Vec<usize> = z.ids.iter().filter(|&&c| rotor[c] == keep).map(|&c| cell[c]).collect();
            (!ids.is_empty()).then(|| Zone {
                name: z.name.clone(),
                ids,
            })
        })
        .collect();
    Mesh::from_topology(MeshTopology {
        points,
        face_offsets,
        owner: faces.iter().map(|&f| cell[own[f]]).collect(),
        neighbour: faces[..n_internal].iter().map(|&f| cell[nei[f]]).collect(),
        face_points,
        patches,
        cell_zones,
        face_zones: vec![],
    })
}

/// The split and join of one entry (D3), refused at its path.
fn join_one(case: &Case, name: &str, mesh: &Mesh) -> Result<Mesh, Diagnostic> {
    let at = format!("{TABLE}.{name}");
    let p = |f: &str| format!("{at}.{f}");
    let (zone, rp, sp) = (
        text(case, &p("rotor_zone")),
        text(case, &p("rotor_patch")),
        text(case, &p("stator_patch")),
    );
    let (origin, axis) = (vec_of(list(case, &p("origin"))), vec_of(list(case, &p("axis"))));
    let n_cells = mesh.n_cells();
    let Some(z) = mesh.cell_zone(&zone) else {
        let names: Vec<&str> = mesh.cell_zones().iter().map(|z| z.name.as_str()).collect();
        return Err(diag(
            p("rotor_zone"),
            format!(
                "no cell zone named '{zone}' in the mesh (the cell zones: {})",
                names.join(", ")
            ),
        ));
    };
    let mut rotor = vec![false; n_cells];
    for &c in &z.ids {
        if let Some(r) = rotor.get_mut(c) {
            *r = true;
        }
    }
    let n_rotor = rotor.iter().filter(|r| **r).count();
    if n_rotor == 0 || n_rotor == n_cells {
        return Err(diag(
            p("rotor_zone"),
            format!("the cell zone '{zone}' holds {n_rotor} of the {n_cells} cells; the rotor block needs at least one cell and not every cell"),
        ));
    }
    for (key, pn) in [("rotor_patch", &rp), ("stator_patch", &sp)] {
        if mesh.patch(pn).is_none() {
            let names: Vec<&str> = mesh.patches().iter().map(|q| q.name.as_str()).collect();
            return Err(diag(
                p(key),
                format!("no patch named '{pn}' in the mesh (the patches: {})", names.join(", ")),
            ));
        }
    }
    if let Some(q) = mesh
        .patches()
        .iter()
        .find(|q| q.kind == PatchKind::Cyclic || q.periodic_with.is_some() || q.rotation.is_some())
    {
        return Err(diag(
            &at,
            format!(
                "the patch '{}' of the mesh is periodic; the interface join does not carry periodic pairs (a sector interface pair is not joined by this key)",
                q.name
            ),
        ));
    }
    // D3 step 3: a point on a face of a rotor cell and on a face of a stator cell
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut side = vec![0u8; mesh.n_points()];
    for f in 0..mesh.n_faces() {
        let bit = |c: usize| if rotor[c] { 1u8 } else { 2u8 };
        let b = bit(own[f]) | nei.get(f).map_or(0, |&c| bit(c));
        for &q in mesh.face_points(f) {
            side[q] |= b;
        }
    }
    let shared: Vec<usize> = (0..side.len()).filter(|&q| side[q] == 3).collect();
    if let Some(&q) = shared.first() {
        let x = mesh.points()[q];
        return Err(diag(
            &at,
            format!(
                "the rotor block (cell zone '{zone}') and the stator block share {} nodes, the first at ({:e}, {:e}, {:e}): the blocks are connected; an interface pair joins two disconnected blocks (a conformal interface is not joined)",
                shared.len(),
                x[0],
                x[1],
                x[2]
            ),
        ));
    }
    for (key, pn, rotor_side, other) in [
        ("rotor_patch", &rp, true, "stator"),
        ("stator_patch", &sp, false, "rotor"),
    ] {
        let faces = mesh.patch(pn).map(|q| q.faces()).unwrap_or(0..0);
        if let Some((i, _)) = faces.enumerate().find(|(_, f)| rotor[own[*f]] != rotor_side) {
            return Err(diag(p(key), format!("face {i} of '{pn}' belongs to the {other} block")));
        }
    }
    let me = |e: rcfd_core::Error| diag(&at, e.to_string());
    let a = block(mesh, &rotor, true).map_err(me)?;
    let b = block(mesh, &rotor, false).map_err(me)?;
    let (m, rep) = nc::join_non_conformal_cylindrical(&a, &rp, &b, &sp, origin, vec3::unit(axis), 1e-8).map_err(me)?;
    let q = nc::interface_non_orthogonality(
        &m,
        &rep.interface_faces,
        nc::CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG,
    )
    .map_err(me)?;
    if q.exceeds {
        return Err(diag(&at, q.message()));
    }
    Ok(m)
}

/// The mesh with the case's interface pairs joined (D3): `mesh` itself without the table; each entry in name order.
pub fn apply(case: &Case, mut mesh: Mesh) -> Result<Mesh, Vec<Diagnostic>> {
    for n in names(case) {
        mesh = join_one(case, &n, &mesh).map_err(|d| vec![d])?;
    }
    Ok(mesh)
}
