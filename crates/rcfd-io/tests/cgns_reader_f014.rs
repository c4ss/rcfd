//! ADR 1214, F-014: the CGNS/HDF5 unstructured mesh reader `rcfd_io::cgns` (part D of ADR 1210).
//!
//! Rows K1 to K6, R, N1 and N2 of the registration. The samples are written byte by byte by `cgns_support` on part A's
//! `hdf5_support`; their volumes and face counts are derived here by hand from the geometry written. Each test prints
//! its numbers and `met` or `MISSED` before its one assertion.

mod cgns_support;
mod hdf5_support;

use cgns_support::{base, bc, file, n, section, D, N};
use rcfd_io::cgns::read_bytes;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::{Mesh, PatchKind};
use std::panic::{catch_unwind, AssertUnwindSafe};

// Element type numbers, their positions in the list of SIDS 7.3 (ADR 1214).
const TRI_3: i64 = 5;
const QUAD_4: i64 = 7;
const TETRA_4: i64 = 10;
const PYRA_5: i64 = 12;
const PENTA_6: i64 = 14;
const HEXA_8: i64 = 17;
const MIXED: i64 = 20;
const NGON_N: i64 = 22;
const NFACE_N: i64 = 23;

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Order a cell's nodes as SIDS 3.3.3 asks: (N2 - N1) x (N3 - N1) points into the cell (towards N4 of a tetrahedron, N5
/// of a pyramid, the upper face of a prism or hexahedron). The first `k` nodes are the lower face; the upper face (if
/// any) follows in the same order. Reversing both faces keeps each upper node above its lower one.
fn oriented(p: &[[f64; 3]], nodes: &[i64], k: usize) -> Vec<i64> {
    let q = |i: usize| p[nodes[i] as usize - 1];
    let c = nodes.iter().fold([0.0; 3], |s, &x| {
        let v = p[x as usize - 1];
        [s[0] + v[0], s[1] + v[1], s[2] + v[2]]
    });
    let c = c.map(|x| x / nodes.len() as f64);
    let (a, b, d) = (sub(q(1), q(0)), sub(q(2), q(0)), sub(c, q(0)));
    let nrm = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let mut out = nodes.to_vec();
    if nrm[0] * d[0] + nrm[1] * d[1] + nrm[2] * d[2] < 0.0 {
        out[..k].reverse();
        if nodes.len() == 2 * k {
            out[k..].reverse();
        }
    }
    out
}

