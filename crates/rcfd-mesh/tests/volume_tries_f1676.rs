//! ADR 1760 (F-1676): a surface that gives no mesh is made finer where it crosses itself. Checks S1, S2, V1, X1 to X3 and
//! D6 of the registration, the series with every fourth size. The shapes are general ones, lengths in metres.

use rcfd_mesh::crossings::crossings;
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, SizeField, SurfaceQuery};
use rcfd_mesh::surface_volume::{volume_mesh, Volume, VolumeOptions};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use std::collections::BTreeMap;
use std::f64::consts::PI;

type Vec3 = [f64; 3];

/// A tube between the radii `ri` and `ro`, `nu` points round and `nz` steps along; `at(r, angle, share of the length)`.
fn tube(nu: usize, nz: usize, ri: f64, ro: f64, at: impl Fn(f64, f64, f64) -> Vec3) -> TriSurface {
    let (mut points, mut tris, mut tags) = (Vec::new(), Vec::new(), Vec::new());
    for r in [ri, ro] {
        for k in 0..=nz {
            for i in 0..nu {
                points.push(at(r, 2.0 * PI * i as f64 / nu as f64, k as f64 / nz as f64));
            }
        }
    }
    let id = |wall: usize, k: usize, i: usize| wall * (nz + 1) * nu + k * nu + i % nu;
    let mut quad = |q: [usize; 4], turn: bool, tag: u32| {
        for [a, b, c] in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            tris.push(if turn { [a, c, b] } else { [a, b, c] });
            tags.push(tag);
        }
    };
    for i in 0..nu {
        for wall in 0..2 {
            for k in 0..nz {
                let q = [
                    id(wall, k, i),
                    id(wall, k, i + 1),
                    id(wall, k + 1, i + 1),
                    id(wall, k + 1, i),
                ];
                quad(q, wall == 0, wall as u32);
            }
        }
        for (tag, k) in [(2, 0), (3, nz)] {
            quad(
                [id(0, k, i), id(1, k, i), id(1, k, i + 1), id(0, k, i + 1)],
                k == 0,
                tag,
            );
        }
    }
    let mut s = TriSurface::new(points, tris);
    s.tags = tags;
    if s.enclosed_volume() < 0.0 {
        s.flip_all();
    }
    s
}

fn pipe(ri: f64, ro: f64, length: f64, nu: usize) -> TriSurface {
    tube(nu, 1, ri, ro, |r, u, z| [r * u.cos(), r * u.sin(), length * z])
}

/// A box with a region for each side.
fn a_box(lo: Vec3, hi: Vec3) -> TriSurface {
    let mut s = box_surface(lo, hi, [1; 3]);
    for i in 0..s.n_tris() {
        let p = s.tri_points(i);
        for k in 0..3 {
            for (side, x) in [lo[k], hi[k]].into_iter().enumerate() {
                if p.iter().all(|q| q[k] == x) {
                    s.tags[i] = (2 * k + side) as u32;
                }
            }
        }
    }
    s
}

fn joined(mut a: TriSurface, b: &TriSurface) -> TriSurface {
    a.append(b);
    a
}

fn ball_in_a_box() -> TriSurface {
    let mut ball = icosphere(0.01, 3);
    ball.set_tag(6);
    ball.flip_all();
    joined(a_box([-0.02; 3], [0.02; 3]), &ball)
}

fn options(size: f64, angle: f64) -> VolumeOptions {
    VolumeOptions::new(SizeField::Curvature {
        theta: angle,
        h_min: size / 10.0,
        h_max: size,
    })
}

fn made(s: &TriSurface, opt: &VolumeOptions) -> Result<Volume, String> {
    volume_mesh(s, &BTreeMap::new(), opt).map_err(|e| e.to_string())
}

/// S1 and V1: every case of `shape` has a mesh that fills its surface. Returns how many needed more than one try.
fn series(name: &str, shape: &TriSurface) -> usize {
    let mut again = 0;
    for angle in [0.5, 0.8, 1.05] {
        for k in 0..19 {
            let size = 0.06 * 0.96f64.powi(4 * k);
            let v = made(shape, &options(size, angle)).unwrap_or_else(|e| panic!("{name} {size} {angle}: {e}"));
            assert!(crossings(&v.surface).is_empty(), "{name} {size} {angle}");
            assert!(v.mesh.cell_volumes().iter().all(|&x| x > 0.0), "{name} {size} {angle}");
            let off = v.mesh.total_volume() / v.surface.enclosed_volume() - 1.0;
            assert!(off.abs() <= 1e-10, "{name} {size} {angle}: {off:e}");
            assert_eq!(v.tries > 1, v.finest.is_some());
            again += (v.tries > 1) as usize;
        }
    }
    println!("{name}: {again} of 57 cases needed more than one try");
    again
}

#[test]
fn s1_box_plate_and_ball_need_one_try() {
    assert_eq!(series("box", &a_box([0.0; 3], [0.02, 0.03, 0.04])), 0);
    assert_eq!(series("ball", &ball_in_a_box()), 0);
    series("plate", &a_box([0.0; 3], [0.05, 0.03, 0.002]));
}

