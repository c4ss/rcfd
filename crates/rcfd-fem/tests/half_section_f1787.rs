//! F-1787 (ADR 1843): solids of revolution in a half section against exact answers, against the same body as a quarter in
//! 3D, and at two angles of the layer. The checks have the letters of the ADR; its limits are the constants here.

mod flat_section;

use flat_section::{block, quarter, rectangle, ring_and_pocket, MM};
use rcfd_core::vec3::Vec3;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::contact::friction::{solve_stages, Stage};
use rcfd_fem::contact::{self, ContactOptions, ContactPair, ContactResult, QuadraticContactor, Target};
use rcfd_fem::half_section::{hold_in_section, FlatKind, FlatMesh, LAYER_DEGREES};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::recover::{nodal_average, principal, von_mises, IntegrationPointField};
use rcfd_fem::solve::{solve_static_report, DirectFactor, StaticOptions, StaticSolver};
use rcfd_fem::tie::{tie, TieMethod, TieOptions};
use rcfd_fem::{Constraint, Load, Material, SolidModel, SolidResult};
use std::collections::BTreeMap;
use std::f64::consts::PI;

const E: f64 = 200e9;
const NU: f64 = 0.3;
const RHO: f64 = 7800.0;
const KINDS: [FlatKind; 4] = [FlatKind::Quad4, FlatKind::Tri3, FlatKind::Quad8, FlatKind::Tri6];

/// `value <= limit`, which a value that is no number fails.
fn within(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:.1e})");
    assert!(value <= limit, "{what}: {value:e} is not within {limit:e}");
}

/// [`within`] for every row, after all of them have been printed.
fn all_within(rows: &[(String, f64, f64)]) {
    for (what, e, limit) in rows {
        println!("{what}: {e:.3e} (limit {limit:e})");
    }
    for (what, e, limit) in rows {
        within(what, *e, *limit);
    }
}

fn steel(nu: f64) -> Material {
    Material::isotropic_elastic(E, nu, RHO, 0.0).unwrap()
}

/// The model of the layer of `flat` about y, of one material.
fn model(flat: &FlatMesh, degrees: f64, nu: f64) -> SolidModel {
    let mut flat = flat.clone();
    flat.element_sets
        .insert("everything".into(), (0..flat.n_elements()).collect());
    let mut m = SolidModel::new(flat.turned(1, degrees).unwrap());
    m.add_material("everything", steel(nu)).unwrap();
    m
}

fn held(m: &mut SolidModel, set: &str, component: usize, value: f64) {
    m.add_constraint(Constraint::displacement(set, component, value))
        .unwrap();
}

fn solved(m: &SolidModel, prescribed: &[Prescribed]) -> SolidResult {
    let options = StaticOptions::with_solver(StaticSolver::SupernodalDirect);
    solve_static_report(m, prescribed, &[], &options).unwrap().0
}

/// The stress at each node of the section.
fn stress(m: &SolidModel, r: &SolidResult) -> Vec<[f64; 6]> {
    let field = IntegrationPointField::from_result(m, r).unwrap();
    let nodal = nodal_average(m, &field, field.stress(), None).unwrap();
    let n = m.mesh().half_section().unwrap().nodes();
    nodal[..n].iter().map(|s| s.expect("a node of the section")).collect()
}

