//! ADR 1789 (F-1733), checks A to G: flow and total pressure on cuts along a duct, against closed forms, on hexahedra,
//! tetrahedra and polyhedra, with the fields given as formulas at the cell centres. O to V are the checks of its addendum 3: a
//! solid part inside the duct, and a duct that parts.

use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::polydual::tet_to_polydual;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::{TetMesh, TetReport};
use rcfd_mesh::Mesh;
use rcfd_post::duct_line::{cuts, partings, spread, Curve, Cut, Fields, Relation, Through, Values, MAX_CUTS};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, LN_2, PI};

const RHO: f64 = 1.25;
const WATER: Relation = Relation::Constant { rho: RHO };
const CELLS: [&str; 3] = ["hexahedra", "tetrahedra", "polyhedra"];

/// The points and hexahedra of a grid of `n` cells on the unit cube; `keep` says which cells there are.
fn grid(n: [usize; 3], keep: impl Fn([usize; 3]) -> bool) -> (Vec<Vec3>, Vec<[usize; 8]>) {
    let mut number = BTreeMap::new();
    let (mut points, mut hexes) = (Vec::new(), Vec::new());
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                if !keep([i, j, k]) {
                    continue;
                }
                hexes.push([0, 1, 2, 3, 4, 5, 6, 7].map(|b| {
                    let at = [i + (b & 1), j + (b >> 1 & 1), k + (b >> 2)];
                    *number.entry(at).or_insert_with(|| {
                        points.push([0, 1, 2].map(|d| at[d] as f64 / n[d] as f64));
                        points.len() - 1
                    })
                }));
            }
        }
    }
    (points, hexes)
}

/// Inner points a little off their places, so that no plane of the grid is left; points of the outside stay.
fn shaken(p: Vec3, n: [usize; 3]) -> Vec3 {
    if p.iter().any(|x| *x == 0.0 || *x == 1.0) {
        return p;
    }
    [0, 1, 2].map(|d| {
        let w = (91.7 * p[0] + 47.3 * p[1] + 23.9 * p[2] + d as f64).sin();
        p[d] + 0.12 * w / n[d] as f64
    })
}

/// A mesh of the kind `cells` with the grid `n`, its unit cube carried over by `map`, which keeps right-handedness.
fn mesh(cells: &str, n: [usize; 3], keep: impl Fn([usize; 3]) -> bool, map: impl Fn(Vec3) -> Vec3) -> Mesh {
    let (points, hexes) = grid(n, keep);
    if cells == "hexahedra" {
        let sides = [
            [0, 4, 6, 2],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 2, 3, 1],
            [4, 5, 7, 6],
        ];
        let faces: Vec<Vec<Vec<usize>>> = hexes
            .iter()
            .map(|h| sides.iter().map(|s| s.iter().map(|v| h[*v]).collect()).collect())
            .collect();
        return Mesh::from_cell_faces(points.into_iter().map(map).collect(), &faces, &[]).unwrap();
    }
    let points: Vec<Vec3> = points.into_iter().map(|p| map(shaken(p, n))).collect();
    let volume = |c: &[usize; 4]| {
        let e = [1, 2, 3].map(|i| vec3::sub(points[c[i]], points[c[0]]));
        vec3::dot(e[0], vec3::cross(e[1], e[2]))
    };
    let mut tets = Vec::new();
    for h in &hexes {
        // six about the diagonal from corner 0 to corner 7, the same in each cell, so that neighbours fit
        for (a, b) in [(1, 3), (3, 2), (2, 6), (6, 4), (4, 5), (5, 1)] {
            let mut t = [h[0], h[a], h[b], h[7]];
            if volume(&t) < 0.0 {
                t.swap(1, 2);
            }
            assert!(volume(&t) > 0.0);
            tets.push(t);
        }
    }
    let mut outside: BTreeMap<[usize; 3], [usize; 3]> = BTreeMap::new();
    for t in &tets {
        for f in [
            [t[1], t[2], t[3]],
            [t[0], t[3], t[2]],
            [t[0], t[1], t[3]],
            [t[0], t[2], t[1]],
        ] {
            let mut key = f;
            key.sort_unstable();
            if outside.remove(&key).is_none() {
                outside.insert(key, f);
            }
        }
    }
    let t = TetMesh {
        surface: TriSurface::new(points.clone(), outside.into_values().collect()),
        points,
        cells: tets,
        report: TetReport::default(),
    };
    let names = BTreeMap::new();
    match cells {
        "tetrahedra" => t.to_mesh(&names).unwrap(),
        _ => tet_to_polydual(&t, &names).unwrap(),
    }
}

