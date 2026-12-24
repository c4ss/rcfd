//! F-1342 (ADR 1444): the tet mesher repairs where the refinement runs away. The two known misses of ADR 1405, from the
//! points of the system on which each was found, and the held-out sweeps H5 and H6.

use rcfd_core::vec3::{cross, dot, sub, Vec3};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::quality::compute_metrics;
use rcfd_mesh::surface::{box_surface, cylinder, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeField};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::collections::BTreeMap;

const LIMIT: f64 = 85.0;

/// x and y of the 16 points round `cylinder(0.5, ..)` as the C library of `ubuntu-24.04` gives them (ADR 1405, run 51307593821).
const LINUX_16: [[u64; 2]; 16] = [
    [0x3fe0_0000_0000_0000, 0x0000_0000_0000_0000],
    [0x3fdd_906b_cf32_8d46, 0x3fc8_7de2_a6ae_a963],
    [0x3fd6_a09e_667f_3bcd, 0x3fd6_a09e_667f_3bcc],
    [0x3fc8_7de2_a6ae_a964, 0x3fdd_906b_cf32_8d46],
    [0x3c81_a626_3314_5c07, 0x3fe0_0000_0000_0000],
    [0xbfc8_7de2_a6ae_a962, 0x3fdd_906b_cf32_8d46],
    [0xbfd6_a09e_667f_3bcc, 0x3fd6_a09e_667f_3bcd],
    [0xbfdd_906b_cf32_8d46, 0x3fc8_7de2_a6ae_a965],
    [0xbfe0_0000_0000_0000, 0x3c91_a626_3314_5c07],
    [0xbfdd_906b_cf32_8d47, 0xbfc8_7de2_a6ae_a961],
    [0xbfd6_a09e_667f_3bce, 0xbfd6_a09e_667f_3bcc],
    [0xbfc8_7de2_a6ae_a96d, 0xbfdd_906b_cf32_8d44],
    [0xbc9a_7939_4c9e_8a0a, 0xbfe0_0000_0000_0000],
    [0x3fc8_7de2_a6ae_a967, 0xbfdd_906b_cf32_8d45],
    [0x3fd6_a09e_667f_3bcb, 0xbfd6_a09e_667f_3bce],
    [0x3fdd_906b_cf32_8d44, 0xbfc8_7de2_a6ae_a96e],
];

/// The same for 24 points on Windows.
const WINDOWS_24: [[u64; 2]; 24] = [
    [0x3fe0_0000_0000_0000, 0x0000_0000_0000_0000],
    [0x3fde_e8dd_4748_bf15, 0x3fc0_907d_c193_0690],
    [0x3fdb_b67a_e858_4cab, 0x3fcf_ffff_ffff_ffff],
    [0x3fd6_a09e_667f_3bcd, 0x3fd6_a09e_667f_3bcd],
    [0x3fd0_0000_0000_0001, 0x3fdb_b67a_e858_4caa],
    [0x3fc0_907d_c193_0690, 0x3fde_e8dd_4748_bf15],
    [0x3c81_a626_3314_5c07, 0x3fe0_0000_0000_0000],
    [0xbfc0_907d_c193_068e, 0x3fde_e8dd_4748_bf15],
    [0xbfcf_ffff_ffff_fffc, 0x3fdb_b67a_e858_4cab],
    [0xbfd6_a09e_667f_3bcc, 0x3fd6_a09e_667f_3bcd],
    [0xbfdb_b67a_e858_4cab, 0x3fcf_ffff_ffff_ffff],
    [0xbfde_e8dd_4748_bf14, 0x3fc0_907d_c193_0695],
    [0xbfe0_0000_0000_0000, 0x3c91_a626_3314_5c07],
    [0xbfde_e8dd_4748_bf15, 0xbfc0_907d_c193_0691],
    [0xbfdb_b67a_e858_4cac, 0xbfcf_ffff_ffff_fffb],
    [0xbfd6_a09e_667f_3bd0, 0xbfd6_a09e_667f_3bc9],
    [0xbfd0_0000_0000_0004, 0xbfdb_b67a_e858_4ca9],
    [0xbfc0_907d_c193_068e, 0xbfde_e8dd_4748_bf15],
    [0xbc9a_7939_4c9e_8a0a, 0xbfe0_0000_0000_0000],
    [0x3fc0_907d_c193_0688, 0xbfde_e8dd_4748_bf16],
    [0x3fd0_0000_0000_0001, 0xbfdb_b67a_e858_4caa],
    [0x3fd6_a09e_667f_3bcb, 0xbfd6_a09e_667f_3bce],
    [0x3fdb_b67a_e858_4ca8, 0xbfd0_0000_0000_0004],
    [0x3fde_e8dd_4748_bf13, 0xbfc0_907d_c193_069f],
];