/// What a sample must read as.
struct Want {
    cells: usize,
    faces: usize,
    internal: usize,
    volume: f64,
    patches: Vec<(&'static str, usize, PatchKind)>,
}

/// Read a sample and report every measure of its row; true if all are met.
fn measure(tag: &str, bytes: Vec<u8>, w: &Want) -> bool {
    let m: Mesh = match read_bytes(bytes) {
        Ok(m) => m,
        Err(e) => {
            println!("{tag}: read error {e}: MISSED");
            return false;
        }
    };
    let q = check_mesh(&m);
    let patches: Vec<(String, usize, PatchKind)> = m
        .patches()
        .iter()
        .map(|p| (p.name.clone(), p.size, p.kind.clone()))
        .collect();
    let want_p: Vec<(String, usize, PatchKind)> = w
        .patches
        .iter()
        .map(|(a, b, c)| (a.to_string(), *b, c.clone()))
        .collect();
    let rel = (m.total_volume() - w.volume).abs() / w.volume;
    let nm = NativeMesh {
        mesh: Some(m.clone()),
        ..NativeMesh::default()
    };
    let diffs = native_mesh::to_bytes(&nm)
        .and_then(|b| native_mesh::from_bytes(&b, tag))
        .map(|back| native_mesh::mesh_differences(&m, back.mesh.as_ref().expect("mesh section")))
        .unwrap_or_else(|e| vec![format!("round trip error {e}")]);
    let checks = [
        ("F-011 check_mesh is_ok", q.is_ok(), format!("{:?}", q.errors)),
        (
            "cells",
            m.n_cells() == w.cells,
            format!("{} (want {})", m.n_cells(), w.cells),
        ),
        (
            "faces",
            m.n_faces() == w.faces,
            format!("{} (want {})", m.n_faces(), w.faces),
        ),
        (
            "internal faces",
            m.n_internal_faces() == w.internal,
            format!("{} (want {})", m.n_internal_faces(), w.internal),
        ),
        ("patches", patches == want_p, format!("{patches:?} (want {want_p:?})")),
        (
            "volume, relative error <= 1e-9",
            rel <= 1e-9,
            format!("{} (want {}, relative error {rel:e})", m.total_volume(), w.volume),
        ),
        ("native round trip differences", diffs.is_empty(), format!("{diffs:?}")),
    ];
    let mut all = true;
    for (what, ok, detail) in checks {
        println!("{tag}: {what}: {detail}: {}", row(ok));
        all &= ok;
    }
    all
}

// ---------------------------------------------------------------------------------------------------------------------
// The samples.

/// K1: the unit cube, corners numbered 1 + i + 2j + 4k at (i, j, k); 6 tetrahedra around the diagonal from corner 1 to
/// corner 8 (each follows the edges of one permutation of the axes); the 2 triangles of z = 0, elements 7 and 8.
fn k1() -> N {
    let p: Vec<[f64; 3]> = (0..8)
        .map(|v| [(v & 1) as f64, (v >> 1 & 1) as f64, (v >> 2 & 1) as f64])
        .collect();
    let id = |x: [i64; 3]| 1 + x[0] + 2 * x[1] + 4 * x[2];
    let mut conn = Vec::new();
    for axes in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let mut x = [0i64; 3];
        let mut tet = vec![id(x)];
        for a in axes {
            x[a] = 1;
            tet.push(id(x));
        }
        conn.extend(oriented(&p, &tet, 3));
    }
    // z = 0 is split along the diagonal from (0,0,0) to (1,1,0): the tetrahedra of paths x-y and y-x
    let floor = vec![1, 3, 4, 1, 4, 2];
    base(
        &p,
        6,
        vec![
            section("Tetra", TETRA_4, 1, 6, conn, None, false),
            section("Floor", TRI_3, 7, 2, floor, None, false),
        ],
        vec![
            bc("bottom", "BCWall", Some("FaceCenter"), None, Some(vec![7, 8])),
            bc("top", "BCOutflow", None, None, Some(vec![5, 6, 7, 8])),
        ],
        false,
    )
}

/// K2: the unit cube and its centre (vertex 9); a pyramid on each of the 6 faces, apex at the centre.
fn k2() -> N {
    let mut p: Vec<[f64; 3]> = (0..8)
        .map(|v| [(v & 1) as f64, (v >> 1 & 1) as f64, (v >> 2 & 1) as f64])
        .collect();
    p.push([0.5, 0.5, 0.5]);
    let faces = [
        [1, 2, 4, 3],
        [5, 6, 8, 7],
        [1, 2, 6, 5],
        [3, 4, 8, 7],
        [1, 3, 7, 5],
        [2, 4, 8, 6],
    ];
    let conn = faces
        .iter()
        .flat_map(|f| oriented(&p, &[f[0], f[1], f[2], f[3], 9], 4))
        .collect();
    base(
        &p,
        6,
        vec![section("Pyra", PYRA_5, 1, 6, conn, None, false)],
        vec![bc("walls", "BCWall", None, Some((1, 8)), None)],
        false,
    )
}

/// K3: the unit cube cut by the plane x = y into 2 prisms; no boundary conditions.
fn k3() -> N {
    let p: Vec<[f64; 3]> = (0..8)
        .map(|v| [(v & 1) as f64, (v >> 1 & 1) as f64, (v >> 2 & 1) as f64])
        .collect();
    let mut conn = oriented(&p, &[1, 2, 4, 5, 6, 8], 3);
    conn.extend(oriented(&p, &[1, 4, 3, 5, 8, 7], 3));
    base(
        &p,
        2,
        vec![section("Penta", PENTA_6, 1, 2, conn, None, false)],
        vec![],
        false,
    )
}