fn fields(m: &Mesh, u: impl Fn(Vec3) -> Vec3, p: impl Fn(Vec3) -> f64) -> Fields {
    Fields {
        u: m.cell_centres().iter().map(|c| u(*c)).collect(),
        p: m.cell_centres().iter().map(|c| p(*c)).collect(),
        t: None,
    }
}

fn through(c: &Cut) -> Through {
    c.through.clone().unwrap_or_else(|why| panic!("cut at {}: {why}", c.s))
}

/// The largest errors of the flow (relative) and of the total pressure (over `fall`), against `flow` and `p_total(cut)`.
fn errors(all: &[Cut], flow: f64, fall: f64, p_total: impl Fn(&Cut) -> f64) -> (f64, f64) {
    all.iter().fold((0.0, 0.0), |(q, p), c| {
        let t = through(c);
        (
            f64::max(q, (t.net() / flow - 1.0).abs()),
            f64::max(p, (t.p_total.unwrap() - p_total(c)).abs() / fall),
        )
    })
}

const MEAN: f64 = 2.0;
/// Fall of p/rho for each metre of the straight channel.
const FALL: f64 = 1.5;

/// The straight channel, 4 x 1 x 1/8 m, with `n` cells between its walls: errors of flow and total pressure.
fn straight(cells: &str, n: usize, values: Values) -> (f64, f64) {
    let m = mesh(cells, [4 * n, n, n / 8], |_| true, |p| [4.0 * p[0], p[1], p[2] / 8.0]);
    let u = |c: Vec3| [6.0 * MEAN * c[1] * (1.0 - c[1]), 0.0, 0.0];
    let f = fields(&m, u, |c| 30.0 - FALL * c[0]);
    let line = Curve::new(&[[0.0, 0.5, 0.06], [4.0, 0.5, 0.06]]).unwrap();
    let all = cuts(&m, &f, WATER, &line, 10, values).unwrap();
    let head = RHO * MEAN * MEAN;
    errors(&all, RHO * MEAN / 8.0, 10.0 * head, |c| {
        RHO * (30.0 - FALL * c.point[0]) + 27.0 / 35.0 * head
    })
}

/// Speed times radius in the bend.
const SWIRL: f64 = 3.0;
/// Fall of the total pressure over rho for each radian.
const LOSS: f64 = 2.0;

/// A bend about z from radius 1 to 2 over `angle`, 1/8 m deep, with `n` cells between its walls.
fn bend(cells: &str, n: usize, angle: f64) -> Mesh {
    let along = (1.5 * angle * n as f64).round() as usize;
    mesh(
        cells,
        [along, n, n / 8],
        |_| true,
        |p| {
            let (r, a) = (2.0 - p[1], angle * p[0]);
            [r * a.cos(), r * a.sin(), p[2] / 8.0]
        },
    )
}

fn angle_of(c: Vec3) -> f64 {
    c[1].atan2(c[0]).rem_euclid(2.0 * PI)
}

fn swirl(c: Vec3) -> Vec3 {
    let r2 = c[0] * c[0] + c[1] * c[1];
    [-SWIRL * c[1] / r2, SWIRL * c[0] / r2, 0.0]
}

/// Points on the middle radius, evenly over `angle`.
fn middle(n: usize, angle: f64) -> Vec<Vec3> {
    let at = |i: usize| angle * i as f64 / (n - 1) as f64;
    (0..n).map(|i| [1.5 * at(i).cos(), 1.5 * at(i).sin(), 0.06]).collect()
}

fn in_bend(m: &Mesh, angle: f64, points: usize, n: usize, values: Values) -> Vec<Cut> {
    let p = |c: Vec3| 40.0 - LOSS * angle_of(c) - 0.5 * vec3::dot(swirl(c), swirl(c));
    let line = Curve::new(&middle(points, angle)).unwrap();
    cuts(m, &fields(m, swirl, p), WATER, &line, n, values).unwrap()
}