/// The reactions of whole rings, per node of the section.
fn rings(m: &SolidModel, r: &SolidResult) -> Vec<Vec3> {
    let half = m.mesh().half_section().unwrap();
    let mut f = r.reactions().unwrap().to_vec();
    half.whole_rings(&mut f);
    assert!(
        f[3 * half.nodes()..].iter().all(|v| *v == 0.0),
        "a copy keeps a reaction"
    );
    f[..3 * half.nodes()].chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// The largest `|found - exact|` over the largest `|exact|`.
fn error(pairs: impl Iterator<Item = (f64, f64)>) -> f64 {
    let (mut worst, mut largest, mut count) = (0.0f64, 0.0f64, 0);
    for (found, exact) in pairs {
        let d = (found - exact).abs();
        assert!(d.is_finite(), "{found} against {exact}");
        worst = worst.max(d);
        largest = largest.max(exact.abs());
        count += 1;
    }
    assert!(count > 0 && largest > 0.0, "nothing to compare");
    worst / largest
}

/// A: a uniform strain on an irregular mesh that has the axis in it.
#[test]
fn a_a_uniform_strain_is_exact() {
    let (c, d) = (2e-4, -1e-4);
    let bent = |s: f64, t: f64| {
        let inside = (PI * s).sin() * (PI * t).sin();
        [
            10.0 * MM * (s + 0.08 * inside * (3.0 * t).cos()),
            8.0 * MM * (t + 0.07 * inside * (5.0 * s).sin()),
        ]
    };
    let lame = E * NU / ((1.0 + NU) * (1.0 - 2.0 * NU));
    let shear = E / (2.0 * (1.0 + NU));
    let round = lame * (2.0 * c + d) + 2.0 * shear * c;
    let axial = lame * (2.0 * c + d) + 2.0 * shear * d;
    for quadratic in [false, true] {
        for which in 0..3 {
            let flat = block(
                [5, 4],
                quadratic,
                |i, j| which == 1 || (which == 2 && (i + j) % 2 == 0),
                bent,
            );
            let mut m = model(&flat, LAYER_DEGREES, NU);
            hold_in_section(&mut m);
            let mut rim: Vec<usize> = flat.node_sets.values().flatten().copied().collect();
            rim.sort_unstable();
            rim.dedup();
            let given: Vec<Prescribed> = rim
                .iter()
                .flat_map(|&n| {
                    let x = flat.nodes[n];
                    [Prescribed::new(n, 0, c * x[0]), Prescribed::new(n, 1, d * x[1])]
                })
                .collect();
            let r = solved(&m, &given);
            let what = format!("A quadratic {quadratic}, cells {which}");
            let at = |n: usize| (r.displacement(n), flat.nodes[n]);
            let u = (0..flat.nodes.len()).map(|n| (at(n).0[0], c * at(n).1[0]));
            within(&format!("{what}: u_r"), error(u), 1e-6);
            let u = (0..flat.nodes.len()).map(|n| (at(n).0[1], d * at(n).1[1]));
            within(&format!("{what}: u_y"), error(u), 1e-6);
            let s = stress(&m, &r);
            let pairs = s.iter().flat_map(|s| {
                let exact = [round, axial, round, 0.0, 0.0, 0.0];
                (0..6).map(move |k| (s[k], exact[k]))
            });
            within(&format!("{what}: stress"), error(pairs), 1e-6);
        }
    }
}

/// The closed form of a tube from `a` to `b` under `p` inside: radial and round stress at `r`.
fn lame(a: f64, b: f64, p: f64, r: f64) -> [f64; 2] {
    let k = p * a * a / (b * b - a * a);
    [k * (1.0 - b * b / (r * r)), k * (1.0 + b * b / (r * r))]
}

/// The errors of a tube that is held at its ends, against the closed form: u_r, then the radial, axial and round stress.
fn tube_errors(m: &SolidModel, r: &SolidResult, a: f64, b: f64, p: f64) -> [f64; 4] {
    let s = stress(m, r);
    let radius = |n: usize| m.mesh().nodes()[n][0];
    let exact = |n: usize| {
        let [radial, round] = lame(a, b, p, radius(n));
        [radial, NU * (radial + round), round]
    };
    let u = error((0..s.len()).map(|n| {
        let [radial, _, round] = exact(n);
        let strain = (1.0 + NU) / E * ((1.0 - NU) * round - NU * radial);
        (r.displacement(n)[0], strain * radius(n))
    }));
    let of = |k: usize| error((0..s.len()).map(|n| (s[n][k], exact(n)[k])));
    [u, of(0), of(1), of(2)]
}

/// The row of B that its limit does not hold (ADR 1843, amendment 7).
const B_MISS: &str = "B Tri6 radial";

/// The rows of B: what, its error and its limit.
fn tube_rows() -> Vec<(String, f64, f64)> {
    let (a, b, p) = (10.0 * MM, 20.0 * MM, 10e6);
    let mut rows = Vec::new();
    for kind in KINDS {
        let cells = if kind.quadratic() { 10 } else { 40 };
        let flat = rectangle(kind, [a, b], [0.0, 1.0 * MM], [cells, 2]);
        let mut m = model(&flat, LAYER_DEGREES, NU);
        held(&mut m, "bottom", 1, 0.0);
        held(&mut m, "top", 1, 0.0);
        hold_in_section(&mut m);
        m.add_load(Load::pressure("left", p)).unwrap();
        let r = solved(&m, &[]);
        let limit = match kind {
            FlatKind::Quad4 => 1e-2,
            FlatKind::Tri3 => 5e-2,
            _ => 2e-3,
        };
        for (what, e) in ["u_r", "radial", "axial", "round"]
            .iter()
            .zip(tube_errors(&m, &r, a, b, p))
        {
            rows.push((format!("B {kind:?} {what}"), e, limit));
        }
        // the stress is that in the section: no shear round the axis is left from the turn of the layer
        let s = stress(&m, &r);
        let largest = s.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
        let round = s.iter().flat_map(|s| [s[4], s[5]]).map(f64::abs);
        let round = round.fold(0.0, |a, v| if v <= a { a } else { v });
        rows.push((format!("B {kind:?} shear round the axis"), round / largest, 1e-6));
    }
    rows
}

/// B: a tube under pressure.
#[test]
fn b_a_tube_under_pressure() {
    let (missed, rows): (Vec<_>, Vec<_>) = tube_rows().into_iter().partition(|row| row.0 == B_MISS);
    let [(what, e, limit)] = &missed[..] else {
        panic!("one row is {B_MISS}")
    };
    println!("{what}: {e:.3e} (told here; the limit {limit:e} is missed)");
    assert!(e.is_finite());
    all_within(&rows);
}

/// B, the one row that is missed.
#[test]
fn b_radial_stress_with_triangles_of_6_nodes() {
    let rows: Vec<_> = tube_rows().into_iter().filter(|row| row.0 == B_MISS).collect();
    assert_eq!(rows.len(), 1);
    all_within(&rows);
}

/// The options that a case file gives a contact: the penalty and the tolerance from the length of the edges in the section.
fn contact_options(m: &SolidModel, set: &str, friction: bool) -> (f64, ContactOptions) {
    let mesh = m.mesh();
    let faces = mesh.surface_set(set).unwrap();
    let size = faces.iter().map(|&f| mesh.face_size(f)).sum::<f64>() / faces.len() as f64;
    let mut options = ContactOptions::new(1, 1e-6 * size)
        .newton(NewtonOptions::new(1).max_iterations(200))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar);
    if friction {
        options = options.max_augmentations(400).max_cycles(200);
    }
    (100.0 * E / size, options)
}

