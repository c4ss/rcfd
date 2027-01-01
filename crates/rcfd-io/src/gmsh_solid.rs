//! A Gmsh `.msh` file (format 2.x or 4.1) read into a [`SolidMesh`] (F-1039, ADR 0991): the volume elements become one
//! solid block (Tet4, Tet10, Hex8 or Hex20; for Tet10 and Hex20 the file's mid-edge nodes are kept, each matched to its edge
//! by geometry), and the linear triangles and quadrilaterals of the surface groups the caller names become Shell3 and
//! Shell4 blocks with an element set and a node set of the group's name. Every other surface group gives the surface and
//! node sets [`rcfd_fem::convert::from_mesh`] gives it.
//!
//! The volume part is the mesh of `from_mesh(gmsh::read_bytes(..))`, built by the same calls, so a file read with no shell
//! group whose volume elements are linear gives exactly that mesh. A solid case without `mesh.element_order`, `mesh.prisms` and shell sections takes
//! [`read_file_linear`]: the mesh of [`crate::gmsh::read_file`] and what it leaves out of the file's cells (ADR 1732).
//!
//! Mid-edge nodes (ADR 0991 D4): each edge of an element takes the file element's mid-edge node nearest to the edge's
//! midpoint; the file's order of the mid-edge nodes is not used. A node displaced from its midpoint by less than half the
//! least distance between two edge midpoints of the element is always matched to its own edge.
//!
//! Shells (ADR 0991 D5, D6): a shell node is the node of its tag where a solid element or an earlier shell element used that
//! tag, otherwise the node already at its position, otherwise a new node. With shell groups named, a group named twice, a
//! name that is no physical surface group, a physical name of a surface group and a volume group, an element in no physical
//! group, a quadratic surface element in a shell group and a surface element in two shell groups are refused.
//!
//! Prisms (ADR 1000 D6, F-1042), on the opt-in entries [`read_bytes_with_prisms`] and [`read_file_with_prisms`] only: a
//! volume of 6-node prisms (Gmsh type 6) gives one Wedge6 block, of 15-node prisms (type 18) one Wedge15 block with the
//! file's mid-edge nodes matched by geometry as above; 18-node prisms (type 13) and pyramids are refused with their counts
//! (the pyramids with their cell ids). [`read_bytes`] and [`read_file`] refuse prisms as before.

use crate::gmsh::{self, classify, Class, Elem, Raw};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_fem::builders::upgrade_to_tet10;
use rcfd_fem::convert::{add_interior_surfaces, from_mesh_with, project_mid_edge_nodes, ConvertOptions};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::wedge::upgrade_to_wedge15;
use rcfd_fem::{ElementKind, FemError, SolidMesh};
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

fn bad<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(format!("gmsh: {}", msg.into())))
}

// A refusal of `rcfd-fem`, its message unchanged.
fn fem(e: FemError) -> Error {
    Error::Io(e.to_string())
}

/// What the caller asks of the reader.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SolidImportOptions {
    /// The physical surface groups read as shells (Shell3 and Shell4 blocks), in this order. Empty (the default): no shell.
    pub shell_groups: Vec<String>,
}

/// What the reader reports beside the mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SolidImportReport {
    /// Non-fatal notes: the mid-edge nodes taken from the file, the shell blocks made, the nodes shared by position.
    pub notes: Vec<String>,
    /// The mid-edge nodes taken from the file.
    pub mid_edge_nodes: usize,
    /// The shell elements made.
    pub shell_elements: usize,
    /// Shell nodes whose tag no element before them used, taken as the node already at their position.
    pub shared_by_position: usize,
    /// The surface groups of [`add_groups`] left out, because the caller has the name.
    pub left_out: Vec<String>,
}

/// Reads a `.msh` file into a solid mesh (ADR 0991).
pub fn read_file(path: impl AsRef<Path>, options: &SolidImportOptions) -> Result<(SolidMesh, SolidImportReport)> {
    let data = std::fs::read(path)?;
    read_bytes(&data, options)
}