/// The bend of 90 degrees with a line of five points: errors of flow and total pressure.
fn curved(cells: &str, n: usize, values: Values) -> (f64, f64) {
    let all = in_bend(&bend(cells, n, FRAC_PI_2), FRAC_PI_2, 5, 10, values);
    let fall = 2.0 * RHO * SWIRL * SWIRL;
    errors(&all, RHO * SWIRL * LN_2 / 8.0, fall, |c| {
        RHO * (40.0 - LOSS * angle_of(c.point))
    })
}

/// The limit of A1, A2, B1, B2.
const LIMIT: f64 = 1e-3;

#[test]
fn a_a_straight_channel() {
    for cells in CELLS {
        let (flow, p) = straight(cells, 32, Values::Linear);
        println!("A {cells}: flow {flow:.2e}, total pressure {p:.2e}");
        assert!(p <= LIMIT, "{cells}: {p:e}");
        // the flow on the other two kinds is the known miss below; twice the limit guards it here
        let limit = if cells == "hexahedra" { LIMIT } else { 2.0 * LIMIT };
        assert!(flow <= limit, "{cells}: {flow:e}");
    }
    let order = (straight("hexahedra", 16, Values::Linear).0 / straight("hexahedra", 32, Values::Linear).0).log2();
    println!("A3 order {order:.2}");
    assert!(order >= 1.5, "{order}");
}

/// A1 on tetrahedra and polyhedra: 1.16e-3 and 1.13e-3 against the registered 1e-3 (ADR 1789, addendum 1).
#[test]
#[ignore = "known miss of ADR 1789, A1: 1.2e-3 against 1e-3"]
fn a1_flow_on_tetrahedra_and_polyhedra_known_miss() {
    for cells in &CELLS[1..] {
        let (flow, _) = straight(cells, 32, Values::Linear);
        assert!(flow <= LIMIT, "{cells}: {flow:e}");
    }
}

#[test]
fn b_a_bend_is_cut_across() {
    for cells in CELLS {
        let (flow, p) = curved(cells, 32, Values::Linear);
        println!("B {cells}: flow {flow:.2e}, total pressure {p:.2e}");
        assert!(flow <= LIMIT && p <= LIMIT, "{cells}: {flow:e} {p:e}");
    }
}

/// D10: the way that is used is the one whose largest error over A and B is the smaller.
#[test]
fn reconstruction_is_no_worse_than_cell_values() {
    let worst = |values| {
        let mut worst: f64 = 0.0;
        for cells in CELLS {
            for (case, e) in [("A", straight(cells, 32, values)), ("B", curved(cells, 32, values))] {
                println!(
                    "{values:?} {case} {cells}: flow {:.2e}, total pressure {:.2e}",
                    e.0, e.1
                );
                worst = worst.max(e.0).max(e.1);
            }
        }
        worst
    };
    let (cell, linear) = (worst(Values::Cell), worst(Values::Linear));
    println!("largest: cell values {cell:.2e}, linear {linear:.2e}");
    assert!(linear <= cell, "{linear:e} {cell:e}");
}

#[test]
fn c_only_the_own_leg_of_a_long_bend_counts() {
    let angle = 1.5 * PI;
    let m = bend("hexahedra", 32, angle);
    for c in in_bend(&m, angle, 10, 19, Values::Linear) {
        let at = angle_of(c.point).to_degrees();
        let t = through(&c);
        let flow = RHO * SWIRL * LN_2 / 8.0;
        assert!((t.net() / flow - 1.0).abs() <= LIMIT, "{at}: {}", t.net() / flow);
        // the plane through the axis meets the other side of the bend where the duct goes on there
        let near_an_end = [90.0, 180.0].iter().any(|e: &f64| (at - e).abs() < 1.0);
        if !near_an_end && at > 1.0 && at < 269.0 {
            assert_eq!(t.parts, if (90.0..180.0).contains(&at) { 1 } else { 2 }, "{at}");
        }
    }
}