/// Two tubes, the outer one `overlap` too small; the cells of the joint do not match.
fn press_fit(
    kind: FlatKind,
    degrees: f64,
    nu: f64,
    overlap: f64,
    friction: f64,
    push: f64,
) -> (SolidModel, ContactPair, ContactOptions) {
    press_fit_rows(kind, degrees, nu, overlap, friction, push, 15)
}

/// [`press_fit`] with `rows` rows of quadratic cells in the outer tube, three times as many linear ones; the inner has 18.
fn press_fit_rows(
    kind: FlatKind,
    degrees: f64,
    nu: f64,
    overlap: f64,
    friction: f64,
    push: f64,
    rows: usize,
) -> (SolidModel, ContactPair, ContactOptions) {
    let (a, b, c, h) = (10.0 * MM, 20.0 * MM, 40.0 * MM, HEIGHT);
    let n = if kind.quadratic() { 1 } else { 3 };
    let inner = rectangle(kind, [a, b], [0.0, h], [6 * n, 18 * n]);
    let outer = rectangle(kind, [b, c], [0.0, h], [7 * n, rows * n]);
    let flat = FlatMesh::assembled(&[("inner", inner), ("outer", outer)]);
    let mut m = model(&flat, degrees, nu);
    held(&mut m, "inner.bottom", 1, push);
    held(&mut m, "outer.bottom", 1, 0.0);
    hold_in_section(&mut m);
    let (penalty, options) = contact_options(&m, "inner.right", friction > 0.0);
    let pair = ContactPair::new("inner.right", Target::Surface("outer.left".into()), penalty)
        .offset(-overlap)
        .friction(friction);
    (m, pair, options)
}

/// The pressure at the contactor nodes of the section, by node.
fn pressures(m: &SolidModel, pair: &ContactPair, options: &ContactOptions, r: &ContactResult) -> Vec<(usize, f64)> {
    let set = contact::ContactSet::new(m, std::slice::from_ref(pair), options).unwrap();
    let p = set.nodal_pressures(&r.nodes).unwrap();
    let n = m.mesh().half_section().unwrap().nodes();
    r.nodes
        .iter()
        .zip(p)
        .filter(|(c, _)| c.node < n)
        .map(|(c, p)| (c.node, p))
        .collect()
}

fn normal_force(m: &SolidModel, r: &ContactResult) -> f64 {
    m.mesh().half_section().unwrap().factor() * r.nodes.iter().map(|n| n.force).sum::<f64>()
}

const OVERLAP: f64 = 0.01 * MM;
/// The height of the press fit above its plane of symmetry.
const HEIGHT: f64 = 30.0 * MM;
/// The exact pressure of the press fit of 10, 20 and 40 mm with free ends, for any lateral contraction.
const EXACT: f64 = 30e6;

/// The rows of C: those of the pressure at each node, and those of its mean.
fn press_fit_errors() -> [Vec<(String, f64, f64)>; 2] {
    let [mut nodes, mut means] = [Vec::new(), Vec::new()];
    for kind in KINDS {
        let (m, pair, options) = press_fit(kind, LAYER_DEGREES, NU, OVERLAP, 0.0, 0.0);
        let r = contact::solve(&m, &[], &[], std::slice::from_ref(&pair), &options).unwrap();
        let limit = if kind.quadratic() { 3e-3 } else { 1e-2 };
        // away from the free end by the thickness of the inner wall
        let p = pressures(&m, &pair, &options, &r);
        let mut along: Vec<[f64; 2]> = p
            .iter()
            .map(|(n, p)| [m.mesh().nodes()[*n][1], p / EXACT - 1.0])
            .collect();
        along.sort_by(|a, b| a[0].total_cmp(&b[0]));
        for [height, off] in along {
            println!("C {kind:?} at {:.3} mm: {off:+.2e}", height / MM);
        }
        let inner = |n: usize| m.mesh().nodes()[n][1] <= HEIGHT - 10.0 * MM + 1e-9;
        let (near, far): (Vec<_>, Vec<_>) = p.iter().partition(|(n, _)| !inner(*n));
        let at_end = error(near.iter().map(|(_, p)| (*p, EXACT)));
        println!("C {kind:?} at the nodes near the free end: {at_end:.3e} (told)");
        let at_nodes = error(far.iter().map(|(_, p)| (*p, EXACT)));
        nodes.push((format!("C {kind:?} at each node"), at_nodes, limit));
        let mean = normal_force(&m, &r) / (2.0 * PI * 20.0 * MM * HEIGHT);
        means.push((format!("C {kind:?} mean"), (mean / EXACT - 1.0).abs(), limit));
    }
    [nodes, means]
}

/// C: the mean pressure of a press fit; the pressure at each node is told here.
#[test]
fn c_the_pressure_of_a_press_fit() {
    let [nodes, means] = press_fit_errors();
    for (what, e, limit) in &nodes {
        println!("{what}: {e:.3e} (told here; the limit {limit:e} is missed)");
        assert!(e.is_finite());
    }
    all_within(&means);
}

/// C: the pressure at each node away from the free end.
#[test]
fn c_the_pressure_at_each_node() {
    all_within(&press_fit_errors()[0]);
}

/// C again with cells that match at the joint, told without a limit (ADR 1843, amendment 6).
#[test]
fn c_the_pressure_with_matching_cells() {
    for kind in KINDS {
        let (m, pair, options) = press_fit_rows(kind, LAYER_DEGREES, NU, OVERLAP, 0.0, 0.0, 18);
        let r = contact::solve(&m, &[], &[], std::slice::from_ref(&pair), &options).unwrap();
        let p = pressures(&m, &pair, &options, &r);
        let inner = |n: usize| m.mesh().nodes()[n][1] <= HEIGHT - 10.0 * MM + 1e-9;
        let (near, far): (Vec<_>, Vec<_>) = p.iter().partition(|(n, _)| !inner(*n));
        let off = |of: &[&(usize, f64)]| error(of.iter().map(|(_, p)| (*p, EXACT)));
        let (near, far) = (off(&near), off(&far));
        println!("C {kind:?} matching cells: at each node {far:.3e}, near the free end {near:.3e} (told)");
        assert!(near.is_finite() && far.is_finite());
    }
}