/// K4: [0,2]^3 in 8 unit cubes, vertices 1 + i + 3j + 9k at (i, j, k); the 4 quads of z = 0 as elements 9 to 12; integers
/// of the zone, ranges and connectivity as I8.
fn k4() -> N {
    let p: Vec<[f64; 3]> = (0..27)
        .map(|v| [(v % 3) as f64, (v / 3 % 3) as f64, (v / 9) as f64])
        .collect();
    let id = |i: i64, j: i64, k: i64| 1 + i + 3 * j + 9 * k;
    let (mut hexa, mut quads) = (Vec::new(), Vec::new());
    for k in 0..2 {
        for j in 0..2 {
            for i in 0..2 {
                let lower = [id(i, j, k), id(i + 1, j, k), id(i + 1, j + 1, k), id(i, j + 1, k)];
                let upper = lower.map(|v| v + 9);
                hexa.extend(oriented(&p, &[lower, upper].concat(), 4));
                if k == 0 {
                    quads.extend(lower);
                }
            }
        }
    }
    base(
        &p,
        8,
        vec![
            section("Hexa", HEXA_8, 1, 8, hexa, None, true),
            section("Inlet", QUAD_4, 9, 4, quads, None, true),
        ],
        vec![
            bc("inlet", "BCInflowSubsonic", Some("FaceCenter"), Some((9, 12)), None),
            bc("outlet", "BCOutflow", None, Some((19, 27)), None),
        ],
        true,
    )
}

/// K5: one MIXED section: a hexahedron [0,1]^3; two prisms on [1,2] x [0,1] x [0,1] cut along (1,0)-(2,1); a pyramid on
/// the hexahedron's top, apex (0.5, 0.5, 1.5); a tetrahedron on the top of the prism (1,0), (2,0), (2,1), apex
/// (5/3, 1/3, 1.5); the quad z = 0 of the hexahedron, element 6. Vertices 1 + i + 3j + 6k at (i, j, k), then the apexes 13
/// and 14.
fn k5() -> N {
    let mut p: Vec<[f64; 3]> = (0..12)
        .map(|v| [(v % 3) as f64, (v / 3 % 2) as f64, (v / 6) as f64])
        .collect();
    p.push([0.5, 0.5, 1.5]);
    p.push([5.0 / 3.0, 1.0 / 3.0, 1.5]);
    let id = |i: i64, j: i64, k: i64| 1 + i + 3 * j + 6 * k;
    let elements: Vec<(i64, Vec<i64>)> = vec![
        (
            HEXA_8,
            oriented(
                &p,
                &[
                    id(0, 0, 0),
                    id(1, 0, 0),
                    id(1, 1, 0),
                    id(0, 1, 0),
                    id(0, 0, 1),
                    id(1, 0, 1),
                    id(1, 1, 1),
                    id(0, 1, 1),
                ],
                4,
            ),
        ),
        (
            PENTA_6,
            oriented(
                &p,
                &[
                    id(1, 0, 0),
                    id(2, 0, 0),
                    id(2, 1, 0),
                    id(1, 0, 1),
                    id(2, 0, 1),
                    id(2, 1, 1),
                ],
                3,
            ),
        ),
        (
            PENTA_6,
            oriented(
                &p,
                &[
                    id(1, 0, 0),
                    id(2, 1, 0),
                    id(1, 1, 0),
                    id(1, 0, 1),
                    id(2, 1, 1),
                    id(1, 1, 1),
                ],
                3,
            ),
        ),
        (
            PYRA_5,
            oriented(&p, &[id(0, 0, 1), id(1, 0, 1), id(1, 1, 1), id(0, 1, 1), 13], 4),
        ),
        (TETRA_4, oriented(&p, &[id(1, 0, 1), id(2, 0, 1), id(2, 1, 1), 14], 3)),
        (QUAD_4, vec![id(0, 0, 0), id(0, 1, 0), id(1, 1, 0), id(1, 0, 0)]),
    ];
    let (mut conn, mut off) = (Vec::new(), vec![0]);
    for (t, nodes) in &elements {
        conn.push(*t);
        conn.extend(nodes);
        off.push(conn.len() as i64);
    }
    base(
        &p,
        5,
        vec![section("Mixed", MIXED, 1, 6, conn, Some(off), false)],
        vec![bc("floor", "BCWall", Some("FaceCenter"), None, Some(vec![6]))],
        false,
    )
}

