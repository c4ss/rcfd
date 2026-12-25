//! F-1383 (ADR 1477): the surface remesher leaves no triangle whose three points lie in a line.
//!
//! Only the edge flip makes one, on a flat face: from the corner of a rim, the middle of the chord beside it and the next
//! corner. Its unit normal is rounding, so the flip's test of the direction passes by chance. With
//! `RemeshOptions::refuse_collinear` the remesher runs again without such flips where its result holds one.

use rcfd_mesh::surface::{box_surface, cylinder, diagnose, DiagOptions, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeField};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use std::collections::BTreeMap;

type Size = (f64, f64, f64);
const K: Size = (0.25, 0.05, 0.5);

/// Bits of x and y of the 16 points round `cylinder(0.5, 1.0, 16, 4)` with the C library of ubuntu-24.04.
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

/// The same with the C library of Windows.
const WINDOWS_16: [[u64; 2]; 16] = [
    [0x3fe0000000000000, 0x0000000000000000],
    [0x3fdd906bcf328d46, 0x3fc87de2a6aea963],
    [0x3fd6a09e667f3bcd, 0x3fd6a09e667f3bcd],
    [0x3fc87de2a6aea964, 0x3fdd906bcf328d46],
    [0x3c81a62633145c07, 0x3fe0000000000000],
    [0xbfc87de2a6aea962, 0x3fdd906bcf328d46],
    [0xbfd6a09e667f3bcc, 0x3fd6a09e667f3bcd],
    [0xbfdd906bcf328d46, 0x3fc87de2a6aea965],
    [0xbfe0000000000000, 0x3c91a62633145c07],
    [0xbfdd906bcf328d47, 0xbfc87de2a6aea961],
    [0xbfd6a09e667f3bce, 0xbfd6a09e667f3bcc],
    [0xbfc87de2a6aea96d, 0xbfdd906bcf328d44],
    [0xbc9a79394c9e8a0a, 0xbfe0000000000000],
    [0x3fc87de2a6aea967, 0xbfdd906bcf328d45],
    [0x3fd6a09e667f3bcb, 0xbfd6a09e667f3bce],
    [0x3fdd906bcf328d44, 0xbfc87de2a6aea96e],
];

fn draw(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 33) % 3
}

/// The last digit of x and y as another C library may round it: equal numbers move together.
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

/// `cylinder(0.5, 1.0, 16, nz)` with the given points round it.
fn ring(bits: &[[u64; 2]; 16], nz: usize) -> TriSurface {
    let mut s = cylinder(0.5, 1.0, 16, nz);
    let n = s.points.len() - 2;
    for (k, p) in s.points[..n].iter_mut().enumerate() {
        [p[0], p[1]] = bits[k % 16].map(f64::from_bits);
    }
    s
}

fn soup(s: &TriSurface) -> TriSurface {
    TriSurface::from_soup(&(0..s.n_tris()).map(|i| s.tri_points(i)).collect::<Vec<_>>(), 0.0)
}

/// The cylinder as a hole in a box, welded as the STL path of ADR 1468 welds it.
fn in_box(mut c: TriSurface) -> TriSurface {
    c.flip_all();
    let mut s = soup(&box_surface([-2.0, -2.0, -1.0], [2.0, 2.0, 1.0], [4, 4, 2]));
    let mut c = soup(&c);
    c.set_tag(1);
    s.append(&c);
    s
}

fn remeshed(s: &TriSurface, (theta, h_min, h_max): Size, iterations: usize, refuse_collinear: bool) -> TriSurface {
    let f = SizeField::Curvature { theta, h_min, h_max };
    let o = RemeshOptions {
        iterations,
        refuse_collinear,
        ..Default::default()
    };
    remesh(s, &f, &o).unwrap().0
}

fn in_a_line(s: &TriSurface) -> usize {
    diagnose(s, &DiagOptions::default()).degenerate_tris
}

fn same(a: &TriSurface, b: &TriSurface) -> bool {
    let bits = |s: &TriSurface| -> Vec<u64> { s.points.iter().flatten().map(|x| x.to_bits()).collect() };
    bits(a) == bits(b) && a.tris == b.tris && a.tags == b.tags
}

