//! F-1694 (ADR 1779): how two surfaces lie to each other in the mesh. F1 parallel, F2 tilted and F3 curved surfaces against
//! closed forms; F4 equal outlines; F5 outlines shifted by known parts of a cell and F6 holes of different size, against
//! nodes counted by hand; F7 the time for a large pair; F12 and F13 the seat of a head over a hole, F14 and F15 which points
//! are a little beside. Every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::tie::{assemble_parts, surface_fit, Overhang, SurfaceFit};
use rcfd_fem::SolidMesh;

const CELL: f64 = 0.01;
const N: usize = 6;
const SIDE: f64 = N as f64 * CELL;

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

fn close(name: &str, value: f64, want: f64, limit: f64) {
    at_most(name, (value - want).abs() / want.abs(), limit);
}

fn moved(mesh: &SolidMesh, to: impl Fn(Vec3) -> Vec3) -> SolidMesh {
    mesh.with_nodes(mesh.nodes().iter().map(|&x| to(x)).collect()).unwrap()
}

/// A block of `cells` square cells of side [`CELL`] along x and y, its faces with `face` nodes.
fn block(face: usize, cells: usize) -> SolidMesh {
    let (size, n) = ([cells as f64 * CELL, cells as f64 * CELL, CELL], [cells, cells, 1]);
    match face {
        4 => hex_box([0.0; 3], size, n).unwrap(),
        8 => upgrade_to_hex20(&hex_box([0.0; 3], size, n).unwrap()).unwrap().0,
        6 => upgrade_to_tet10(&tet_box([0.0; 3], size, n).unwrap()).unwrap().0,
        3 => tet_box([0.0; 3], size, n).unwrap(),
        _ => unreachable!(),
    }
}

/// The top of `low`, the first surface, against the bottom of `up`.
fn fit(low: &SolidMesh, up: &SolidMesh) -> SurfaceFit {
    let mesh = assemble_parts(&[("low", low), ("up", up)]).unwrap();
    surface_fit(&mesh, "low.zmax", "up.zmin").unwrap()
}

/// `mesh` with its lower face `gap` above the top of the first block, moved by `x` and `y`.
fn above(mesh: &SolidMesh, x: f64, y: f64, gap: f64) -> SolidMesh {
    moved(mesh, |p| [p[0] + x, p[1] + y, p[2] + CELL + gap])
}

fn none_beyond(name: &str, o: &Overhang) {
    println!("{name}: {o:?}");
    assert_eq!((o.beyond, o.edge_beyond, o.length, o.edges), (0, 0, 0.0, 0.0), "{name}");
}

#[test]
fn f1_parallel() {
    for face in [4, 8, 6] {
        for gap in [1e-3, -2e-4] {
            let wide = above(&block(face, N + 4), -2.0 * CELL, -2.0 * CELL, gap);
            let f = fit(&block(face, N), &wide);
            let [low, high] = f.gap.unwrap();
            for (g, _) in [low, high] {
                at_most(&format!("F1 {face} {gap:e} gap"), (g - gap).abs() / SIDE, 1e-12);
            }
            at_most(&format!("F1 {face} {gap:e} angle"), f.angle.unwrap().0, 1e-6);
            none_beyond("F1 first", &f.first);
            // the wide one goes two cells beyond on each side: that is told, and is no fault of the first
            println!("F1 second {:?}", f.second);
            assert!(f.second.beyond > 0);
        }
    }
}

