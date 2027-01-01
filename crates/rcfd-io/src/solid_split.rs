//! A body of a solid mesh split along surfaces into two that share no node, with the same nodes on both sides (F-1770,
//! ADR 1826). The cells are cut by [`rcfd_mesh::body_split`]; here are the names, the middle nodes, the two sides of the
//! new faces, and what is told of them.

use crate::gmsh;
use crate::gmsh_solid::{self, SolidImportOptions};
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_core::{Error, Result};
use rcfd_fem::convert::{from_mesh_with, interior_surfaces, ConvertOptions};
use rcfd_fem::mesh::{ElementKind, FaceRef, SolidMesh};
use rcfd_mesh::body_split::{onto, sides, split as cut, CutSurface, Tets, FAR, ON_SURFACE};
use rcfd_mesh::remesh::mean_ratio;
use rcfd_mesh::Mesh;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// A cell that the split changed is told as a sliver below this mean ratio (D10).
pub const SLIVER: f64 = 0.1;
/// Below this the split is refused (D10).
pub const TOO_FLAT: f64 = 0.01;
/// The middle nodes around are bent along where `det J` at a node of a ten-node cell falls below this part of what it is
/// with straight edges (D17).
const BENT: f64 = 0.2;
/// Slivers told one by one.
const TOLD: usize = 10;
/// The cosine of the largest angle between a new face and the surface it is named after (D8).
const ALONG: f64 = 0.866_025_403_784_438_6;

/// What is to be split and how.
#[derive(Debug, Clone)]
pub struct SplitRequest {
    /// The element set to split; may be left out if the mesh has one body.
    pub body: Option<String>,
    /// The name of the new body.
    pub name: String,
    /// The surfaces with the names of their faces; the new body lies inside all of them.
    pub surfaces: Vec<(String, CutSurface)>,
}

/// One of the two bodies.
#[derive(Debug, Clone, Serialize)]
pub struct BodyReport {
    /// Its name.
    pub name: String,
    /// Its cells.
    pub cells: usize,
    /// Its volume.
    pub volume: f64,
    /// The parts that hang together by faces.
    pub pieces: usize,
}

/// New faces of one name, which both bodies have.
#[derive(Debug, Clone, Serialize)]
pub struct FaceReport {
    /// The names on the new body and on the old one.
    pub names: [String; 2],
    /// Faces on each side.
    pub faces: usize,
    /// Nodes on each side.
    pub nodes: usize,
    /// Area of each side.
    pub area: f64,
    /// The largest distance of one of its nodes from its surface; none for the faces that lie on no surface.
    pub off: Option<f64>,
    /// The root mean square of these distances.
    pub off_rms: Option<f64>,
}

/// A named face that is now on both bodies.
#[derive(Debug, Clone, Serialize)]
pub struct DividedFace {
    /// Its name, still over both parts.
    pub name: String,
    /// The names of its parts on the new body and on the old one, without one that is another face already.
    pub parts: Vec<String>,
}

/// A bad cell (D10).
#[derive(Debug, Clone, Serialize)]
pub struct Sliver {
    /// Its number in the file written.
    pub cell: usize,
    /// The body it is in.
    pub body: String,
    /// Mean ratio: 1 for the regular tetrahedron, 0 for a flat one.
    pub quality: f64,
    /// Volume.
    pub volume: f64,
    /// Shortest and longest edge.
    pub edges: [f64; 2],
    /// Centre.
    pub at: Vec3,
}

/// What a split did; lengths as in the mesh.
#[derive(Debug, Clone, Serialize)]
pub struct SplitReport {
    /// The new body, then the old one.
    pub bodies: Vec<BodyReport>,
    /// The new faces.
    pub faces: Vec<FaceReport>,
    /// The faces from before that are on both bodies.
    pub divided: Vec<DividedFace>,
    /// Nodes moved onto a surface.
    pub moved_nodes: usize,
    /// Edges cut.
    pub cut_edges: usize,
    /// Steps of the repair.
    pub repairs: usize,
    /// Smallest mean ratio of a cell before and after; none for cells other than tetrahedra.
    pub worst_quality: Option<[f64; 2]>,
    /// Cells below [`SLIVER`] that the split made.
    pub slivers: usize,
    /// The worst of them.
    pub worst_slivers: Vec<Sliver>,
    /// Cells below [`SLIVER`] that were so before.
    pub slivers_before: usize,
    /// What the file leaves out.
    pub notes: Vec<String>,
}

fn refused<T>(m: impl Into<String>) -> Result<T> {
    Err(Error::Mesh(m.into()))
}

fn fem(e: rcfd_fem::error::FemError) -> Error {
    Error::Mesh(e.to_string())
}

