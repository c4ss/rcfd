//! F-1328 (ADR 1405): the default tet mesh keeps the 85 degree limit of `check_mesh` on every system. The set R of fourteen
//! default meshes, the last-digit sweep P and the limits are those registered in ADR 1405.

use rcfd_core::vec3::{cross, dot, sub, Vec3};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::surface::{box_surface, cube, cylinder, icosphere, torus, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeField};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::collections::BTreeMap;

const LIMIT: f64 = 85.0;

struct Member {
    name: &'static str,
    built: TriSurface,
    /// `theta`, `h_min`, `h_max` of the curvature remesh, if the member is remeshed.
    remesh: Option<[f64; 3]>,
    size: Option<f64>,
}

fn hole_in_box(mut hole: TriSurface) -> TriSurface {
    let mut s = box_surface([-2.0, -2.0, -1.0], [2.0, 2.0, 1.0], [4, 4, 2]);
    hole.flip_all();
    hole.set_tag(1);
    s.append(&hole);
    s
}

fn set_r() -> Vec<Member> {
    let m = |name, built, remesh, size| Member {
        name,
        built,
        remesh,
        size,
    };
    let p1 = Some([0.5, 0.1, 1.0]);
    let cyl = || hole_in_box(cylinder(0.5, 1.0, 16, 4));
    let mut small = cyl();
    for p in &mut small.points {
        *p = p.map(|x| x * 0.01);
    }
    vec![
        m("cube", cube(2.0, 2), None, None),
        m("sphere", icosphere(1.0, 2), None, None),
        m("torus", torus(2.0, 0.5, 24, 12), None, None),
        m("cylinder in a box", cyl(), None, None),
        m("p1", cyl(), p1, None),
        m("torus remeshed", torus(2.0, 0.5, 48, 24), Some([0.6, 0.05, 0.8]), None),
        m("sphere, size 0.3", icosphere(1.0, 2), None, Some(0.3)),
        m("cube, size 0.5", cube(2.0, 4), None, Some(0.5)),
        m("cylinder", cylinder(0.5, 1.0, 16, 4), None, None),
        m("long cylinder", cylinder(0.5, 4.0, 24, 8), None, None),
        m(
            "thin box",
            box_surface([0.0; 3], [1.0, 0.1, 0.1], [10, 1, 1]),
            None,
            Some(0.035),
        ),
        m("p1 with 24 around", hole_in_box(cylinder(0.5, 1.0, 24, 4)), p1, None),
        m("p1 x 0.01", small, Some([0.5, 0.001, 0.01]), None),
        m("sphere in a box", hole_in_box(icosphere(0.6, 2)), p1, None),
    ]
}

fn remeshed(built: &TriSurface, f: Option<[f64; 3]>) -> TriSurface {
    let Some([theta, h_min, h_max]) = f else {
        return built.clone();
    };
    let f = SizeField::Curvature { theta, h_min, h_max };
    remesh(built, &f, &RemeshOptions::default()).expect("remesh").0
}

fn tets(s: &TriSurface, size: Option<f64>) -> TetMesh {
    let opt = TetOptions {
        size,
        ..TetOptions::default()
    };
    tetrahedralize(s, &opt).expect("tetrahedralize")
}

fn fnv(xs: impl Iterator<Item = u64>) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in xs {
        for b in x.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    h
}

fn surface_digest(s: &TriSurface) -> u64 {
    fnv(s
        .points
        .iter()
        .flatten()
        .map(|x| x.to_bits())
        .chain(s.tris.iter().flatten().map(|&v| v as u64))
        .chain(s.tags.iter().map(|&t| u64::from(t))))
}

fn tet_digest(m: &TetMesh) -> u64 {
    fnv(m
        .points
        .iter()
        .flatten()
        .map(|x| x.to_bits())
        .chain(m.cells.iter().flatten().map(|&v| v as u64)))
}

/// The number and the angle of the worst face, by a loop of its own over the faces of the solver mesh.
fn worst(m: &TetMesh) -> (usize, f64) {
    let mesh = m.to_mesh(&BTreeMap::new()).expect("mesh");
    let mut w = (0, 0.0);
    for (f, &a) in compute_metrics(&mesh).non_orthogonality.iter().enumerate() {
        if a > w.1 {
            w = (f, a);
        }
    }
    w
}

