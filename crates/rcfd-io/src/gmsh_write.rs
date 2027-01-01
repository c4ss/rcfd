//! A [`SolidMesh`] as a Gmsh `.msh` file of format 4.1, text (F-1770, ADR 1826 D2): its element sets become physical
//! volumes and its surface sets physical surfaces, by the layout of the Gmsh reference manual. [`crate::gmsh`] and
//! [`crate::gmsh_solid`] read it back to the last bit. The sets `all`, which the readers make themselves, are left out,
//! and so are node sets, for which the file has no place that they read.

use rcfd_core::{Error, Result};
use rcfd_fem::mesh::{ElementKind, FaceRef, SolidMesh};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The Gmsh type of an element and, for each of its middle nodes, the edge it is on.
fn volume_type(kind: ElementKind) -> Option<(i64, &'static [[usize; 2]])> {
    Some(match kind {
        ElementKind::Tet4 => (4, &[]),
        ElementKind::Hex8 => (5, &[]),
        ElementKind::Wedge6 => (6, &[]),
        ElementKind::Tet10 => (11, &[[0, 1], [1, 2], [0, 2], [0, 3], [2, 3], [1, 3]]),
        ElementKind::Hex20 => (
            17,
            &[
                [0, 1],
                [0, 3],
                [0, 4],
                [1, 2],
                [1, 5],
                [2, 3],
                [2, 6],
                [3, 7],
                [4, 5],
                [4, 7],
                [5, 6],
                [6, 7],
            ],
        ),
        ElementKind::Wedge15 => (
            18,
            &[[0, 1], [0, 2], [0, 3], [1, 2], [1, 4], [2, 5], [3, 4], [3, 5], [4, 5]],
        ),
        _ => return None,
    })
}

/// The members of each set, turned round: for every item the numbers of its sets, ascending.
fn sets_of<K: Ord + Copy>(sets: &[(&str, Vec<K>)]) -> BTreeMap<K, Vec<usize>> {
    let mut out: BTreeMap<K, Vec<usize>> = BTreeMap::new();
    for (i, (_, members)) in sets.iter().enumerate() {
        for &m in members {
            out.entry(m).or_default().push(i + 1);
        }
    }
    out
}

/// Items with the same sets, as one entity of the file; the order of the first of each is kept.
fn entities<K: Ord + Copy>(items: impl Iterator<Item = K>, of: &BTreeMap<K, Vec<usize>>) -> Vec<(Vec<usize>, Vec<K>)> {
    let mut number: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    let mut out: Vec<(Vec<usize>, Vec<K>)> = Vec::new();
    for k in items {
        let sets = of.get(&k).cloned().unwrap_or_default();
        let i = *number.entry(sets.clone()).or_insert_with(|| {
            out.push((sets, Vec::new()));
            out.len() - 1
        });
        out[i].1.push(k);
    }
    out
}

