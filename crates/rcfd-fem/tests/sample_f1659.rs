//! F-1659 (ADR 1741), E1, E2, E3 and N1: fields of a mesh at the nodes of another, for each pair of the four kinds of cells.
//! What the cells hold exactly is passed on exactly, also to nodes outside the mesh; the planted fault MU1 takes the nearest
//! node.

use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::sample::Sampler;
use rcfd_fem::SolidMesh;

type Point = [f64; 3];

const KINDS: [&str; 4] = ["Tet4", "Hex8", "Tet10", "Hex20"];

/// The box `[0, 2] x [0, 1] x [0, 1]` with `n` cells to the unit, its inner nodes moved by `uneven` of a cell, then sheared.
fn mesh(kind: &str, n: usize, uneven: f64) -> SolidMesh {
    let (size, cells) = ([2.0, 1.0, 1.0], [2 * n, n, n]);
    let tets = kind.starts_with("Tet");
    let flat = if tets { tet_box } else { hex_box }([0.0; 3], size, cells).unwrap();
    let place = |(i, p): (usize, &Point)| {
        let inner = (0..3).all(|k| p[k] > 1e-9 && p[k] < size[k] - 1e-9);
        let by = |k: usize| {
            if inner {
                uneven / n as f64 * ((3 * i + k) as f64).sin()
            } else {
                0.0
            }
        };
        let q = [p[0] + by(0), p[1] + by(1), p[2] + by(2)];
        [q[0] + 0.2 * q[1], q[1] + 0.1 * q[2], q[2]]
    };
    let mut out = SolidMesh::new(flat.nodes().iter().enumerate().map(place).collect()).unwrap();
    for b in flat.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    match kind {
        "Tet10" => upgrade_to_tet10(&out).unwrap().0,
        "Hex20" => upgrade_to_hex20(&out).unwrap().0,
        _ => out,
    }
}

fn linear(x: Point) -> [f64; 4] {
    let f = |a: f64, b: f64, c: f64, d: f64| a + b * x[0] + c * x[1] + d * x[2];
    [
        f(1e-3, 2e-3, -1e-3, 5e-4),
        f(0.0, 3e-4, 1e-3, -2e-3),
        f(-2e-3, 0.0, 1e-3, 1e-3),
        f(3e-3, 1e-3, 1e-3, -1e-3),
    ]
}

fn quadratic(x: Point) -> [f64; 4] {
    let [a, b, c] = x;
    [
        a * a - b * c,
        a * b + 0.5 * c * c,
        1.0 + b * b - a * c,
        a * a + b * b + c * c,
    ]
}

/// The largest error of the field `f` of `from` at `targets`, over its largest value there, and the largest distance.
fn passed_on(from: &SolidMesh, targets: &[Point], f: fn(Point) -> [f64; 4]) -> (f64, f64) {
    let field: Vec<[f64; 4]> = from.nodes().iter().map(|&x| f(x)).collect();
    let sampler = Sampler::new(from).unwrap();
    let (mut off, mut largest, mut away) = (0.0f64, 0.0f64, 0.0f64);
    for &x in targets {
        let p = sampler.find(x, None, f64::INFINITY).expect("a place");
        away = away.max(p.distance);
        for (k, want) in f(x).into_iter().enumerate() {
            let nodes = from.element_nodes(p.element);
            let got: f64 = nodes.iter().zip(&p.weights).map(|(&n, w)| w * field[n][k]).sum();
            off = off.max((got - want).abs());
            largest = largest.max(want.abs());
        }
    }
    (off / largest, away)
}

fn finish(missed: Vec<String>) {
    assert!(missed.is_empty(), "missed: {missed:?}");
}

#[test]
fn e1_e3_a_linear_field_between_all_kinds() {
    let mut missed = Vec::new();
    let mut check = |name: String, value: f64, limit: f64| {
        let ok = value <= limit;
        println!(
            "{name}: {value:.3e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            missed.push(name);
        }
    };
    for a in KINDS {
        let from = mesh(a, 3, 0.15);
        for b in KINDS {
            let to = mesh(b, 4, 0.15);
            let (off, away) = passed_on(&from, to.nodes(), linear);
            check(format!("E1 {a} to {b}"), off, 1e-10);
            check(format!("E1 {a} to {b}, distance"), away, 1e-9);
            // every node of the face x = 2 is moved out by 1e-3 of a cell
            let out = 1e-3 / 3.0;
            let moved: Vec<Point> = to
                .nodes()
                .iter()
                .map(|x| {
                    [
                        x[0] + if x[0] - 0.2 * x[1] + 0.02 * x[2] > 2.0 - 1e-9 {
                            out
                        } else {
                            0.0
                        },
                        x[1],
                        x[2],
                    ]
                })
                .collect();
            let (off, away) = passed_on(&from, &moved, linear);
            check(format!("E3 {a} to {b}"), off, 1e-10);
            check(
                format!("E3 {a} to {b}, distance over the way out"),
                away / out,
                1.0 + 1e-6,
            );
            check(format!("E3 {a} to {b}, distance is seen"), 0.5 * out / away, 1.0);
        }
    }
    finish(missed);
}

#[test]
fn e2_n1_a_quadratic_field() {
    let mut missed = Vec::new();
    let to = mesh("Tet10", 4, 0.15);
    for a in KINDS {
        // the map of a cell with straight parallel edges is linear, so both quadratic kinds hold the field
        let uneven = if a == "Tet10" { 0.15 } else { 0.0 };
        let (off, _) = passed_on(&mesh(a, 3, uneven), to.nodes(), quadratic);
        let (name, ok, limit) = match a {
            "Tet10" | "Hex20" => ("E2", off <= 1e-10, "<= 1e-10"),
            "Tet4" => ("N1", off > 1e-3, "> 1e-3"),
            _ => ("printed only", true, "none"),
        };
        println!(
            "{name} from {a}: {off:.3e} (limit {limit}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            missed.push(format!("{name} {a}"));
        }
    }
    finish(missed);
}

#[test]
fn a_place_far_away_and_bodies_side_by_side() {
    let one = mesh("Hex8", 2, 0.0);
    let two = rcfd_fem::tie::assemble_parts(&[("a", &one), ("b", &one)]).unwrap();
    let sampler = Sampler::new(&two).unwrap();
    let half = two.n_elements() / 2;
    let x = [1.0, 0.4, 0.3];
    let [a, b] = [0, half].map(|e| sampler.part_of(e));
    assert_ne!(a, b);
    for (part, range) in [(a, 0..half), (b, half..2 * half)] {
        let p = sampler.find(x, Some(part), f64::INFINITY).unwrap();
        assert!(range.contains(&p.element) && p.distance == 0.0);
    }
    // the corner (2, 0, 0) is the closest point to a place straight out of it
    let far = sampler.find([12.0, 0.0, 0.0], None, f64::INFINITY).unwrap();
    println!("far away: {:?}", far.distance);
    assert!((9.5..=10.0).contains(&far.distance));
    assert!((far.closest.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(sampler.find([12.0, 0.0, 0.0], None, 5.0).is_none());
}