/// E: a solid bar, pulled at its end and pressed at its side.
#[test]
fn e_a_solid_bar_is_exact() {
    let (radius, pull, side) = (10.0 * MM, 50e6, 20e6);
    for kind in KINDS {
        let flat = rectangle(kind, [0.0, radius], [0.0, 30.0 * MM], [5, 6]);
        let mut m = model(&flat, LAYER_DEGREES, NU);
        held(&mut m, "bottom", 1, 0.0);
        hold_in_section(&mut m);
        m.add_load(Load::traction("top", [0.0, pull, 0.0])).unwrap();
        m.add_load(Load::pressure("right", side)).unwrap();
        let r = solved(&m, &[]);
        let s = stress(&m, &r);
        let exact = [-side, pull, -side, 0.0, 0.0, 0.0];
        let pairs = s.iter().flat_map(|s| (0..6).map(move |k| (s[k], exact[k])));
        within(&format!("E {kind:?} stress"), error(pairs), 1e-6);
        let strain = [(-side * (1.0 - NU) - NU * pull) / E, (pull + 2.0 * NU * side) / E];
        for (k, strain) in strain.iter().enumerate() {
            let u = flat
                .nodes
                .iter()
                .enumerate()
                .map(|(n, x)| (r.displacement(n)[k], strain * x[k]));
            within(&format!("E {kind:?} displacement {k}"), error(u), 1e-6);
        }
        let force: f64 = rings(&m, &r).iter().map(|f| f[1]).sum();
        let exact = -pull * PI * radius * radius;
        within(&format!("E {kind:?} reaction"), (force / exact - 1.0).abs(), 1e-6);
    }
}

/// A ring whose lower outer edge is a cone at 45 degrees, and the seat of it. `open`: how much steeper the seat is, over
/// the height of the cone.
fn cone_and_seat(kind: FlatKind, open: f64) -> FlatMesh {
    let cone = |s: f64, t: f64| [(4.0 + s * (4.0 + 4.0 * t)) * MM, 4.0 * t * MM];
    let seat = move |s: f64, t: f64| {
        let flank = 8.0 * MM + t * (4.0 * MM + open);
        [flank + s * (20.0 * MM - flank), 4.0 * t * MM]
    };
    let triangles = kind.corners() == 3;
    let n = if kind.quadratic() { 1 } else { 2 };
    FlatMesh::assembled(&[
        ("cone", block([5 * n, 6 * n], kind.quadratic(), |_, _| triangles, cone)),
        ("seat", block([7 * n, 5 * n], kind.quadratic(), |_, _| triangles, seat)),
    ])
}

/// What F compares: the largest contact pressure, the largest von Mises stress and the axial travel of the cone's top; and
/// what it tells: the largest mean of the pressure round the axis, and that of von Mises at the places `told`.
fn seat_values(
    m: &SolidModel,
    pair: &ContactPair,
    options: &ContactOptions,
    flat: &FlatMesh,
    told: &[usize],
) -> ([f64; 3], Vec<f64>) {
    let r = contact::solve(m, &[], &[], std::slice::from_ref(pair), options).unwrap();
    let set = contact::ContactSet::new(m, std::slice::from_ref(pair), options).unwrap();
    let p = set.nodal_pressures(&r.nodes).unwrap();
    let field = IntegrationPointField::from_result(m, &r.result).unwrap();
    let nodal = nodal_average(m, &field, field.stress(), None).unwrap();
    let top = m.mesh().node_set("cone.top").unwrap();
    let travel = top.iter().map(|&n| r.result.displacement(n)[1]).sum::<f64>() / top.len() as f64;
    // the planes of a quarter follow one another with the nodes of the section in its order; its two ends count half
    let n = flat.nodes.len();
    let planes = if m.mesh().half_section().is_some() {
        1
    } else {
        m.mesh().nodes().len() / n
    };
    let mean = |value: &dyn Fn(usize) -> f64, node: usize| {
        let share = |k: usize| {
            if planes > 1 && (k == 0 || k == planes - 1) {
                0.5
            } else {
                1.0
            }
        };
        let all = (0..planes).map(|k| share(k) * value(node + n * k)).sum::<f64>();
        all / (0..planes).map(share).sum::<f64>()
    };
    let at: BTreeMap<usize, f64> = r.nodes.iter().map(|c| c.node).zip(p.iter().copied()).collect();
    let pressure = |node: usize| at[&node];
    let mises = |node: usize| von_mises(&nodal[node].expect("a node of the body"));
    let round = at
        .keys()
        .filter(|&&v| v < n)
        .map(|&v| mean(&pressure, v))
        .fold(0.0, f64::max);
    let mut beside = vec![round];
    beside.extend(told.iter().map(|&v| mean(&mises, v)));
    let values = [
        p.into_iter().fold(0.0, f64::max),
        nodal.iter().flatten().map(von_mises).fold(0.0, f64::max),
        travel,
    ];
    (values, beside)
}

/// The load steps of F.
const SEAT_STEPS: usize = 10;