/// Reads a `.msh` file held in memory into a solid mesh (ADR 0991).
pub fn read_bytes(data: &[u8], options: &SolidImportOptions) -> Result<(SolidMesh, SolidImportReport)> {
    read(data, options, &ConvertOptions::default(), false, &|_| false)
}

/// [`read_file`] with prisms read as Wedge6 or Wedge15 (ADR 1000 D6): opt-in.
pub fn read_file_with_prisms(
    path: impl AsRef<Path>,
    options: &SolidImportOptions,
) -> Result<(SolidMesh, SolidImportReport)> {
    let data = std::fs::read(path)?;
    read_bytes_with_prisms(&data, options)
}

/// [`read_bytes`] with prisms read as Wedge6 or Wedge15 (ADR 1000 D6): opt-in.
pub fn read_bytes_with_prisms(data: &[u8], options: &SolidImportOptions) -> Result<(SolidMesh, SolidImportReport)> {
    read(data, options, &ConvertOptions::with_prisms(), false, &|_| false)
}

/// [`read_file_with_prisms`] with the named surfaces between cells as surface sets too (F-1651, ADR 1732 B3), except a name
/// that a surface set has already.
pub fn read_file_with_interior_surfaces(
    path: impl AsRef<Path>,
    options: &SolidImportOptions,
) -> Result<(SolidMesh, SolidImportReport)> {
    read(
        &std::fs::read(path)?,
        options,
        &ConvertOptions::with_prisms(),
        true,
        &|_| false,
    )
}

/// What [`read_file_linear`] leaves out of the volume cells of a file (F-1651, ADR 1732 D1).
#[derive(Debug, Clone, PartialEq)]
pub struct LeftOut {
    /// The distinct nodes of the volume cells of the file.
    pub in_file: usize,
    /// Those of them that are corners, the nodes of the mesh.
    pub used: usize,
    /// The number of volume cells of each Gmsh element type, ascending.
    pub cells: Vec<(i64, usize)>,
    /// The largest distance of a mid-edge node of a 10-node tetrahedron or a 20-node hexahedron from the middle of the
    /// nearest edge of its cell, over the length of that edge; 0 without such cells.
    pub off_middle: f64,
}

/// The mesh of [`gmsh::read_file`], which has the corners of the volume cells alone, and what it leaves out of them; `None`
/// where every volume cell is linear (F-1651, ADR 1732 D1).
pub fn read_file_linear(path: impl AsRef<Path>) -> Result<(Mesh, Option<LeftOut>)> {
    read_file_linear_with_groups(path).map(|(mesh, left, _)| (mesh, left))
}

/// [`read_file_linear`] with the groups that [`gmsh::read_file_with_groups`] gives (ADR 1826 D15).
pub fn read_file_linear_with_groups(path: impl AsRef<Path>) -> Result<(Mesh, Option<LeftOut>, gmsh::SurfaceGroups)> {
    let raw = gmsh::parse(&std::fs::read(path)?)?;
    let (left, several) = (left_out(&raw), gmsh::groups_that_share(&raw));
    let (mesh, _, point_tag) = gmsh::assemble_tagged(raw)?;
    Ok((mesh, left, gmsh::by_points(several, &point_tag)))
}