#[test]
fn f2_tilted() {
    let angle = 1f64.to_radians();
    let (sin, cos) = angle.sin_cos();
    // the first surface is the bottom of the tilted block, which turns about its edge x = 0
    let turned = moved(&block(4, N), |p| {
        [p[0] * cos - p[2] * sin, p[1], p[0] * sin + p[2] * cos]
    });
    let flat = moved(&block(4, N + 2), |p| [p[0] - CELL, p[1] - CELL, p[2] - CELL]);
    let mesh = assemble_parts(&[("a", &turned), ("b", &flat)]).unwrap();
    let f = surface_fit(&mesh, "a.zmin", "b.zmax").unwrap();
    let [low, high] = f.gap.unwrap();
    at_most("F2 smallest gap", low.0.abs() / SIDE, 1e-9);
    at_most("F2 its place", low.1[0].abs() / SIDE, 1e-9);
    close("F2 largest gap", high.0, SIDE * sin, 1e-9);
    close("F2 its place", high.1[0], SIDE * cos, 1e-9);
    close("F2 largest angle", f.angle.unwrap().0, 1.0, 1e-9);
    close("F2 mean angle", f.mean_angle, 1.0, 1e-9);
    none_beyond("F2", &f.first);
}

/// Where the nearest point of `z = -c x^2` to `(at, gap)` lies: the root of a cubic, by halving.
fn nearest_on_parabola(c: f64, at: f64, gap: f64) -> f64 {
    let slope = |x: f64| x - at + 2.0 * c * x * (gap + c * x * x);
    let (mut lo, mut hi) = (-at.abs(), at.abs());
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if slope(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[test]
fn f3_curved() {
    let (c, gap) = (2.0, 5e-4);
    // an even number of cells, so that a node lies on the top line of the curved surface
    let flat = moved(&block(8, N), |p| [p[0] - 0.5 * SIDE, p[1], p[2] + gap]);
    let wide = SIDE + 2.0 * CELL;
    let round = moved(&block(8, N + 2), |p| {
        let x = p[0] - 0.5 * wide;
        [x, p[1] - CELL, p[2] - CELL - c * x * x]
    });
    let mesh = assemble_parts(&[("a", &flat), ("b", &round)]).unwrap();
    let f = surface_fit(&mesh, "a.zmin", "b.zmax").unwrap();
    let [low, high] = f.gap.unwrap();
    close("F3 smallest gap", low.0, gap, 1e-8);
    let end = 0.5 * SIDE;
    let x = nearest_on_parabola(c, end, gap);
    close("F3 largest gap", high.0, (end - x).hypot(gap + c * x * x), 1e-8);
    close("F3 its place", high.1[0].abs(), end, 1e-8);
    let angle = |at: f64| (2.0 * c * nearest_on_parabola(c, at, gap)).atan().to_degrees();
    let middles: Vec<f64> = (0..N / 2).map(|k| (k as f64 + 0.5) * CELL).collect();
    close("F3 largest angle", f.angle.unwrap().0, angle(middles[N / 2 - 1]), 1e-8);
    let mean = middles.iter().map(|&x| angle(x)).sum::<f64>() / middles.len() as f64;
    close("F3 mean angle", f.mean_angle, mean, 1e-8);
    none_beyond("F3", &f.first);
}

#[test]
fn f4_equal_outlines() {
    for face in [4, 8, 6] {
        let same = block(face, N);
        // the same outline with other cells
        let other = moved(&block(face, N + 1), |p| {
            let part = N as f64 / (N + 1) as f64;
            [p[0] * part, p[1] * part, p[2]]
        });
        for (name, up) in [("same cells", &same), ("other cells", &other)] {
            let f = fit(&block(face, N), &above(up, 0.0, 0.0, 1e-3));
            none_beyond(&format!("F4 {face} {name} first"), &f.first);
            none_beyond(&format!("F4 {face} {name} second"), &f.second);
        }
    }
}

/// The nodes of a face with `N` by `N` cells and `face` nodes to a face, and those on its outline, that lie less than `x`
/// cells from one side or less than `y` from the next.
fn count(face: usize, x: f64, y: f64) -> [usize; 2] {
    let end = 2 * N;
    let mut n = [0; 2];
    for i in 0..=end {
        for j in 0..=end {
            let there = match face {
                4 => i % 2 == 0 && j % 2 == 0,
                8 => i % 2 == 0 || j % 2 == 0,
                _ => true,
            };
            if there && (0.5 * (i as f64) < x || 0.5 * (j as f64) < y) {
                n[0] += 1;
                n[1] += usize::from([0, end].contains(&i) || [0, end].contains(&j));
            }
        }
    }
    n
}

#[test]
fn f5_shifted_outlines() {
    let shifts = [
        [0.005, 0.0],
        [0.02, 0.0],
        [0.3, 0.0],
        [1.0, 0.0],
        [2.4, 0.0],
        [0.3, 0.4],
    ];
    for face in [4, 8, 6] {
        // the third side of a triangle is a diagonal
        let edge = if face == 6 { (2.0 + 2f64.sqrt()) / 3.0 } else { 1.0 };
        for [x, y] in shifts {
            let name = format!("F5 {face} {x} {y}");
            let b = block(face, N);
            let f = fit(&b, &above(&b, x * CELL, y * CELL, 0.1 * CELL));
            let near = 0.01 * edge;
            let want = count(
                face,
                if x > near { x - 1e-6 } else { 0.0 },
                if y > near { y - 1e-6 } else { 0.0 },
            );
            for (side, o) in [("first", &f.first), ("second", &f.second)] {
                println!("{name} {side}: {o:?}, by hand {want:?}");
                assert_eq!([o.beyond, o.edge_beyond], want, "{name} {side}");
                assert_eq!(o.edge_nodes, if face == 4 { 4 * N } else { 8 * N }, "{name} {side}");
                if want[0] > 0 {
                    close(&format!("{name} {side} length"), o.length, x.hypot(y) * CELL, 1e-9);
                    close(&format!("{name} {side} edges"), o.edges, x.hypot(y) / edge, 1e-9);
                }
            }
            let [low, high] = f.gap.unwrap();
            at_most(&format!("{name} gap"), (high.0 - low.0) / SIDE, 1e-12);
        }
    }
}

/// `mesh` with the surface set `ring`: `set` without the faces whose middle is within `half` of the middle of the block.
fn with_hole(mut mesh: SolidMesh, set: &str, half: f64) -> SolidMesh {
    let middle = 0.5 * 8.0 * CELL;
    let mut faces = mesh.surface_set(set).unwrap().to_vec();
    faces.retain(|&f| {
        let nodes = mesh.face_nodes(f);
        let at = |i: usize| nodes.iter().map(|&n| mesh.nodes()[n][i]).sum::<f64>() / nodes.len() as f64;
        (0..2).any(|i| (at(i) - middle).abs() > half)
    });
    mesh.add_surface_set("ring", faces).unwrap();
    mesh
}

#[test]
fn f6_holes() {
    let low = with_hole(block(4, 8), "zmax", CELL);
    let up = with_hole(above(&block(4, 8), 0.0, 0.0, 1e-4), "zmin", 2.0 * CELL);
    let mesh = assemble_parts(&[("low", &low), ("up", &up)]).unwrap();
    let f = surface_fit(&mesh, "low.ring", "up.ring").unwrap();
    println!("F6 {:?}", f.first);
    // the hole of the first has 2 by 2 cells and that of the second 4 by 4: the 8 nodes round the first lie beyond
    assert_eq!([f.first.beyond, f.first.edge_beyond, f.first.edge_nodes], [8, 8, 40]);
    close("F6 length", f.first.length, CELL, 1e-9);
    none_beyond("F6 second", &f.second);
}

/// A quarter of a ring from radius `a` to `b`, mm, with `n` cells along the radius and around.
fn ring(face: usize, a: f64, b: f64, n: [usize; 2], z: f64) -> SolidMesh {
    let (size, n) = ([1.0; 3], [n[0], n[1], 1]);
    let flat = match face {
        3 => tet_box([0.0; 3], size, n).unwrap(),
        4 => hex_box([0.0; 3], size, n).unwrap(),
        6 => upgrade_to_tet10(&tet_box([0.0; 3], size, n).unwrap()).unwrap().0,
        _ => upgrade_to_hex20(&hex_box([0.0; 3], size, n).unwrap()).unwrap().0,
    };
    moved(&flat, |p| {
        let (r, t) = (1e-3 * (a + (b - a) * p[0]), std::f64::consts::FRAC_PI_2 * p[1]);
        [r * t.cos(), r * t.sin(), 1e-3 * (p[2] + z)]
    })
}

/// The seat of a head, a ring from 5 to 9 mm in cells of 0.4 mm along the radius, over a hole of radius `hole`.
fn seat(face: usize, hole: f64) -> Overhang {
    let (head, plate) = (
        ring(face, 5.0, 9.0, [10, 16], 0.0),
        ring(face, hole, 14.0, [14, 20], 1.0),
    );
    let o = fit(&head, &plate).first;
    println!("{face} nodes, hole {hole}: {o:?}");
    o
}

#[test]
fn f12_a_head_over_a_wide_hole() {
    // the rows at 5.0 and 5.4 mm, and between them the middle nodes; on the outline the inner ring and the two cuts
    for (face, want) in [(3, [34, 19]), (4, [34, 19]), (6, [99, 37]), (8, [83, 37])] {
        let o = seat(face, 5.5);
        assert_eq!([o.beyond, o.edge_beyond], want, "{face}");
        assert_eq!(o.beside.nodes, 0, "{face}");
    }
}

#[test]
fn f13_a_head_a_little_over_a_hole() {
    for (face, inner) in [(3, 17), (4, 17), (6, 33), (8, 33)] {
        let o = seat(face, 5.1);
        assert_eq!([o.beyond, o.edge_beyond, o.beside.nodes], [inner; 3], "{face}");
        assert_eq!((o.beside.length, o.beside.place), (o.length, o.place));
    }
}

/// The points of a block that are a little beside the same block shifted by `x` cells.
fn beside(face: usize, x: f64) -> usize {
    let b = block(face, N);
    let o = fit(&b, &above(&b, x * CELL, 0.0, 1e-4)).first;
    println!("{face} nodes, shift {x}: {o:?}");
    o.beside.nodes
}

#[test]
fn f14_the_border_is_half_a_face() {
    for face in [3, 4] {
        let got = [0.2, 0.45, 0.55, 1.0].map(|x| beside(face, x));
        assert_eq!(got, [N + 1, N + 1, 0, 0], "{face}");
    }
    // from 0.5 cells on the middle nodes go over the edge too, first by less than 5 %
    for face in [6, 8] {
        let got = [0.2, 0.45, 0.65, 1.0].map(|x| beside(face, x));
        assert_eq!(got, [2 * N + 1, 2 * N + 1, 0, 0], "{face}");
    }
}

#[test]
fn f15_a_row_behind_an_overhang() {
    assert_eq!([1.03, 1.1].map(|x| beside(4, x)), [N + 1, 0]);
}

#[test]
fn f7_a_large_pair() {
    if cfg!(debug_assertions) {
        println!("F7 is for a release build");
        return;
    }
    let scale = 157.0 / 158.0;
    let up = moved(&block(6, 158), |p| [p[0] * scale + 2.5 * CELL, p[1] * scale, p[2]]);
    let mesh = assemble_parts(&[("low", &block(6, 158)), ("up", &above(&up, 0.0, 0.0, 1e-4))]).unwrap();
    let start = std::time::Instant::now();
    let f = surface_fit(&mesh, "low.zmax", "up.zmin").unwrap();
    let time = start.elapsed().as_secs_f64();
    println!("F7 {:?} {:?}", f.first, f.second);
    assert_eq!([f.first.nodes, f.second.nodes], [317 * 317; 2]);
    at_most("F7 seconds", time, 20.0);
}
