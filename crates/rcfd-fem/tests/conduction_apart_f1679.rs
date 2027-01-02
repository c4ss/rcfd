//! F-1679 (ADR 1763): a heat contact whose surfaces lie apart. Two slabs in closed form with a gap (A), the tolerance on both
//! sides of the gap (B), what is said of a gap like a wedge (C) and of several faults at once (D), surfaces of different size
//! (F), and points beyond a slanted and a curved edge (J). Every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::conduction::{Boundary, Conduction, Conductivity, HeatContact, Place};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;

const SIDE: f64 = 0.04;
const THICK: f64 = 0.05;
const K: [f64; 2] = [15.0, 45.0];
const ENDS: [f64; 2] = [600.0, 300.0];
const JOINT: f64 = 1e-3;
/// Cells along the slabs, and across the first and the second.
const N: [usize; 3] = [3, 4, 3];

/// Two slabs along x, the second `gap(y)` behind the first and `reach` times as wide in y; the ends stay flat.
fn slabs(gap: impl Fn(f64) -> f64, reach: f64) -> SolidMesh {
    slabs_of(N[1], gap, reach)
}

/// The same with `n` cells across the first slab.
fn slabs_of(n: usize, gap: impl Fn(f64) -> f64, reach: f64) -> SolidMesh {
    let slab = |wide: f64, n: usize| hex_box([0.0; 3], [THICK, SIDE * wide, SIDE], [N[0], n, n]).unwrap();
    let second = slab(reach, N[2]);
    let open = |p: &Vec3| [THICK + p[0] + gap(p[1]) * (1.0 - p[0] / THICK), p[1], p[2]];
    let moved = second.with_nodes(second.nodes().iter().map(open).collect()).unwrap();
    assemble_parts(&[("a", &slab(1.0, n)), ("b", &moved)]).unwrap()
}

fn joined() -> Conduction {
    let constant = |set: &str, k| (set.to_string(), Conductivity::constant(k).unwrap());
    Conduction {
        conductivity: vec![constant("a.all", K[0]), constant("b.all", K[1])],
        boundaries: vec![
            ("a.xmin".into(), Boundary::Temperature(ENDS[0])),
            ("b.xmax".into(), Boundary::Temperature(ENDS[1])),
        ],
        contacts: vec![HeatContact {
            first: "a.xmax".into(),
            second: "b.xmin".into(),
            resistance: JOINT,
        }],
    }
}

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

/// The heat and the temperatures of both walls of the joint against three resistances in a row; the second slab is thinner by
/// `gap`, as its far end stays where it is.
fn in_a_row(name: &str, mesh: &SolidMesh, gap: f64, tolerance: f64) {
    let r = joined().solve_within(mesh, &[Some(tolerance)]).unwrap();
    let second = (THICK - gap) / K[1];
    // the gap is not a body: it has the resistance of the contact and no other
    let q = (ENDS[0] - ENDS[1]) / (THICK / K[0] + JOINT + second);
    let heat = q * SIDE * SIDE;
    at_most(&format!("{name} heat"), (r.contact_heat[0] - heat).abs() / heat, 1e-9);
    let walls = [("a.xmax", ENDS[0] - q * THICK / K[0]), ("b.xmin", ENDS[1] + q * second)];
    for (set, want) in walls {
        let off = |n: &usize| (r.temperature[*n] - want).abs() / want;
        let nodes = mesh.surface_set_nodes(set).unwrap();
        at_most(
            &format!("{name} {set}"),
            nodes.iter().map(off).fold(0.0, f64::max),
            1e-9,
        );
    }
}

#[test]
fn a_b_a_gap_within_the_tolerance() {
    let gap = 2e-3;
    // as many cells on both sides: else the points of the joint load the second one a little unevenly, and the row of three
    // resistances is not exact
    let mesh = slabs_of(N[2], |_| gap, 1.0);
    in_a_row("A", &mesh, gap, 1.5 * gap);
    in_a_row("B just above", &mesh, gap, gap * (1.0 + 1e-6));
    let below = joined().solve_within(&mesh, &[Some(gap * (1.0 - 1e-6))]);
    assert!(below.is_err(), "B just below is taken");
    // the default is 0.05 of the mean face size of the second surface, and the same number does the same
    let near = slabs(|_| 1e-5, 1.0);
    let size = 0.05 * SIDE / N[2] as f64;
    let [own, given] = [None, Some(size)].map(|t| joined().solve_within(&near, &[t]).unwrap());
    assert_eq!(own.temperature, given.temperature, "the same tolerance written out");
    let old = joined().solve(&near).unwrap();
    assert_eq!(own.temperature, old.temperature, "without a tolerance");
}