/// K6: two cells stacked, [0,1]^2 x [0,1] and [0,1]^2 x [1,2], the top face split into 4 quads around (0.5, 0.5, 2);
/// NGON_n elements 1 to 14 (the faces), NFACE_n elements 15 and 16 (the cells).
fn k6() -> N {
    let mut p: Vec<[f64; 3]> = (0..8)
        .map(|v| [(v & 1) as f64, (v >> 1 & 1) as f64, (v >> 2 & 1) as f64])
        .collect();
    p.extend([[0., 0., 2.], [1., 0., 2.], [0., 1., 2.], [1., 1., 2.]]); // 9 to 12
    p.extend([
        [0.5, 0., 2.],
        [1., 0.5, 2.],
        [0.5, 1., 2.],
        [0., 0.5, 2.],
        [0.5, 0.5, 2.],
    ]); // 13 to 17
    let faces: Vec<Vec<i64>> = vec![
        vec![1, 3, 4, 2],       // 1 z = 0
        vec![1, 2, 6, 5],       // 2 y = 0
        vec![2, 4, 8, 6],       // 3 x = 1
        vec![4, 3, 7, 8],       // 4 y = 1
        vec![3, 1, 5, 7],       // 5 x = 0
        vec![5, 6, 8, 7],       // 6 z = 1, shared
        vec![5, 9, 13, 10, 6],  // 7 y = 0, upper
        vec![6, 10, 14, 12, 8], // 8 x = 1, upper
        vec![8, 12, 15, 11, 7], // 9 y = 1, upper
        vec![7, 11, 16, 9, 5],  // 10 x = 0, upper
        vec![9, 16, 17, 13],    // 11 to 14: the top quads
        vec![13, 17, 14, 10],
        vec![17, 15, 12, 14],
        vec![16, 11, 15, 17],
    ];
    let (mut conn, mut off) = (Vec::new(), vec![0]);
    for f in &faces {
        conn.extend(f);
        off.push(conn.len() as i64);
    }
    let cells = vec![1, 2, 3, 4, 5, 6, -6, 7, 8, 9, 10, 11, 12, 13, 14];
    base(
        &p,
        2,
        vec![
            section("Faces", NGON_N, 1, 14, conn, Some(off), false),
            section("Cells", NFACE_N, 15, 2, cells, Some(vec![0, 6, 15]), false),
        ],
        vec![bc("lid", "BCWall", Some("FaceCenter"), Some((11, 14)), None)],
        false,
    )
}

// ---------------------------------------------------------------------------------------------------------------------
// K1 to K6.

/// Volume 1. 6 x 4 = 24 cell faces; the boundary is 6 squares of 2 triangles, 12; internal (24 - 12) / 2 = 6; 18 faces.
/// `bottom`: the 2 triangles of z = 0; `top` (Vertex, corners 5 to 8 at z = 1): the 2 triangles of z = 1; the other 8.
#[test]
fn k1_tetra_4_cube_with_tri_3_and_vertex_patches() {
    let w = Want {
        cells: 6,
        faces: 18,
        internal: 6,
        volume: 1.0,
        patches: vec![
            ("bottom", 2, PatchKind::Wall),
            ("top", 2, PatchKind::Outlet),
            ("defaultFaces", 8, PatchKind::Generic),
        ],
    };
    assert!(measure("K1", file(&[k1()], 2), &w));
}

