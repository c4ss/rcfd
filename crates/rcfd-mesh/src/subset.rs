//! A mesh without some of its cells (F-1119, ADR 1281): the cells of named groups are removed and the faces between a kept
//! cell and a removed one become a boundary patch named after the group ([`remove_cells`]); [`split`] says whether the
//! cells left of a connected part are still connected.
//!
//! The numbering is a subset of the old one (ADR 1281 D3). Kept cells, points, internal faces and boundary faces keep their
//! order; the order of the internal faces by (owner, neighbour) survives because the map of the kept cells is increasing.

use crate::mesh::{Mesh, MeshTopology, Patch, PatchKind, Zone};
use rcfd_core::{Error, Result};

const NONE: usize = usize::MAX;

/// The ids of `ids` that `map` keeps, renumbered; `None` when nothing is left.
fn renumbered(z: &Zone, map: &[usize]) -> Option<Zone> {
    let mut ids: Vec<usize> = z.ids.iter().map(|&i| map[i]).filter(|&i| i != NONE).collect();
    ids.sort_unstable();
    (!ids.is_empty()).then(|| Zone {
        name: z.name.clone(),
        ids,
    })
}

/// `mesh` without the cells of `groups`, each a name and cell ids. After the old patches (one without a face left is
/// dropped) every group has one patch of kind wall with its name: the faces between a kept cell and a cell of the group; a
/// cell in two groups belongs to the first. Zones and node sets are renumbered, and dropped when nothing is left of them or
/// when they have a group's name (cell zones).
pub fn remove_cells(mesh: &Mesh, groups: &[(&str, &[usize])]) -> Result<Mesh> {
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    // the group of each removed cell
    let mut group = vec![NONE; mesh.n_cells()];
    for (g, (name, ids)) in groups.iter().enumerate() {
        for &c in *ids {
            let at = group
                .get_mut(c)
                .ok_or_else(|| Error::Mesh(format!("'{name}' has out-of-range cell {c}")))?;
            if *at == NONE {
                *at = g;
            }
        }
    }
    let kept = |c: usize| group[c] == NONE;
    let mut cell = vec![NONE; mesh.n_cells()];
    let mut n_cells = 0;
    for (c, new) in cell.iter_mut().enumerate() {
        if kept(c) {
            *new = n_cells;
            n_cells += 1;
        }
    }
    if n_cells == 0 {
        return Err(Error::Mesh("no cell is left".into()));
    }

    let mut faces: Vec<usize> = (0..nei.len()).filter(|&f| kept(own[f]) && kept(nei[f])).collect();
    let n_internal = faces.len();
    let mut patches = Vec::new();
    for p in mesh.patches() {
        let start = faces.len();
        faces.extend(p.faces().filter(|&f| kept(own[f])));
        if faces.len() > start {
            patches.push(Patch {
                start,
                size: faces.len() - start,
                ..p.clone()
            });
        }
    }
    for (g, (name, _)) in groups.iter().enumerate() {
        let start = faces.len();
        faces.extend((0..nei.len()).filter(|&f| {
            let (o, n) = (group[own[f]], group[nei[f]]);
            (o == NONE && n == g) || (o == g && n == NONE)
        }));
        if faces.len() > start {
            patches.push(Patch {
                name: name.to_string(),
                kind: PatchKind::Wall,
                start,
                size: faces.len() - start,
                periodic_with: None,
                rotation: None,
            });
        }
    }

    let mut point = vec![NONE; mesh.n_points()];
    for &f in &faces {
        for &q in mesh.face_points(f) {
            point[q] = 0;
        }
    }
    let mut points = Vec::new();
    for (new, x) in point.iter_mut().zip(mesh.points()) {
        if *new != NONE {
            *new = points.len();
            points.push(*x);
        }
    }

    let mut face = vec![NONE; mesh.n_faces()];
    let mut owner = Vec::with_capacity(faces.len());
    let mut face_offsets = vec![0];
    let mut face_points = Vec::new();
    for (i, &f) in faces.iter().enumerate() {
        face[f] = i;
        let ids = mesh.face_points(f).iter().map(|&q| point[q]);
        if kept(own[f]) {
            owner.push(cell[own[f]]);
            face_points.extend(ids);
        } else {
            // the kept cell was the neighbour: its outward normal is the opposite one
            owner.push(cell[nei[f]]);
            face_points.extend(ids.rev());
        }
        face_offsets.push(face_points.len());
    }
    let mut out = Mesh::from_topology(MeshTopology {
        points,
        face_offsets,
        face_points,
        owner,
        neighbour: faces[..n_internal].iter().map(|&f| cell[nei[f]]).collect(),
        patches,
        cell_zones: mesh
            .cell_zones()
            .iter()
            .filter(|z| groups.iter().all(|(n, _)| *n != z.name))
            .filter_map(|z| renumbered(z, &cell))
            .collect(),
        face_zones: mesh.face_zones().iter().filter_map(|z| renumbered(z, &face)).collect(),
    })?;
    for z in mesh.node_sets() {
        if let Some(z) = renumbered(z, &point) {
            out.add_node_set(&z.name, z.ids)?;
        }
    }
    Ok(out)
}