fn left_out(raw: &Raw) -> Option<LeftOut> {
    let (mut all, mut corners) = (BTreeSet::<usize>::new(), BTreeSet::<usize>::new());
    let mut cells: BTreeMap<i64, usize> = BTreeMap::new();
    for e in &raw.elems {
        if let Class::Cell(_, nc) = classify(e.etype) {
            all.extend(&e.nodes);
            corners.extend(&e.nodes[..nc]);
            *cells.entry(e.etype).or_default() += 1;
        }
    }
    if all.len() == corners.len() {
        return None;
    }
    let at: HashMap<usize, Vec3> = raw.nodes.iter().copied().collect();
    let mut off_middle = 0.0f64;
    for e in &raw.elems {
        let kind = match e.etype {
            11 => ElementKind::Tet10,
            17 => ElementKind::Hex20,
            _ => continue,
        };
        // a node that the file does not have is refused by the reader
        let Some(x) = e
            .nodes
            .iter()
            .map(|t| at.get(t).copied())
            .collect::<Option<Vec<Vec3>>>()
        else {
            continue;
        };
        for p in &x[kind.corners()..] {
            let off = kind.edges().iter().map(|&[a, b]| {
                let (a, b) = (x[a], x[b]);
                let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])];
                (d2(*p, m), d2(a, b))
            });
            let nearest = off.min_by(|u, v| u.0.total_cmp(&v.0));
            if let Some((d, edge)) = nearest.filter(|n| n.1 > 0.0) {
                off_middle = off_middle.max((d / edge).sqrt());
            }
        }
    }
    Some(LeftOut {
        in_file: all.len(),
        used: corners.len(),
        cells: cells.into_iter().collect(),
        off_middle,
    })
}

/// [`read_file_with_prisms`] for a caller with names of its own, which win over a group that [`add_groups`] would add.
pub fn read_file_with_prisms_beside(
    path: impl AsRef<Path>,
    options: &SolidImportOptions,
    own: &dyn Fn(&str) -> bool,
) -> Result<(SolidMesh, SolidImportReport)> {
    read(
        &std::fs::read(path)?,
        options,
        &ConvertOptions::with_prisms(),
        false,
        own,
    )
}

fn read(
    data: &[u8],
    options: &SolidImportOptions,
    convert: &ConvertOptions,
    interior: bool,
    own: &dyn Fn(&str) -> bool,
) -> Result<(SolidMesh, SolidImportReport)> {
    let raw = gmsh::parse(data)?;
    let shells: Vec<&str> = options.shell_groups.iter().map(String::as_str).collect();
    if !shells.is_empty() {
        check(&raw, &shells)?;
    }
    let shell_tags: BTreeSet<i64> = raw
        .elems
        .iter()
        .filter(|e| matches!(classify(e.etype), Class::Surface(_)))
        .flat_map(|e| e.phys.iter().copied())
        .filter(|&p| p != 0 && shells.contains(&phys_name(&raw, 2, p).as_str()))
        .collect();
    let mut report = SolidImportReport::default();
    let mut tag_node: HashMap<usize, usize> = HashMap::new();
    let has_cells = raw.elems.iter().any(|e| matches!(classify(e.etype), Class::Cell(..)));
    let solid = if has_cells {
        let copy = if shell_tags.is_empty() {
            raw.clone()
        } else {
            strip(&raw, &shell_tags)
        };
        let several = if shells.is_empty() {
            gmsh::groups_that_share(&raw)
        } else {
            Vec::new()
        };
        let (flow, _, point_tag) = gmsh::assemble_tagged(copy)?;
        let mut mesh = from_mesh_with(&flow, convert).map_err(fem)?;
        report.left_out = add_groups(&mut mesh, &gmsh::by_points(several, &point_tag), own)?;
        if interior {
            add_interior_surfaces(&flow, &mut mesh).map_err(fem)?;
        }
        for (i, &t) in point_tag.iter().enumerate() {
            tag_node.insert(t, i);
        }
        quadratic(&raw, mesh, &point_tag, &mut tag_node, &mut report, convert.prisms)?
    } else if shells.is_empty() {
        return bad("no 3D cells found (2D meshes are not supported)");
    } else {
        SolidMesh::new(Vec::new()).map_err(fem)?
    };
    if shells.is_empty() {
        return Ok((solid, report));
    }
    add_shells(&raw, solid, &shells, &tag_node, &mut report).map(|m| (m, report))
}