/// The file. Volume elements come first and are numbered from 1, in the order of the mesh where the elements of each
/// combination of sets follow each other.
pub fn to_string(mesh: &SolidMesh) -> Result<String> {
    let bad = |m: String| Error::Io(format!("gmsh: {m}"));
    let volumes: Vec<(&str, Vec<usize>)> = mesh
        .element_set_names()
        .filter(|n| *n != "all")
        .map(|n| (n, mesh.element_set(n).unwrap_or_default().to_vec()))
        .collect();
    let mut surfaces: Vec<(&str, Vec<FaceRef>)> = mesh
        .surface_set_names()
        .filter(|n| *n != "all")
        .map(|n| (n, mesh.surface_set(n).unwrap_or_default().to_vec()))
        .collect();
    // a face is in the patch of its first group: the widest first, so that it stays whole
    surfaces.sort_by_key(|(_, f)| std::cmp::Reverse(f.len()));
    if let Some((n, _)) = volumes.iter().find(|(n, _)| n.contains(['"', '\n', '\r'])) {
        return Err(bad(format!("the name {n:?} cannot be written")));
    }
    if let Some((n, _)) = surfaces.iter().find(|(n, _)| n.contains(['"', '\n', '\r'])) {
        return Err(bad(format!("the name {n:?} cannot be written")));
    }
    let solid = entities(0..mesh.n_elements(), &sets_of(&volumes));
    let of_face = sets_of(&surfaces);
    let faces = entities(of_face.keys().copied(), &of_face);

    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in mesh.nodes() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let mut s = String::from("$MeshFormat\n4.1 0 8\n$EndMeshFormat\n");
    // writing into a String cannot fail
    let _ = writeln!(s, "$PhysicalNames\n{}", volumes.len() + surfaces.len());
    for (i, (n, _)) in surfaces.iter().enumerate() {
        let _ = writeln!(s, "2 {} \"{n}\"", i + 1);
    }
    for (i, (n, _)) in volumes.iter().enumerate() {
        let _ = writeln!(s, "3 {} \"{n}\"", i + 1);
    }
    let _ = writeln!(s, "$EndPhysicalNames\n$Entities\n0 0 {} {}", faces.len(), solid.len());
    let mut entity = |i: usize, sets: &[usize]| {
        let _ = write!(s, "{}", i + 1);
        for v in lo.iter().chain(&hi) {
            let _ = write!(s, " {v:?}");
        }
        let _ = write!(s, " {}", sets.len());
        for p in sets {
            let _ = write!(s, " {p}");
        }
        s.push_str(" 0\n");
    };
    for list in [
        faces.iter().map(|e| &e.0).collect::<Vec<_>>(),
        solid.iter().map(|e| &e.0).collect(),
    ] {
        for (i, sets) in list.into_iter().enumerate() {
            entity(i, sets);
        }
    }
    let n = mesh.nodes().len();
    let _ = writeln!(s, "$EndEntities\n$Nodes\n1 {n} 1 {n}\n3 1 0 {n}");
    for i in 1..=n {
        let _ = writeln!(s, "{i}");
    }
    for [x, y, z] in mesh.nodes() {
        let _ = writeln!(s, "{x:?} {y:?} {z:?}");
    }
    s.push_str("$EndNodes\n");

    // blocks of one entity and one type
    let mut blocks: Vec<(usize, usize, i64, Vec<Vec<usize>>)> = Vec::new();
    let mut put = |dim: usize, tag: usize, etype: i64, nodes: Vec<usize>| match blocks.last_mut() {
        Some(b) if (b.0, b.1, b.2) == (dim, tag, etype) => b.3.push(nodes),
        _ => blocks.push((dim, tag, etype, vec![nodes])),
    };
    for (i, (_, list)) in solid.iter().enumerate() {
        for &e in list {
            let kind = mesh.element_kind(e);
            let (etype, order) =
                volume_type(kind).ok_or_else(|| bad(format!("elements {} cannot be written", kind.name())))?;
            let nodes = mesh.element_nodes(e);
            let mut out = nodes[..kind.corners()].to_vec();
            for edge in order {
                let same = |x: &[usize; 2]| x == edge || [x[1], x[0]] == *edge;
                let k = kind.edges().iter().position(same).expect("an edge of the element");
                out.push(nodes[kind.corners() + k]);
            }
            put(3, i + 1, etype, out);
        }
    }
    for (i, (_, list)) in faces.iter().enumerate() {
        for &f in list {
            let nodes = mesh.face_nodes(f);
            let etype = match nodes.len() {
                3 => 2,
                4 => 3,
                6 => 9,
                _ => 16,
            };
            put(2, i + 1, etype, nodes);
        }
    }
    let total: usize = blocks.iter().map(|b| b.3.len()).sum();
    let _ = writeln!(s, "$Elements\n{} {total} 1 {total}", blocks.len());
    let mut tag = 0;
    for (dim, entity, etype, list) in &blocks {
        let _ = writeln!(s, "{dim} {entity} {etype} {}", list.len());
        for nodes in list {
            tag += 1;
            let _ = write!(s, "{tag}");
            for n in nodes {
                let _ = write!(s, " {}", n + 1);
            }
            s.push('\n');
        }
    }
    s.push_str("$EndElements\n");
    Ok(s)
}