/// The surfaces of a sweep that hold a triangle in a line with the switch off and on. Asserts that a clean one stays as it is
/// and that one made again is sound (W1); `mesh` also makes a tet mesh of it (W2).
fn sweep(name: &str, inputs: &[TriSurface], size: Size, mesh: bool) -> (usize, usize) {
    let (mut off, mut on, mut area, mut volume) = (0, 0, 0.0_f64, 0.0_f64);
    for (k, s) in inputs.iter().enumerate() {
        let (a, b) = (remeshed(s, size, 10, false), remeshed(s, size, 10, true));
        on += usize::from(in_a_line(&b) > 0);
        if in_a_line(&a) == 0 {
            assert!(same(&a, &b), "{name} {k}: a clean surface changed");
            continue;
        }
        off += 1;
        let (d, e) = (
            diagnose(&a, &DiagOptions::default()),
            diagnose(&b, &DiagOptions::default()),
        );
        assert!(e.is_closed_manifold() && e.duplicate_faces == 0, "{name} {k}: {e:?}");
        assert_eq!(e.euler, diagnose(s, &DiagOptions::default()).euler, "{name} {k}");
        area = area.max((e.area / d.area - 1.0).abs());
        volume = volume.max((e.enclosed_volume / d.enclosed_volume - 1.0).abs());
        if mesh {
            tetrahedralize(&b, &TetOptions::default()).unwrap_or_else(|x| panic!("{name} {k}: {x}"));
        }
    }
    println!(
        "{name}: in a line {off} off, {on} on, of {}; area {area:.2e}, volume {volume:.2e}",
        inputs.len()
    );
    assert!(area <= 1e-3 && volume <= 1e-3, "{name}: area {area}, volume {volume}");
    (off, on)
}

/// `c` and `n` variants of it, in the box.
fn variants(c: TriSurface, n: usize, mut seed: u64) -> Vec<TriSurface> {
    let mut v = vec![in_box(c.clone())];
    v.extend((0..n).map(|_| in_box(other_library(c.clone(), &mut seed))));
    v
}

/// A1: on one input, the check of the flip alone decides whether a triangle in a line is left.
#[test]
fn a1_the_flip_leaves_three_points_in_a_line() {
    let s = ring(&WINDOWS_16, 2);
    let (a, b) = (remeshed(&s, K, 2, false), remeshed(&s, K, 2, true));
    println!("A1: {} off, {} on", in_a_line(&a), in_a_line(&b));
    assert_eq!(in_a_line(&s), 0);
    assert!(in_a_line(&a) > 0, "the input no longer shows it");
    assert_eq!(in_a_line(&b), 0);
}

/// The 202 surfaces of ADR 1468: 101 with the points of each system.
fn adr_1468() -> Vec<TriSurface> {
    let mut s = variants(ring(&WINDOWS_16, 4), 100, 0x1377);
    s.extend(variants(ring(&LINUX_16, 4), 100, 0x1377));
    s
}

/// P0, P1, W1 and D2.
#[test]
fn p1_none_of_the_202_surfaces_of_adr_1468_keeps_one() {
    assert_eq!(sweep("P1", &adr_1468(), K, false), (85, 0));
}

/// W2: those that were made again give a tet mesh.
#[test]
#[ignore = "minutes: 85 tet meshes, some after a long first try of the boundary recovery"]
fn w2_the_surfaces_made_again_give_a_tet_mesh() {
    assert_eq!(sweep("W2", &adr_1468(), K, true), (85, 0));
}

/// H, held out: two other sizes and another cylinder, run once per system after the code was final.
#[test]
fn h_held_out_families() {
    let mut on = 0;
    for (name, c, size) in [
        ("H1", cylinder(0.5, 1.0, 16, 4), (0.28, 0.055, 0.55)),
        ("H2", cylinder(0.5, 1.0, 16, 4), (0.17, 0.032, 0.32)),
        ("H3", cylinder(0.4, 1.0, 24, 4), K),
    ] {
        on += sweep(name, &variants(c, 40, 0x1477), size, false).1;
    }
    assert_eq!(on, 0);
}