/// The rows of F: pressure, von Mises and travel.
fn seat_rows() -> Vec<(String, f64, f64)> {
    let force = 20e3;
    let flat = cone_and_seat(FlatKind::Quad4, 0.0);
    let top = PI * (12.0f64.powi(2) - 4.0f64.powi(2)) * MM * MM;
    // two and three cells of the seat from its sharp lower end, where no stress has a limit
    let told = [2.0, 3.0].map(|k| {
        let (s, t) = (k / 14.0, k / 10.0);
        let flank = 8.0 + 4.0 * t;
        let place = [(flank + s * (20.0 - flank)) * MM, 4.0 * t * MM];
        let here = |p: &Vec3| (p[0] - place[0]).hypot(p[1] - place[1]) < 1e-3 * MM;
        flat.nodes.iter().position(here).expect("a node of the seat")
    });
    // the contact is closed at the start by a hundredth of a micrometre, as a case file asks for
    let load = |m: &mut SolidModel| {
        held(m, "seat.bottom", 1, 0.0);
        m.add_load(Load::traction("cone.top", [0.0, -force / top, 0.0]))
            .unwrap();
    };
    let pair =
        |penalty: f64| ContactPair::new("cone.right", Target::Surface("seat.left".into()), penalty).offset(-1e-8);
    let mut half = model(&flat, LAYER_DEGREES, NU);
    load(&mut half);
    hold_in_section(&mut half);
    let (penalty, mut options) = contact_options(&half, "cone.right", false);
    // nothing but the seat holds the cone along the axis, and its first slip under the whole load would open it everywhere
    options.steps = SEAT_STEPS;
    let (found, beside) = seat_values(&half, &pair(penalty), &options, &flat, &told);
    let [coarse, fine] = [12, 24].map(|bricks| {
        let mut m = SolidModel::new(quarter(&flat, bricks));
        m.add_material("everything", steel(NU)).unwrap();
        held(&mut m, "plane_x", 0, 0.0);
        held(&mut m, "plane_z", 2, 0.0);
        load(&mut m);
        seat_values(&m, &pair(penalty), &options, &flat, &told)
    });
    let names = [
        "mean pressure round the axis",
        "von Mises at 2 cells",
        "von Mises at 3 cells",
    ];
    for (k, what) in names.iter().enumerate() {
        println!(
            "F {what}: 12 bricks {:e}, 24 bricks {:e}, half section {:e}, off by {:.2e} (told)",
            coarse.1[k],
            fine.1[k],
            beside[k],
            beside[k] / fine.1[k] - 1.0
        );
    }
    let rows = ["largest pressure", "largest von Mises", "travel"].iter().enumerate();
    let row = |(k, what): (usize, &&str)| {
        let (coarse, fine) = (coarse.0[k], fine.0[k]);
        let limit = fine + (fine - coarse) / 3.0;
        println!(
            "F {what}: 12 bricks {coarse:e}, 24 bricks {fine:e}, limit {limit:e}, half section {:e}",
            found[k]
        );
        (format!("F {what}"), (found[k] / limit - 1.0).abs(), 1e-2)
    };
    rows.map(row).collect()
}

/// F: a seat at 45 degrees under a given axial force, against the same section as a quarter in 3D. The travel is judged
/// here, the other two rows are told.
#[test]
fn f_a_cone_in_its_seat_against_a_quarter_in_3d() {
    let rows = seat_rows();
    for (what, e, limit) in &rows[..2] {
        println!("{what}: {e:.3e} (told here; the limit {limit:e} is missed)");
        assert!(e.is_finite());
    }
    all_within(&rows[2..]);
}

/// F: the largest pressure and the largest von Mises stress.
#[test]
fn f_the_largest_values_of_the_seat() {
    all_within(&seat_rows()[..2]);
}

/// Z: the cone of F under its whole load in one step opens its seat everywhere, and the error says what to do.
#[test]
fn z_a_seat_that_opens_in_one_step_is_named() {
    let mut m = model(&cone_and_seat(FlatKind::Quad4, 0.0), LAYER_DEGREES, NU);
    held(&mut m, "seat.bottom", 1, 0.0);
    let top = PI * (12.0f64.powi(2) - 4.0f64.powi(2)) * MM * MM;
    m.add_load(Load::traction("cone.top", [0.0, -20e3 / top, 0.0])).unwrap();
    hold_in_section(&mut m);
    let (penalty, options) = contact_options(&m, "cone.right", false);
    let pair = ContactPair::new("cone.right", Target::Surface("seat.left".into()), penalty).offset(-1e-8);
    let e = contact::solve(&m, &[], &[], &[pair], &options)
        .expect_err("no answer")
        .to_string();
    println!("Z {e}");
    for part in [
        "pair 0: it opened everywhere",
        "along the axis y",
        "take more load steps",
    ] {
        assert!(e.contains(part), "'{part}' is not in: {e}");
    }
}

const FRICTION: f64 = 0.15;

/// The press fit without lateral contraction, and the inner tube pushed along the outer one until all of it slides.
fn push_out(kind: FlatKind, degrees: f64) -> (SolidModel, ContactPair, ContactOptions, ContactResult) {
    let (m, pair, options) = press_fit(kind, degrees, 0.0, OVERLAP, FRICTION, 0.0);
    let end = press_fit(kind, degrees, 0.0, OVERLAP, FRICTION, 0.02 * MM).0;
    let stages = [Stage::new(&m, 1), Stage::new(&end, 4)];
    let r = solve_stages(&stages, std::slice::from_ref(&pair), &options, None).unwrap();
    (end, pair, options, r)
}

