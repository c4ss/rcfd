//! ADR 1298 (F-1248), V1 to V3: `Mesh::validate` against a frozen copy of itself, and `Mesh::faults` against every cell taken
//! alone, on meshes changed at random and on one hand-made mesh per fault. Unit tests, for the build before `validate`.

use super::*;
use crate::gen::{box_mesh, Grading};
use std::collections::BTreeSet;

mod base_4fda3080;

/// A fixed generator (Knuth's MMIX constants, the high bits used).
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

fn a_box(n: [usize; 3]) -> MeshTopology {
    box_mesh(n, n.map(|k| k as f64), [Grading::Uniform; 3])
        .unwrap()
        .topology()
        .clone()
}

fn reverse(t: &mut MeshTopology, f: usize) {
    let (a, b) = (t.face_offsets[f], t.face_offsets[f + 1]);
    t.face_points[a..b].reverse();
}

/// The box with 0 to 3 changes.
fn changed(good: &MeshTopology, r: &mut Lcg) -> MeshTopology {
    let mut t = good.clone();
    for _ in 0..r.below(4) {
        let (nf, ni, np) = (t.owner.len(), t.neighbour.len(), t.points.len());
        // half of the changes are of the cells
        match r.below(16) {
            0..=3 => reverse(&mut t, r.below(nf)),
            4..=7 => {
                let p = r.below(np);
                t.points[p][r.below(3)] += (r.below(13) as f64 - 6.0) * 0.37;
            }
            8 => {
                // the last face dropped, the patch as it was or one shorter
                t.owner.pop();
                t.face_offsets.pop();
                t.face_points.truncate(*t.face_offsets.last().unwrap());
                if r.below(2) == 0 {
                    t.patches.last_mut().unwrap().size -= 1;
                }
            }
            9 => t.patches[r.below(6)].start += 1,
            10 => t.patches[1].name = t.patches[0].name.clone(),
            11 => {
                let f = r.below(ni);
                std::mem::swap(&mut t.owner[f], &mut t.neighbour[f]);
            }
            12 => {
                let f = r.below(ni - 1);
                t.owner.swap(f, f + 1);
                t.neighbour.swap(f, f + 1);
            }
            13 => t.cell_zones.push(Zone {
                name: "cz".into(),
                ids: vec![r.below(24)],
            }),
            14 => t.face_zones.push(Zone {
                name: "fz".into(),
                ids: vec![r.below(120)],
            }),
            _ => t.points.iter_mut().for_each(|p| p[0] = -p[0]),
        }
    }
    t
}

/// The text of a refusal without its numbers and names, to tell the kinds apart.
fn kind(e: &str) -> String {
    let bare = e.split(':').skip(1).collect::<Vec<_>>().join(":");
    let mut quoted = false;
    bare.split_inclusive('\'')
        .map(|s| {
            let keep = if quoted { "" } else { s };
            quoted = !quoted;
            keep
        })
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_ascii_digit() && !"-.e".contains(*c))
        .collect()
}

fn text(r: Result<()>) -> Option<String> {
    r.err().map(|e| e.to_string())
}