#[test]
fn c_what_is_said_of_a_wedge() {
    let tilt = 0.05;
    let mesh = slabs(|y| tilt * y, 1.0);
    let faults = joined().faults(&mesh, &[]);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert_eq!(faults[0].at, Place::Contact(0));
    let said = faults[0].error.to_string();
    println!("C {said}");
    let after = |words: &str| -> f64 {
        let rest = said
            .split(words)
            .nth(1)
            .unwrap_or_else(|| panic!("no '{words}' in {said}"));
        rest.split([' ', ',', ']']).next().unwrap().parse().unwrap()
    };
    // the points of the faces: three in each direction of each of the cells of the first slab
    let own = |t: f64| (0..N[1]).map(move |j| SIDE / N[1] as f64 * (j as f64 + t));
    let out = 0.5 * 0.6f64.sqrt();
    let y: Vec<f64> = own(0.5 - out).chain(own(0.5)).chain(own(0.5 + out)).collect();
    // the distance to a plane through the edge with this slope
    let away = |y: f64| tilt * y / (1.0 + tilt * tilt).sqrt();
    let worst = y.iter().copied().map(away).fold(0.0, f64::max);
    at_most(
        "C worst distance",
        (after(" m from it, at ") - worst).abs() / worst,
        1e-9,
    );
    let size = SIDE / N[2] as f64 * (1.0f64 + tilt * tilt).powf(0.25);
    at_most(
        "C tolerance",
        (after("is farther than ") - 0.05 * size).abs() / size,
        1e-9,
    );
    let far = y.iter().filter(|y| away(**y) > 0.05 * size).count() * y.len();
    let all = y.len() * y.len();
    assert!(far > 0 && far < all, "{far} of {all}");
    for words in [
        format!("{far} of the {all} points of surface 'a.xmax'"),
        "0.05 of the mean face size of 'b.xmin'".into(),
        "the key `tolerance` gives another".into(),
    ] {
        assert!(said.contains(&words), "no '{words}' in {said}");
    }
    let given = joined().faults(&mesh, &[Some(1e-6)]).remove(0).error.to_string();
    assert!(
        given.contains("1e-6 m") && given.contains("That is the key `tolerance`"),
        "{given}"
    );
}

#[test]
fn d_every_fault_at_once() {
    let mesh = slabs(|_| 2e-3, 1.0);
    let mut heat = joined();
    heat.contacts.push(HeatContact {
        first: "a.xmin".into(),
        ..heat.contacts[0].clone()
    });
    heat.boundaries.push(("a.xmin".into(), Boundary::Temperature(500.0)));
    heat.conductivity.truncate(1);
    let faults = heat.faults(&mesh, &[]);
    let at: Vec<Place> = faults.iter().map(|f| f.at).collect();
    println!("D {faults:?}");
    assert_eq!(
        at,
        [Place::Whole, Place::Contact(0), Place::Contact(1), Place::Boundary(2)]
    );
    let first = heat.solve(&mesh).err().map(|e| e.to_string());
    assert_eq!(first, Some(faults[0].error.to_string()), "the solve says the first");
}

#[test]
fn f_surfaces_of_different_size() {
    // the wide second slab has one temperature at the joint and behind it, so that the heat of the first stays in a row
    let mesh = slabs(|_| 1e-5, 2.0);
    let mut wide = joined();
    wide.boundaries.push(("b.xmin".into(), Boundary::Temperature(ENDS[1])));
    let r = wide.solve(&mesh).unwrap();
    let heat = (ENDS[0] - ENDS[1]) / (THICK / K[0] + JOINT) * SIDE * SIDE;
    at_most("F heat", (r.contact_heat[0] - heat).abs() / heat, 1e-9);
    let mut turned = joined();
    let c = &mut turned.contacts[0];
    std::mem::swap(&mut c.first, &mut c.second);
    let said = turned.solve(&mesh).unwrap_err().to_string();
    println!("F {said}");
    assert!(said.contains("give the smaller surface first"), "{said}");
}

#[test]
fn j_points_beyond_a_slanted_edge() {
    let gap = 1e-3;
    // the upper edge of the second surface is y = SIDE + slant z + bend z^2
    for (name, slant, bend) in [("straight", 0.5, 0.0), ("curved", 0.3, 12.0)] {
        let edge = |z: f64| SIDE + slant * z + bend * z * z;
        let mut second = hex_box([THICK + gap, 0.0, 0.0], [THICK, SIDE, SIDE], [2, 2, 2]).unwrap();
        if bend != 0.0 {
            second = upgrade_to_hex20(&second).unwrap().0;
        }
        let moved = second.nodes().iter().map(|p| [p[0], p[1] + edge(p[2]) - SIDE, p[2]]);
        let second = second.with_nodes(moved.collect()).unwrap();
        let (low, wide) = ([edge(0.5 * SIDE) + 0.05 * SIDE, 0.4 * SIDE], 0.1 * SIDE);
        let first = hex_box([0.0, low[0], low[1]], [THICK, wide, wide], [1, 1, 1]).unwrap();
        let mesh = assemble_parts(&[("a", &first), ("b", &second)]).unwrap();
        let said = joined().faults(&mesh, &[Some(1e-6)]).remove(0).error.to_string();
        println!("J {name} {said}");
        let told: f64 = {
            let rest = said.split(" m from it, at ").nth(1).unwrap();
            rest.split(' ').next().unwrap().parse().unwrap()
        };
        let out = 0.5 * 0.6f64.sqrt();
        let mut worst = 0.0f64;
        for y in [-out, 0.0, out].map(|t| low[0] + wide * (0.5 + t)) {
            for z in [-out, 0.0, out].map(|t| low[1] + wide * (0.5 + t)) {
                assert!(y > edge(z), "the point is not beyond the edge");
                // finer and finer steps along the edge
                let far = |t: f64| (gap * gap + (y - edge(t)).powi(2) + (z - t).powi(2)).sqrt();
                let (mut at, mut step) = (0.5 * SIDE, SIDE / 100.0);
                while step > 1e-13 {
                    let near = (-60..=60).map(|k| (at + step * f64::from(k)).clamp(0.0, SIDE));
                    at = near.min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
                    step *= 0.1;
                }
                worst = worst.max(far(at));
            }
        }
        at_most(&format!("J {name}"), (told - worst).abs() / worst, 1e-9);
    }
}
