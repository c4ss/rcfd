//! F-1863, ADR 1919, rows T1 to T5: the one-sided fit beside a sharp turn of a wall, as a formula, on triangles whose remaining
//! neighbours stand almost on one line, and where a shaft of 24 sides meets a plane. The conductivity is 1.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;

const LAYERS: usize = 4;

/// Height of layer line `j` above the wall: first 0.0005, growth 1.3.
fn height(j: usize) -> f64 {
    0.0005 * (1.3f64.powi(j as i32) - 1.0) / 0.3
}

/// A mesh of columns of layers: cell `LAYERS * column + j`.
struct Columns {
    geom: FvGeometry,
    /// Per column: the normal of its wall face, into the fluid.
    up: Vec<Vec3>,
}

/// Columns on the wall polygons `walls`, given by lines; `lines[l][j]` is the point of line `l` at the height `j`.
fn columns(lines: &[Vec<Vec3>], walls: &[Vec<usize>]) -> Columns {
    let points: Vec<Vec3> = lines.concat();
    let id = |l: usize, j: usize| l * (LAYERS + 1) + j;
    let (mut cells, mut wall) = (Vec::new(), Vec::new());
    for ring in walls {
        for j in 0..LAYERS {
            let cap = |j: usize| ring.iter().map(|l| id(*l, j)).collect::<Vec<_>>();
            let mut faces = vec![cap(j), cap(j + 1)];
            for (a, l) in ring.iter().enumerate() {
                let m = ring[(a + 1) % ring.len()];
                faces.push(vec![id(*l, j), id(m, j), id(m, j + 1), id(*l, j + 1)]);
            }
            cells.push(faces);
        }
        wall.push(ring.iter().map(|l| id(*l, 0)).collect());
    }
    let patch = BoundarySpec {
        name: "wall".into(),
        kind: PatchKind::Wall,
        faces: wall,
    };
    let mesh = Mesh::from_cell_faces(points, &cells, &[patch]).unwrap();
    let geom = FvGeometry::new(Arc::new(mesh)).unwrap();
    let mut up = vec![[0.0; 3]; walls.len()];
    for f in geom.mesh.patch("wall").unwrap().faces() {
        up[geom.mesh.owner()[f] / LAYERS] = vec3::scale(geom.normal(f), -1.0);
    }
    Columns { geom, up }
}

/// Rules 2 and 4 of ADR 1919. No cell here is higher than rule 3 allows.
#[derive(Clone, Copy)]
struct Rule {
    degrees: f64,
    /// Smallest measure that is enough; 0 always leaves out.
    least: f64,
    /// Rule 4 as in amendment 2; without it all neighbours come back at once.
    in_order: bool,
}

/// A point of the fit: from the cell to it, its value, whether it is above or below the cell, and the turn of the wall to it.
struct Point {
    way: Vec3,
    value: f64,
    column: bool,
    turn: f64,
}

/// How well the points beside the cell fix a slope in every direction along the wall: the smaller eigenvalue.
fn measure(points: &[&Point], up: Vec3) -> f64 {
    let mut m = [[0.0f64; 3]; 3];
    for p in points.iter().filter(|p| !p.column) {
        let e = vec3::sub(p.way, vec3::scale(up, vec3::dot(p.way, up)));
        let size = vec3::dot(e, e);
        for (row, x) in m.iter_mut().zip(e) {
            for (at, y) in row.iter_mut().zip(e) {
                *at += x * y / size;
            }
        }
    }
    let trace = m[0][0] + m[1][1] + m[2][2];
    let minor = |i: usize, j: usize| m[i][i] * m[j][j] - m[i][j] * m[j][i];
    let minors = minor(0, 1) + minor(0, 2) + minor(1, 2);
    0.5 * (trace - (trace * trace - 4.0 * minors).max(0.0).sqrt())
}