/// Whether the frozen copy refuses cell `c` taken alone: its own faces, turned out of it, as a mesh of one cell.
fn alone_is_faulty(m: &Mesh, c: usize) -> bool {
    let mut t = MeshTopology {
        points: m.topo.points.clone(),
        face_offsets: vec![0],
        face_points: vec![],
        owner: vec![],
        neighbour: vec![],
        patches: vec![],
        cell_zones: vec![],
        face_zones: vec![],
    };
    for f in 0..m.n_faces() {
        let owner = m.topo.owner[f] == c;
        if !owner && m.topo.neighbour.get(f) != Some(&c) {
            continue;
        }
        let mut ids = m.face_points(f).to_vec();
        if !owner {
            ids.reverse();
        }
        t.face_points.extend(ids);
        t.face_offsets.push(t.face_points.len());
        t.owner.push(0);
    }
    t.patches.push(Patch {
        name: "all".into(),
        kind: PatchKind::Wall,
        start: 0,
        size: t.owner.len(),
        periodic_with: None,
        rotation: None,
    });
    Mesh::derive(t).unwrap().validate_base().is_err()
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

#[test]
fn v1_v2_validate_is_unchanged_and_faults_counts_each_cell() {
    let good = a_box([3, 3, 2]);
    let mut r = Lcg(1298);
    let mut kinds = BTreeSet::new();
    let (mut differ, mut miscount, mut misnamed, mut valid, mut most) = (0, 0, 0, 0, 0);
    for _ in 0..2000 {
        let t = changed(&good, &mut r);
        let m = Mesh::derive(t.clone()).unwrap();
        let old = text(m.validate_base());
        differ += usize::from(old != text(m.validate()));
        let built = Mesh::from_topology(t.clone()).err().map(|e| e.to_string());
        differ += usize::from(old != built);
        let faults = Mesh::faults(t, 3);
        let Some(old) = old else {
            valid += 1;
            miscount += usize::from(faults.is_some());
            continue;
        };
        kinds.insert(kind(&old));
        let faults = faults.unwrap();
        let alone: Vec<usize> = (0..m.n_cells()).filter(|&c| alone_is_faulty(&m, c)).collect();
        most = most.max(alone.len());
        let kept: Vec<usize> = faults.first.iter().map(|f| f.cell).collect();
        miscount += usize::from(faults.count != alone.len() || kept[..] != alone[..alone.len().min(3)]);
        misnamed += usize::from(faults.message != old);
        if old.contains(": cell ") && !old.contains("cell zone") {
            misnamed += usize::from(!old.ends_with(&faults.first[0].to_string()));
        }
    }
    // by hand, for the faults a changed topology seldom or never gives
    let by_hand: [&dyn Fn(&mut Mesh); 4] = [
        &|m| m.face_area_vectors[0] = [9.0, 9.0, 9.0],
        &|m| m.cell_centres.reverse(),
        &|m| m.cell_volumes[4] = 0.0,
        &|m| {
            // a tetrahedron without one of its faces
            let mut t = m.topo.clone();
            t.face_offsets = vec![0, 3, 6, 9];
            t.face_points = vec![0, 1, 2, 0, 1, 3, 0, 2, 3];
            (t.owner, t.neighbour) = (vec![0; 3], vec![]);
            t.patches.truncate(1);
            (t.patches[0].start, t.patches[0].size) = (0, 3);
            *m = Mesh::derive(t).unwrap();
        },
    ];
    for change in by_hand {
        let mut m = Mesh::derive(good.clone()).unwrap();
        change(&mut m);
        let old = text(m.validate_base());
        differ += usize::from(old != text(m.validate()));
        kinds.insert(kind(&old.unwrap()));
    }
    let ok1 = differ == 0 && kinds.len() == 13;
    println!(
        "V1: 2000 random meshes ({valid} valid) and 4 by hand: {differ} differ, {} of 13 texts seen; limit 0, 13: {}\n{kinds:#?}",
        kinds.len(),
        verdict(ok1)
    );
    let ok2 = miscount == 0 && misnamed == 0;
    println!(
        "V2: {miscount} counts and {misnamed} names differ (up to {most} faulty cells); limit 0, 0: {}",
        verdict(ok2)
    );
    assert!(ok1 && ok2);
}

#[test]
fn v3_the_list_is_bounded_where_every_cell_is_faulty() {
    let mut t = a_box([20, 20, 20]);
    t.points.iter_mut().for_each(|p| p[0] = -p[0]);
    let f = Mesh::faults(t, 5).unwrap();
    let kept: Vec<usize> = f.first.iter().map(|c| c.cell).collect();
    let ok = f.count == 8000 && f.n_cells == 8000 && kept == [0, 1, 2, 3, 4];
    println!(
        "V3: count {} of {}, kept {kept:?}; limit 8000, 5 kept: {}",
        f.count,
        f.n_cells,
        verdict(ok)
    );
    assert!(ok);
}
