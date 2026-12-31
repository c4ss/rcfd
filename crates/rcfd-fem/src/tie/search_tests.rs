//! T3 of F-1732 (ADR 1788): the search in the order of the boxes finds what a look at every face in the order of the set
//! finds, bit for bit.

use super::*;
use crate::builders::{hex_box, tet_box, upgrade_to_tet10};
use crate::hex20::upgrade_to_hex20;

const N: usize = 6;

/// A plate of `N` by `N` cells of side 1 whose faces have `face` nodes, and its lower surface mapped by `map`.
fn faces(face: usize, map: &dyn Fn(Vec3) -> Vec3) -> Vec<Face> {
    let (size, n) = ([N as f64, N as f64, 1.0], [N, N, 1]);
    let mesh = match face {
        3 => tet_box([0.0; 3], size, n).unwrap(),
        4 => hex_box([0.0; 3], size, n).unwrap(),
        6 => upgrade_to_tet10(&tet_box([0.0; 3], size, n).unwrap()).unwrap().0,
        _ => upgrade_to_hex20(&hex_box([0.0; 3], size, n).unwrap()).unwrap().0,
    };
    faces_of(&mesh, "zmin", map).unwrap()
}

/// Points over and beside the plate at several heights; many lie over an edge between two faces or over a corner.
fn points() -> Vec<Vec3> {
    let mut out = Vec::new();
    for i in -6..=30 {
        for j in -6..=30 {
            for h in [0.0, 1e-3, -0.02, 0.4] {
                // most between the lines of the mesh, a part on them
                let off = if (i + j) % 3 == 0 { 0.0 } else { 0.0137 };
                out.push([0.25 * i as f64 + off, 0.25 * j as f64 - off, h]);
            }
        }
    }
    out
}

#[test]
fn t3_the_same_face_as_a_look_at_all() {
    let flat: &dyn Fn(Vec3) -> Vec3 = &|x| x;
    let tilted: &dyn Fn(Vec3) -> Vec3 = &|x| [x[0] + 0.1 * x[1], x[1], 0.07 * x[0] - 0.03 * x[1] + x[2]];
    let curved: &dyn Fn(Vec3) -> Vec3 = &|x| [x[0], x[1], 0.05 * (x[0] - 2.0).powi(2) + 0.02 * x[0] * x[1] + x[2]];
    // corners that make no parallelogram
    let skewed: &dyn Fn(Vec3) -> Vec3 = &|x| [x[0] * (1.0 + 0.05 * x[1]), x[1] * (1.0 - 0.03 * x[0]), x[2]];
    let (mut both, mut inside, mut outside) = (0, 0, 0);
    for face in [3, 4, 6, 8] {
        for (name, map) in [
            ("flat", flat),
            ("tilted", tilted),
            ("curved", curved),
            ("skewed", skewed),
        ] {
            let f = faces(face, map);
            for (cell, pad) in [(1.0, 0.05), (3.0, 3.0), (1.0, 3.0)] {
                let b = Buckets::new(&f, cell, pad);
                // the cells of a face with its padding
                let cells = |k: usize| {
                    let (l, h) = f[k].bbox();
                    (b.key(l.map(|x| x - pad)), b.key(h.map(|x| x + pad)))
                };
                for p in points() {
                    let around = |by: f64| -> Vec<usize> {
                        let (lo, hi) = (b.key(p.map(|x| x - by)), b.key(p.map(|x| x + by)));
                        let meet = |&k: &usize| (0..3).all(|i| cells(k).0[i] <= hi[i] && lo[i] <= cells(k).1[i]);
                        (0..f.len()).filter(meet).collect()
                    };
                    let what = format!("{face} nodes, {name}, cell {cell}, padding {pad}, {p:?}");
                    assert_eq!(b.near(p).collect::<Vec<_>>(), around(0.0), "near: {what}");
                    let boxed = b.near_box(p.map(|x| x - 1.7), p.map(|x| x + 1.7));
                    assert_eq!(boxed.into_iter().collect::<Vec<_>>(), around(1.7), "near a box: {what}");
                    let mut near: Option<(f64, usize, [f64; 2])> = None;
                    let mut tied: Option<(bool, f64, usize, [f64; 2])> = None;
                    for k in around(0.0) {
                        let (at, d) = f[k].nearest(p).unwrap();
                        if near.map_or(true, |b| d < b.0) {
                            near = Some((d, k, at));
                        }
                        let (uv, d, inside) = f[k].project(p).unwrap();
                        if tied.map_or(true, |(bi, bd, ..)| (inside && !bi) || (inside == bi && d < bd)) {
                            tied = Some((inside, d, k, uv));
                        }
                    }
                    let bits = |uv: [f64; 2]| uv.map(f64::to_bits);
                    let key = |b: (f64, usize, [f64; 2])| (b.0.to_bits(), b.1, bits(b.2));
                    assert_eq!(b.nearest(&f, p).unwrap().map(key), near.map(key), "nearest: {what}");
                    let key = |b: (bool, f64, usize, [f64; 2])| (b.0, b.1.to_bits(), b.2, bits(b.3));
                    assert_eq!(b.tied(&f, p).unwrap().map(key), tied.map(key), "tied: {what}");
                    match tied {
                        Some((true, ..)) => inside += 1,
                        Some(_) => outside += 1,
                        None => both += 1,
                    }
                }
            }
        }
    }
    println!("T3: {inside} points with the foot inside, {outside} beside, {both} with no face near");
    assert!(inside > 10_000 && outside > 1_000 && both > 1_000);
}
