//! F-1787 (ADR 1843): solids of revolution in a half section against exact answers, against the same body as a quarter in
//! 3D, and at two angles of the layer. The checks have the letters of the ADR; its limits are the constants here.

use rcfd_core::vec3::Vec3;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::contact::friction::{solve_stages, Stage};
use rcfd_fem::contact::{self, ContactOptions, ContactPair, ContactResult, QuadraticContactor, Target};
use rcfd_fem::half_section::{hold_in_section, FlatKind, FlatMesh, LAYER_DEGREES};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::recover::{nodal_average, principal, von_mises, IntegrationPointField};
use rcfd_fem::solve::{solve_static_report, DirectFactor, StaticOptions, StaticSolver};
use rcfd_fem::tie::{tie, TieMethod, TieOptions};
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel, SolidResult};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI};

const E: f64 = 200e9;
const NU: f64 = 0.3;
const RHO: f64 = 7800.0;
const MM: f64 = 1e-3;
const KINDS: [FlatKind; 4] = [FlatKind::Quad4, FlatKind::Tri3, FlatKind::Quad8, FlatKind::Tri6];

/// `value <= limit`, which a value that is no number fails.
fn within(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:.1e})");
    assert!(value <= limit, "{what}: {value:e} is not within {limit:e}");
}

/// A block of `n[0]` by `n[1]` cells over the unit square, placed by `place`. Of the cell (i, j) `split` says whether it is
/// two triangles. Edge and node sets: left (s = 0), right, bottom (t = 0), top.
fn block(
    n: [usize; 2],
    quadratic: bool,
    split: impl Fn(usize, usize) -> bool,
    place: impl Fn(f64, f64) -> [f64; 2],
) -> FlatMesh {
    let mut m = FlatMesh::default();
    let mut at: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let (mut quads, mut triangles) = (Vec::new(), Vec::new());
    for j in 0..n[1] {
        for i in 0..n[0] {
            let mut node = |a: usize, b: usize| {
                let key = (2 * i + a, 2 * j + b);
                *at.entry(key).or_insert_with(|| {
                    let [x, y] = place(key.0 as f64 / (2 * n[0]) as f64, key.1 as f64 / (2 * n[1]) as f64);
                    m.nodes.push([x, y, 0.0]);
                    m.nodes.len() - 1
                })
            };
            if split(i, j) {
                triangles.extend([node(0, 0), node(2, 0), node(2, 2)]);
                if quadratic {
                    triangles.extend([node(1, 0), node(2, 1), node(1, 1)]);
                }
                triangles.extend([node(0, 0), node(2, 2), node(0, 2)]);
                if quadratic {
                    triangles.extend([node(1, 1), node(1, 2), node(0, 1)]);
                }
            } else {
                quads.extend([node(0, 0), node(2, 0), node(2, 2), node(0, 2)]);
                if quadratic {
                    quads.extend([node(1, 0), node(2, 1), node(1, 2), node(0, 1)]);
                }
            }
        }
    }
    let kinds = if quadratic {
        [FlatKind::Quad8, FlatKind::Tri6]
    } else {
        [FlatKind::Quad4, FlatKind::Tri3]
    };
    m.blocks = kinds
        .into_iter()
        .zip([quads, triangles])
        .filter(|(_, l)| !l.is_empty())
        .collect();
    let (right, top) = (2 * n[0], 2 * n[1]);
    for (name, along, other) in [("left", 1, 0), ("right", 1, right), ("bottom", 0, 0), ("top", 0, top)] {
        let on = |k: usize| if along == 1 { (other, k) } else { (k, other) };
        let edges = (0..n[along]).map(|k| [at[&on(2 * k)], at[&on(2 * k + 2)]]).collect();
        m.edge_sets.insert(name.into(), edges);
        let nodes = (0..=2 * n[along]).filter_map(|k| at.get(&on(k)).copied()).collect();
        m.node_sets.insert(name.into(), nodes);
    }
    m.element_sets.insert("all".into(), (0..m.n_elements()).collect());
    m
}