/// Why `surfaces` do not split a body: which of them leaves nothing of it, and where the body is.
fn no_split(nodes: &[Vec3], cells: &[&[usize]], surfaces: &[(String, CutSurface)], nothing: bool) -> String {
    let corners = || cells.iter().flat_map(|c| c.iter()).map(|&n| nodes[n]);
    let low = corners().fold([f64::INFINITY; 3], |a, p| [0, 1, 2].map(|k| a[k].min(p[k])));
    let high = corners().fold([f64::NEG_INFINITY; 3], |a, p| [0, 1, 2].map(|k| a[k].max(p[k])));
    let reach = ["x", "y", "z"].iter().enumerate();
    let reach: Vec<String> = reach
        .map(|(k, n)| format!("{n} {:.6e} to {:.6e}", low[k], high[k]))
        .collect();
    let reach = format!("The body reaches from {}; lengths are as in the mesh", reach.join(", "));
    if !nothing {
        return format!("all of it lies inside. {reach}");
    }
    // a cell is inside by its middle
    let inside: Vec<Vec<bool>> = cells
        .iter()
        .map(|c| {
            let m = scale(c.iter().fold([0.0; 3], |a, &n| add(a, nodes[n])), 1.0 / c.len() as f64);
            surfaces.iter().map(|s| s.1.value(m) < 0.0).collect()
        })
        .collect();
    let quoted = |list: Vec<usize>| -> Vec<String> { list.iter().map(|&s| format!("'{}'", surfaces[s].0)).collect() };
    let all = 0..surfaces.len();
    let empty: Vec<usize> = all.clone().filter(|&s| !inside.iter().any(|i| i[s])).collect();
    let blamed = |s: usize| empty.is_empty() || empty.contains(&s);
    let plane = all
        .clone()
        .any(|s| blamed(s) && matches!(surfaces[s].1, CutSurface::Plane { .. }));
    let alone = quoted(empty.clone());
    let why = if !alone.is_empty() {
        format!("nothing of it lies inside {}", alone.join(", nor inside "))
    } else {
        let but = |s: usize| inside.iter().any(|i| (0..i.len()).all(|k| k == s || i[k]));
        let one = quoted(all.filter(|&s| but(s)).collect());
        let without = if one.is_empty() {
            String::new()
        } else {
            format!(", but something does without {}", one.join(" or without "))
        };
        format!("nothing of it lies inside all of them at once{without}")
    };
    let turn = if plane {
        ". The normal of a plane points to the new body"
    } else {
        ""
    };
    format!("{why}{turn}. {reach}")
}

fn place(p: Vec3) -> String {
    format!("({:.6e}, {:.6e}, {:.6e})", p[0], p[1], p[2])
}

fn key(nodes: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut k: Vec<usize> = nodes.collect();
    k.sort_unstable();
    k
}

fn pair(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// The mesh between reading and writing.
struct Cells {
    kind: ElementKind,
    points: Vec<Vec3>,
    /// All nodes of each cell.
    nodes: Vec<Vec<usize>>,
    /// The group of each cell.
    group: Vec<usize>,
    inside: Vec<bool>,
    /// Names of faces by their sorted corners.
    named: BTreeMap<Vec<usize>, usize>,
    before: Vec<f64>,
    changed: Vec<bool>,
}

impl Cells {
    fn corners(&self, c: usize) -> &[usize] {
        &self.nodes[c][..self.kind.corners()]
    }

    fn face(&self, c: usize, f: usize) -> Vec<usize> {
        let corners = self.kind.corners_of_face(f);
        key(self.kind.faces()[f][..corners].iter().map(|&l| self.nodes[c][l]))
    }

    /// Every face with its one or two cells.
    fn faces(&self) -> BTreeMap<Vec<usize>, Vec<FaceRef>> {
        let mut out: BTreeMap<Vec<usize>, Vec<FaceRef>> = BTreeMap::new();
        for element in 0..self.nodes.len() {
            for face in 0..self.kind.n_faces() {
                out.entry(self.face(element, face))
                    .or_default()
                    .push(FaceRef { element, face });
            }
        }
        out
    }

    fn quality(&self, c: usize) -> Option<f64> {
        let p: [Vec3; 4] = self
            .corners(c)
            .iter()
            .map(|&n| self.points[n])
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        Some(mean_ratio(&p))
    }
}

/// The smallest `det J` at a node of a ten-node tetrahedron, as a part of the one with straight edges.
fn least_jacobian(gradients: &[Vec<Vec3>], p: &[Vec3]) -> f64 {
    let straight = dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0]));
    let det = gradients.iter().map(|g| {
        let mut j = [[0.0; 3]; 3];
        for (x, d) in p.iter().zip(g) {
            for (row, d) in j.iter_mut().zip(d) {
                *row = add(*row, scale(*x, *d));
            }
        }
        dot(cross(j[0], j[1]), j[2])
    });
    det.fold(f64::INFINITY, f64::min) / straight
}