/// The gradient of cell `c` for the values `of`, and the measure of the points that stay when all sharp ones are left out.
fn fit(mesh: &Columns, of: &dyn Fn(Vec3) -> f64, c: usize, rule: Rule) -> (Vec3, f64) {
    let g = &mesh.geom;
    let (own, nei, centres) = (g.mesh.owner(), g.mesh.neighbour(), g.mesh.cell_centres());
    let up = mesh.up[c / LAYERS];
    let points: Vec<Point> = g
        .mesh
        .cell_faces(c)
        .iter()
        .map(|&f| {
            let (at, column, turn) = if f < g.n_internal {
                let o = if own[f] == c { nei[f] } else { own[f] };
                let cos = vec3::dot(mesh.up[o / LAYERS], up).clamp(-1.0, 1.0);
                (centres[o], o / LAYERS == c / LAYERS, cos.acos().to_degrees())
            } else {
                let column = vec3::dot(g.normal(f), up).abs() > 0.9;
                (g.mesh.face_centres()[f], column, 0.0)
            };
            Point {
                way: vec3::sub(at, centres[c]),
                value: of(at) - of(centres[c]),
                column,
                turn,
            }
        })
        .collect();
    let (mut stay, mut out): (Vec<&Point>, Vec<&Point>) = points.iter().partition(|p| p.turn <= rule.degrees);
    let first = measure(&stay, up);
    out.sort_by(|a, b| a.turn.total_cmp(&b.turn));
    while !out.is_empty() && measure(&stay, up) < rule.least {
        let limit = if rule.in_order {
            out[0].turn + 1.0
        } else {
            f64::INFINITY
        };
        let back = out.partition_point(|p| p.turn <= limit);
        stay.extend(out.drain(..back));
    }
    let (mut m, mut b) = ([[0.0f64; 3]; 3], [0.0f64; 3]);
    for p in &stay {
        let w = 1.0 / vec3::dot(p.way, p.way);
        for ((row, rhs), x) in m.iter_mut().zip(&mut b).zip(p.way) {
            for (at, y) in row.iter_mut().zip(p.way) {
                *at += w * x * y;
            }
            *rhs += w * x * p.value;
        }
    }
    let inverse = [
        vec3::cross(m[1], m[2]),
        vec3::cross(m[2], m[0]),
        vec3::cross(m[0], m[1]),
    ];
    let det = vec3::dot(m[0], inverse[0]);
    let grad = inverse
        .iter()
        .zip(b)
        .fold([0.0; 3], |sum, (row, b)| vec3::add(sum, vec3::scale(*row, b / det)));
    (grad, first)
}

/// Heat through the wall face of `column` over `exact` per area, minus 1, with the gradient `grad` in its first cell.
fn off(mesh: &Columns, of: &dyn Fn(Vec3) -> f64, column: usize, grad: Vec3, exact: f64) -> f64 {
    let g = &mesh.geom;
    let mut faces = g.mesh.patch("wall").unwrap().faces();
    let f = faces.find(|f| g.mesh.owner()[*f] == LAYERS * column).unwrap();
    let (s, d) = (g.mesh.face_area_vectors()[f], g.delta[f]);
    let lap = vec3::dot(s, s) / vec3::dot(s, d);
    let step = of(g.mesh.face_centres()[f]) - of(g.mesh.cell_centres()[LAYERS * column]);
    let along = vec3::sub(s, vec3::scale(d, lap));
    -(lap * step + vec3::dot(along, grad)) / (vec3::norm(s) * exact) - 1.0
}

/// Lean of line `i` from the edge, as a share of that of the edge.
fn share(i: usize) -> f64 {
    [1.0, 2.0 / 3.0, 1.0 / 3.0].get(i).copied().unwrap_or(0.0)
}