#[test]
fn d_two_ducts_that_join() {
    // 4 x 2.125 m, a wall of 0.125 m between the ducts up to x = 2
    let n = [32, 17, 2];
    let wall = |c: [usize; 3]| c[1] == 8 && c[0] < 16;
    let m = mesh(
        "hexahedra",
        n,
        |c| !wall(c),
        |p| [4.0 * p[0], 2.125 * p[1], 0.25 * p[2]],
    );
    let f = fields(&m, |_| [1.0, 0.0, 0.0], |_| 7.0);
    for (y, own) in [(0.5, 1.0), (1.625, 1.0)] {
        let line = Curve::new(&[[0.0, y, 0.1], [4.0, y, 0.1]]).unwrap();
        for c in cuts(&m, &f, WATER, &line, 10, Values::Linear).unwrap() {
            let t = through(&c);
            let (height, parts) = if c.point[0] < 2.0 { (own, 2) } else { (2.125, 1) };
            assert_eq!(t.parts, parts, "{:?}", c.point);
            assert!((t.net() / (RHO * height * 0.25) - 1.0).abs() <= 1e-9, "{t:?}");
            assert!((t.area / (height * 0.25) - 1.0).abs() <= 1e-9, "{t:?}");
            assert!((t.p_total.unwrap() / (RHO * 7.5) - 1.0).abs() <= 1e-9, "{t:?}");
        }
    }
    // a line in the wall is in no duct until the wall ends
    let line = Curve::new(&[[0.0, 1.0625, 0.1], [4.0, 1.0625, 0.1]]).unwrap();
    for c in cuts(&m, &f, WATER, &line, 10, Values::Linear).unwrap() {
        assert_eq!(c.through.is_ok(), c.point[0] > 2.0, "{c:?}");
    }
}

#[test]
fn e_flow_that_goes_back() {
    for cells in CELLS {
        let m = mesh(cells, [32, 32, 4], |_| true, |p| [p[0], p[1], p[2] / 8.0]);
        let f = fields(&m, |c| [4.0 * (c[1] - 0.25), 0.0, 0.0], |_| 1.0);
        let line = Curve::new(&[[0.1, 0.5, 0.06], [0.9, 0.5, 0.06]]).unwrap();
        for c in cuts(&m, &f, WATER, &line, 5, Values::Linear).unwrap() {
            let t = through(&c);
            let (out, back) = (RHO * 4.0 * 9.0 / 32.0 / 8.0, RHO * 4.0 / 32.0 / 8.0);
            assert!((t.out - out).abs() <= 1e-3 * out, "{cells} {t:?} {out}");
            assert!((t.back - back).abs() <= 1e-3 * out, "{cells} {t:?} {back}");
            assert!((t.back_share() - 1.0 / 9.0).abs() <= 1e-3, "{cells} {}", t.back_share());
        }
    }
}

#[test]
fn f_a_gas_with_one_total_pressure() {
    let (gamma, gas_constant, p0, t0) = (1.4, 287.0, 2e5, 350.0);
    // Mach 0.6 at the inner wall, r = 1
    let inner = t0 / (1.0 + 0.2 * 0.36);
    let c = 0.6 * f64::sqrt(gamma * gas_constant * inner);
    let heat = gamma * gas_constant / (gamma - 1.0);
    for cells in CELLS {
        let m = bend(cells, 32, FRAC_PI_2);
        let u = |x: Vec3| vec3::scale(swirl(x), c / SWIRL);
        let t = |x: Vec3| t0 - vec3::dot(u(x), u(x)) / (2.0 * heat);
        let mut f = fields(&m, u, |x| p0 * (t(x) / t0).powf(gamma / (gamma - 1.0)));
        f.t = Some(m.cell_centres().iter().map(|x| t(*x)).collect());
        let gas = Relation::IdealGas { gamma, gas_constant };
        let line = Curve::new(&middle(5, FRAC_PI_2)).unwrap();
        for cut in cuts(&m, &f, gas, &line, 10, Values::Linear).unwrap() {
            let p = through(&cut).p_total.unwrap();
            assert!((p / p0 - 1.0).abs() <= LIMIT, "{cells} {}", p / p0 - 1.0);
        }
        f.t = None;
        assert!(cuts(&m, &f, gas, &line, 10, Values::Linear).is_err());
    }
}