impl Cells {
    /// Bends the free edges of ten-node cells that the curved new faces press flat (D17). `fixed` are the middle nodes of
    /// the new faces. Gives how many middle nodes were moved.
    fn bend_along(&mut self, faces: &BTreeMap<Vec<usize>, Vec<FaceRef>>, fixed: &BTreeSet<usize>) -> Result<usize> {
        let kind = self.kind;
        let at: Vec<Vec3> = kind.reference_nodes().to_vec();
        let gradients: Vec<Vec<Vec3>> = at.into_iter().map(|xi| kind.shape_gradients(xi)).collect();
        let least = |points: &[Vec3], c: &[usize]| {
            least_jacobian(&gradients, &c.iter().map(|&n| points[n]).collect::<Vec<_>>())
        };
        let near: Vec<usize> = (0..self.nodes.len())
            .filter(|&c| self.nodes[c][4..].iter().any(|m| fixed.contains(m)))
            .collect();
        let mut bad: Vec<usize> = near
            .into_iter()
            .filter(|&c| least(&self.points, &self.nodes[c]) < BENT)
            .collect();
        if bad.is_empty() {
            return Ok(0);
        }
        let mut star: HashMap<usize, Vec<usize>> = HashMap::new();
        for (c, nodes) in self.nodes.iter().enumerate() {
            for &m in &nodes[4..] {
                star.entry(m).or_default().push(c);
            }
        }
        // the normals of the kept faces at each edge, which its middle node stays in
        let mut held: HashMap<(usize, usize), Vec<Vec3>> = HashMap::new();
        for (k, f) in faces {
            let inner = f.len() == 2 && self.group[f[0].element] == self.group[f[1].element];
            if inner && !self.named.contains_key(k) {
                continue;
            }
            let p = |i: usize| self.points[k[i]];
            let n = unit(cross(sub(p(1), p(0)), sub(p(2), p(0))));
            for e in [(0, 1), (0, 2), (1, 2)] {
                held.entry((k[e.0], k[e.1])).or_default().push(n);
            }
        }
        let mut moved = BTreeSet::new();
        for _ in 0..20 {
            let mut next = BTreeSet::new();
            for &c in &bad {
                let nodes = self.nodes[c].clone();
                if least(&self.points, &nodes) >= BENT {
                    continue;
                }
                let bend = |points: &[Vec3], i: usize| {
                    let [a, b] = kind.edges()[i];
                    let chord = scale(add(points[nodes[a]], points[nodes[b]]), 0.5);
                    sub(points[nodes[4 + i]], chord)
                };
                let mut best: Option<(f64, usize, Vec3)> = None;
                for i in 0..6 {
                    let (m, [a, b]) = (nodes[4 + i], kind.edges()[i]);
                    let normals = held.get(&pair(nodes[a], nodes[b])).map_or(&[][..], Vec::as_slice);
                    let size = norm(sub(self.points[nodes[a]], self.points[nodes[b]]));
                    let own = bend(&self.points, i);
                    // a middle node on a curved outside stays
                    if fixed.contains(&m) || normals.iter().any(|n| dot(own, *n).abs() > 1e-9 * size) {
                        continue;
                    }
                    let mut base: Vec<Vec3> = Vec::new();
                    for n in normals {
                        let rest = base.iter().fold(*n, |r, x| sub(r, scale(*x, dot(*n, *x))));
                        if norm(rest) > 1e-6 {
                            base.push(unit(rest));
                        }
                    }
                    let around = &star[&m];
                    let old = around.iter().map(|&c| least(&self.points, &self.nodes[c]));
                    let old = old.fold(f64::INFINITY, f64::min);
                    let given = self.points[m];
                    for j in (0..6).filter(|j| *j != i) {
                        let d = bend(&self.points, j);
                        let d = base.iter().fold(d, |r, x| sub(r, scale(*x, dot(r, *x))));
                        for part in [0.5, 0.25, 0.1, -0.1, -0.25] {
                            let x = add(given, scale(d, part));
                            self.points[m] = x;
                            let q = around.iter().map(|&c| least(&self.points, &self.nodes[c]));
                            let q = q.fold(f64::INFINITY, f64::min);
                            self.points[m] = given;
                            if q > old + 1e-3 && best.map_or(true, |b| q - old > b.0) {
                                best = Some((q - old, m, x));
                            }
                        }
                    }
                }
                if let Some((_, m, x)) = best {
                    self.points[m] = x;
                    moved.insert(m);
                    next.extend(star[&m].iter().copied());
                }
            }
            if next.is_empty() {
                break;
            }
            next.extend(bad.iter().copied());
            bad = next.into_iter().collect();
        }
        let worst = bad.iter().map(|&c| (least(&self.points, &self.nodes[c]), c));
        if let Some((q, c)) = worst.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|w| w.0 <= 0.0) {
            let p = self.nodes[c][..4].iter().map(|&n| self.points[n]);
            return refused(format!(
                "the curved face turns a ten-node cell inside out at {} (det J {q:.2} of the one with straight edges): the \
                 cells there are too large for the radius, or the surface runs too close along the outside. Mesh finer \
                 there, move the surface, or split a mesh without middle nodes",
                place(scale(p.fold([0.0; 3], add), 0.25))
            ));
        }
        Ok(moved.len())
    }
}

/// The shortest edge at each node.
fn shortest(points: &[Vec3], cells: &[&[usize]], edges: &[[usize; 2]]) -> Vec<f64> {
    let mut out = vec![f64::INFINITY; points.len()];
    for cell in cells {
        for &[a, b] in edges {
            let (a, b) = (cell[a], cell[b]);
            let l = norm(sub(points[a], points[b]));
            out[a] = out[a].min(l);
            out[b] = out[b].min(l);
        }
    }
    out
}

/// A mesh for [`split`]: its elements and its named faces between them.
pub type Solid = (SolidMesh, Vec<(String, Vec<FaceRef>)>);