/// The rectangle from `r[0]` to `r[1]` and from `z[0]` to `z[1]`, in elements of `kind`.
fn rectangle(kind: FlatKind, r: [f64; 2], z: [f64; 2], n: [usize; 2]) -> FlatMesh {
    let triangles = kind.corners() == 3;
    block(
        n,
        kind.quadratic(),
        |_, _| triangles,
        |s, t| [r[0] + s * (r[1] - r[0]), z[0] + t * (z[1] - z[0])],
    )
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
                    let x = m.mesh().nodes()[n];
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

/// B: a tube under pressure.
#[test]
fn b_a_tube_under_pressure() {
    let (a, b, p) = (10.0 * MM, 20.0 * MM, 10e6);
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
            within(&format!("B {kind:?} {what}"), e, limit);
        }
        // the stress is that in the section: no shear round the axis is left from the turn of the layer
        let s = stress(&m, &r);
        let largest = s.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
        let round = s.iter().flat_map(|s| [s[4], s[5]]).map(f64::abs);
        let round = round.fold(0.0, |a, v| if v <= a { a } else { v });
        within(&format!("B {kind:?} shear round the axis"), round / largest, 1e-6);
    }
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
    let (a, b, c, h) = (10.0 * MM, 20.0 * MM, 40.0 * MM, HEIGHT);
    let n = if kind.quadratic() { 1 } else { 3 };
    let inner = rectangle(kind, [a, b], [0.0, h], [6 * n, 18 * n]);
    let outer = rectangle(kind, [b, c], [0.0, h], [7 * n, 15 * n]);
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