/// The parts of the cells with `keep` that the internal faces and `pairs` (faces a flux passes between besides, as the two
/// faces of a periodic pair) connect: a representative cell for every cell, [`usize::MAX`] for a cell not kept.
fn parts(mesh: &Mesh, keep: &[bool], pairs: &[(usize, usize)]) -> Vec<usize> {
    fn root(up: &mut [usize], mut c: usize) -> usize {
        while up[c] != c {
            up[c] = up[up[c]];
            c = up[c];
        }
        c
    }
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut up: Vec<usize> = (0..mesh.n_cells()).collect();
    let internal = nei.iter().enumerate().map(|(f, &n)| (own[f], n));
    for (a, b) in internal.chain(pairs.iter().map(|&(f, g)| (own[f], own[g]))) {
        if keep[a] && keep[b] {
            let (a, b) = (root(&mut up, a), root(&mut up, b));
            up[a.max(b)] = a.min(b);
        }
    }
    (0..mesh.n_cells())
        .map(|c| if keep[c] { root(&mut up, c) } else { NONE })
        .collect()
}

/// Whether the kept cells of a connected part of `mesh` are in more than one piece (ADR 1281 D4): the number of pieces and
/// a cell of the smallest one, of the first such part. `pairs` are the face pairs of the periodic patches.
pub fn split(mesh: &Mesh, keep: &[bool], pairs: &[(usize, usize)]) -> Option<(usize, usize)> {
    let before = parts(mesh, &vec![true; mesh.n_cells()], pairs);
    let after = parts(mesh, keep, pairs);
    // the pieces (part, representative) with their sizes
    let mut size = std::collections::BTreeMap::<(usize, usize), usize>::new();
    for (b, a) in before.iter().zip(&after).filter(|(_, a)| **a != NONE) {
        *size.entry((*b, *a)).or_default() += 1;
    }
    let pieces = |part: usize| size.iter().filter(move |((p, _), _)| *p == part);
    let part = size.keys().map(|(p, _)| *p).find(|&p| pieces(p).count() > 1)?;
    let smallest = pieces(part).min_by_key(|(_, n)| **n).map(|((_, c), _)| *c)?;
    Some((pieces(part).count(), smallest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::{box_mesh, Grading};

    fn row(n: usize) -> Mesh {
        box_mesh([n, 1, 1], [n as f64, 1.0, 1.0], [Grading::Uniform; 3]).unwrap()
    }

    /// ADR 1281 D3 on a row of three cells, the first removed: the cut face turns, and `xmin` is gone.
    #[test]
    fn the_cut_face_leaves_the_kept_cell() {
        let m = remove_cells(&row(3), &[("void", &[0])]).unwrap();
        assert_eq!((m.n_cells(), m.n_internal_faces(), m.n_points()), (2, 1, 12));
        assert!(m.patch("xmin").is_none());
        let p = m.patch("void").unwrap();
        assert_eq!((p.size, p.start + p.size), (1, m.n_faces()));
        assert_eq!(m.owner()[p.start], 0);
        assert_eq!(m.face_area_vectors()[p.start], [-1.0, 0.0, 0.0]);
        assert!(remove_cells(&row(3), &[("void", &[0, 1, 2])]).is_err());
        assert!(remove_cells(&row(3), &[("void", &[3])]).is_err());
    }

    /// ADR 1281 D4: a row cut in the middle is in two pieces unless its ends are a pair.
    #[test]
    fn a_split_part_is_found() {
        let m = row(5);
        let keep = [true, true, false, true, false];
        assert_eq!(split(&m, &keep, &[]), Some((2, 3)));
        assert_eq!(split(&m, &[false, true, true, true, false], &[]), None);
        let ends = (m.patch("xmin").unwrap().start, m.patch("xmax").unwrap().start);
        assert_eq!(split(&m, &[true, true, false, true, true], &[ends]), None);
        assert_eq!(split(&m, &[true, true, false, true, true], &[]), Some((2, 0)));
    }
}