/// The elements of a mesh of cells.
pub fn of_mesh(flow: &Mesh) -> Result<Solid> {
    let solid = from_mesh_with(flow, &ConvertOptions::with_prisms()).map_err(fem)?;
    let interior = interior_surfaces(flow, &solid).map_err(fem)?;
    Ok((solid, interior))
}

/// A Gmsh file with its middle nodes, or `None` for a file that is none.
pub fn read_gmsh(path: impl AsRef<Path>) -> Result<Option<Solid>> {
    if path.as_ref().is_dir() {
        return Ok(None);
    }
    let data = std::fs::read(path)?;
    if !data.starts_with(b"$MeshFormat") {
        return Ok(None);
    }
    // the one reader keeps the middle nodes, the other the named faces between cells
    let (solid, _) = gmsh_solid::read_bytes_with_prisms(&data, &SolidImportOptions::default())?;
    let interior = interior_surfaces(&gmsh::read_bytes(&data)?, &solid).map_err(fem)?;
    Ok(Some((solid, interior)))
}

/// Splits `mesh`; `interior` are its named faces between cells, as [`rcfd_fem::convert::interior_surfaces`] gives them.
pub fn split(
    mesh: &SolidMesh,
    interior: &[(String, Vec<FaceRef>)],
    request: &SplitRequest,
) -> Result<(SolidMesh, SplitReport)> {
    let [block] = mesh.blocks() else {
        return refused("only a mesh with one kind of cell can be split");
    };
    let kind = block.kind();
    if !kind.is_solid() {
        return refused(format!("elements {} cannot be split", kind.name()));
    }
    let tets = matches!(kind, ElementKind::Tet4 | ElementKind::Tet10);
    if request.surfaces.is_empty() {
        return refused("no surface is given");
    }

    // the bodies: cells with the same sets are one group
    let sets: Vec<&str> = mesh.element_set_names().filter(|n| *n != "all").collect();
    let mut of_cell: Vec<Vec<String>> = vec![Vec::new(); mesh.n_elements()];
    for n in &sets {
        for &e in mesh.element_set(n).unwrap_or_default() {
            of_cell[e].push(n.to_string());
        }
    }
    let old_name = match &request.body {
        Some(b) if sets.contains(&b.as_str()) => b.clone(),
        Some(b) => return refused(format!("the mesh has no body '{b}'; it has: {}", sets.join(", "))),
        None if sets.is_empty() => {
            of_cell.iter_mut().for_each(|s| s.push("body".into()));
            "body".to_string()
        }
        None if sets.len() == 1 && of_cell.iter().all(|s| !s.is_empty()) => sets[0].to_string(),
        None => return refused(format!("say which body to split: {}", sets.join(", "))),
    };
    let new_name = request.name.as_str();
    if new_name.is_empty() || new_name == "all" || new_name.contains(['"', '\n', '\r']) {
        return refused(format!("'{new_name}' cannot be the name of a body"));
    }
    if new_name == old_name || sets.contains(&new_name) {
        return refused(format!("the mesh has a body '{new_name}' already"));
    }
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut number: BTreeMap<&Vec<String>, usize> = BTreeMap::new();
    let mut group = Vec::with_capacity(of_cell.len());
    for s in &of_cell {
        group.push(*number.entry(s).or_insert_with(|| {
            groups.push(s.clone());
            groups.len() - 1
        }));
    }
    let in_body: Vec<bool> = groups.iter().map(|g| g.contains(&old_name)).collect();

    // the named faces
    let mut names: Vec<String> = Vec::new();
    let mut of_face: BTreeMap<Vec<usize>, BTreeSet<usize>> = BTreeMap::new();
    let outer = mesh.surface_set_names().filter(|n| *n != "all");
    let outer = outer.map(|n| (n, mesh.surface_set(n).unwrap_or_default()));
    for (n, faces) in outer.chain(interior.iter().map(|(n, f)| (n.as_str(), f.as_slice()))) {
        let i = names.iter().position(|x| x == n).unwrap_or_else(|| {
            names.push(n.to_string());
            names.len() - 1
        });
        for &f in faces {
            let nodes = mesh.face_nodes(f);
            let corners = key(nodes[..kind.corners_of_face(f.face)].iter().copied());
            of_face.entry(corners).or_default().insert(i);
        }
    }
    // faces with the same names have one number
    let mut alike: Vec<BTreeSet<usize>> = of_face.values().cloned().collect();
    alike.sort();
    alike.dedup();
    let number_of = |n: &BTreeSet<usize>| alike.binary_search(n).expect("one of them");
    let named = of_face.iter().map(|(k, n)| (k.clone(), number_of(n))).collect();
    let mut face_names: Vec<&str> = request.surfaces.iter().map(|s| s.0.as_str()).collect();
    // the faces on no surface; another name if the mesh has a face of that one
    let taken = |n: &str| {
        names
            .iter()
            .any(|x| *x == n || *x == format!("{new_name}.{n}") || *x == format!("{old_name}.{n}"))
    };
    let rest = (1..).map(|i| {
        if i == 1 {
            "edge".to_string()
        } else {
            format!("edge_{i}")
        }
    });
    let rest = rest.into_iter().find(|n| !taken(n)).expect("a free name");
    face_names.push(&rest);
    for (i, n) in face_names.iter().enumerate() {
        if n.is_empty() || n.contains(['"', '\n', '\r']) || face_names[..i].contains(n) {
            return refused(format!(
                "the face name '{n}' is empty, used twice or the one for faces that lie on no surface"
            ));
        }
        for full in [format!("{new_name}.{n}"), format!("{old_name}.{n}")] {
            if names.contains(&full) || mesh.node_set(&full).is_some() {
                return refused(format!("the mesh has a face or node set '{full}' already"));
            }
        }
    }
    let mut notes = Vec::new();
    for n in mesh
        .node_set_names()
        .filter(|n| *n != "all" && mesh.surface_set(n).is_none())
    {
        notes.push(format!(
            "node set '{n}' belongs to no face and is left out: a .msh file has no place for it"
        ));
    }

    let surfaces: Vec<CutSurface> = request.surfaces.iter().map(|s| s.1.clone()).collect();
    let all: Vec<&[usize]> = (0..mesh.n_elements()).map(|e| mesh.element_nodes(e)).collect();
    let body: Vec<usize> = (0..all.len()).filter(|&e| in_body[group[e]]).collect();
    let in_cells: Vec<&[usize]> = body.iter().map(|&e| &all[e][..kind.corners()]).collect();
    let near: Vec<f64> = shortest(mesh.nodes(), &all, kind.edges())
        .iter()
        .map(|l| l * ON_SURFACE)
        .collect();
    let mut work = Cells {
        kind,
        points: mesh.nodes().to_vec(),
        nodes: Vec::new(),
        inside: vec![false; all.len()],
        group: group.clone(),
        named,
        before: Vec::new(),
        changed: vec![false; all.len()],
    };
    let (mut moved_nodes, mut cut_edges, mut repairs) = (0, 0, 0);
    let mut on: Vec<BTreeSet<usize>> = Vec::new();
    let mut through_nodes = false;
    match sides(mesh.nodes(), &near, &in_cells, kind.edges(), &surfaces) {
        Ok(side) => {
            work.nodes = all.iter().map(|c| c.to_vec()).collect();
            for (&e, s) in body.iter().zip(side) {
                work.inside[e] = s;
            }
            work.before = (0..all.len()).map(|c| work.quality(c).unwrap_or(1.0)).collect();
        }
        Err(t) if !tets => {
            return refused(format!(
                "cells {} are not cut, and the surface '{}' goes through some: the worst at {}, whose nearest node is \
                 {:.3e} off it. Mesh the body along the surface, or with tetrahedra",
                kind.name(),
                request.surfaces[t.surface].0,
                place(t.at),
                t.distance
            ))
        }
        Err(_) => {
            let mut input = Tets {
                points: mesh.nodes().to_vec(),
                cells: all.iter().map(|c| [c[0], c[1], c[2], c[3]]).collect(),
                body: group.clone(),
                ..Tets::default()
            };
            for (f, &i) in &work.named {
                input.faces.insert([f[0], f[1], f[2]], i);
            }
            if kind == ElementKind::Tet10 {
                for c in &all {
                    for (k, &[a, b]) in kind.edges().iter().enumerate() {
                        let (pa, pb) = (mesh.nodes()[c[a]], mesh.nodes()[c[b]]);
                        let bend = sub(mesh.nodes()[c[4 + k]], scale(add(pa, pb), 0.5));
                        if norm(bend) > 1e-12 * norm(sub(pa, pb)) {
                            input.bends.insert(pair(c[a], c[b]), bend);
                        }
                    }
                }
            }
            let split = group.iter().map(|&g| in_body[g]).collect();
            let out = cut(input, split, &surfaces)?;
            (moved_nodes, cut_edges, repairs) = (out.moved, out.cut, out.repaired);
            (on, through_nodes) = (out.on, out.bent);
            work.group = out.mesh.body;
            work.points = out.mesh.points;
            work.nodes = out.mesh.cells.iter().map(|c| c.to_vec()).collect();
            work.named = out.mesh.faces.iter().map(|(f, &i)| (f.to_vec(), i)).collect();
            (work.inside, work.before, work.changed) = (out.inside, out.before, out.changed);
            if kind == ElementKind::Tet10 {
                // an edge that is as it was keeps its middle node to the last bit
                let mut given: HashMap<(usize, usize), usize> = HashMap::new();
                for c in &all {
                    for (k, &[a, b]) in kind.edges().iter().enumerate() {
                        given.insert(pair(c[a], c[b]), c[4 + k]);
                    }
                }
                let stays = |n: usize, points: &[Vec3]| mesh.nodes().get(n) == Some(&points[n]);
                let mut middle: HashMap<(usize, usize), usize> = HashMap::new();
                for c in &mut work.nodes {
                    for &[a, b] in kind.edges() {
                        let e = pair(c[a], c[b]);
                        let points = &mut work.points;
                        let node = *middle.entry(e).or_insert_with(|| {
                            let straight = scale(add(points[e.0], points[e.1]), 0.5);
                            let new = out.mesh.bends.get(&e).map_or(straight, |d| add(straight, *d));
                            let same = stays(e.0, points) && stays(e.1, points);
                            points.push(given.get(&e).filter(|_| same).map_or(new, |&m| mesh.nodes()[m]));
                            points.len() - 1
                        });
                        c.push(node);
                    }
                }
            }
        }
    }
    let n_in = work.inside.iter().filter(|i| **i).count();
    if n_in == 0 || (0..work.nodes.len()).all(|c| !in_body[work.group[c]] || work.inside[c]) {
        return refused(format!(
            "the surfaces do not split the body '{old_name}': {}",
            no_split(mesh.nodes(), &in_cells, &request.surfaces, n_in == 0)
        ));
    }

    // another body that hangs on the new one would lose its hold
    let mut inner: BTreeSet<usize> = BTreeSet::new();
    for c in (0..work.nodes.len()).filter(|&c| work.inside[c]) {
        inner.extend(work.nodes[c].iter().copied());
    }
    for c in (0..work.nodes.len()).filter(|&c| !in_body[work.group[c]]) {
        if let Some(&n) = work.nodes[c].iter().find(|n| inner.contains(n)) {
            return refused(format!(
                "a cell of the group '{}' shares a node with the new body at {}; it would be cut off without a word",
                groups[work.group[c]].join(", "),
                place(work.points[n])
            ));
        }
    }

    // the new faces
    let faces = work.faces();
    let new: Vec<(&Vec<usize>, FaceRef, FaceRef)> = faces
        .iter()
        .filter_map(|(k, f)| match f[..] {
            [a, b] if work.inside[a.element] && !work.inside[b.element] => Some((k, a, b)),
            [a, b] if work.inside[b.element] && !work.inside[a.element] => Some((k, b, a)),
            _ => None,
        })
        .collect();
    let near: Vec<f64> = {
        let cells: Vec<&[usize]> = work.nodes.iter().map(Vec::as_slice).collect();
        shortest(&work.points, &cells, kind.edges())
            .iter()
            .map(|l| l * ON_SURFACE)
            .collect()
    };
    let lies_on = |n: usize, s: usize| {
        on.get(n).is_some_and(|o| o.contains(&s)) || surfaces[s].value(work.points[n]).abs() <= near[n]
    };
    let named_as: Vec<usize> = new
        .iter()
        .map(|(k, _, _)| {
            let p: Vec<Vec3> = k.iter().map(|&n| work.points[n]).collect();
            let normal = if p.len() == 3 {
                unit(cross(sub(p[1], p[0]), sub(p[2], p[0])))
            } else {
                // the corners are sorted by number: the longest of the three products is not flat
                let x = [(1, 2, 3), (2, 1, 3), (3, 1, 2)].map(|(a, b, c)| cross(sub(p[a], p[0]), sub(p[c], p[b])));
                unit(
                    x.into_iter()
                        .max_by(|a, b| norm(*a).total_cmp(&norm(*b)))
                        .expect("three"),
                )
            };
            let middle = scale(p.iter().fold([0.0; 3], |a, b| add(a, *b)), 1.0 / p.len() as f64);
            // where the cut goes through nodes off the surface, a steep face belongs to it all the same (D19)
            let bent = |s: usize| k.iter().any(|&n| surfaces[s].value(work.points[n]).abs() > near[n]);
            (0..surfaces.len())
                .filter(|&s| k.iter().all(|&n| lies_on(n, s)))
                .map(|s| (dot(surfaces[s].distance(middle).1, normal).abs(), s))
                .filter(|x| x.0 >= ALONG || bent(x.1))
                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
                .or_else(|| {
                    // beside such a node: the surface that the whole face is near to
                    let edges = (0..p.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
                    let short = edges.map(|(i, j)| norm(sub(p[i], p[j]))).fold(f64::INFINITY, f64::min);
                    (0..surfaces.len())
                        .filter(|_| through_nodes)
                        .map(|s| (p.iter().map(|&x| surfaces[s].value(x).abs()).fold(0.0, f64::max), s))
                        .filter(|x| x.0 <= FAR * short)
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
                })
                .map_or(surfaces.len(), |x| x.1)
        })
        .collect();

    // the middle nodes of the new faces, onto the surfaces
    let corners = kind.corners();
    if kind.nodes_per_element() > corners {
        let mut edges: BTreeMap<(usize, usize), (usize, BTreeSet<usize>)> = BTreeMap::new();
        for ((k, a, _), &s) in new.iter().zip(&named_as) {
            for (i, &[x, y]) in kind.edges().iter().enumerate() {
                let c = &work.nodes[a.element];
                if k.contains(&c[x]) && k.contains(&c[y]) {
                    let e = edges
                        .entry(pair(c[x], c[y]))
                        .or_insert((c[corners + i], BTreeSet::new()));
                    if s < surfaces.len() {
                        e.1.insert(s);
                    }
                }
            }
        }
        // the flat faces outside that such an edge lies in
        let mut flat: BTreeMap<(usize, usize), Vec<Vec3>> = BTreeMap::new();
        for (k, f) in &faces {
            if f.len() == 2 && !work.named.contains_key(k) {
                continue;
            }
            let p = |i: usize| work.points[k[i]];
            let n = unit(cross(sub(p(1), p(0)), sub(p(2), p(0))));
            for (i, &a) in k.iter().enumerate() {
                for &b in &k[i + 1..] {
                    if let Some((m, _)) = edges.get(&(a, b)) {
                        let d = sub(work.points[*m], work.points[a]);
                        if dot(d, n).abs() <= 1e-9 * norm(d) {
                            flat.entry((a, b)).or_default().push(n);
                        }
                    }
                }
            }
        }
        let fixed: BTreeSet<usize> = edges.values().map(|e| e.0).collect();
        for (e, (m, on)) in edges {
            // beside a node that the cut goes through the edge stays straight (D19)
            let off = |n: usize, s: &usize| surfaces[*s].value(work.points[n]).abs() > near[n];
            if on.iter().any(|s| off(e.0, s) || off(e.1, s)) {
                continue;
            }
            let size = norm(sub(work.points[e.0], work.points[e.1]));
            let on: Vec<&CutSurface> = on.iter().map(|&s| &surfaces[s]).collect();
            let held = flat.get(&e).map_or(&[][..], Vec::as_slice);
            if let Some(x) = onto(work.points[m], &on, held, size) {
                work.points[m] = x;
            }
        }
        if kind == ElementKind::Tet10 {
            let n = work.bend_along(&faces, &fixed)?;
            if n > 0 {
                notes.push(format!(
                    "{n} middle nodes inside the bodies were moved, so that the cells beside the curved new faces stay whole"
                ));
            }
        }
    }

    // two nodes for each that both sides use; the group of the new body
    let mut outer: BTreeSet<usize> = BTreeSet::new();
    for c in (0..work.nodes.len()).filter(|&c| !work.inside[c]) {
        outer.extend(work.nodes[c].iter().copied());
    }
    let mut twin: HashMap<usize, usize> = HashMap::new();
    for n in inner.intersection(&outer) {
        twin.insert(*n, work.points.len());
        work.points.push(work.points[*n]);
    }
    let with_new = |g: usize| -> Vec<String> {
        let mut s: Vec<String> = groups[g].iter().filter(|n| **n != old_name).cloned().collect();
        s.push(new_name.to_string());
        s
    };
    let mut order: Vec<usize> = (0..work.nodes.len()).collect();
    order.sort_by_key(|&c| (work.inside[c], work.group[c]));
    let mut position = vec![0; order.len()];
    for (i, &c) in order.iter().enumerate() {
        position[c] = i;
    }

    // the new mesh, its nodes numbered as they come
    let mut number: HashMap<usize, usize> = HashMap::new();
    let mut points = Vec::new();
    let mut connectivity = Vec::new();
    let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, &c) in order.iter().enumerate() {
        for &n in &work.nodes[c] {
            let n = if work.inside[c] { *twin.get(&n).unwrap_or(&n) } else { n };
            connectivity.push(*number.entry(n).or_insert_with(|| {
                points.push(work.points[n]);
                points.len() - 1
            }));
        }
        let g = work.group[c];
        for s in if work.inside[c] { with_new(g) } else { groups[g].clone() } {
            members.entry(s).or_default().push(i);
        }
    }
    let mut out = SolidMesh::new(points).map_err(fem)?;
    out.add_block(kind, connectivity).map_err(fem)?;
    for (n, list) in members {
        out.add_element_set(&n, list).map_err(fem)?;
    }
    let moved = |f: FaceRef| FaceRef {
        element: position[f.element],
        face: f.face,
    };
    let mut old_faces: Vec<Vec<FaceRef>> = vec![Vec::new(); names.len()];
    for (k, &i) in &work.named {
        let Some(f) = faces.get(k) else {
            return refused("a named face was lost; this is an error of rcfd");
        };
        let apart = f.len() == 2 && work.inside[f[0].element] != work.inside[f[1].element];
        for &n in &alike[i] {
            old_faces[n].extend(f[..if apart { 2 } else { 1 }].iter().map(|&f| moved(f)));
        }
    }
    let mut divided = Vec::new();
    for (n, list) in names.iter().zip(old_faces) {
        if list.is_empty() {
            continue;
        }
        // a face on both bodies gets a name for its part on each
        let on = |new_body: bool| -> Vec<FaceRef> {
            let here = |f: &&FaceRef| {
                let c = order[f.element];
                in_body[work.group[c]] && work.inside[c] == new_body
            };
            list.iter().filter(here).copied().collect()
        };
        let parts = [on(true), on(false)];
        if parts.iter().all(|p| !p.is_empty()) {
            let mut given = Vec::new();
            for (f, p) in [new_name, old_name.as_str()].iter().zip(parts) {
                let full = format!("{f}.{n}");
                if face_names.contains(&n.as_str()) {
                    return refused(format!(
                        "the part of the face '{n}' on '{f}' would be called {full}, as a new face"
                    ));
                }
                // a split before this one may have given the name, and then it keeps what it means
                if names.contains(&full) {
                    notes.push(format!(
                        "the part of {n} on '{f}' has no name for {n} of its own: {full} is another face"
                    ));
                } else {
                    out.add_surface_set(&full, p).map_err(fem)?;
                    given.push(full);
                }
            }
            divided.push(DividedFace {
                name: n.clone(),
                parts: given,
            });
        }
        out.add_surface_set(n, list).map_err(fem)?;
    }
    let mut face_reports = Vec::new();
    for (s, n) in face_names.iter().enumerate() {
        let here: Vec<usize> = (0..new.len()).filter(|&i| named_as[i] == s).collect();
        if here.is_empty() {
            continue;
        }
        let full = [format!("{new_name}.{n}"), format!("{old_name}.{n}")];
        let side = |new_body: bool| -> Vec<FaceRef> {
            here.iter()
                .map(|&i| moved(if new_body { new[i].1 } else { new[i].2 }))
                .collect()
        };
        out.add_surface_set(&full[0], side(true)).map_err(fem)?;
        out.add_surface_set(&full[1], side(false)).map_err(fem)?;
        let nodes = out.surface_set_nodes(&full[0]).map_err(fem)?;
        let off: Option<Vec<f64>> = surfaces
            .get(s)
            .map(|s| nodes.iter().map(|&n| s.value(out.nodes()[n]).abs()).collect());
        let rms = |d: &Vec<f64>| (d.iter().map(|d| d * d).sum::<f64>() / d.len() as f64).sqrt();
        face_reports.push(FaceReport {
            faces: here.len(),
            nodes: nodes.len(),
            area: side(true).iter().map(|&f| out.face_area(f)).sum(),
            off: off.as_ref().map(|d| d.iter().copied().fold(0.0, f64::max)),
            off_rms: off.as_ref().map(rms),
            names: full,
        });
    }

    // what is told of the cells
    let mut slivers = Vec::new();
    let mut slivers_before = 0;
    let mut worst = f64::INFINITY;
    for (i, &c) in order.iter().enumerate().filter(|_| tets) {
        let q = work.quality(c).expect("a tetrahedron");
        worst = worst.min(q);
        if q >= SLIVER {
            continue;
        }
        if work.before[c] < SLIVER && (!work.changed[c] || q >= TOO_FLAT || work.before[c] < TOO_FLAT) {
            slivers_before += 1;
            continue;
        }
        let p: Vec<Vec3> = work.corners(c).iter().map(|&n| work.points[n]).collect();
        let edges = kind.edges().iter().map(|&[a, b]| norm(sub(p[a], p[b])));
        let edges = edges.fold([f64::INFINITY, 0.0f64], |[lo, hi], l| [lo.min(l), hi.max(l)]);
        slivers.push(Sliver {
            cell: i + 1,
            body: if work.inside[c] {
                new_name.to_string()
            } else {
                groups[work.group[c]].join(", ")
            },
            quality: q,
            volume: dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0,
            edges,
            at: scale(p.iter().fold([0.0; 3], |a, b| add(a, *b)), 0.25),
        });
    }
    slivers.sort_by(|a, b| a.quality.total_cmp(&b.quality).then(a.cell.cmp(&b.cell)));
    if let Some(s) = slivers.first().filter(|s| s.quality < TOO_FLAT) {
        return refused(format!("the split would leave a flat cell: {}", sliver_text(s)));
    }
    let count = slivers.len();
    slivers.truncate(TOLD);
    let report_body = |name: &str, inside: bool| {
        let cells: Vec<usize> = (0..order.len())
            .filter(|&c| work.inside[c] == inside && in_body[work.group[c]])
            .collect();
        let in_order: BTreeSet<usize> = cells.iter().map(|&c| position[c]).collect();
        BodyReport {
            name: name.to_string(),
            cells: cells.len(),
            volume: in_order.iter().map(|&e| out.element_volume(e)).sum(),
            pieces: pieces(&cells, &faces, &work),
        }
    };
    let before = (0..all.len()).filter_map(|e| {
        let p: [Vec3; 4] = all[e][..corners]
            .iter()
            .map(|&n| mesh.nodes()[n])
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        Some(mean_ratio(&p))
    });
    let report = SplitReport {
        bodies: vec![report_body(new_name, true), report_body(&old_name, false)],
        faces: face_reports,
        divided,
        moved_nodes,
        cut_edges,
        repairs,
        worst_quality: tets.then(|| [before.fold(f64::INFINITY, f64::min), worst]),
        slivers: count,
        worst_slivers: slivers,
        slivers_before,
        notes,
    };
    Ok((out, report))
}

