//! ADR 0957, F-1037: CalculiX decks whose surfaces use every face label, S1 to S6 and S1 to S4.
//!
//! Rows I5 and I6 of the registration. The decks `calculix_every_face_*.inp` and their MSH 2.2 twins were written by
//! `tests/data/gen_calculix_samples.py` from the CalculiX ccx user manual 2.22 (section 7.128, Figures 57 and 62); each
//! surface `Sk` holds every boundary face of label `Sk`, and the twin holds the same faces as node tuples. Each test
//! prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_io::{calculix, gmsh};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// The differences between two meshes' topologies (`==` and the coordinates by their bits), as a list (ADR 0954).
fn topology_differences(a: &Mesh, b: &Mesh) -> Vec<String> {
    let mut d = Vec::new();
    let (ta, tb) = (a.topology(), b.topology());
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|x| x.to_bits()).collect() };
    if a.n_points() != b.n_points() || bits(a) != bits(b) {
        d.push(format!("points ({} and {})", a.n_points(), b.n_points()));
    }
    if ta.face_offsets != tb.face_offsets || ta.face_points != tb.face_points {
        d.push("faces".into());
    }
    if ta.owner != tb.owner || ta.neighbour != tb.neighbour {
        d.push("owner or neighbour".into());
    }
    if ta.patches != tb.patches {
        d.push("patches".into());
    }
    if ta.cell_zones != tb.cell_zones {
        d.push("cell zones".into());
    }
    if ta.face_zones != tb.face_zones {
        d.push("face zones".into());
    }
    if ta != tb && d.is_empty() {
        d.push("topology (==)".into());
    }
    d
}

/// The faces of a patch, each as its points' coordinate bits sorted, the list sorted.
fn patch_faces(m: &Mesh, name: &str) -> Vec<Vec<[u64; 3]>> {
    let Some(p) = m.patch(name) else {
        return Vec::new();
    };
    let mut faces: Vec<Vec<[u64; 3]>> = (p.start..p.start + p.size)
        .map(|f| {
            let mut v: Vec<[u64; 3]> = m
                .face_points(f)
                .iter()
                .map(|&i| {
                    let x = m.points()[i];
                    [x[0].to_bits(), x[1].to_bits(), x[2].to_bits()]
                })
                .collect();
            v.sort_unstable();
            v
        })
        .collect();
    faces.sort();
    faces
}

fn size(m: &Mesh, name: &str) -> usize {
    m.patch(name).map_or(0, |p| p.size)
}

/// Reads the deck and its twin and compares them label by label: (differences, sizes, labels equal to the twin,
/// boundary faces, report surfaces as (name, count)).
struct Compared {
    m: Mesh,
    diffs: Vec<String>,
    sizes: Vec<usize>,
    equal: Vec<bool>,
    boundary: usize,
    surfaces: Vec<(String, usize)>,
}

fn compare(deck: &str, twin: &str, labels: usize) -> Compared {
    let t = gmsh::read_file(data(twin)).unwrap_or_else(|e| panic!("{twin}: {e}"));
    let (m, rep) = calculix::read_file_with_report(data(deck)).unwrap_or_else(|e| panic!("{deck}: {e}"));
    let diffs = topology_differences(&m, &t);
    let names: Vec<String> = (1..=labels).map(|k| format!("S{k}")).collect();
    let sizes = names.iter().map(|n| size(&m, n)).collect();
    let equal = names
        .iter()
        .map(|n| size(&m, n) > 0 && patch_faces(&m, n) == patch_faces(&t, n))
        .collect();
    let boundary = m.n_faces() - m.n_internal_faces();
    let surfaces = rep.surfaces.iter().map(|s| (s.name.clone(), s.count)).collect();
    Compared {
        m,
        diffs,
        sizes,
        equal,
        boundary,
        surfaces,
    }
}