fn friction_force(m: &SolidModel, r: &ContactResult) -> f64 {
    let half = m.mesh().half_section().unwrap();
    let last = r.steps.last().unwrap();
    // a point that is open bears nothing and does not slide
    let pressed: Vec<_> = last.friction.iter().filter(|f| f.limit > 0.0).collect();
    let stuck: Vec<_> = pressed
        .iter()
        .filter(|f| !f.sliding)
        .map(|f| (f.node, f.force, f.limit))
        .collect();
    println!(
        "{} of {} points press, {} of them stick",
        pressed.len(),
        last.friction.len(),
        stuck.len()
    );
    assert!(
        !pressed.is_empty() && stuck.is_empty(),
        "points that press and stick: {stuck:?}"
    );
    let sum = (0..3)
        .map(|c| last.friction.iter().map(|f| f.force[c]).sum::<f64>())
        .collect::<Vec<_>>();
    half.whole_force([sum[0], sum[1], sum[2]])[1]
}

/// G: the force that pushes a press fit out.
#[test]
fn g_the_force_that_pushes_a_press_fit_out() {
    for kind in KINDS {
        let (m, _, _, r) = push_out(kind, LAYER_DEGREES);
        let pushed = m.mesh().node_set("inner.bottom").unwrap();
        let f = rings(&m, &r.result);
        let force: f64 = pushed.iter().map(|&n| f[n][1]).sum();
        let law = FRICTION * normal_force(&m, &r);
        within(&format!("G {kind:?} against Coulomb"), (force / law - 1.0).abs(), 1e-3);
        within(
            &format!("G {kind:?} friction of the joint"),
            (friction_force(&m, &r) / -force - 1.0).abs(),
            1e-3,
        );
        let exact = FRICTION * EXACT * 2.0 * PI * 20.0 * MM * HEIGHT;
        within(
            &format!("G {kind:?} against the closed form"),
            (force / exact - 1.0).abs(),
            2e-2,
        );
    }
}

/// A thin solid disc of 100 mm that turns at 1000 rad/s, held in its middle plane.
fn disc(kind: FlatKind) -> (SolidModel, SolidResult) {
    let flat = rectangle(kind, [0.0, 50.0 * MM], [0.0, 0.5 * MM], [40, 1]);
    let mut m = model(&flat, LAYER_DEGREES, NU);
    held(&mut m, "bottom", 1, 0.0);
    hold_in_section(&mut m);
    m.add_load(Load::centrifugal([0.0, 1.0, 0.0], [0.0; 3], 1000.0))
        .unwrap();
    let r = solved(&m, &[]);
    (m, r)
}

/// H: a turning disc.
#[test]
fn h_a_turning_disc() {
    let whole = RHO * 1000.0f64.powi(2) * (50.0 * MM).powi(2);
    for kind in [FlatKind::Quad8, FlatKind::Tri6] {
        let (m, r) = disc(kind);
        let s = stress(&m, &r);
        for (set, k, share) in [
            ("left", 0, (3.0 + NU) / 8.0),
            ("left", 2, (3.0 + NU) / 8.0),
            ("right", 2, (1.0 - NU) / 4.0),
        ] {
            let nodes = m.mesh().node_set(set).unwrap();
            let e = error(nodes.iter().map(|&n| (s[n][k], share * whole)));
            within(&format!("H {kind:?} {set} component {k}"), e, 1e-2);
        }
    }
}

/// I: a tube in two parts that are tied and whose cells do not match.
#[test]
fn i_two_tied_tubes_are_one() {
    let (a, b, p) = (10.0 * MM, 20.0 * MM, 10e6);
    for kind in KINDS {
        let n = if kind.quadratic() { 1 } else { 4 };
        let inner = rectangle(kind, [a, 15.0 * MM], [0.0, 6.0 * MM], [6 * n, 5 * n]);
        let outer = rectangle(kind, [15.0 * MM, b], [0.0, 6.0 * MM], [5 * n, 3 * n]);
        let flat = FlatMesh::assembled(&[("inner", inner), ("outer", outer)]);
        let mut m = model(&flat, LAYER_DEGREES, NU);
        for set in ["inner.bottom", "inner.top", "outer.bottom", "outer.top"] {
            held(&mut m, set, 1, 0.0);
        }
        hold_in_section(&mut m);
        let made = tie(&m, "inner.right", "outer.left", &TieOptions::new(TieMethod::Mortar)).unwrap();
        let rows = m.mesh().half_section().unwrap().tie_rows(&made.constraints);
        assert!(!rows.is_empty() && rows.len() < made.constraints.len());
        for row in rows {
            m.add_constraint(row).unwrap();
        }
        m.add_load(Load::pressure("inner.left", p)).unwrap();
        let r = solved(&m, &[]);
        let limit = if kind == FlatKind::Tri3 { 5e-2 } else { 1e-2 };
        for (what, e) in ["u_r", "radial", "axial", "round"]
            .iter()
            .zip(tube_errors(&m, &r, a, b, p))
        {
            within(&format!("I {kind:?} {what}"), e, limit);
        }
    }
}

/// J: the force of a pressure on an end and the weight of the body, at the other end.
#[test]
fn j_force_and_weight_of_the_full_turn() {
    let (radius, height, p, g) = (12.0 * MM, 20.0 * MM, 3e6, 9.81);
    for kind in KINDS {
        let flat = rectangle(kind, [0.0, radius], [0.0, height], [4, 5]);
        for weight in [false, true] {
            let mut m = model(&flat, LAYER_DEGREES, NU);
            held(&mut m, "bottom", 1, 0.0);
            hold_in_section(&mut m);
            let exact = if weight {
                m.add_load(Load::gravity([0.0, -g, 0.0])).unwrap();
                RHO * g * PI * radius * radius * height
            } else {
                m.add_load(Load::pressure("top", p)).unwrap();
                p * PI * radius * radius
            };
            let r = solved(&m, &[]);
            let force: f64 = rings(&m, &r).iter().map(|f| f[1]).sum();
            within(
                &format!("J {kind:?} weight {weight}"),
                (force / exact - 1.0).abs(),
                1e-6,
            );
        }
    }
}