/// One line for a bad cell.
pub fn sliver_text(s: &Sliver) -> String {
    format!(
        "cell {} of '{}' at {}: quality {:.4}, volume {:.3e}, edges from {:.3e} to {:.3e}",
        s.cell,
        s.body,
        place(s.at),
        s.quality,
        s.volume,
        s.edges[0],
        s.edges[1]
    )
}

/// How many parts that hang together by faces `cells` are.
fn pieces(cells: &[usize], faces: &BTreeMap<Vec<usize>, Vec<FaceRef>>, work: &Cells) -> usize {
    let mut root: HashMap<usize, usize> = cells.iter().map(|&c| (c, c)).collect();
    fn find(root: &mut HashMap<usize, usize>, mut c: usize) -> usize {
        while root[&c] != c {
            let up = root[&root[&c]];
            root.insert(c, up);
            c = up;
        }
        c
    }
    let mut n = cells.len();
    for f in faces.values() {
        if let [a, b] = f[..] {
            let (a, b) = (a.element, b.element);
            if work.inside[a] == work.inside[b] && root.contains_key(&a) && root.contains_key(&b) {
                let (x, y) = (find(&mut root, a), find(&mut root, b));
                if x != y {
                    root.insert(x, y);
                    n -= 1;
                }
            }
        }
    }
    n
}