/// C: the pressure of a press fit.
#[test]
fn c_the_pressure_of_a_press_fit() {
    for kind in KINDS {
        let (m, pair, options) = press_fit(kind, LAYER_DEGREES, NU, OVERLAP, 0.0, 0.0);
        let r = contact::solve(&m, &[], &[], std::slice::from_ref(&pair), &options).unwrap();
        let limit = if kind.quadratic() { 3e-3 } else { 1e-2 };
        // away from the free end by the thickness of the inner wall
        let p = pressures(&m, &pair, &options, &r);
        let inner = |n: usize| m.mesh().nodes()[n][1] <= HEIGHT - 10.0 * MM + 1e-9;
        let (near, far): (Vec<_>, Vec<_>) = p.iter().partition(|(n, _)| !inner(*n));
        let at_end = error(near.iter().map(|(_, p)| (*p, EXACT)));
        println!("C {kind:?} at the nodes near the free end: {at_end:.3e} (told)");
        let at_nodes = error(far.iter().map(|(_, p)| (*p, EXACT)));
        within(&format!("C {kind:?} at each node"), at_nodes, limit);
        let mean = normal_force(&m, &r) / (2.0 * PI * 20.0 * MM * HEIGHT);
        within(&format!("C {kind:?} mean"), (mean / EXACT - 1.0).abs(), limit);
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

/// The flat quadrilaterals of 4 nodes turned by 90 degrees in `bricks` steps; faces over every edge set, and the two planes
/// of the quarter as the node sets `plane_x` (x = 0) and `plane_z` (z = 0).
fn quarter(flat: &FlatMesh, bricks: usize) -> SolidMesh {
    let n = flat.nodes.len();
    let mut nodes = Vec::with_capacity(n * (bricks + 1));
    for k in 0..=bricks {
        let (sin, cos) = (k as f64 / bricks as f64 * FRAC_PI_2).sin_cos();
        let cos = if k == bricks { 0.0 } else { cos };
        nodes.extend(flat.nodes.iter().map(|p| [p[0] * cos, p[1], p[0] * sin]));
    }
    let mut list = Vec::new();
    let mut of_edge: BTreeMap<[usize; 2], (usize, usize)> = BTreeMap::new();
    let mut e = 0;
    for (kind, own) in &flat.blocks {
        assert_eq!(*kind, FlatKind::Quad4);
        for q in own.chunks(4) {
            for i in 0..4 {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                // face 2 + i of a brick stands on its edge i
                of_edge.insert([a.min(b), a.max(b)], (e, 2 + i));
            }
            e += 1;
            list.push(q.to_vec());
        }
    }
    let mut all = Vec::new();
    for k in 0..bricks {
        for q in &list {
            all.extend(q.iter().map(|a| a + k * n));
            all.extend(q.iter().map(|a| a + (k + 1) * n));
        }
    }
    let mut m = SolidMesh::new(nodes).unwrap();
    m.add_block(ElementKind::Hex8, all).unwrap();
    for (name, edges) in &flat.edge_sets {
        let faces = (0..bricks).flat_map(|k| edges.iter().map(move |&[a, b]| (k, [a.min(b), a.max(b)])));
        let faces = faces.map(|(k, edge)| {
            let (element, face) = of_edge[&edge];
            FaceRef {
                element: element + k * list.len(),
                face,
            }
        });
        m.add_surface_set(name, faces.collect()).unwrap();
    }
    for (name, own) in &flat.node_sets {
        let of_all = (0..=bricks).flat_map(|k| own.iter().map(move |a| a + k * n)).collect();
        m.add_node_set(name, of_all).unwrap();
    }
    m.add_node_set("plane_z", (0..n).collect()).unwrap();
    m.add_node_set("plane_x", (bricks * n..(bricks + 1) * n).collect())
        .unwrap();
    m.add_element_set("everything", (0..bricks * list.len()).collect())
        .unwrap();
    m
}

/// What F compares: the largest contact pressure, the largest von Mises stress and the axial travel of the cone's top.
fn seat_values(m: &SolidModel, pair: &ContactPair, options: &ContactOptions) -> [f64; 3] {
    let r = contact::solve(m, &[], &[], std::slice::from_ref(pair), options).unwrap();
    let set = contact::ContactSet::new(m, std::slice::from_ref(pair), options).unwrap();
    let p = set.nodal_pressures(&r.nodes).unwrap();
    let field = IntegrationPointField::from_result(m, &r.result).unwrap();
    let nodal = nodal_average(m, &field, field.stress(), None).unwrap();
    let top = m.mesh().node_set("cone.top").unwrap();
    let travel = top.iter().map(|&n| r.result.displacement(n)[1]).sum::<f64>() / top.len() as f64;
    [
        p.into_iter().fold(0.0, f64::max),
        nodal.iter().flatten().map(von_mises).fold(0.0, f64::max),
        travel,
    ]
}

/// F: a seat at 45 degrees under a given axial force, against the same section as a quarter in 3D.
#[test]
fn f_a_cone_in_its_seat_against_a_quarter_in_3d() {
    let force = 20e3;
    let flat = cone_and_seat(FlatKind::Quad4, 0.0);
    let top = PI * (12.0f64.powi(2) - 4.0f64.powi(2)) * MM * MM;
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
    let (penalty, options) = contact_options(&half, "cone.right", false);
    let found = seat_values(&half, &pair(penalty), &options);
    let [coarse, fine] = [12, 24].map(|bricks| {
        let mut m = SolidModel::new(quarter(&flat, bricks));
        m.add_material("everything", steel(NU)).unwrap();
        held(&mut m, "plane_x", 0, 0.0);
        held(&mut m, "plane_z", 2, 0.0);
        load(&mut m);
        seat_values(&m, &pair(penalty), &options)
    });
    for (k, what) in ["largest pressure", "largest von Mises", "travel"].iter().enumerate() {
        let limit = fine[k] + (fine[k] - coarse[k]) / 3.0;
        println!(
            "F {what}: 12 bricks {:e}, 24 bricks {:e}, limit {limit:e}, half section {:e}",
            coarse[k], fine[k], found[k]
        );
        within(&format!("F {what}"), (found[k] / limit - 1.0).abs(), 1e-2);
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
    assert!(last.friction.iter().all(|f| f.sliding), "a point of the joint sticks");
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
    closed: Vec<usize>,
    normal: f64,
    friction: f64,
}

fn at_angle(m: &SolidModel, pair: &ContactPair, options: &ContactOptions, r: &ContactResult) -> AtAngle {
    let n = m.mesh().half_section().unwrap().nodes();
    let own = || r.nodes.iter().filter(move |c| c.node < n);
    AtAngle {
        pressure: pressures(m, pair, options, r),
        gaps: own()
            .filter(|c| c.force == 0.0)
            .map(|c| (c.node, c.gap.expect("in reach")))
            .collect(),
        closed: own().filter(|c| c.force > 0.0).map(|c| c.node).collect(),
        normal: normal_force(m, r),
        friction: if pair.friction > 0.0 { friction_force(m, r) } else { 0.0 },
    }
}

fn same_at_both(what: &str, [thin, thick]: [AtAngle; 2]) {
    assert_eq!(thin.closed, thick.closed, "{what}: other nodes are closed");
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
    for kind in KINDS {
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
            held(&mut m, "cone.top", 1, -0.004 * MM);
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

/// The edges of the set `from` whose two ends `keep` takes, as the set `name`.
fn part_of_edge(m: &mut FlatMesh, from: &str, name: &str, keep: impl Fn(Vec3) -> bool) {
    let edges = m.edge_sets[from].iter().copied();
    let edges: Vec<[usize; 2]> = edges.filter(|e| e.iter().all(|&n| keep(m.nodes[n]))).collect();
    assert!(!edges.is_empty(), "{name} is empty");
    m.edge_sets.insert(name.into(), edges);
    let nodes = m.node_sets[from]
        .iter()
        .copied()
        .filter(|&n| keep(m.nodes[n]))
        .collect();
    m.node_sets.insert(name.into(), nodes);
}

/// A ring with a chamfer and the block with its pocket, lengths in mm; `cells` along the radius of the fillet.
fn ring_and_pocket(cells: usize) -> FlatMesh {
    let size = 2.0 / cells as f64;
    let count = |length: f64| (length / size).round() as usize;
    let ring = |s: f64, t: f64| {
        let z = 10.0 * t;
        [(12.0 + s * (5.0 + z.min(3.0))) * MM, (z - 10.0) * MM]
    };
    let mut ring = block([count(6.0), count(10.0)], true, |_, _| false, ring);
    let low = |y: f64| y < -10.0 * MM + 1e-9;
    part_of_edge(&mut ring, "right", "side", |p| p[0] > 20.0 * MM - 1e-9);
    // along the pocket: its floor, the fillet and its side; then out into the block, with growing cells
    let (floor, arc, side) = (count(18.0), 2 * cells, count(8.0));
    let along = floor + arc + side;
    let (growth, mut layers, mut depth) = (1.25f64, 0, 0.0);
    while depth < 20.0 {
        depth += size * growth.powi(layers);
        layers += 1;
    }
    let pocket = move |s: f64, t: f64| {
        let k = s * along as f64;
        let (inner, outer) = if k <= floor as f64 {
            let x = 18.0 * k / floor as f64;
            ([x, -10.0], [x, -30.0])
        } else if k <= (floor + arc) as f64 {
            let w = (k - floor as f64) / arc as f64;
            let (sin, cos) = (w * FRAC_PI_2).sin_cos();
            let outer = if w <= 0.5 {
                [18.0 + 44.0 * w, -30.0]
            } else {
                [40.0, -30.0 + 44.0 * (w - 0.5)]
            };
            ([18.0 + 2.0 * sin, -8.0 - 2.0 * cos], outer)
        } else {
            let y = -8.0 + 8.0 * (k - (floor + arc) as f64) / side as f64;
            ([20.0, y], [40.0, y])
        };
        let n = layers as f64;
        let t = (growth.powf(n * t) - 1.0) / (growth.powf(n) - 1.0);
        [0, 1].map(|c| ((1.0 - t) * inner[c] + t * outer[c]) * MM)
    };
    let mut body = block([along, layers as usize], true, |_, _| false, pocket);
    part_of_edge(&mut body, "bottom", "floor", |p| low(p[1]) && p[0] < 18.0 * MM + 1e-9);
    part_of_edge(&mut body, "bottom", "side", |p| p[0] > 20.0 * MM - 1e-9);
    let fillet = |p: Vec3| p[0] > 18.0 * MM - 1e-9 && p[1] < -8.0 * MM + 1e-9;
    part_of_edge(&mut body, "bottom", "fillet", fillet);
    part_of_edge(&mut body, "top", "foot", |p| p[1] < -30.0 * MM + 1e-9);
    FlatMesh::assembled(&[("ring", ring), ("body", body)])
}

/// Q: the stress in the fillet of a pocket with a ring pressed in, at three sizes of the cells. Told, without a limit.
#[test]
fn q_a_ring_in_a_pocket_with_a_fillet() {
    let force = 10e3;
    for cells in [2, 4, 8] {
        let flat = ring_and_pocket(cells);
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
