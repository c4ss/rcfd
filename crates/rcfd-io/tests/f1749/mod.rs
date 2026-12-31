//! Shapes of ADR 1805 (F-1749) as Gmsh files; also used by `crates/rcfd-workspace/tests/layers_f1749.rs`.
#![allow(dead_code)]

use rcfd_io::gmsh;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::fmt::Write;

type Vec3 = [f64; 3];
pub type Soup = Vec<[Vec3; 3]>;

/// A closed surface in named parts, meshed, written and read.
pub struct Shape {
    pub what: &'static str,
    pub surface: TriSurface,
    pub names: Vec<String>,
    /// The Gmsh file.
    pub file: String,
    pub mesh: Mesh,
}

/// A Gmsh file (MSH 2.2) of triangles with their groups and of tetrahedra.
pub fn msh(points: &[Vec3], tris: &[([usize; 3], usize)], cells: &[[usize; 4]], names: &[String]) -> String {
    let n = names.len();
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n", n + 1);
    for (i, name) in names.iter().enumerate() {
        writeln!(s, "2 {} \"{name}\"", i + 1).unwrap();
    }
    writeln!(s, "3 {} \"fluid\"\n$EndPhysicalNames\n$Nodes\n{}", n + 1, points.len()).unwrap();
    for (i, [x, y, z]) in points.iter().enumerate() {
        writeln!(s, "{} {x} {y} {z}", i + 1).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", tris.len() + cells.len()).unwrap();
    for (i, ([a, b, c], g)) in tris.iter().enumerate() {
        writeln!(s, "{} 2 2 {t} {t} {} {} {}", i + 1, a + 1, b + 1, c + 1, t = g + 1).unwrap();
    }
    for (i, [a, b, c, d]) in cells.iter().enumerate() {
        let k = tris.len() + i + 1;
        writeln!(s, "{k} 4 2 {t} {t} {} {} {} {}", a + 1, b + 1, c + 1, d + 1, t = n + 1).unwrap();
    }
    s + "$EndElements\n"
}

impl Shape {
    pub fn new(what: &'static str, parts: Vec<(&str, Soup)>) -> Shape {
        let soup: Soup = parts.iter().flat_map(|p| p.1.clone()).collect();
        let mut surface = TriSurface::from_soup(&soup, 0.0);
        surface.tags = (0u32..).zip(&parts).flat_map(|(i, p)| vec![i; p.1.len()]).collect();
        let names: Vec<String> = parts.iter().map(|p| p.0.to_string()).collect();
        let tm = tetrahedralize(&surface, &TetOptions::default()).unwrap();
        let tris = tm.surface.tris.iter().zip(&tm.surface.tags);
        let tris: Vec<_> = tris.map(|(&t, &g)| (t, g as usize)).collect();
        let file = msh(&tm.points, &tris, &tm.cells, &names);
        let mesh = gmsh::read_bytes(file.as_bytes()).unwrap();
        Shape {
            what,
            surface,
            names,
            file,
            mesh,
        }
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The triangles of a quadrilateral, turned so that they look along `out`.
pub fn quad(q: [Vec3; 4], out: Vec3) -> [[Vec3; 3]; 2] {
    [facing([q[0], q[1], q[2]], out), facing([q[0], q[2], q[3]], out)]
}

pub fn facing(t: [Vec3; 3], out: Vec3) -> [Vec3; 3] {
    if dot(cross(sub(t[1], t[0]), sub(t[2], t[0])), out) < 0.0 {
        [t[0], t[2], t[1]]
    } else {
        t
    }
}

/// Rings of the half disc, with 4 k sides on ring k.
pub const RINGS: usize = 8;

/// Point m of ring k of the half disc of radius 0.5 above y = 0.
pub fn disc(k: usize, m: usize) -> [f64; 2] {
    let r = 0.5 * k as f64 / RINGS as f64;
    if m == 0 {
        [r, 0.0]
    } else if m == 4 * k {
        [-r, 0.0]
    } else {
        let a = PI * m as f64 / (4 * k) as f64;
        [r * a.cos(), r * a.sin()]
    }
}

/// Stations along a pipe less one.
const N: usize = 32;

/// Half of a round pipe along `at(point of the disc, 0..=N)`: `wall` by the name of its side, `mirror`, `inlet`, `outlet`.
pub fn half_pipe(
    what: &'static str,
    wall: fn(usize, usize) -> &'static str,
    at: impl Fn([f64; 2], usize) -> Vec3,
) -> Shape {
    let mut parts: Vec<(&str, Soup)> = Vec::new();
    let mut put = |name: &'static str, t: Vec<[Vec3; 3]>| match parts.iter_mut().find(|p| p.0 == name) {
        Some(p) => p.1.extend(t),
        None => parts.push((name, t)),
    };
    for j in 0..N {
        for m in 0..4 * RINGS {
            let (p, q) = (disc(RINGS, m), disc(RINGS, m + 1));
            let out = sub(at(p, j), at([0.0, 0.0], j));
            put(
                wall(m, j),
                quad([at(p, j), at(q, j), at(q, j + 1), at(p, j + 1)], out).to_vec(),
            );
        }
        let line: Vec<[f64; 2]> = (0..=RINGS)
            .rev()
            .map(|k| disc(k, 4 * k))
            .chain((1..=RINGS).map(|k| disc(k, 0)))
            .collect();
        for w in line.windows(2) {
            let out = sub(at([0.0, 0.0], j), at([0.0, 0.5], j));
            put(
                "mirror",
                quad([at(w[0], j), at(w[1], j), at(w[1], j + 1), at(w[0], j + 1)], out).to_vec(),
            );
        }
    }
    for (name, j, on) in [("inlet", 0, 1), ("outlet", N, N - 1)] {
        let out = sub(at([0.0, 0.0], j), at([0.0, 0.0], on));
        for k in 0..RINGS {
            for s in 0..4 {
                for i in 0..=k {
                    let far = |i: usize| at(disc(k + 1, s * (k + 1) + i), j);
                    let near = |i: usize| at(disc(k, s * k + i), j);
                    put(name, vec![facing([far(i), far(i + 1), near(i)], out)]);
                    if i < k {
                        put(name, vec![facing([near(i), far(i + 1), near(i + 1)], out)]);
                    }
                }
            }
        }
    }
    Shape::new(what, parts)
}

pub fn straight([x, y]: [f64; 2], j: usize) -> Vec3 {
    [x, y, 0.125 * j as f64]
}