#[test]
fn s1_every_pipe_has_a_mesh() {
    assert!(series("pipe", &pipe(0.01, 0.02, 0.05, 32)) > 0);
}

#[test]
fn s1_every_bent_pipe_has_a_mesh() {
    let quarter = |r: f64, u: f64, z: f64| {
        let (a, x) = (z * PI / 2.0, 0.04 + r * u.cos());
        [x * a.cos(), r * u.sin(), x * a.sin()]
    };
    series("bent pipe", &tube(32, 24, 0.01, 0.016, quarter));
}

/// S2: a thin wall and long edges; a message with a place would do as well.
#[test]
fn s2_a_thin_pipe_has_a_mesh_or_a_place() {
    let s = pipe(0.018, 0.02, 0.05, 48);
    for size in [0.06, 0.045, 0.03, 0.021, 0.017, 0.01, 0.005] {
        match made(&s, &options(size, 0.5)) {
            Ok(v) => assert!(v.mesh.cell_volumes().iter().all(|&x| x > 0.0)),
            Err(e) => assert!(e.contains(" near ("), "{e}"),
        }
    }
}

fn two(tris: Vec<[usize; 3]>, points: Vec<Vec3>) -> Vec<(usize, usize)> {
    crossings(&TriSurface::new(points, tris))
}

/// X1.
#[test]
fn x1_crossings_are_found_and_nothing_else() {
    let cube = |x: f64| box_surface([x, 0.1 * x, 0.2 * x], [x + 1.0, 1.0 + 0.1 * x, 1.0 + 0.2 * x], [2; 3]);
    assert!(!crossings(&joined(cube(0.0), &cube(0.5))).is_empty());
    assert!(crossings(&joined(cube(0.0), &cube(1.5))).is_empty());
    assert!(crossings(&pipe(0.01, 0.02, 0.05, 32)).is_empty());
    // a common edge from 0 to 1: the third points on both sides, and folded onto one side
    let (a, b) = ([0.0; 3], [1.0, 0.0, 0.0]);
    let flat = |y: f64| vec![a, b, [0.4, 1.0, 0.0], [0.6, y, 0.0]];
    assert_eq!(two(vec![[0, 1, 2], [1, 0, 3]], flat(-0.5)), []);
    assert_eq!(two(vec![[0, 1, 2], [1, 0, 3]], flat(0.5)), [(0, 1)]);
    // no common point, in one plane; then the same a little above it
    let second = |h: f64| {
        let p = vec![a, b, [0.0, 1.0, 0.0], [0.2, 0.2, h], [1.2, 0.2, h], [0.2, 1.2, h]];
        two(vec![[0, 1, 2], [3, 4, 5]], p)
    };
    assert_eq!(second(0.0), [(0, 1)]);
    assert_eq!(second(1e-9), []);
    // one common point: the far edge of the first goes through the second
    let p = vec![a, b, [0.0, 1.0, 0.0], [0.3, 0.3, -1.0], [0.3, 0.3, 1.0]];
    assert_eq!(two(vec![[0, 1, 2], [0, 3, 4]], p), [(0, 1)]);
}

/// The place that a message names.
fn place(message: &str) -> Vec3 {
    let from = message.find(" near (").unwrap_or_else(|| panic!("{message}")) + 7;
    let text = &message[from..from + message[from..].find(')').unwrap()];
    let x: Vec<f64> = text.split(", ").map(|t| t.parse().unwrap()).collect();
    [x[0], x[1], x[2]]
}

/// X2: two boxes of side 1 that cross in the box from 0.7 to 1.
#[test]
fn x2_an_input_that_crosses_itself_is_refused_at_its_place() {
    let s = joined(a_box([0.0; 3], [1.0; 3]), &a_box([0.7; 3], [1.7; 3]));
    let e = made(&s, &options(0.2, 0.5)).unwrap_err();
    assert!(e.contains("the surface crosses itself"), "{e}");
    let at = place(&e);
    assert!(at.iter().all(|x| (0.0..=1.7).contains(x)), "{e}");
}

/// X3: without more tries the message has a place on the surface.
#[test]
fn x3_the_last_message_names_the_place() {
    let s = pipe(0.01, 0.02, 0.05, 32);
    for (size, what) in [(0.03, "crosses itself"), (0.05, "")] {
        let mut opt = options(size, 1.05);
        opt.more_tries = 0;
        let e = made(&s, &opt).unwrap_err();
        assert!(e.contains(what) && e.contains("after 1 try,"), "{e}");
        assert!(SurfaceQuery::new(&s).distance(place(&e)) < 0.01, "{e}");
        assert!(made(&s, &options(size, 1.05)).unwrap().tries > 1);
    }
}

/// D6: `tetrahedralize` by itself ends with the error of before.
#[test]
fn d6_the_mesher_alone_keeps_its_error() {
    let opt = options(0.05, 1.05);
    let (s, _) = remesh(&pipe(0.018, 0.02, 0.05, 48), &opt.size, &opt.remesh).unwrap();
    assert!(crossings(&s).is_empty());
    let e = tetrahedralize(&s, &TetOptions::default()).unwrap_err().to_string();
    assert_eq!(
        e,
        "mesh error: Steiner point budget exhausted during boundary recovery or refinement"
    );
}