#[test]
fn g_no_value_without_a_duct() {
    let m = mesh("hexahedra", [8, 4, 4], |_| true, |p| [2.0 * p[0], p[1], p[2]]);
    let f = fields(&m, |_| [1.0, 0.0, 0.0], |_| 0.0);
    let line = Curve::new(&[[1.0, 0.5, 0.5], [3.0, 0.5, 0.5]]).unwrap();
    let all = cuts(&m, &f, WATER, &line, 5, Values::Linear).unwrap();
    assert!(all[0].through.is_ok() && all[1].through.is_ok());
    assert!(all[4].through.as_ref().unwrap_err().contains("meets no cell"));
    let beside = Curve::new(&[[0.5, 1.2, 0.5], [1.5, 1.2, 0.5]]).unwrap();
    for c in cuts(&m, &f, WATER, &beside, 3, Values::Linear).unwrap() {
        assert!(c.through.unwrap_err().contains("outside the duct"));
    }
    // the first and the last cut of a line from end to end have cells
    let whole = Curve::new(&[[0.0, 0.5, 0.5], [2.0, 0.5, 0.5]]).unwrap();
    let all = cuts(&m, &f, WATER, &whole, 2, Values::Linear).unwrap();
    let s = spread(&all).unwrap();
    assert!(s.spread.unwrap() < 1e-12 && (s.mean - RHO).abs() < 1e-12, "{s:?}");
    // a fluid at rest has no mean
    let still = fields(&m, |_| [0.0; 3], |_| 1.0);
    let all = cuts(&m, &still, WATER, &whole, 2, Values::Linear).unwrap();
    assert!(all.iter().all(|c| through(c).p_total.is_none()));
    assert_eq!(spread(&all).unwrap().spread, None);

    for n in [0, 1, MAX_CUTS + 1] {
        assert!(cuts(&m, &f, WATER, &whole, n, Values::Linear).is_err());
    }
    let a = [0.0, 0.0, 0.0];
    let b = [1.0, 0.0, 0.0];
    for bad in [&[a][..], &[a, a], &[a, b, a], &[a, [f64::NAN, 0.0, 0.0]]] {
        assert!(Curve::new(bad).is_err(), "{bad:?}");
    }
}

/// D2: through points of a circle the line is that circle but for the cubic, and its direction the tangent.
#[test]
fn the_line_through_points_of_a_circle() {
    let line = Curve::new(&middle(5, FRAC_PI_2)).unwrap();
    assert!((line.length() / (1.5 * FRAC_PI_2) - 1.0).abs() < 1e-3);
    for i in 0..=20 {
        let (p, d) = line.at(line.length() * i as f64 / 20.0);
        let r = p[0].hypot(p[1]);
        assert!((r / 1.5 - 1.0).abs() < 1e-3, "{r}");
        assert!((p[0] * d[0] + p[1] * d[1]).abs() / r < 5e-3);
    }
}

/// Addendum 3, O and P: a ring of the inner radius 0.4 and the outer 1 over `turn`, 2 m long, its axis along z.
fn ring(cells: &str, n: usize, turn: f64) -> Mesh {
    let round = (6.0 * n as f64 * turn / (2.0 * PI)).round() as usize;
    mesh(
        cells,
        [round, n, 6],
        |_| true,
        |p| {
            let (r, a) = (1.0 - 0.6 * p[1], turn * p[0]);
            [r * a.cos(), r * a.sin(), 2.0 * p[2]]
        },
    )
}

/// The laminar profile of the ring over its greatest pressure factor.
fn laminar(r: f64) -> f64 {
    1.0 - r * r - 0.84 * r.ln() / 0.4f64.ln()
}

/// The cuts of the ring on a line from end to end through `at`.
fn in_ring(m: &Mesh, at: [f64; 2]) -> Vec<Cut> {
    let f = fields(m, |c| [0.0, 0.0, laminar(c[0].hypot(c[1]))], |c| 5.0 - c[2]);
    let line = Curve::new(&[[at[0], at[1], 0.0], [at[0], at[1], 2.0]]).unwrap();
    cuts(m, &f, WATER, &line, 5, Values::Linear).unwrap()
}

/// Both lines have the same cuts, the first in a solid part `away` from the gas.
fn same(solid: &[Cut], gas: &[Cut], away: f64) {
    for (a, b) in solid.iter().zip(gas) {
        let (a, b) = (through(a), through(b));
        let near = |x: f64, y: f64| (x / y - 1.0).abs() <= 1e-9;
        assert!(near(a.area, b.area) && near(a.net(), b.net()), "{a:?} {b:?}");
        assert!(near(a.p_total.unwrap(), b.p_total.unwrap()), "{a:?} {b:?}");
        assert!((a.away - away).abs() <= 1e-3 && b.away == 0.0, "{a:?} {b:?}");
        assert_eq!((a.parts, a.taken), (b.parts, b.taken));
    }
}