/// `s`, a cylinder whose rings come first, with the points of its rings at `ring`.
fn with_ring(mut s: TriSurface, ring: &[[u64; 2]]) -> TriSurface {
    let n = s.points.len() - 2;
    for (k, p) in s.points[..n].iter_mut().enumerate() {
        let [x, y] = ring[k % ring.len()].map(f64::from_bits);
        assert!((p[0] - x).abs() < 1e-14 && (p[1] - y).abs() < 1e-14);
        (p[0], p[1]) = (x, y);
    }
    s
}

fn draw(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 33) % 3
}

/// The x and y of `s` with the last digit moved by -1, 0 or 1, equal numbers together (ADR 1405 amendment 1).
fn other_library(mut s: TriSurface, seed: &mut u64) -> TriSurface {
    let mut moved: BTreeMap<u64, f64> = BTreeMap::new();
    for p in &mut s.points {
        for x in &mut p[..2] {
            *x = *moved.entry(x.to_bits()).or_insert_with(|| match draw(seed) {
                _ if x.abs() < 1e-300 => *x,
                d => f64::from_bits(x.to_bits() + d - 1),
            });
        }
    }
    s
}

/// Variant `k` of the sweep that starts the generator at `seed`.
fn variant(s: &TriSurface, mut seed: u64, k: usize) -> TriSurface {
    for _ in 0..k {
        other_library(s.clone(), &mut seed);
    }
    other_library(s.clone(), &mut seed)
}

/// The surface of p1: the cylinder as a hole in a box, remeshed by curvature.
fn p1(mut hole: TriSurface) -> TriSurface {
    let mut s = box_surface([-2.0, -2.0, -1.0], [2.0, 2.0, 1.0], [4, 4, 2]);
    hole.flip_all();
    hole.set_tag(1);
    s.append(&hole);
    let f = SizeField::Curvature {
        theta: 0.5,
        h_min: 0.1,
        h_max: 1.0,
    };
    remesh(&s, &f, &RemeshOptions::default()).expect("remesh").0
}

fn tets(s: &TriSurface, limit_face_angle: bool) -> rcfd_core::Result<TetMesh> {
    let opt = TetOptions {
        limit_face_angle,
        ..TetOptions::default()
    };
    tetrahedralize(s, &opt)
}

fn worst(m: &TetMesh) -> f64 {
    let mesh = m.to_mesh(&BTreeMap::new()).expect("mesh");
    compute_metrics(&mesh)
        .non_orthogonality
        .iter()
        .copied()
        .fold(0.0, f64::max)
}

fn corners(m: &TetMesh, c: &[usize; 4]) -> [Vec3; 4] {
    c.map(|v| m.points[v])
}

fn volume(p: [Vec3; 4]) -> f64 {
    dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0
}

/// Smallest volume over the cube of the root mean square edge, 0.118 for a regular cell.
fn volume_quality(m: &TetMesh) -> f64 {
    let q = |c| {
        let p = corners(m, c);
        let mut l2 = 0.0;
        for i in 0..4 {
            for j in i + 1..4 {
                let e = sub(p[i], p[j]);
                l2 += dot(e, e) / 6.0;
            }
        }
        volume(p) / l2.powf(1.5)
    };
    m.cells.iter().map(q).fold(f64::INFINITY, f64::min)
}