/// Volume 6 x (1 x 0.5 / 3) = 1. 6 x 5 = 30 cell faces: 6 boundary quads, 24 triangles each on a cube edge and the
/// centre, shared by two pyramids, 12 internal; 18 faces. `walls` (Vertex, the corners 1 to 8): the 6 quads.
#[test]
fn k2_pyra_5_cube_of_six_pyramids() {
    let w = Want {
        cells: 6,
        faces: 18,
        internal: 12,
        volume: 1.0,
        patches: vec![("walls", 6, PatchKind::Wall)],
    };
    assert!(measure("K2", file(&[k2()], 2), &w));
}

/// Volume 2 x (0.5 x 1) = 1. 2 x 5 = 10 cell faces; 1 internal (the quad on x = y); 4 triangles and 4 quads on the
/// boundary; 9 faces. Written in old style (superblock 0).
#[test]
fn k3_penta_6_two_prisms() {
    let w = Want {
        cells: 2,
        faces: 9,
        internal: 1,
        volume: 1.0,
        patches: vec![("defaultFaces", 8, PatchKind::Generic)],
    };
    assert!(measure("K3", file(&[k3()], 0), &w));
}

/// Volume 8. 8 x 6 = 48 cell faces; boundary 6 x 4 = 24; internal 3 planes x 4 = 12; 36 faces. `inlet`: the 4 quads of
/// z = 0 (elements 9 to 12); `outlet` (Vertex, vertices 19 to 27, the plane z = 2): its 4 quads; the other 16.
#[test]
fn k4_hexa_8_grid_with_quad_4_and_point_ranges() {
    let w = Want {
        cells: 8,
        faces: 36,
        internal: 12,
        volume: 8.0,
        patches: vec![
            ("inlet", 4, PatchKind::Inlet),
            ("outlet", 4, PatchKind::Outlet),
            ("defaultFaces", 16, PatchKind::Generic),
        ],
    };
    assert!(measure("K4", file(&[k4()], 2), &w));
}

/// Volume 1 + 2 x 0.5 + 1 x 0.5 / 3 + 0.5 x 0.5 / 3 = 9/4. 6 + 2 x 5 + 5 + 4 = 25 cell faces; internal: hexahedron and
/// prism (x = 1), prism and prism (the cut), hexahedron and pyramid (its base), prism and tetrahedron (its base), 4;
/// boundary 25 - 8 = 17; 21 faces. `floor`: element 6; the other 16.
#[test]
fn k5_mixed_section() {
    let w = Want {
        cells: 5,
        faces: 21,
        internal: 4,
        volume: 2.25,
        patches: vec![("floor", 1, PatchKind::Wall), ("defaultFaces", 16, PatchKind::Generic)],
    };
    assert!(measure("K5", file(&[k5()], 2), &w));
}

/// Volume 2. 6 + 9 = 15 cell faces; 1 internal (z = 1); 13 boundary; 14 faces. `lid`: NGON_n elements 11 to 14; the other
/// 9.
#[test]
fn k6_ngon_n_and_nface_n_polyhedra() {
    let w = Want {
        cells: 2,
        faces: 14,
        internal: 1,
        volume: 2.0,
        patches: vec![("lid", 4, PatchKind::Wall), ("defaultFaces", 9, PatchKind::Generic)],
    };
    assert!(measure("K6", file(&[k6()], 2), &w));
}

// ---------------------------------------------------------------------------------------------------------------------
// R, N1, N2.

/// Each case: the bytes and the text its error must hold. True if all are errors with that text and none panics.
fn refusals(tag: &str, cases: Vec<(&str, Vec<u8>, &str)>) -> bool {
    let mut all = true;
    for (what, bytes, want) in cases {
        let got = catch_unwind(AssertUnwindSafe(|| read_bytes(bytes)));
        let (ok, seen) = match got {
            Ok(Err(e)) => {
                let s = e.to_string();
                (s.contains(want), s)
            }
            Ok(Ok(_)) => (false, "read without an error".to_string()),
            Err(_) => (false, "PANIC".to_string()),
        };
        println!("{tag} {what}: want '{want}', got '{seen}': {}", row(ok));
        all &= ok;
    }
    all
}