#[test]
fn i5_hex_deck_uses_every_face_label() {
    let c = compare("calculix_every_face_hex8.inp", "calculix_every_face_hex8.msh", 6);
    let m = &c.m;
    let want = [40usize, 40, 40, 4, 40, 4];
    let lo: Vec<f64> = (0..3)
        .map(|a| m.points().iter().map(|p| p[a]).fold(f64::INFINITY, f64::min))
        .collect();
    let hi: Vec<f64> = (0..3)
        .map(|a| m.points().iter().map(|p| p[a]).fold(f64::NEG_INFINITY, f64::max))
        .collect();
    // the ccx manual, Figure 57 with section 7.128, on an axis-aligned box: faces 1 to 6 are z low, z high, y low,
    // x high, y high, x low
    let sides: [(usize, f64); 6] = [(2, lo[2]), (2, hi[2]), (1, lo[1]), (0, hi[0]), (1, hi[1]), (0, lo[0])];
    let on_side: Vec<bool> = sides
        .iter()
        .enumerate()
        .map(|(k, &(a, v))| {
            m.patch(&format!("S{}", k + 1)).is_some_and(|p| {
                p.size > 0
                    && (p.start..p.start + p.size).all(|f| m.face_points(f).iter().all(|&i| m.points()[i][a] == v))
            })
        })
        .collect();
    let want_surfaces: Vec<(String, usize)> = want
        .iter()
        .enumerate()
        .map(|(k, &n)| (format!("S{}", k + 1), n))
        .collect();
    let solid = m.cell_zone("solid").map_or(0, |z| z.ids.len());
    let n_equal = c.equal.iter().filter(|&&b| b).count();
    let n_side = on_side.iter().filter(|&&b| b).count();
    let ok = c.diffs.is_empty()
        && m.n_cells() == 80
        && solid == 80
        && c.sizes == want
        && c.sizes.iter().sum::<usize>() == c.boundary
        && n_equal == 6
        && n_side == 6
        && c.surfaces == want_surfaces;
    println!(
        "I5: {} cells, differences from the twin {:?}, zone solid {solid}; patches S1 to S6 {:?} (want {want:?}), sum {} \
         of {} boundary faces; labels equal to the twin {:?} ({n_equal} of 6); labels on their sides {:?} ({n_side} of 6); \
         report surfaces {:?}: {}",
        m.n_cells(),
        c.diffs,
        c.sizes,
        c.sizes.iter().sum::<usize>(),
        c.boundary,
        c.equal,
        on_side,
        c.surfaces,
        row(ok)
    );
    assert!(ok, "I5 missed");
}

#[test]
fn i6_tet_deck_uses_every_face_label() {
    let c = compare("calculix_every_face_tet4.inp", "calculix_every_face_tet4.msh", 4);
    let m = &c.m;
    let want = [6usize, 5, 4, 5];
    let want_surfaces: Vec<(String, usize)> = want
        .iter()
        .enumerate()
        .map(|(k, &n)| (format!("S{}", k + 1), n))
        .collect();
    let z = |n: &str| m.cell_zone(n).map_or(0, |z| z.ids.len());
    let n_equal = c.equal.iter().filter(|&&b| b).count();
    let ok = c.diffs.is_empty()
        && m.n_cells() == 12
        && z("left") == 6
        && z("right") == 6
        && c.sizes == want
        && c.sizes.iter().sum::<usize>() == c.boundary
        && n_equal == 4
        && c.surfaces == want_surfaces;
    println!(
        "I6: {} cells, differences from the twin {:?}, left {}, right {}; patches S1 to S4 {:?} (want {want:?}), sum {} of \
         {} boundary faces; labels equal to the twin {:?} ({n_equal} of 4); report surfaces {:?}: {}",
        m.n_cells(),
        c.diffs,
        z("left"),
        z("right"),
        c.sizes,
        c.sizes.iter().sum::<usize>(),
        c.boundary,
        c.equal,
        c.surfaces,
        row(ok)
    );
    assert!(ok, "I6 missed");
}