/// The values of O at one angle.
struct AtAngle {
    pressure: Vec<(usize, f64)>,
    gaps: Vec<(usize, f64)>,
    /// The open nodes with no face of the target opposite, such as one that has slid past its end.
    beyond: Vec<usize>,
    closed: Vec<usize>,
    normal: f64,
    friction: f64,
}

fn at_angle(m: &SolidModel, pair: &ContactPair, options: &ContactOptions, r: &ContactResult) -> AtAngle {
    let n = m.mesh().half_section().unwrap().nodes();
    assert!(r.nodes.iter().all(|c| c.node < n), "a ring has more than one entry");
    let own = || r.nodes.iter();
    AtAngle {
        pressure: pressures(m, pair, options, r),
        gaps: own()
            .filter(|c| c.force == 0.0)
            .filter_map(|c| Some((c.node, c.gap?)))
            .collect(),
        beyond: own().filter(|c| c.gap.is_none()).map(|c| c.node).collect(),
        closed: own().filter(|c| c.force > 0.0).map(|c| c.node).collect(),
        normal: normal_force(m, r),
        friction: if pair.friction > 0.0 { friction_force(m, r) } else { 0.0 },
    }
}

fn same_at_both(what: &str, [thin, thick]: [AtAngle; 2]) {
    assert_eq!(thin.closed, thick.closed, "{what}: other nodes are closed");
    assert_eq!(thin.beyond, thick.beyond, "{what}: other nodes have nothing opposite");
    let both = |a: &[(usize, f64)], b: &[(usize, f64)]| {
        assert!(a.iter().map(|p| p.0).eq(b.iter().map(|p| p.0)));
        error(a.iter().zip(b).map(|(a, b)| (b.1, a.1)))
    };
    within(
        &format!("O {what}: pressure at each node"),
        both(&thin.pressure, &thick.pressure),
        1e-3,
    );
    let largest = |p: &[(usize, f64)]| p.iter().map(|p| p.1).fold(0.0, f64::max);
    let ratio = largest(&thick.pressure) / largest(&thin.pressure);
    within(&format!("O {what}: largest pressure"), (ratio - 1.0).abs(), 1e-3);
    within(
        &format!("O {what}: normal force"),
        (thick.normal / thin.normal - 1.0).abs(),
        1e-3,
    );
    if thin.friction != 0.0 {
        within(
            &format!("O {what}: friction force"),
            (thick.friction / thin.friction - 1.0).abs(),
            1e-3,
        );
    }
    if !thin.gaps.is_empty() {
        within(&format!("O {what}: gaps"), both(&thin.gaps, &thick.gaps), 1e-3);
    }
}

/// O: contact does not depend on the angle of the layer.
#[test]
fn o_contact_does_not_depend_on_the_angle() {
    let bad: Vec<_> = KINDS
        .iter()
        .filter(|&&kind| std::panic::catch_unwind(|| o_of(kind)).is_err())
        .collect();
    assert!(bad.is_empty(), "{bad:?}");
}

fn o_of(kind: FlatKind) {
    {
        let fits = [LAYER_DEGREES, 1.0].map(|degrees| {
            let (m, pair, options) = press_fit(kind, degrees, NU, OVERLAP, 0.0, 0.0);
            let r = contact::solve(&m, &[], &[], std::slice::from_ref(&pair), &options).unwrap();
            at_angle(&m, &pair, &options, &r)
        });
        same_at_both(&format!("{kind:?} press fit"), fits);
        let pushed = [LAYER_DEGREES, 1.0].map(|degrees| {
            let (m, pair, options, r) = push_out(kind, degrees);
            at_angle(&m, &pair, &options, &r)
        });
        same_at_both(&format!("{kind:?} push-out"), pushed);
        let seats = [LAYER_DEGREES, 1.0].map(|degrees| {
            let mut m = model(&cone_and_seat(kind, 0.02 * MM), degrees, NU);
            held(&mut m, "seat.bottom", 1, 0.0);
            held(&mut m, "cone.top", 1, -0.02 * MM);
            hold_in_section(&mut m);
            let (penalty, options) = contact_options(&m, "cone.right", false);
            let pair = ContactPair::new("cone.right", Target::Surface("seat.left".into()), penalty);
            let r = contact::solve(&m, &[], &[], std::slice::from_ref(&pair), &options).unwrap();
            let values = at_angle(&m, &pair, &options, &r);
            assert!(
                !values.gaps.is_empty() && values.closed.len() >= 2,
                "{kind:?}: the seat is not partly open"
            );
            values
        });
        same_at_both(&format!("{kind:?} seat that is partly open"), seats);
    }
}

#[test]
fn zz_trace() {
    std::env::set_var("F1787_TRACE", "1");
    for (degrees, whole) in [(1.0, false), (1.0, true), (0.5, false), (2.0, false)] {
        match whole {
            true => std::env::set_var("F1787_WHOLE", "1"),
            false => std::env::remove_var("F1787_WHOLE"),
        }
        println!("== {degrees} whole {whole}");
        let r = std::panic::catch_unwind(|| push_out(FlatKind::Tri3, degrees).3.steps.len());
        println!("== {degrees} whole {whole}: {:?}", r.is_ok());
    }
}