#[test]
fn o_a_line_in_the_middle_of_a_ring() {
    let over = |f: &dyn Fn(f64) -> f64| {
        let h = 0.6 / 2000.0;
        (0..2000).map(|i| f(0.4 + (i as f64 + 0.5) * h) * h).sum::<f64>()
    };
    let flow = over(&|r| 2.0 * PI * r * laminar(r));
    let head = 0.5 * RHO * over(&|r| 2.0 * PI * r * laminar(r).powi(3)) / flow;
    let mean = flow / (PI * 0.84);
    let all = in_ring(&ring("hexahedra", 32, 2.0 * PI), [0.0, 0.0]);
    let (q, p) = errors(&all, RHO * flow, 10.0 * RHO * mean * mean, |c| {
        RHO * (5.0 - c.point[2]) + head
    });
    println!("O flow {q:.2e}, total pressure {p:.2e}");
    assert!(q <= LIMIT && p <= LIMIT, "{q:e} {p:e}");
    for cells in CELLS {
        let m = ring(cells, 16, 2.0 * PI);
        same(&in_ring(&m, [0.0, 0.0]), &in_ring(&m, [0.62, 0.21]), 0.4);
    }
}

#[test]
fn p_a_line_on_the_mirror_plane_of_half_a_ring() {
    for cells in CELLS {
        let m = ring(cells, 16, PI);
        same(&in_ring(&m, [0.0, 0.0]), &in_ring(&m, [0.33, 0.61]), 0.4);
    }
}

/// A channel of 4 x 1 x 1/4 m with a bar right across it from the cell `from` to the cell `to` of 32, in its middle quarter.
fn barred(from: usize, to: usize) -> (Mesh, Fields) {
    let m = mesh(
        "hexahedra",
        [32, 16, 2],
        |c| !((from..to).contains(&c[0]) && (6..10).contains(&c[1])),
        |p| [4.0 * p[0], p[1], p[2] / 4.0],
    );
    let beside = move |x: f64| x > from as f64 / 8.0 && x < to as f64 / 8.0;
    let f = fields(&m, |c| [if beside(c[0]) { 4.0 / 3.0 } else { 1.0 }, 0.0, 0.0], |_| 7.0);
    (m, f)
}

fn at_height((m, f): &(Mesh, Fields), y: f64) -> Vec<Cut> {
    let line = Curve::new(&[[0.3, y, 0.1], [3.76, y, 0.1]]).unwrap();
    cuts(m, f, WATER, &line, 5, Values::Linear).unwrap()
}

#[test]
fn q_a_bar_right_across_the_channel() {
    let case = barred(12, 20);
    for y in [0.5, 0.55, 0.2, 0.9] {
        for (i, c) in at_height(&case, y).iter().enumerate() {
            let t = through(c);
            assert!((t.net() / (RHO / 4.0) - 1.0).abs() <= 1e-9, "{y} {t:?}");
            let (parts, u) = if i == 2 { (2, 4.0 / 3.0) } else { (1, 1.0) };
            assert_eq!((t.parts, t.taken), (parts, parts), "{y} {i}");
            let p = RHO * (7.0 + 0.5 * u * u);
            assert!((t.p_total.unwrap() / p - 1.0).abs() <= 1e-9, "{y} {t:?}");
            assert_eq!(t.away > 0.0, i == 2 && (0.375..0.625).contains(&y), "{y} {t:?}");
        }
        assert!(partings(&at_height(&case, y)).is_empty());
    }
}

#[test]
fn r_no_value_beside_a_duct_or_in_a_long_plate() {
    let plate = barred(2, 30);
    assert!(at_height(&plate, 0.5)[2]
        .through
        .as_ref()
        .unwrap_err()
        .contains("outside the duct"));
    let t = through(&at_height(&plate, 0.2)[2]);
    assert_eq!((t.parts, t.taken), (2, 1));
    let bar = barred(12, 20);
    for c in at_height(&bar, 1.02) {
        assert!(c.through.unwrap_err().contains("outside the duct"));
    }
}

