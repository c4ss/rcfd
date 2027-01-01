//! ADR 1805 (F-1749), part 2, the rows P1 and P2 with amendment 1: a group that is plane but for single points is named
//! with their number, the largest distance and its place; a group that is meant as it is stays silent.

use rcfd_mesh::nearly_plane::{nearly_plane, NearlyPlane};

type P = [f64; 3];
type Group = (Vec<P>, Vec<Vec<usize>>);

/// Points of a lattice in a row.
const N: usize = 21;

/// A lattice of N x N points over the unit square, bent by `at`, as triangles.
fn sheet(at: impl Fn(f64, f64) -> P) -> Group {
    let h = 1.0 / (N - 1) as f64;
    let mut points = Vec::new();
    let mut faces = Vec::new();
    for j in 0..N {
        for i in 0..N {
            points.push(at(i as f64 * h, j as f64 * h));
            if i + 1 < N && j + 1 < N {
                let p = j * N + i;
                faces.push(vec![p, p + 1, p + N + 1]);
                faces.push(vec![p, p + N + 1, p + N]);
            }
        }
    }
    (points, faces)
}

fn plane() -> Group {
    sheet(|x, y| [x, y, 0.0])
}

fn look(g: &Group) -> Option<NearlyPlane> {
    let faces: Vec<&[usize]> = g.1.iter().map(Vec::as_slice).collect();
    nearly_plane("mirror", &g.0, &faces)
}

/// Turned about two axes and moved.
fn turned([x, y, z]: P, by: f64) -> P {
    let ((s, c), (t, d)) = (0.7f64.sin_cos(), 0.4f64.sin_cos());
    let (x, y) = (c * x - s * y, s * x + c * y);
    let (y, z) = (d * y - t * z, t * y + d * z);
    [x + by, y + by, z + by]
}

/// As a file with seven digits has it.
fn seven(p: P) -> P {
    p.map(|x| format!("{x:.6e}").parse().unwrap())
}

/// Move the points `which` by `d` along z.
fn moved(mut g: Group, which: &[usize], d: f64) -> Group {
    for (k, &p) in which.iter().enumerate() {
        g.0[p][2] += if k % 2 == 0 { d } else { -0.5 * d };
    }
    g
}

#[test]
fn p1_single_points_off_a_plane_are_named() {
    let middle = 10 * N + 10;
    let many: Vec<usize> = (0..40).map(|k| k * 11).collect();
    let rows = [
        ("one point, 1e-5 of the size", vec![middle], 1e-5),
        ("one point, a tenth of its edge", vec![middle], 0.1 / 20.0),
        ("three points", vec![3 * N + 4, middle, 15 * N + 2], 1e-4),
        ("forty points", many, 1e-4),
    ];
    let mut missed = Vec::new();
    for (what, which, d) in rows {
        let flat = moved(plane(), &which, d);
        let r = look(&flat);
        let space = (
            flat.0.iter().map(|&p| turned(p, 0.3)).collect::<Vec<P>>(),
            flat.1.clone(),
        );
        let s = look(&space);
        let good = |r: &Option<NearlyPlane>, place: P| {
            r.as_ref().is_some_and(|r| {
                (r.off, r.of) == (which.len(), N * N)
                    && (r.distance - d).abs() <= 1e-9
                    && (0..3).all(|k| (r.place[k] - place[k]).abs() <= 1e-9)
            })
        };
        // with several points at the same distance the turned one may name another of them
        let place = s.as_ref().map_or([0.0; 3], |s| s.place);
        let known = which
            .iter()
            .any(|&p| (0..3).all(|k| (space.0[p][k] - place[k]).abs() <= 1e-9));
        let ok = good(&r, flat.0[which[0]]) && good(&s, place) && known;
        println!("P1 {what}: {}; {r:?}; turned {s:?}", if ok { "met" } else { "MISSED" });
        if !ok {
            missed.push(what);
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
    let text = look(&moved(plane(), &[middle], 1e-4)).unwrap().to_string();
    assert!(
        text.starts_with("group 'mirror' is nearly plane: 1 of 441 points lies off its plane, the farthest by 1.000e-4 at (5.00000e-1, 5.00000e-1, 1.00000e-4)"),
        "{text}"
    );
}

#[test]
fn p2_a_group_that_is_meant_as_it_is_stays_silent() {
    let pi = std::f64::consts::PI;
    let h = 1.0 / (N - 1) as f64;
    let on_sphere = |x: f64, y: f64, r: f64| {
        let (a, b) = (x - 0.5, y - 0.5);
        [x, y, (r * r - a * a - b * b).sqrt() - r]
    };
    let mut beside_large = moved(plane(), &[10 * N + 10], 0.4 * h);
    let n = beside_large.0.len();
    beside_large
        .0
        .extend([[2.0, 0.0, 0.0], [4.0, 0.0, 0.0], [2.0, 2.0, 0.0]]);
    beside_large.1.push(vec![n, n + 1, n + 2]);
    let bent = 5f64.to_radians();
    let strip = (
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0 + bent.cos(), 0.0, bent.sin()],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0 + bent.cos(), 1.0, bent.sin()],
        ],
        vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4]],
    );
    let rows: Vec<(&str, Group)> = vec![
        ("a plane", plane()),
        ("a plane in space", sheet(|x, y| turned([x, y, 0.0], 0.0))),
        ("seven digits", sheet(|x, y| seven([x, y, 1.0 / 3.0]))),
        ("seven digits, turned", sheet(|x, y| seven(turned([x, y, 0.0], 0.0)))),
        (
            "seven digits, turned and moved",
            sheet(|x, y| seven(turned([x, y, 0.0], 3.0))),
        ),
        ("moved by half an edge", moved(plane(), &[10 * N + 10], 0.5 * h)),
        ("moved by 0.4 of an edge, beside a large face", beside_large),
        (
            "a half cylinder",
            sheet(|x, y| [0.5 * (pi * x).cos(), 0.5 * (pi * x).sin(), 4.0 * y]),
        ),
        (
            "a bend",
            sheet(|x, y| {
                let ((s, c), (t, d)) = ((pi * x).sin_cos(), (0.5 * pi * y).sin_cos());
                [(1.5 + 0.5 * c) * d, (1.5 + 0.5 * c) * t, 0.5 * s]
            }),
        ),
        ("a sphere", sheet(|x, y| on_sphere(x, y, 0.8))),
        ("a cap that rises by 1e-3", sheet(|x, y| on_sphere(x, y, 250.0))),
        (
            "a floor that goes over into a gentle rise",
            sheet(|x, y| {
                let a = (x - 7.0 * h).max(0.0);
                [x, y, 30.0 - (900.0 - a * a).sqrt()]
            }),
        ),
        (
            "a step",
            sheet(|x, y| {
                let s = 1.2 * x;
                if s <= 0.6 {
                    [s, y, 0.0]
                } else if s <= 0.78 {
                    [0.6, y, s - 0.6]
                } else {
                    [s - 0.18, y, 0.18]
                }
            }),
        ),
        (
            "a chamfered rim",
            sheet(|x, y| {
                let rim = x.min(1.0 - x).min(y).min(1.0 - y) < 0.5 * h;
                [x, y, if rim { -0.5 * h } else { 0.0 }]
            }),
        ),
        ("a strip bent by five degrees", strip),
    ];
    let mut missed = Vec::new();
    for (what, g) in rows {
        let r = look(&g);
        println!("P2 {what}: {}", if r.is_none() { "met" } else { "MISSED" });
        if let Some(r) = r {
            missed.push(format!("{what}: {r}"));
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}
