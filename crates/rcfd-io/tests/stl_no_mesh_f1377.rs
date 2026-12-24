//! F-1377 (ADR 1468): the STL surface (0.25, 0.05, 0.5) of the F-306 sweep, which gave no tet mesh with Linux points.
//!
//! The boundary recovery halves a missing edge. Where that edge is a diagonal of a flat face and not the Delaunay one, the
//! halves are missing in turn, without end. The mesher now tries such a surface again with the Delaunay diagonals.
//! `limit_face_angle: false` is the mesher without that second try.

use rcfd_core::vec3::{cross, dot, norm, sub, unit};
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::surface::{box_surface, cylinder, diagnose, DiagOptions, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeField};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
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

fn solid(name: &str, s: &TriSurface) -> StlSolid {
    let triangles: Vec<_> = (0..s.n_tris()).map(|i| s.tri_points(i)).collect();
    let stored_normals = triangles
        .iter()
        .map(|[a, b, c]| unit(cross(sub(*b, *a), sub(*c, *a))))
        .collect();
    StlSolid {
        name: name.into(),
        triangles,
        stored_normals,
    }
}

/// V of ADR 0228.
fn validity(s: &TriSurface, m: &TetMesh) -> Result<(), String> {
    let mut vol = 0.0;
    for (i, c) in m.cells.iter().enumerate() {
        let p = c.map(|v| m.points[v]);
        if orient3d(p[0], p[1], p[2], p[3]) <= 0 {
            return Err(format!("V(a): cell {i} is not positively oriented"));
        }
        vol += dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0;
    }
    let e = diagnose(s, &DiagOptions::default()).enclosed_volume;
    let rel = (vol - e).abs() / e;
    if rel.is_nan() || rel > 1e-12 {
        return Err(format!(
            "V(b): cell volume {vol:.15e} against enclosed {e:.15e}, relative {rel:.3e}"
        ));
    }
    m.to_mesh(&BTreeMap::new()).map_err(|x| format!("V(c): to_mesh: {x}"))?;
    Ok(())
}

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

/// The cylinder of the sweep with the given points round it, or with those of this system.
fn ring(bits: Option<&[[u64; 2]; 16]>) -> TriSurface {
    let mut s = cylinder(0.5, 1.0, 16, 4);
    let n = s.points.len() - 2;
    if let Some(bits) = bits {
        for (k, p) in s.points[..n].iter_mut().enumerate() {
            [p[0], p[1]] = bits[k % 16].map(f64::from_bits);
        }
    }
    s
}

/// The ADR 0093 STL path: box and cylinder as ASCII solids, read back, welded, the cylinder tagged 1. Then remeshed.
fn surface(mut c: TriSurface, (theta, h_min, h_max): Size) -> TriSurface {
    c.flip_all();
    let b = box_surface([-2.0, -2.0, -1.0], [2.0, 2.0, 1.0], [4, 4, 2]);
    let text = stl::write_ascii(&solid("box", &b)).unwrap() + &stl::write_ascii(&solid("cylinder", &c)).unwrap();
    let back = stl::read_bytes(text.as_bytes()).unwrap();
    let mut s = TriSurface::from_soup(&back[0].triangles, 0.0);
    let mut cyl = TriSurface::from_soup(&back[1].triangles, 0.0);
    cyl.set_tag(1);
    s.append(&cyl);
    let f = SizeField::Curvature { theta, h_min, h_max };
    remesh(&s, &f, &RemeshOptions::default()).unwrap().0
}

/// Without the second try.
fn as_given() -> TetOptions {
    TetOptions {
        limit_face_angle: false,
        ..Default::default()
    }
}

/// The surface with the Delaunay diagonals on its two flat caps `z = -0.5` and `z = 0.5`, and how many were exchanged.
fn caps_exchanged(s: &TriSurface) -> (TriSurface, usize) {
    let (mut s, mut n) = (s.clone(), 0);
    'again: loop {
        for i in 0..s.n_tris() {
            for j in 0..i {
                let (a, b) = (s.tris[i], s.tris[j]);
                let common = a.iter().filter(|v| b.contains(v)).count();
                let z = s.points[a[0]][2];
                let flat = a.iter().chain(&b).all(|&v| s.points[v][2] == z) && z.abs() == 0.5;
                if common != 2 || !flat || s.tags[i] != 1 || s.tags[j] != 1 {
                    continue;
                }
                let k = (0..3).find(|&k| !b.contains(&a[k])).unwrap();
                let (c, u, v) = (a[k], a[(k + 1) % 3], a[(k + 2) % 3]);
                let d = *b.iter().find(|x| !a.contains(x)).unwrap();
                let angle = |x: usize| {
                    let (e, f) = (sub(s.points[u], s.points[x]), sub(s.points[v], s.points[x]));
                    norm(cross(e, f)).atan2(dot(e, f))
                };
                if angle(c) + angle(d) > std::f64::consts::PI + 1e-9 {
                    (s.tris[i], s.tris[j]) = ([c, u, d], [c, d, v]);
                    n += 1;
                    continue 'again;
                }
            }
        }
        return (s, n);
    }
}

