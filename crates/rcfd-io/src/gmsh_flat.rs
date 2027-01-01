//! A flat Gmsh `.msh` file (format 2.x or 4.1) read into a [`FlatMesh`], the half section of a body of revolution (F-1787,
//! ADR 1843 D2).
//!
//! Triangles of 3 and 6 nodes and quadrilaterals of 4 and 8 (Gmsh types 2, 9, 3, 16), in the order of the file; the nodes
//! in the order of the file too, without those that no such element has. A physical surface gives an element set, a physical
//! curve an edge set and a node set, a physical point a node set; the element set `all` has every element. A file with
//! volume cells or with quadrilaterals of 9 nodes (type 10) is refused.

use crate::gmsh::{self, classify, Class, Elem, Raw};
use rcfd_core::{Error, Result};
use rcfd_fem::half_section::{FlatKind, FlatMesh};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

fn bad<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(format!("gmsh: {}", msg.into())))
}

/// Reads a flat `.msh` file.
pub fn read_file(path: impl AsRef<Path>) -> Result<FlatMesh> {
    read_bytes(&std::fs::read(path)?)
}

/// The names of the physical groups of an element of dimension `dim`.
fn names(raw: &Raw, e: &Elem, dim: i64) -> Vec<String> {
    let name = |p: &i64| {
        let given = raw.names.get(&(dim, *p)).cloned();
        given.unwrap_or_else(|| format!("physical_{dim}_{p}"))
    };
    e.phys.iter().filter(|p| **p != 0).map(name).collect()
}

/// Reads a flat `.msh` file held in memory.
pub fn read_bytes(data: &[u8]) -> Result<FlatMesh> {
    let raw = gmsh::parse(data)?;
    let count = |t: fn(&Elem) -> bool| raw.elems.iter().filter(|e| t(e)).count();
    let cells = count(|e| matches!(classify(e.etype), Class::Cell(..)));
    if cells > 0 {
        return bad(format!(
            "{cells} volume cells: a half section is a flat mesh of triangles and quadrilaterals"
        ));
    }
    let nine = count(|e| e.etype == 10);
    if nine > 0 {
        return bad(format!(
            "{nine} quadrilaterals of 9 nodes (type 10): a half section takes those of 8 (Mesh.SecondOrderIncomplete = 1)"
        ));
    }
    let kind = |e: &Elem| match e.etype {
        2 => Some(FlatKind::Tri3),
        3 => Some(FlatKind::Quad4),
        9 => Some(FlatKind::Tri6),
        16 => Some(FlatKind::Quad8),
        _ => None,
    };
    let flat = || raw.elems.iter().filter_map(|e| Some((e, kind(e)?)));
    let used: BTreeSet<usize> = flat().flat_map(|(e, _)| e.nodes.iter().copied()).collect();
    if used.is_empty() {
        return bad("no triangle and no quadrilateral found");
    }
    let mut mesh = FlatMesh::default();
    let mut index: HashMap<usize, usize> = HashMap::new();
    for (tag, x) in raw.nodes.iter().filter(|(tag, _)| used.contains(tag)) {
        if index.insert(*tag, mesh.nodes.len()).is_some() {
            return bad("duplicate node tags");
        }
        mesh.nodes.push(*x);
    }
    if let Some(tag) = used.iter().find(|t| !index.contains_key(t)) {
        return bad(format!("element references unknown node {tag}"));
    }

    // format 2 writes an element once for each of its groups
    let mut seen: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut elements = 0;
    for (e, kind) in flat() {
        let own: Vec<usize> = e.nodes.iter().map(|t| index[t]).collect();
        let mut key = own.clone();
        key.sort_unstable();
        let at = *seen.entry(key).or_insert_with(|| {
            match mesh.blocks.last_mut() {
                Some((k, list)) if *k == kind => list.extend(&own),
                _ => mesh.blocks.push((kind, own.clone())),
            }
            elements += 1;
            elements - 1
        });
        for name in names(&raw, e, 2) {
            let set = mesh.element_sets.entry(name).or_default();
            if set.last() != Some(&at) {
                set.push(at);
            }
        }
    }
    mesh.element_sets.insert("all".into(), (0..elements).collect());

    let mut nodes: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let mut edges: BTreeMap<String, BTreeSet<[usize; 2]>> = BTreeMap::new();
    for e in &raw.elems {
        let dim = match e.etype {
            1 | 8 => 1,
            15 => 0,
            _ => continue,
        };
        // a point or a curve that carries no element is construction
        let Some(own) = e
            .nodes
            .iter()
            .map(|t| index.get(t).copied())
            .collect::<Option<Vec<usize>>>()
        else {
            continue;
        };
        for name in names(&raw, e, dim) {
            if dim == 1 {
                let (a, b) = (own[0], own[1]);
                edges.entry(name.clone()).or_default().insert([a.min(b), a.max(b)]);
            }
            nodes.entry(name).or_default().extend(&own);
        }
    }
    mesh.edge_sets = edges.into_iter().map(|(n, s)| (n, s.into_iter().collect())).collect();
    mesh.node_sets = nodes.into_iter().map(|(n, s)| (n, s.into_iter().collect())).collect();
    Ok(mesh)
}