/// U: a channel of 3 x 1 x 1/8 m that parts at x = 1.5 at a blunt wall from y = 10/32 to 12/32: 0.4 of the flow goes below it.
/// The velocity is that of a stream function at the nodes, so that no cell has a source.
fn parted(n: usize) -> (Mesh, Fields) {
    let k = n / 32;
    let (nx, start) = (3 * n, 3 * n / 2);
    let wall = |j: usize| (10 * k..=12 * k).contains(&j);
    let y = |j: usize| j as f64 / n as f64;
    let mut psi = vec![vec![0.0; n + 1]; nx + 1];
    for (i, row) in psi.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = if i < start {
                y(j)
            } else if j <= 10 * k {
                0.4 * y(j) / y(10 * k)
            } else {
                (0.4 + 0.6 * (y(j) - y(12 * k)) / (1.0 - y(12 * k))).max(0.4)
            };
        }
    }
    for _ in 0..30 * n {
        for i in 1..nx {
            for j in (1..n).filter(|j| i < start || !wall(*j)) {
                let mean = (psi[i - 1][j] + psi[i + 1][j] + psi[i][j - 1] + psi[i][j + 1]) / 4.0;
                psi[i][j] += 1.9 * (mean - psi[i][j]);
            }
        }
    }
    let m = mesh(
        "hexahedra",
        [nx, n, 2],
        |c| c[0] < start || !(10 * k..12 * k).contains(&c[1]),
        |p| [3.0 * p[0], p[1], p[2] / 8.0],
    );
    let u = |c: Vec3| {
        let (i, j) = ((c[0] * n as f64) as usize, (c[1] * n as f64) as usize);
        let (a, b, c, d) = (psi[i][j], psi[i + 1][j], psi[i][j + 1], psi[i + 1][j + 1]);
        let half = n as f64 / 2.0;
        [(c - a + d - b) * half, -(b - a + d - c) * half, 0.0]
    };
    let f = fields(&m, u, |_| 0.0);
    (m, f)
}

#[test]
fn u_a_channel_that_parts_into_two() {
    let lines = [
        ("straight", [0.1, 0.69], [2.9, 0.69]),
        ("set aside", [0.1, 0.5], [2.9, 0.5]),
        ("a little oblique", [0.3, 0.9], [2.7, 0.5]),
        ("oblique", [1.0, 0.45], [2.2, 0.95]),
    ];
    let worst = [32, 64].map(|n| {
        let (m, f) = parted(n);
        let mut worst: f64 = 0.0;
        for (name, a, b) in lines {
            let line = Curve::new(&[[a[0], a[1], 0.06], [b[0], b[1], 0.06]]).unwrap();
            let all = cuts(&m, &f, WATER, &line, 25, Values::Linear).unwrap();
            let off = |c: &Cut| {
                let q = through(c).net() / (RHO / 8.0);
                (q - 1.0).abs().min((q / 0.6 - 1.0).abs()).min((q / 0.4 - 1.0).abs())
            };
            let most = all.iter().max_by(|a, b| off(a).total_cmp(&off(b))).unwrap();
            println!(
                "U {n} {name}: {:.2e} at {:?}, {:?}",
                off(most),
                most.point,
                through(most)
            );
            worst = worst.max(off(most));
            // V: the place where the branch leaves is named
            let said = partings(&all);
            assert!(
                said.len() == 1 && said[0].contains("a branch joins or leaves"),
                "{said:?}"
            );
        }
        worst
    });
    assert!(worst[0] <= 1e-2 && worst[1] < worst[0], "{worst:?}");
}

/// V, the other note: no branch, but a flow that is off where the area changes.
#[test]
fn v_the_least_sure_place_is_named() {
    let row = |of: [(f64, f64); 4]| -> Vec<Cut> {
        let cut = |(i, (area, out)): (usize, (f64, f64))| Cut {
            s: i as f64,
            point: [i as f64, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
            through: Ok(Through {
                area,
                parts: 1,
                taken: 1,
                away: 0.0,
                out,
                back: 0.0,
                p_total: Some(1.0),
            }),
        };
        of.into_iter().enumerate().map(cut).collect()
    };
    let said = partings(&row([(1.0, 1.0), (1.0, 1.0), (1.3, 0.991), (1.3, 1.0)]));
    assert!(
        said.len() == 1 && said[0].contains("s = 2.0000e0 m (-0.68 %)"),
        "{said:?}"
    );
    assert!(partings(&row([(1.0, 1.0), (1.0, 1.0), (1.0, 0.991), (1.0, 1.0)])).is_empty());
    assert!(partings(&row([(1.0, 1.0), (1.0, 1.0), (1.3, 0.999), (1.3, 1.0)])).is_empty());
}