/// V1: positive cells, the volume and the area of the input surface.
fn valid(name: &str, s: &TriSurface, m: &TetMesh) {
    let mut vol = 0.0;
    for c in &m.cells {
        let p = corners(m, c);
        assert!(orient3d(p[0], p[1], p[2], p[3]) > 0, "{name}: a cell is not positive");
        vol += volume(p);
    }
    let (ev, ea) = (s.enclosed_volume(), s.area());
    assert!((vol - ev).abs() <= 1e-10 * ev, "{name}: volume {vol} against {ev}");
    assert!((m.surface.area() - ea).abs() <= 1e-10 * ea, "{name}: area");
}

fn digest(m: &TetMesh) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let words = m.points.iter().flatten().map(|x| x.to_bits());
    for x in words.chain(m.cells.iter().flatten().map(|&v| v as u64)) {
        for b in x.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    h
}

fn within(name: &str, s: &TriSurface) {
    let m = tets(s, true).expect("a mesh");
    valid(name, s, &m);
    let a = worst(&m);
    println!(
        "{name}: {} cells, worst {a:.3}, smallest volume quality {:.2e}, digest {:016x}, {:?}",
        m.cells.len(),
        volume_quality(&m),
        digest(&m),
        m.report
    );
    assert!(a <= LIMIT, "{name}: {a}");
    assert_eq!(m.report.angle_left, 0);
}

/// N1: variant 9 of L3 on Linux. No filling keeps the volume quality; one that gives some of it up meets the limit.
#[test]
fn n1_a_filling_of_lower_volume_quality_is_taken_if_it_meets_the_limit() {
    let s = p1(variant(&with_ring(cylinder(0.5, 1.0, 16, 4), &LINUX_16), 0x1328, 9));
    let off = tets(&s, false).unwrap();
    println!(
        "N1 without the repair: worst {:.3}, smallest volume quality {:.2e}",
        worst(&off),
        volume_quality(&off)
    );
    assert!(worst(&off) > LIMIT);
    within("N1", &s);
}

/// N2: variant 58 of H4 on Windows. The first refinement runs out of points; the spaced one is tried.
#[test]
fn n2_the_spaced_refinement_is_tried_where_the_first_gives_no_mesh() {
    let s = variant(&with_ring(cylinder(0.5, 4.0, 24, 8), &WINDOWS_24), 0x1405, 58);
    let e = tets(&s, false).expect_err("the case needs a refinement that ends without a mesh");
    assert!(e.to_string().contains("Steiner point budget exhausted"), "{e}");
    within("N2", &s);
}

/// 100 variants of `base`, meshed after `then`: none above the limit, none without a mesh.
fn sweep(name: &str, base: &TriSurface, then: impl Fn(TriSurface) -> TriSurface) {
    let (mut seed, mut bad, mut repaired) = (0x1342, Vec::new(), 0);
    for k in 0..100 {
        let s = then(other_library(base.clone(), &mut seed));
        match tets(&s, true) {
            Err(e) => bad.push(format!("{k}: {e}")),
            Ok(m) => {
                valid(name, &s, &m);
                let a = worst(&m);
                println!("{name} {k}: {} cells, worst {a:.3}, {:?}", m.cells.len(), m.report);
                repaired += usize::from(m.report.angle_changes > 0);
                if a > LIMIT {
                    bad.push(format!("{k}: {a:.3}"));
                }
            }
        }
    }
    println!("{name}: {} missed, {repaired} repaired", bad.len());
    assert!(bad.is_empty(), "above {LIMIT} degrees or without a mesh: {bad:?}");
    assert!(repaired > 10, "the sweep does not reach the repair");
}

/// H5 and H6: held out until the code was final (ADR 1444), on the points of the system that runs them.
#[test]
fn h5_held_out_p1() {
    sweep("H5", &cylinder(0.5, 1.0, 16, 4), p1);
}

#[test]
fn h6_held_out_long_cylinder() {
    sweep("H6", &cylinder(0.5, 4.0, 24, 8), |s| s);
}