fn zone_of(b: &mut N) -> &mut N {
    b.at(&["Zone"])
}

#[test]
fn r_refusals_by_name_at_read() {
    let mut r1 = k1();
    zone_of(&mut r1).at(&["ZoneType"]).data = D::C1("Structured".to_string());
    let mut second_base = k1();
    second_base.name = "Base2".to_string();
    let mut r3 = k1();
    let mut z2 = zone_of(&mut r3).clone();
    z2.name = "Zone2".to_string();
    r3.kids.push(z2);
    let mut r4 = k1();
    {
        let s = zone_of(&mut r4).at(&["Tetra"]);
        s.data = D::I4(vec![11, 0]);
        s.at(&["ElementConnectivity"]).data = D::I4((0..60).map(|i| 1 + i % 8).collect());
    }
    let mut r5 = k1();
    zone_of(&mut r5).at(&["Tetra"]).data = D::I4(vec![99, 0]);
    let mut r6 = k1();
    zone_of(&mut r6).at(&["Tetra"]).data = D::I4(vec![1, 0]);
    let cases = vec![
        ("R1 structured zone", file(&[r1], 2), "Structured"),
        (
            "R2 two bases",
            file(&[k1(), second_base], 2),
            "more than one CGNSBase_t",
        ),
        ("R3 two zones", file(&[r3], 2), "more than one Zone_t"),
        ("R4 TETRA_10", file(&[r4], 2), "higher-order element type TETRA_10"),
        ("R5 type 99", file(&[r5], 2), "unknown element type 99"),
        ("R6 type 1", file(&[r6], 2), "unknown element type 1"),
    ];
    assert!(refusals("R", cases));
}

#[test]
fn n1_not_cgns_and_malformed_trees_are_errors() {
    let mut no_offsets = k6();
    zone_of(&mut no_offsets)
        .at(&["Faces"])
        .kids
        .retain(|k| k.name != "ElementStartOffset");
    let mut bad_node = k4();
    if let D::I8(v) = &mut zone_of(&mut bad_node).at(&["Hexa", "ElementConnectivity"]).data {
        v[0] = 28;
    }
    let mut both = k1();
    {
        let b = zone_of(&mut both).at(&["ZoneBC", "bottom"]);
        b.kids.push(n("PointRange", "IndexRange_t", D::I4(vec![7, 8]), vec![]));
    }
    let mut cell_center = k1();
    zone_of(&mut cell_center).at(&["ZoneBC", "bottom", "GridLocation"]).data = D::C1("CellCenter".to_string());
    let cases = vec![
        (
            "no HDF5 signature",
            b"CGNS? no: plain text, not an HDF5 file".to_vec(),
            "II.A",
        ),
        ("no base", file(&[], 2), "CGNSBase_t"),
        ("NGON_n without offsets", file(&[no_offsets], 2), "ElementStartOffset"),
        ("node number 28 of 27", file(&[bad_node], 2), "node number 28"),
        ("PointRange and PointList", file(&[both], 2), "PointRange"),
        ("GridLocation CellCenter", file(&[cell_center], 2), "CellCenter"),
    ];
    assert!(refusals("N1", cases));
}

#[test]
fn n2_every_truncation_of_k4_is_an_error_without_a_panic() {
    let bytes = file(&[k4()], 2);
    let (mut panics, mut read) = (0, 0);
    for len in 0..bytes.len() {
        match catch_unwind(AssertUnwindSafe(|| read_bytes(bytes[..len].to_vec()))) {
            Err(_) => panics += 1,
            Ok(Ok(_)) => read += 1,
            Ok(Err(_)) => {}
        }
    }
    let ok = panics == 0 && read == 0;
    println!(
        "N2: {} prefixes, {panics} panics, {read} read without an error: {}",
        bytes.len(),
        row(ok)
    );
    assert!(ok);
}