/// Meshes at default options, checks V and the limit, and returns the worst face.
fn meshed(s: &TriSurface) -> Result<f64, String> {
    let m = tetrahedralize(s, &TetOptions::default()).map_err(|e| e.to_string())?;
    validity(s, &m)?;
    let q = rcfd_mesh::quality::compute_metrics(&m.to_mesh(&BTreeMap::new()).unwrap()).non_orthogonality;
    let w = q.into_iter().fold(0.0, f64::max);
    if w > 85.0 {
        return Err(format!("worst face {w:.3} degrees"));
    }
    Ok(w)
}

/// `n` variants of this system's points and the unchanged ones: how many fail.
fn sweep(name: &str, size: Size, n: usize, mut seed: u64) -> usize {
    let (mut bad, mut worst) = (0, 0.0_f64);
    for k in 0..=n {
        let c = ring(None);
        let c = if k == 0 { c } else { other_library(c, &mut seed) };
        match meshed(&surface(c, size)) {
            Ok(w) => worst = worst.max(w),
            Err(e) => {
                bad += 1;
                println!("{name} variant {k}: {e}");
            }
        }
    }
    println!("{name}: {bad} of {n} variants and the input itself fail, worst face {worst:.4}");
    bad
}

/// A surface refused for three points in a line on a cap: the second variant of the Windows points.
fn in_a_line() -> TriSurface {
    let mut seed = 0x1377;
    other_library(ring(Some(&WINDOWS_16)), &mut seed);
    surface(other_library(ring(Some(&WINDOWS_16)), &mut seed), K)
}

/// A1: only the diagonals of the flat caps decide whether the mesher without the second try gives a mesh.
#[test]
fn a1_only_the_diagonals_of_the_flat_caps_decide() {
    let s = surface(ring(Some(&LINUX_16)), K);
    let e = tetrahedralize(&s, &as_given()).unwrap_err().to_string();
    assert!(
        e.contains("Steiner point budget exhausted during boundary recovery"),
        "{e}"
    );
    let (t, n) = caps_exchanged(&s);
    println!("A1: {n} diagonals exchanged");
    assert!(n > 0 && s.points == t.points && s.tags == t.tags);
    let m = tetrahedralize(&t, &as_given()).unwrap();
    validity(&s, &m).unwrap();
}

/// A2: the same for a surface refused because of three points in a line.
#[test]
fn a2_only_the_diagonals_decide_for_three_points_in_a_line() {
    let s = in_a_line();
    let e = tetrahedralize(&s, &as_given()).unwrap_err().to_string();
    assert!(e.contains("surface has 1 degenerate"), "{e}");
    let (t, n) = caps_exchanged(&s);
    println!("A2: {n} diagonals exchanged");
    let m = tetrahedralize(&t, &as_given()).unwrap();
    validity(&s, &m).unwrap();
    println!("A2: at default options worst face {:.4}", meshed(&s).unwrap());
}

/// K1: the input with the points of this system, of Linux and of Windows.
#[test]
fn k1_the_input_gives_a_mesh_with_the_points_of_both_systems() {
    for (name, bits) in [
        ("this system", None),
        ("Linux", Some(&LINUX_16)),
        ("Windows", Some(&WINDOWS_16)),
    ] {
        let w = meshed(&surface(ring(bits), K)).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!("K1 {name}: worst face {w:.4}");
    }
}

/// N1: what cannot be meshed stays an error: two boxes that cross, and an open box.
#[test]
fn n1_surfaces_without_an_inside_stay_errors() {
    let b = box_surface([0.0; 3], [1.0; 3], [1, 1, 1]);
    let mut two = b.clone();
    two.append(&box_surface([0.5, 0.3, 0.2], [1.5, 1.3, 1.2], [1, 1, 1]));
    let mut open = b;
    open.tris.pop();
    open.tags.pop();
    for (name, s) in [("crossing", two), ("open", open)] {
        for o in [as_given(), TetOptions::default()] {
            let t = std::time::Instant::now();
            let e = tetrahedralize(&s, &o).unwrap_err().to_string();
            println!(
                "N1 {name}, second try {}: {:.1} s, {e}",
                o.limit_face_angle,
                t.elapsed().as_secs_f64()
            );
        }
    }
}

/// P1: the last digits of 100 other C libraries, looked at while the code was written.
#[test]
#[ignore = "about 6 minutes: 100 variants, some of which first run out of points"]
fn p1_a_hundred_other_c_libraries() {
    assert_eq!(sweep("P1", K, 100, 0x1377), 0);
}

/// Q1, held out: another 100, run once per system after the code was final.
#[test]
#[ignore = "about 6 minutes: 100 variants, some of which first run out of points"]
fn q1_a_hundred_held_out_c_libraries() {
    assert_eq!(sweep("Q1", K, 100, 0x1468), 0);
}

/// G, held out: three inputs of the family that were never run before, each with 20 variants.
#[test]
#[ignore = "minutes: 63 inputs, run once per system"]
fn g_held_out_inputs_of_the_family() {
    let sizes = [(0.3, 0.06, 0.6), (0.22, 0.045, 0.45), (0.18, 0.035, 0.35)];
    let bad: usize = sizes.iter().map(|&s| sweep(&format!("G {s:?}"), s, 20, 0x1468)).sum();
    assert_eq!(bad, 0);
}