/// Adds the surface groups that [`gmsh::read_file_with_groups`] gives and that `mesh` has no set of, each as a surface set
/// and a node set. A group with a face that is not outside is left out, and so is one whose name is the caller's `own`;
/// the names of these are given back.
pub fn add_groups(
    mesh: &mut SolidMesh,
    groups: &gmsh::SurfaceGroups,
    own: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>> {
    let new = |n: &str| n != "all" && mesh.surface_set(n).is_none() && mesh.node_set(n).is_none();
    let groups: Vec<_> = groups.iter().filter(|g| new(&g.0)).collect();
    let mut left = Vec::new();
    if groups.is_empty() {
        return Ok(left);
    }
    let outside = mesh.face_incidence();
    for (name, faces) in groups {
        let mut found: BTreeSet<FaceRef> = BTreeSet::new();
        let all = faces.iter().all(|f| {
            let mut key = f.clone();
            key.sort_unstable();
            let only = outside.get(&key).filter(|f| f.len() == 1).map(|f| f[0]);
            found.extend(only);
            only.is_some()
        });
        if all && own(name) {
            left.push(name.clone());
        } else if all {
            mesh.add_surface_set(name, found.into_iter().collect()).map_err(fem)?;
            let nodes = mesh.surface_set_nodes(name).map_err(fem)?;
            mesh.add_node_set(name, nodes).map_err(fem)?;
        }
    }
    Ok(left)
}

// The name of physical group `p` of dimension `dim`, as the flow reader names it.
fn phys_name(raw: &Raw, dim: i64, p: i64) -> String {
    raw.names
        .get(&(dim, p))
        .cloned()
        .unwrap_or_else(|| format!("physical_{dim}_{p}"))
}

// The dimension of an element the reader uses (2 or 3), or None.
fn dim_of(e: &Elem) -> Option<i64> {
    match classify(e.etype) {
        Class::Cell(..) => Some(3),
        Class::Surface(_) => Some(2),
        Class::Ignore => None,
    }
}

// The physical names of an element, without the entity name the flow reader gives an element in no group.
fn names_of(raw: &Raw, e: &Elem, dim: i64) -> Vec<String> {
    e.phys
        .iter()
        .filter(|&&p| p != 0)
        .map(|&p| phys_name(raw, dim, p))
        .collect()
}

/// The refusals of ADR 0991 D6, in their registered order.
fn check(raw: &Raw, shells: &[&str]) -> Result<()> {
    for (i, s) in shells.iter().enumerate() {
        if shells[..i].contains(s) {
            return bad(format!("shell group '{s}' is named twice"));
        }
    }
    // name -> element count, per dimension
    let mut count: [BTreeMap<String, usize>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for (&(dim, _), name) in &raw.names {
        if dim == 2 || dim == 3 {
            count[(dim - 2) as usize].entry(name.clone()).or_default();
        }
    }
    let mut no_group: Vec<((i64, i64), usize)> = Vec::new();
    for e in &raw.elems {
        let Some(dim) = dim_of(e) else { continue };
        let names = names_of(raw, e, dim);
        if names.is_empty() {
            match no_group.iter_mut().find(|(k, _)| *k == (dim, e.entity)) {
                Some((_, n)) => *n += 1,
                None => no_group.push(((dim, e.entity), 1)),
            }
        }
        for n in names {
            *count[(dim - 2) as usize].entry(n).or_default() += 1;
        }
    }
    for s in shells {
        if !count[0].contains_key(*s) {
            let list: Vec<&str> = count[0].keys().map(String::as_str).collect();
            return bad(format!(
                "shell group '{s}' is no physical surface group of the file (physical surface groups: {})",
                list.join(", ")
            ));
        }
    }
    for (name, &n2) in &count[0] {
        if let Some(&n3) = count[1].get(name) {
            return bad(format!(
                "physical name '{name}' is used in two dimensions: {n2} surface elements and {n3} volume elements"
            ));
        }
    }
    if let Some(&((dim, entity), n)) = no_group.first() {
        let what = if dim == 2 { "surface" } else { "volume" };
        return bad(format!(
            "{n} {what} elements of entity_{dim}_{entity} are in no physical group; with shell groups named every element \
             must be in one"
        ));
    }
    for s in shells {
        let n = raw
            .elems
            .iter()
            .filter(|e| matches!(e.etype, 9 | 10 | 16) && names_of(raw, e, 2).iter().any(|x| x == s))
            .count();
        if n > 0 {
            return bad(format!(
                "shell group '{s}': {n} quadratic surface elements (Gmsh types 9, 10 or 16); shells are linear (Shell3, \
                 Shell4), ADR 0931 Q2 (a)"
            ));
        }
    }
    // a surface element in two shell groups: by its node set, since format 2 writes it once per group
    let mut owner: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut both: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for e in &raw.elems {
        if dim_of(e) != Some(2) {
            continue;
        }
        let mut key = e.nodes.clone();
        key.sort_unstable();
        for n in names_of(raw, e, 2) {
            let Some(g) = shells.iter().position(|s| *s == n) else {
                continue;
            };
            match owner.get(&key) {
                Some(&h) if h != g => *both.entry((h.min(g), h.max(g))).or_default() += 1,
                Some(_) => {}
                None => {
                    owner.insert(key.clone(), g);
                }
            }
        }
    }
    if let Some((&(a, b), &n)) = both.iter().next() {
        return bad(format!(
            "{n} surface elements are in both shell groups '{}' and '{}'",
            shells[a], shells[b]
        ));
    }
    Ok(())
}

/// The parsed file with the shell groups' physical tags taken from every surface element, and a surface element left with
/// no group dropped (ADR 0991 D3 step 2).
fn strip(raw: &Raw, shell_tags: &BTreeSet<i64>) -> Raw {
    let mut copy = raw.clone();
    copy.elems = raw
        .elems
        .iter()
        .filter_map(|e| {
            if !matches!(classify(e.etype), Class::Surface(_)) || !e.phys.iter().any(|p| shell_tags.contains(p)) {
                return Some(e.clone());
            }
            let phys: Vec<i64> = e.phys.iter().copied().filter(|p| !shell_tags.contains(p)).collect();
            if phys.iter().all(|&p| p == 0) {
                None
            } else {
                Some(Elem { phys, ..e.clone() })
            }
        })
        .collect();
    copy
}

fn d2(a: Vec3, b: Vec3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

/// The file's mid-edge nodes, matched to their edges by geometry (ADR 0991 D4), or the mesh itself for linear elements.
fn quadratic(
    raw: &Raw,
    mesh: SolidMesh,
    point_tag: &[usize],
    tag_node: &mut HashMap<usize, usize>,
    report: &mut SolidImportReport,
    prisms: bool,
) -> Result<SolidMesh> {
    let vols: Vec<&Elem> = raw
        .elems
        .iter()
        .filter(|e| matches!(classify(e.etype), Class::Cell(..)))
        .collect();
    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
    for e in &vols {
        *counts.entry(e.etype).or_default() += 1;
    }
    if prisms {
        if let Some(n) = counts.get(&13) {
            return bad(format!(
                "{n} volume elements of type 13 (18-node prism) are refused; prisms are read on the opt-in entries \
                 (read_bytes_with_prisms, read_file_with_prisms) as 6-node (type 6, Wedge6) or 15-node (type 18, Wedge15) elements (ADR 1000)"
            ));
        }
    }
    if counts.keys().all(|&t| t == 4 || t == 5 || (prisms && t == 6)) {
        return Ok(mesh);
    }
    let kind = match counts.keys().copied().collect::<Vec<_>>()[..] {
        [11] => ElementKind::Tet10,
        [17] => ElementKind::Hex20,
        [18] if prisms => ElementKind::Wedge15,
        _ => {
            let list: Vec<String> = counts.iter().map(|(t, n)| format!("{n} of type {t}")).collect();
            return bad(format!(
                "the volume elements are {} (counts by Gmsh type); the file's mid-edge nodes are kept only where every \
                 volume element is a 10-node tetrahedron (type 11, Tet10) or every one a 20-node hexahedron (type 17, \
                 Hex20), and a linear file is read as Tet4 or Hex8",
                list.join(", ")
            ));
        }
    };
    let (up, mids) = match kind {
        ElementKind::Tet10 => upgrade_to_tet10(&mesh),
        ElementKind::Wedge15 => upgrade_to_wedge15(&mesh),
        _ => upgrade_to_hex20(&mesh),
    }
    .map_err(fem)?;
    let index: HashMap<usize, usize> = raw.nodes.iter().enumerate().map(|(i, (t, _))| (*t, i)).collect();
    let pos = |t: usize| -> Result<Vec3> {
        index
            .get(&t)
            .map(|&i| raw.nodes[i].1)
            .ok_or_else(|| Error::Io(format!("gmsh: element references unknown node {t}")))
    };
    let nc = kind.corners();
    let mut mid_tag: Vec<Option<usize>> = vec![None; up.nodes().len()];
    for (e, fe) in vols.iter().enumerate() {
        let conn = up.element_nodes(e);
        let mut have: Vec<usize> = conn[..nc].iter().map(|&n| point_tag[n]).collect();
        let mut want: Vec<usize> = fe.nodes[..nc].to_vec();
        have.sort_unstable();
        want.sort_unstable();
        if have != want {
            return bad(format!(
                "volume element {e}: its corner nodes are not those of the solid element built from it"
            ));
        }
        let file_mids = &fe.nodes[nc..];
        let xs: Vec<Vec3> = file_mids.iter().map(|&t| pos(t)).collect::<Result<_>>()?;
        let mut taken = vec![false; xs.len()];
        for (k, [la, lb]) in kind.edges().iter().enumerate() {
            let (pa, pb) = (up.nodes()[conn[*la]], up.nodes()[conn[*lb]]);
            let m = [0.5 * (pa[0] + pb[0]), 0.5 * (pa[1] + pb[1]), 0.5 * (pa[2] + pb[2])];
            let j = (0..xs.len())
                .min_by(|&i, &j| d2(xs[i], m).total_cmp(&d2(xs[j], m)))
                .expect("a quadratic element has mid-edge nodes");
            if taken[j] {
                return bad(format!(
                    "volume element {e}: its mid-edge nodes cannot be matched to its edges one to one (node {} is the \
                     nearest to the midpoints of two edges)",
                    file_mids[j]
                ));
            }
            taken[j] = true;
            let node = conn[nc + k];
            match mid_tag[node] {
                None => mid_tag[node] = Some(file_mids[j]),
                Some(t) if t != file_mids[j] => {
                    return bad(format!(
                        "volume element {e}: the edge of nodes {} and {} has the mid-edge node {} here and {t} in an \
                         earlier element",
                        point_tag[conn[*la]], point_tag[conn[*lb]], file_mids[j]
                    ))
                }
                Some(_) => {}
            }
        }
    }
    let mut coords: Vec<Option<Vec3>> = vec![None; up.nodes().len()];
    for m in &mids {
        let t = mid_tag[m.node].expect("every edge of every element was matched");
        coords[m.node] = Some(pos(t)?);
        tag_node.insert(t, m.node);
    }
    let out = project_mid_edge_nodes(&up, &mids, |m, _| coords[m.node]).map_err(|e| {
        // F-1651 (ADR 1732 A4): where the cell is
        let FemError::InvertedElement {
            element, local_node, ..
        } = e
        else {
            return fem(e);
        };
        let node = up.element_nodes(element)[local_node];
        let p = coords[node].unwrap_or(up.nodes()[node]);
        Error::Io(format!(
            "{e} at ({:.6e}, {:.6e}, {:.6e}): the mid-edge nodes of the file fold this cell",
            p[0], p[1], p[2]
        ))
    })?;
    report.mid_edge_nodes = mids.len();
    report.notes.push(format!(
        "{} mid-edge nodes taken from the file, matched to their edges by geometry ({} {} elements)",
        mids.len(),
        vols.len(),
        kind.name()
    ));
    Ok(out)
}

// A position as a key: the three coordinates, `-0.0` as `0.0`.
fn key(p: Vec3) -> [u64; 3] {
    [(p[0] + 0.0).to_bits(), (p[1] + 0.0).to_bits(), (p[2] + 0.0).to_bits()]
}

/// The shell blocks of the named groups and the rebuilt mesh (ADR 0991 D5).
fn add_shells(
    raw: &Raw,
    solid: SolidMesh,
    shells: &[&str],
    tag_node: &HashMap<usize, usize>,
    report: &mut SolidImportReport,
) -> Result<SolidMesh> {
    let index: HashMap<usize, usize> = raw.nodes.iter().enumerate().map(|(i, (t, _))| (*t, i)).collect();
    let mut nodes: Vec<Vec3> = solid.nodes().to_vec();
    let mut by_tag = tag_node.clone();
    let mut by_pos: HashMap<[u64; 3], usize> = HashMap::new();
    for (i, &p) in nodes.iter().enumerate() {
        by_pos.entry(key(p)).or_insert(i);
    }
    // (kind, connectivity, group)
    let mut blocks: Vec<(ElementKind, Vec<usize>, usize)> = Vec::new();
    for (g, name) in shells.iter().enumerate() {
        for (etype, kind) in [(2, ElementKind::Shell3), (3, ElementKind::Shell4)] {
            let mut conn = Vec::new();
            for e in &raw.elems {
                if e.etype != etype || !names_of(raw, e, 2).iter().any(|x| x == name) {
                    continue;
                }
                for &t in &e.nodes {
                    let n = match by_tag.get(&t) {
                        Some(&n) => n,
                        None => {
                            let i = *index
                                .get(&t)
                                .ok_or_else(|| Error::Io(format!("gmsh: element references unknown node {t}")))?;
                            let p = raw.nodes[i].1;
                            let n = match by_pos.get(&key(p)) {
                                Some(&n) => {
                                    report.shared_by_position += 1;
                                    n
                                }
                                None => {
                                    nodes.push(p);
                                    by_pos.insert(key(p), nodes.len() - 1);
                                    nodes.len() - 1
                                }
                            };
                            by_tag.insert(t, n);
                            n
                        }
                    };
                    conn.push(n);
                }
            }
            if !conn.is_empty() {
                blocks.push((kind, conn, g));
            }
        }
    }
    let mut out = SolidMesh::new(nodes).map_err(fem)?;
    for b in solid.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).map_err(fem)?;
    }
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); shells.len()];
    let mut group_nodes: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); shells.len()];
    let mut counts = vec![[0usize; 2]; shells.len()];
    for (kind, conn, g) in blocks {
        let start = out.n_elements();
        let n = conn.len() / kind.nodes_per_element();
        group_nodes[g].extend(conn.iter().copied());
        out.add_block(kind, conn).map_err(fem)?;
        members[g].extend(start..start + n);
        counts[g][usize::from(kind == ElementKind::Shell4)] += n;
        report.shell_elements += n;
    }
    for name in solid.node_set_names().filter(|&n| n != "all") {
        out.add_node_set(name, solid.node_set(name).expect("listed").to_vec())
            .map_err(fem)?;
    }
    for name in solid.element_set_names().filter(|&n| n != "all") {
        out.add_element_set(name, solid.element_set(name).expect("listed").to_vec())
            .map_err(fem)?;
    }
    for name in solid.surface_set_names() {
        out.add_surface_set(name, solid.surface_set(name).expect("listed").to_vec())
            .map_err(fem)?;
    }
    for (g, name) in shells.iter().enumerate() {
        out.add_element_set(name, std::mem::take(&mut members[g]))
            .map_err(fem)?;
        out.add_node_set(name, group_nodes[g].iter().copied().collect())
            .map_err(fem)?;
        report.notes.push(format!(
            "shell group '{name}': {} Shell3 and {} Shell4 elements",
            counts[g][0], counts[g][1]
        ));
    }
    let (nn, ne) = (out.nodes().len(), out.n_elements());
    out.add_node_set("all", (0..nn).collect()).map_err(fem)?;
    out.add_element_set("all", (0..ne).collect()).map_err(fem)?;
    if report.shared_by_position > 0 {
        report.notes.push(format!(
            "{} shell nodes share the node at their position under another tag",
            report.shared_by_position
        ));
    }
    Ok(out)
}