/// Two walls with the fluid on 270 degrees and the edge along z, each cut into triangles: `a` the width of the first row, `b` the length
/// of a cell along the edge, `tip` where the tip of the triangle on the edge lies, over `b`. The column `8` has an edge of the
/// triangle on the edge of the walls and lies in the middle.
fn triangles(a: f64, b: f64, tip: f64) -> Columns {
    const ROWS: usize = 5;
    const ACROSS: usize = 2;
    let mut lines = Vec::new();
    let mut at = std::collections::BTreeMap::new();
    let mut walls = Vec::new();
    for way in [[1.0, 0.0], [0.0, -1.0]] {
        // into the fluid
        let normal = if way[0] == 1.0 { [0.0, 1.0] } else { [-1.0, 0.0] };
        let mut ids = vec![vec![0; ROWS + 1]; ACROSS + 1];
        for (i, k) in (0..=ACROSS).flat_map(|i| (0..=ROWS).map(move |k| (i, k))) {
            let key = if i == 0 {
                (0, 0, k)
            } else {
                (1 + (way[0] == 0.0) as usize, i, k)
            };
            ids[i][k] = *at.entry(key).or_insert_with(|| {
                let line = (0..=LAYERS).map(|j| {
                    let h = height(j);
                    let s = a * i as f64 - share(i) * h;
                    let z = b * (k as f64 + tip * i as f64);
                    [s * way[0] + h * normal[0], s * way[1] + h * normal[1], z]
                });
                lines.push(line.collect::<Vec<Vec3>>());
                lines.len() - 1
            });
        }
        for (i, k) in (0..ACROSS).flat_map(|i| (0..ROWS).map(move |k| (i, k))) {
            walls.push(vec![ids[i][k], ids[i][k + 1], ids[i + 1][k]]);
            walls.push(vec![ids[i][k + 1], ids[i + 1][k + 1], ids[i + 1][k]]);
        }
    }
    columns(&lines, &walls)
}

/// The column of [`triangles`] that is looked at: first row, third triangle on the edge.
const MIDDLE: usize = 4;
const MEASURES: [f64; 4] = [0.03, 0.06, 0.1, 0.3];

/// `b / a` of the triangle for which the two neighbours that stay have the measure `wanted`.
fn slim(wanted: f64, tip: f64) -> f64 {
    let of = |r: f64| {
        let (p, q) = ((1.0 + tip) * r, (tip - 2.0) * r);
        1.0 - ((1.0 + p * q) / ((1.0 + p * p) * (1.0 + q * q)).sqrt()).abs()
    };
    // from the slimmest triangle towards the first one with this measure
    let (mut slimmer, mut wider) = (100.0f64, 1.0f64);
    while of(wider) < wanted {
        wider *= 0.9;
        assert!(wider > 0.1, "no such triangle");
    }
    for _ in 0..200 {
        let middle = 0.5 * (slimmer + wider);
        if of(middle) < wanted {
            slimmer = middle;
        } else {
            wider = middle;
        }
    }
    wider
}

fn edge_field(x: Vec3) -> f64 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]).rem_euclid(std::f64::consts::TAU));
    r.powf(2.0 / 3.0) * (2.0 * t / 3.0).sin()
}

#[test]
fn t1_to_t3_triangles_at_an_edge() {
    let leave = Rule {
        degrees: 25.0,
        least: 0.0,
        in_order: true,
    };
    let keep = Rule {
        least: f64::INFINITY,
        ..leave
    };
    let mut within = [true; 4];
    for (n, wanted) in MEASURES.into_iter().enumerate() {
        for tip in [0.5, 1.0] {
            // the wall faces have the area of a square of 0.05
            let ratio = slim(wanted, tip);
            let a = 0.05 * (2.0 / ratio).sqrt();
            let b = ratio * a;
            let mesh = triangles(a, b, tip);
            let g = &mesh.geom;
            let mut faces = g.mesh.patch("wall").unwrap().faces();
            let f = faces.find(|f| g.mesh.owner()[*f] == LAYERS * MIDDLE).unwrap();
            let exact = 2.0 / 3.0 * g.mesh.face_centres()[f][0].powf(-1.0 / 3.0);
            let even = |x: Vec3| edge_field(x) + 0.02 * x[2];
            let bent = |x: Vec3| edge_field(x) + 0.01 / b * (x[2] * x[2] - x[1] * x[1]);
            let fields: [(&str, &dyn Fn(Vec3) -> f64); 2] = [("T1", &even), ("T3", &bent)];
            for (row, of) in fields {
                let (grad, built) = fit(&mesh, of, LAYERS * MIDDLE, leave);
                let (today, _) = fit(&mesh, of, LAYERS * MIDDLE, keep);
                let [without, with] = [grad, today].map(|x| off(&mesh, of, MIDDLE, x, exact));
                println!(
                    "{row} measure {built:.4}, tip {tip}, b/a {ratio:.2}: left out {:+.2} %, kept {:+.2} %",
                    100.0 * without,
                    100.0 * with
                );
                assert!((built / wanted - 1.0).abs() < 0.05, "{row}: {built} is not {wanted}");
                within[n] &= row == "T3" || without.abs() <= 0.02;
            }
        }
    }
    let good = within.iter().rev().take_while(|x| **x).count();
    match good {
        0 => println!("T2: not even at 0.3"),
        _ => println!("T2: rule 4 takes {}", MEASURES[MEASURES.len() - good]),
    }
}