/// P: on the axis the radial stress is the one round the axis.
#[test]
fn p_radial_and_round_stress_are_equal_on_the_axis() {
    let check = |what: &str, m: &SolidModel, r: &SolidResult| {
        let s = stress(m, r);
        let largest = s.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
        let axis = m.mesh().node_set("left").unwrap();
        let worst = axis.iter().map(|&n| (s[n][0] - s[n][2]).abs()).fold(0.0, f64::max);
        assert!(largest > 0.0 && s.iter().flatten().all(|v| v.is_finite()));
        within(&format!("P {what}"), worst / largest, 1e-2);
    };
    for kind in [FlatKind::Quad8, FlatKind::Tri6] {
        let (m, r) = disc(kind);
        check(&format!("{kind:?} disc"), &m, &r);
        let mut flat = rectangle(kind, [0.0, 10.0 * MM], [0.0, 40.0 * MM], [16, 48]);
        let side = flat.edge_sets["right"][..20].to_vec();
        flat.edge_sets.insert("pressed".into(), side);
        let mut m = model(&flat, LAYER_DEGREES, NU);
        held(&mut m, "bottom", 1, 0.0);
        hold_in_section(&mut m);
        m.add_load(Load::pressure("pressed", 100e6)).unwrap();
        let r = solved(&m, &[]);
        check(&format!("{kind:?} bar pressed over a part"), &m, &r);
    }
}

/// Q: the stress in the fillet of a pocket with a ring pressed in, at four sizes of the cells. Told, without a limit.
#[test]
fn q_a_ring_in_a_pocket_with_a_fillet() {
    let force = 10e3;
    for cells in [2, 4, 8, 16] {
        let flat = ring_and_pocket(cells, 0.0);
        let mut m = model(&flat, LAYER_DEGREES, NU);
        held(&mut m, "body.foot", 1, 0.0);
        hold_in_section(&mut m);
        let top = PI * (20.0f64.powi(2) - 12.0f64.powi(2)) * MM * MM;
        m.add_load(Load::traction("ring.top", [0.0, -force / top, 0.0]))
            .unwrap();
        let (penalty, options) = contact_options(&m, "ring.side", false);
        let pairs = [
            ContactPair::new("ring.side", Target::Surface("body.side".into()), penalty).offset(-0.02 * MM),
            ContactPair::new("ring.bottom", Target::Surface("body.floor".into()), penalty).offset(-1e-8),
        ];
        let r = contact::solve(&m, &[], &[], &pairs, &options).unwrap();
        let s = stress(&m, &r.result);
        let fillet = m.mesh().node_set("body.fillet").unwrap();
        let largest = |of: &dyn Fn(&[f64; 6]) -> f64| fillet.iter().map(|&n| of(&s[n])).fold(0.0, f64::max);
        let (mises, first) = (
            largest(&|s| von_mises(s)),
            largest(&|s| principal(s).values.into_iter().fold(0.0, f64::max)),
        );
        let whole = m.mesh().half_section().unwrap().factor();
        let of = |pair: usize| whole * r.nodes.iter().filter(|n| n.pair == pair).map(|n| n.force).sum::<f64>();
        println!(
            "Q cells of 1/{cells} of the radius, {} nodes: von Mises {:.2} MPa, first principal {:.2} MPa, side {:.1} N, floor {:.1} N",
            flat.nodes.len(),
            mises / 1e6,
            first / 1e6,
            of(0),
            of(1)
        );
        assert!(s.iter().flatten().all(|v| v.is_finite()) && mises > 0.0 && of(0) > 0.0 && of(1) > 0.0);
    }
}

/// D2, D3: what a flat mesh may not be.
#[test]
fn k_flat_meshes_that_are_refused() {
    let good = rectangle(FlatKind::Quad4, [0.0, 1.0], [0.0, 1.0], [2, 2]);
    let refusal = |m: &FlatMesh, axis: usize| m.turned(axis, LAYER_DEGREES).unwrap_err().to_string();
    assert!(good.turned(1, LAYER_DEGREES).is_ok());
    assert!(refusal(&good, 2).contains("not in the section"));
    let mut m = good.clone();
    m.nodes[0][0] = -0.1;
    assert!(refusal(&m, 1).contains("negative radius"));
    let mut m = good.clone();
    m.nodes.push([0.5, 0.5, 0.0]);
    assert!(refusal(&m, 1).contains("belongs to no element"));
    let mut m = good.clone();
    m.nodes[0][0] = f64::NAN;
    assert!(m.turned(1, LAYER_DEGREES).is_err());
    let mut m = good.clone();
    let mid = m.nodes.len();
    m.nodes.extend([
        [1.5, 0.0, 0.0],
        [1.25, 0.0, 0.0],
        [1.25, 0.25, 0.0],
        [1.0, 0.25, 0.0],
        [1.5, 0.5, 0.0],
    ]);
    let corner = good.nodes.iter().position(|p| p[0] == 1.0 && p[1] == 0.0).unwrap();
    m.blocks
        .push((FlatKind::Tri6, vec![corner, mid, mid + 4, mid + 1, mid + 2, mid + 3]));
    assert!(refusal(&m, 1).contains("linear and a quadratic"));
    // a clockwise element is turned over, not refused
    let mut m = good.clone();
    m.blocks[0].1[..4].reverse();
    assert!(m.turned(1, LAYER_DEGREES).is_ok());
}
