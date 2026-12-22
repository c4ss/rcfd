//! Cell zones excluded from the flow (F-1119, ADR 1281): the optional table `[mesh.exclude]` {zones} removes the cells of
//! the listed zones from the mesh before the run ([`rcfd_mesh::subset`]). The faces between a kept and a removed cell become a
//! patch named after the zone, which `boundaries` must condition ([`check_patches`]).
//!
//! It acts on the mesh of every source, after `mesh.scale`, `mesh.periodic_pairs` and `mesh.interfaces` and before
//! `[mesh.transform]`. A case without the table keeps its data, text, hash and mesh.

use crate::case::{Case, Diagnostic};
use rcfd_core::settings::Schema;
use rcfd_mesh::{subset, Mesh};
use std::sync::Arc;

/// Path of the list.
pub const ZONES: &str = "mesh.exclude.zones";

/// The optional table `mesh.exclude` (absent from a case that does not write it).
pub fn schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Cell zones excluded from the flow (F-1119, ADR 1281). Absent = the whole mesh is solved")
        .field(
            "zones",
            Schema::list(Schema::string("")).doc("Names of the cell zones whose cells are removed before the run, after mesh.scale, mesh.periodic_pairs and mesh.interfaces and before mesh.transform. The faces between a kept and a removed cell become a wall patch named after the zone (the first of the list for a cell in two), which needs its boundaries entry. Refused: a zone that leaves no cell or splits the mesh, and the key with mesh.sliding, mesh.overset, mesh.adapt, dynamic_mesh or cosim. Empty = none"),
        )
}

fn diag(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// The excluded zones, in the order of the list.
pub fn zones(case: &Case) -> Vec<String> {
    let list = case.get(ZONES).ok();
    list.as_ref()
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

/// Settings checks of the table (no mesh needed, ADR 1281 D5).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let zones = zones(case);
    let mut out = Vec::new();
    if zones.is_empty() {
        return out;
    }
    for (i, z) in zones.iter().enumerate() {
        if z.is_empty() {
            out.push(diag(ZONES, format!("entry {} is empty; name a cell zone", i + 1)));
        } else if zones[..i].contains(z) {
            out.push(diag(ZONES, format!("the cell zone '{z}' is listed twice")));
        }
    }
    for (on, table) in [
        (crate::sim::has_mesh_sliding(case), "[mesh.sliding]"),
        (crate::sim::has_mesh_overset(case), "[mesh.overset]"),
        (crate::sim::has_mesh_adapt(case), "[mesh.adapt]"),
        (crate::dynmesh::enabled(case), "dynamic_mesh.enabled"),
        (crate::cosim_case::present(case), "[cosim]"),
    ] {
        if on {
            out.push(diag(
                ZONES,
                format!("excluded zones are not available with {table}, which builds or moves its own mesh"),
            ));
        }
    }
    out
}

/// The faces of the periodic pairs of `mesh`, as its solver pairs them.
fn periodic_pairs(mesh: &Mesh) -> Result<Vec<(usize, usize)>, Diagnostic> {
    if mesh.patches().iter().all(|p| p.periodic_with.is_none()) {
        return Ok(Vec::new());
    }
    let pairs = rcfd_fv::FvGeometry::new(Arc::new(mesh.clone())).and_then(|g| g.periodic_pairs());
    let pairs = pairs.map_err(|e| diag("mesh", e.to_string()))?;
    Ok(pairs.iter().map(|p| (p.f, p.g)).collect())
}

/// Why the mesh without the cells of `zones` is refused, if it is.
fn refusal(mesh: &Mesh, pairs: &[(usize, usize)], zones: &[(&str, &[usize])]) -> Option<String> {
    let mut keep = vec![true; mesh.n_cells()];
    for &c in zones.iter().flat_map(|(_, ids)| *ids) {
        keep[c] = false;
    }
    let at = |c: usize| {
        let x = mesh.cell_centres()[c];
        format!("({:e}, {:e}, {:e})", x[0], x[1], x[2])
    };
    if !keep.contains(&true) {
        return Some(format!("leaves none of the {} cells of the mesh", mesh.n_cells()));
    }
    let own = mesh.owner();
    if let Some(&(f, g)) = pairs.iter().find(|&&(f, g)| keep[own[f]] != keep[own[g]]) {
        let (gone, left) = if keep[own[g]] { (f, g) } else { (g, f) };
        let patch = |f| mesh.patch_of_face(f).map_or("?", |p| p.name.as_str());
        return Some(format!(
            "removes the cell at {} on the periodic patch '{}' and keeps its partner on '{}'; a periodic pair needs both",
            at(own[gone]),
            patch(gone),
            patch(left)
        ));
    }
    let (n, c) = subset::split(mesh, &keep, pairs)?;
    Some(format!(
        "splits the mesh into {n} pieces that no face connects, the smallest one holding the cell at {}",
        at(c)
    ))
}

/// The mesh without the cells of the case's excluded zones (ADR 1281 D3): `mesh` itself without one, else reduced or
/// refused at [`ZONES`] (D5).
pub fn apply(case: &Case, mesh: Mesh) -> Result<Mesh, Vec<Diagnostic>> {
    let names = zones(case);
    if names.is_empty() {
        return Ok(mesh);
    }
    let refuse = |message: String| vec![diag(ZONES, message)];
    let mut groups: Vec<(&str, &[usize])> = Vec::new();
    for n in &names {
        let Some(z) = mesh.cell_zone(n) else {
            let known: Vec<&str> = mesh.cell_zones().iter().map(|z| z.name.as_str()).collect();
            let known = if known.is_empty() {
                "none".into()
            } else {
                known.join(", ")
            };
            return Err(refuse(format!(
                "no cell zone named '{n}' in the mesh (the cell zones: {known})"
            )));
        };
        if z.ids.is_empty() {
            return Err(refuse(format!("the cell zone '{n}' holds no cell")));
        }
        if mesh.patch(n).is_some() {
            return Err(refuse(format!(
                "the mesh already has a patch named '{n}', the name the cut faces of the zone '{n}' take; rename the zone or the patch"
            )));
        }
        groups.push((n, &z.ids));
    }
    let pairs = periodic_pairs(&mesh).map_err(|d| vec![d])?;
    if let Some(mut why) = refusal(&mesh, &pairs, &groups) {
        // the first zone from which every longer prefix fails
        let mut n = groups.len();
        while let Some(w) = refusal(&mesh, &pairs, &groups[..n - 1]) {
            n -= 1;
            why = w;
        }
        let with = if n > 1 {
            format!(" with '{}'", names[..n - 1].join("', '"))
        } else {
            String::new()
        };
        return Err(refuse(format!(
            "excluding the cell zone '{}'{with} {why}",
            names[n - 1]
        )));
    }
    subset::remove_cells(&mesh, &groups).map_err(|e| refuse(e.to_string()))
}

/// The patches cut by the excluded zones that no `boundaries` entry conditions (ADR 1281 D6).
pub fn check_patches(case: &Case, mesh: &Mesh) -> Vec<Diagnostic> {
    let cut = zones(case).into_iter().filter(|z| mesh.patch(z).is_some());
    cut.map(|z| (format!("boundaries.{z}"), z))
        .filter(|(b, _)| case.tree.get(b).is_err())
        .map(|(b, z)| {
            diag(
                b,
                format!(
                    "no boundary condition for the patch '{z}', the faces cut by excluding the cell zone '{z}' ({ZONES})"
                ),
            )
        })
        .collect()
}
