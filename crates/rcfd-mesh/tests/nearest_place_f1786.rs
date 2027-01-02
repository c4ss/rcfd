//! F-1786 (ADR 1842), row B4: the nearest place of a surface, found through the tree, is that of a loop over all triangles, bit for bit.

use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::surface_remesh::SurfaceQuery;

type Vec3 = [f64; 3];

/// The least over the triangles taken one by one, the first of equal ones.
fn one_by_one(alone: &[TriSurface], p: Vec3) -> (Vec3, usize, [f64; 3]) {
    let mut best = (f64::INFINITY, [0.0; 3], 0, [0.0; 3]);
    for (i, t) in alone.iter().enumerate() {
        let (q, _, w) = SurfaceQuery::new(t).closest(p);
        let d2: f64 = (0..3).map(|k| (p[k] - q[k]) * (p[k] - q[k])).sum();
        if d2 < best.0 {
            best = (d2, q, i, w);
        }
    }
    (best.1, best.2, best.3)
}

/// Quadrilaterals of a grid of `n` by `m` under `at`, each cut in two.
fn sheet(n: usize, m: usize, at: impl Fn(f64, f64) -> Vec3) -> Vec<[Vec3; 3]> {
    let p = |i: usize, j: usize| at(i as f64 / n as f64, j as f64 / m as f64);
    (0..n * m)
        .map(|k| (k % n, k / n))
        .flat_map(|(i, j)| {
            let [a, b, c, d] = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
            [[a, b, c], [a, c, d]]
        })
        .collect()
}

/// A box with equal squares, so that many distances are equal.
fn cube() -> Vec<[Vec3; 3]> {
    let mut all = Vec::new();
    for axis in 0..3 {
        for side in [0.0, 1.0] {
            all.extend(sheet(6, 6, |u, v| {
                let mut p = [side; 3];
                p[(axis + 1) % 3] = u;
                p[(axis + 2) % 3] = v;
                p
            }));
        }
    }
    all
}

fn pipe() -> Vec<[Vec3; 3]> {
    sheet(24, 16, |u, v| {
        let (s, c) = (std::f64::consts::TAU * u).sin_cos();
        [0.5 * c, 0.5 * s, 3.0 * v]
    })
}

/// Strips that get thinner down to 1e-7 of their length, and one triangle without an area.
fn needles() -> Vec<[Vec3; 3]> {
    let mut all = Vec::new();
    let mut y = 0.0;
    for k in 1..=7 {
        let h = 0.1f64.powi(k);
        all.push([[0.0, y, 0.0], [1.0, y, 0.0], [1.0, y + h, 0.1 * h]]);
        all.push([[0.0, y, 0.0], [1.0, y + h, 0.1 * h], [0.0, y + h, 0.0]]);
        y += h;
    }
    all.push([[0.0, y, 0.0], [0.5, y, 0.0], [1.0, y, 0.0]]);
    all
}

#[test]
fn b4_the_nearest_place_is_that_of_the_loop_over_all() {
    // a fixed sequence of numbers from 0 to 1
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut number = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let turned = |soup: Vec<[Vec3; 3]>| -> Vec<[Vec3; 3]> {
        let ((s, c), (t, d)) = (0.7f64.sin_cos(), 0.4f64.sin_cos());
        let turn = |[x, y, z]: Vec3| {
            let (x, y) = (c * x - s * y, s * x + c * y);
            [x, d * y - t * z, t * y + d * z]
        };
        soup.into_iter().map(|q| q.map(turn)).collect()
    };
    let shapes = [
        ("cube", cube()),
        ("pipe", pipe()),
        ("needles", needles()),
        ("turned pipe", turned(pipe())),
        ("turned needles", turned(needles())),
    ];
    for (name, soup) in shapes {
        let s = TriSurface::from_soup(&soup, 0.0);
        let alone: Vec<TriSurface> = s
            .tris
            .iter()
            .map(|t| TriSurface {
                points: t.map(|v| s.points[v]).to_vec(),
                tris: vec![[0, 1, 2]],
                tags: vec![0],
            })
            .collect();
        let mut places = s.points.clone();
        // a raster with the planes of symmetry, and the middle
        places.extend((0..343).map(|k| [k % 7, k / 7 % 7, k / 49].map(|i| i as f64 / 6.0)));
        places.push([0.5; 3]);
        for _ in 0..400 {
            let t = soup[(number() * soup.len() as f64) as usize];
            let (u, v) = (number(), number());
            let on: Vec3 =
                std::array::from_fn(|k| t[0][k] + u * (t[1][k] - t[0][k]) + v * (1.0 - u) * (t[2][k] - t[0][k]));
            places.push(on);
            for far in [1e-9, 1e-3, 0.3, 30.0] {
                places.push(on.map(|x| x + far * (number() - 0.5)));
            }
        }
        let query = SurfaceQuery::new(&s);
        let bits = |(q, i, w): (Vec3, usize, [f64; 3])| (q.map(f64::to_bits), i, w.map(f64::to_bits));
        let other: Vec<Vec3> = places
            .iter()
            .copied()
            .filter(|&p| bits(query.closest(p)) != bits(one_by_one(&alone, p)))
            .collect();
        println!(
            "B4, {name}: {} triangles, {} points, {} other answers",
            s.tris.len(),
            places.len(),
            other.len()
        );
        assert!(other.is_empty(), "{name}: {:?}", &other[..other.len().min(5)]);
    }
}