/// V1: positive cells, the volume and the area of the input surface.
fn valid(name: &str, s: &TriSurface, m: &TetMesh) {
    let at = |v: usize| -> Vec3 { m.points[v] };
    let mut vol = 0.0;
    for c in &m.cells {
        let p = c.map(at);
        assert!(orient3d(p[0], p[1], p[2], p[3]) > 0, "{name}: a cell is not positive");
        vol += dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0;
    }
    let (ev, ea) = (s.enclosed_volume(), s.area());
    assert!((vol - ev).abs() <= 1e-10 * ev, "{name}: volume {vol} against {ev}");
    assert!((m.surface.area() - ea).abs() <= 1e-10 * ea, "{name}: area");
}

/// C1: digests after each step. With `F1328_WRITE` the built surfaces are saved in that folder, with `F1328_READ` they are read
/// from it, so that the steps after them run on the bits of the other system.
#[test]
#[ignore = "ADR 1405 C1: prints the digests that are compared between the systems"]
fn c1_digest_after_each_step() {
    let read = std::env::var("F1328_READ").ok();
    let write = std::env::var("F1328_WRITE").ok();
    for (k, mut r) in set_r().into_iter().enumerate() {
        if let Some(d) = &read {
            let text = std::fs::read_to_string(format!("{d}/{k}.txt")).unwrap();
            let x: Vec<f64> = text
                .split_whitespace()
                .map(|w| f64::from_bits(u64::from_str_radix(w, 16).unwrap()))
                .collect();
            assert_eq!(x.len(), 3 * r.built.points.len());
            for (p, q) in r.built.points.iter_mut().zip(x.chunks(3)) {
                *p = [q[0], q[1], q[2]];
            }
        }
        if let Some(d) = &write {
            let words: Vec<String> = r
                .built
                .points
                .iter()
                .flatten()
                .map(|x| format!("{:016x}", x.to_bits()))
                .collect();
            std::fs::write(format!("{d}/{k}.txt"), words.join("\n")).unwrap();
        }
        let s = remeshed(&r.built, r.remesh);
        let m = tets(&s, r.size);
        println!(
            "C1 {k} | {} | built {:016x} | remeshed {:016x} {} tris | tets {:016x} {} cells | worst {:.3}",
            r.name,
            surface_digest(&r.built),
            surface_digest(&s),
            s.tris.len(),
            tet_digest(&m),
            m.cells.len(),
            worst(&m).1
        );
    }
}

/// L1 and L2, V1: the worst face over R, on the system that runs the test.
#[test]
fn l1_the_registered_set_keeps_the_limit() {
    let mut over = Vec::new();
    for r in set_r() {
        let s = remeshed(&r.built, r.remesh);
        let m = tets(&s, r.size);
        valid(r.name, &s, &m);
        let (f, a) = worst(&m);
        println!("L1 {}: {} cells, worst face {f} at {a:.3}", r.name, m.cells.len());
        if a > LIMIT {
            over.push(format!("{}: face {f} at {a:.3}", r.name));
        }
        let mesh = m.to_mesh(&BTreeMap::new()).unwrap();
        assert_eq!(check_mesh(&mesh).is_ok(), a <= LIMIT, "{}", r.name);
    }
    assert!(over.is_empty(), "above {LIMIT} degrees: {over:?}");
}

/// L3, V1: p1 with the last digit of the cylinder's points moved, 100 variants.
#[test]
fn l3_the_last_digit_does_not_decide() {
    let built = hole_in_box(cylinder(0.5, 1.0, 16, 4));
    let n_box = built.points.len() - cylinder(0.5, 1.0, 16, 4).points.len();
    let mut seed: u64 = 0x1328;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % 3
    };
    let (mut over, mut near) = (Vec::new(), 0);
    for k in 0..100 {
        let mut b = built.clone();
        for p in &mut b.points[n_box..] {
            for x in &mut p[..2] {
                *x = match draw() {
                    0 => x.next_down(),
                    1 => *x,
                    _ => x.next_up(),
                };
            }
        }
        let s = remeshed(&b, Some([0.5, 0.1, 1.0]));
        let m = tets(&s, None);
        valid("variant", &s, &m);
        let a = worst(&m).1;
        println!("L3 {k}: {} cells, worst {a:.3}", m.cells.len());
        if a > LIMIT {
            over.push((k, a));
        } else if a > 80.0 {
            near += 1;
        }
    }
    println!("L3: {} above {LIMIT}, {near} between 80 and {LIMIT}", over.len());
    assert!(over.is_empty(), "above {LIMIT} degrees: {over:?}");
}