/// Three of the 24 sides of a shaft along y, and the plane y = 0 around it. Column 3 is that of the middle side in the corner.
fn shaft() -> Columns {
    const CELLS: usize = 3;
    let half = std::f64::consts::PI / 24.0;
    let radius = 0.025 / half.tan();
    let (mut lines, mut walls) = (Vec::new(), Vec::new());
    // lines on the shaft first, from the corner up, then those on the plane
    let across = 2 * CELLS + 1;
    for k in 0..4 {
        let angle = (2.0 * k as f64 - 3.0) * half;
        for l in 0..across {
            let i = if l <= CELLS { l } else { l - CELLS };
            let line = (0..=LAYERS).map(|j| {
                let (s, h) = (0.05 * i as f64 + share(i) * height(j), height(j));
                let (x, y) = if l <= CELLS { (h, s) } else { (s, h) };
                let r = (radius + x) / half.cos();
                [r * angle.cos(), y, r * angle.sin()]
            });
            lines.push(line.collect::<Vec<Vec3>>());
        }
    }
    for on_shaft in [true, false] {
        for (k, i) in (0..3).flat_map(|k| (0..CELLS).map(move |i| (k, i))) {
            let of = |k: usize, i: usize| k * across + if on_shaft || i == 0 { i } else { CELLS + i };
            walls.push(vec![of(k, i), of(k, i + 1), of(k + 1, i + 1), of(k + 1, i)]);
        }
    }
    columns(&lines, &walls)
}

#[test]
fn t4_t5_shaft_on_a_plane() {
    let mesh = shaft();
    let half = std::f64::consts::PI / 24.0;
    let radius = 0.025 / half.tan();
    // height over the plane times distance from the side of the shaft
    let of = |x: Vec3| {
        let side = (x[2].atan2(x[0]) / (2.0 * half)).round() * 2.0 * half;
        x[1] * (x[0] * side.cos() + x[2] * side.sin() - radius)
    };
    let rule = |degrees: f64, in_order: bool| Rule {
        degrees,
        least: 0.1,
        in_order,
    };
    let cell = LAYERS * 3;
    let heat = |name: &str, rule: Rule| {
        let (grad, left) = fit(&mesh, &of, cell, rule);
        let off = off(&mesh, &of, 3, grad, 0.025);
        println!(
            "T4 {name}: {:+.2} %, measure without the sharp ones {left:.3}",
            100.0 * off
        );
        off
    };
    let all = Rule {
        least: f64::INFINITY,
        ..rule(25.0, true)
    };
    heat("all neighbours", all);
    let at_25 = heat("25 degrees", rule(25.0, true));
    heat("10 degrees, all back at once", rule(10.0, false));
    let at_10 = heat("10 degrees, back in order", rule(10.0, true));
    assert!((at_10 - at_25).abs() <= 1e-12, "T5: {at_10} {at_25}");
}
