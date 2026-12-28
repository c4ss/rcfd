//! F-1615 (ADR 1698 and its amendments), part 1: Coulomb friction of the contact solve, by library calls. Closed forms: a
//! block below and past the slip limit, a bar on a floor pulled and let go, a belt on a drum; the coupled tangent against
//! the default; the bits without friction; the refusals.

mod common;

use common::Checks;
use rcfd_core::vec3::{cross, dot, sub, Vec3};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::contact::friction::{solve_stages, FrictionNode, Stage};
use rcfd_fem::contact::{
    solve, ContactOptions, ContactPair, ContactResult, Kinematics, NewtonSolve, QuadraticContactor, Target,
};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

const E: f64 = 2.0e11;

// ------------------------------------------------------------------------------------------------------------ the bodies

/// A block of `n` cells with the corners `at(i, j, k)`, in Hex8 or in six Tet10 a cell.
struct Body {
    nodes: Vec<Vec3>,
    elements: Vec<Vec<usize>>,
    kind: ElementKind,
}

fn volume(x: &[Vec3], a: usize, b: usize, c: usize, d: usize) -> f64 {
    dot(cross(sub(x[b], x[a]), sub(x[c], x[a])), sub(x[d], x[a]))
}

fn body(kind: ElementKind, n: [usize; 3], at: impl Fn(f64, f64, f64) -> Vec3) -> Body {
    // Tet10 takes the middles of the edges, so its grid is twice as fine.
    let f = if kind == ElementKind::Tet10 { 2 } else { 1 };
    let m = n.map(|c| f * c + 1);
    let index = |c: [usize; 3]| c[0] + m[0] * (c[1] + m[1] * c[2]);
    let mut nodes = Vec::new();
    for k in 0..m[2] {
        for j in 0..m[1] {
            for i in 0..m[0] {
                let [x, y, z] = [i, j, k].map(|c| c as f64 / f as f64);
                nodes.push(at(x, y, z));
            }
        }
    }
    let mut elements = Vec::new();
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                let corner = |d: [usize; 3]| [f * (i + d[0]), f * (j + d[1]), f * (k + d[2])];
                if kind == ElementKind::Hex8 {
                    let ring = [[0, 0], [1, 0], [1, 1], [0, 1]];
                    let mut c: Vec<usize> = (0..2)
                        .flat_map(|t| ring.map(|r| index(corner([r[0], r[1], t]))))
                        .collect();
                    if volume(&nodes, c[0], c[1], c[3], c[4]) < 0.0 {
                        c.rotate_left(4);
                    }
                    elements.push(c);
                    continue;
                }
                for path in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                    let mut d = [0; 3];
                    let mut v = vec![corner(d)];
                    for axis in path {
                        d[axis] = 1;
                        v.push(corner(d));
                    }
                    let id: Vec<usize> = v.iter().map(|&c| index(c)).collect();
                    if volume(&nodes, id[0], id[1], id[2], id[3]) < 0.0 {
                        v.swap(1, 2);
                    }
                    let mut c: Vec<usize> = v.iter().map(|&c| index(c)).collect();
                    for [a, b] in [[0, 1], [1, 2], [0, 2], [0, 3], [1, 3], [2, 3]] {
                        c.push(index(std::array::from_fn(|q| (v[a][q] + v[b][q]) / 2)));
                    }
                    elements.push(c);
                }
            }
        }
    }
    Body { nodes, elements, kind }
}

type Place<'a> = &'a dyn Fn(Vec3) -> bool;

/// The mesh of `moving` and `floor`. Each name is a surface set and a node set: the faces whose nodes all satisfy the
/// place, on the moving body (`true`) or the floor. The nodes of the floor are the set `held`, all nodes the set `every`.
fn mesh(moving: Body, floor: Body, sets: &[(&str, bool, Place)]) -> SolidMesh {
    let first = moving.nodes.len();
    let split = moving.elements.len();
    let mut nodes = moving.nodes;
    nodes.extend(&floor.nodes);
    let total = nodes.len();
    let mut out = SolidMesh::new(nodes).unwrap();
    out.add_block(moving.kind, moving.elements.concat()).unwrap();
    let lower: Vec<usize> = floor.elements.concat().iter().map(|v| v + first).collect();
    out.add_block(floor.kind, lower).unwrap();
    out.add_element_set("all", (0..out.n_elements()).collect()).unwrap();
    out.add_node_set("held", (first..total).collect()).unwrap();
    out.add_node_set("every", (0..total).collect()).unwrap();
    for (name, on_moving, place) in sets {
        let mut faces = Vec::new();
        let mut of_faces = Vec::new();
        for element in 0..out.n_elements() {
            if (element < split) != *on_moving {
                continue;
            }
            for face in 0..out.element_kind(element).n_faces() {
                let f = FaceRef { element, face };
                let on = out.face_nodes(f);
                if on.iter().all(|&v| place(out.nodes()[v])) {
                    faces.push(f);
                    of_faces.extend(on);
                }
            }
        }
        of_faces.sort_unstable();
        of_faces.dedup();
        out.add_surface_set(name, faces).unwrap();
        out.add_node_set(name, of_faces).unwrap();
    }
    out
}

/// The model of `mesh` with the floor held, the given values on node sets, and tractions on surface sets.
fn model(mesh: &SolidMesh, nu: f64, values: &[(&str, usize, f64)], tractions: &[(&str, Vec3)]) -> SolidModel {
    let mut m = SolidModel::new(mesh.clone());
    m.add_material("all", Material::isotropic_elastic(E, nu, 1.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("held", c, 0.0)).unwrap();
    }
    for &(set, component, value) in values {
        m.add_constraint(Constraint::displacement(set, component, value))
            .unwrap();
    }
    for &(set, t) in tractions {
        m.add_load(Load::traction(set, t)).unwrap();
    }
    m
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn pair(penalty: f64, mu: f64) -> ContactPair {
    ContactPair::new("foot", Target::Surface("floor".into()), penalty).friction(mu)
}

/// Tight options: updates and iterations enough for the slip front to pass a mesh node by node.
fn options(tolerance: f64) -> ContactOptions {
    let mut newton = NewtonOptions::new(1);
    newton.max_iterations = 400;
    ContactOptions::new(1, tolerance)
        .max_augmentations(400)
        .max_cycles(200)
        .factor(DirectFactor::SupernodalNestedDissection)
        .newton(newton)
}

fn sum(friction: &[FrictionNode], c: usize) -> f64 {
    friction.iter().map(|f| f.force[c]).sum()
}

/// The last step of stage `stage` (1-based).
fn at_end(r: &ContactResult, stage: usize) -> &rcfd_fem::contact::ContactStep {
    r.steps.iter().rev().find(|s| s.stage == stage).expect("a stage")
}

fn say(name: &str, r: &ContactResult) {
    let solves: Vec<&NewtonSolve> = r.steps.iter().flat_map(|s| &s.solves).collect();
    let iterations: usize = solves.iter().map(|s| s.residuals.len() - 1).sum();
    println!(
        "{name}: {} steps, {} solves, {iterations} iterations",
        r.steps.len(),
        solves.len()
    );
}

/// The largest difference of the displacements over the largest displacement.
fn apart(a: &ContactResult, b: &ContactResult) -> f64 {
    let largest = |v: &mut dyn Iterator<Item = f64>| {
        v.fold(
            0.0f64,
            |m, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
        )
    };
    let (x, y) = (&a.end.displacement, &b.end.displacement);
    largest(&mut x.iter().zip(y).map(|(p, q)| p - q)) / largest(&mut y.iter().copied())
}

// ------------------------------------------------------------------------------------------------------------ the block

/// A block of 2 x 2 x 1 on a wider floor; `kind` for both.
fn block(kind: ElementKind) -> SolidMesh {
    let upper = body(kind, [4, 4, 2], |i, j, k| [0.5 * i, 0.5 * j, 0.5 * k]);
    let s = 4.0 / 3.0;
    let lower = body(kind, [3, 3, 1], |i, j, k| [s * i - 1.0, s * j - 1.0, k - 1.0]);
    mesh(
        upper,
        lower,
        &[
            ("foot", true, &|x| near(x[2], 0.0)),
            ("top", true, &|x| near(x[2], 1.0)),
            ("front", true, &|x| near(x[0], 2.0)),
            ("back", true, &|x| near(x[0], 0.0)),
            ("floor", false, &|x| near(x[2], 0.0)),
        ],
    )
}

fn k1(kind: ElementKind, name: &str) {
    let (p, s, mu) = (1.0e6, 1.0e5, 0.3);
    let m = model(
        &block(kind),
        0.0,
        &[],
        &[
            ("top", [s, 0.0, -p]),
            ("front", [0.0, 0.0, s]),
            ("back", [0.0, 0.0, -s]),
        ],
    );
    let o = options(1e-15).quadratic_contactor(QuadraticContactor::Mortar);
    let r = solve(&m, &[], &[], &[pair(10.0 * E, mu)], &o).unwrap();
    say(name, &r);
    let last = r.steps.last().unwrap();
    let (mut off, mut slip): (f64, f64) = (0.0, 0.0);
    assert_eq!(last.friction.len(), r.nodes.len());
    assert!(!r.nodes.is_empty());
    let shear = s / (E / 2.0);
    for (f, n) in last.friction.iter().zip(&r.nodes) {
        assert_eq!(f.node, n.node);
        let t = f.force.map(|v| v / n.area);
        off = off
            .max((t[0] / s + 1.0).abs())
            .max((t[1] / s).abs())
            .max((t[2] / s).abs());
        off = off.max((f.limit / n.area / (mu * p) - 1.0).abs());
        slip = f.slip.iter().fold(slip, |a, v| a.max(v.abs() / shear));
        assert!(off.is_finite() && slip.is_finite());
    }
    let mut c = Checks::new();
    c.at_most(&format!("K1 {name} traction at every node"), off, 1e-6);
    c.at_most(&format!("K1 {name} slip over the shear displacement"), slip, 1e-6);
    c.at_most(
        &format!("K1 {name} sliding nodes"),
        last.friction.iter().filter(|f| f.sliding).count() as f64,
        0.0,
    );
    c.finish();
}

#[test]
fn k1_a_block_below_the_limit_hex8() {
    k1(ElementKind::Hex8, "Hex8");
}

#[test]
fn k1_a_block_below_the_limit_tet10() {
    k1(ElementKind::Tet10, "Tet10");
}

const K2_MU: f64 = 0.3;
const K2_P: f64 = 1.0e6;

/// The block pressed by 4 `K2_P`, then moved to one side and back by its top.
fn k2(o: &ContactOptions, mu: f64) -> ContactResult {
    let mesh = block(ElementKind::Hex8);
    let moved = |d: f64| {
        model(
            &mesh,
            0.3,
            &[("top", 0, d), ("top", 1, 0.0)],
            &[("top", [0.0, 0.0, -K2_P])],
        )
    };
    let (press, there, back) = (moved(0.0), moved(4e-3), moved(-4e-3));
    let stages = [Stage::new(&press, 2), Stage::new(&there, 4), Stage::new(&back, 4)];
    solve_stages(&stages, &[pair(10.0 * E, mu)], o, None).unwrap()
}

#[test]
fn k2_a_block_past_the_limit_there_and_back() {
    let r = k2(&options(1e-15), K2_MU);
    say("K2", &r);
    let grip = K2_MU * 4.0 * K2_P;
    let mut c = Checks::new();
    for (stage, sign) in [(2, -1.0), (3, 1.0)] {
        let friction = &at_end(&r, stage).friction;
        c.at_most(
            &format!("K2 stage {stage} friction force over mu N"),
            (sum(friction, 0) / (sign * grip) - 1.0).abs(),
            1e-6,
        );
        let resting = friction.iter().filter(|f| f.limit > 0.0 && !f.sliding).count();
        c.at_most(&format!("K2 stage {stage} closed nodes at rest"), resting as f64, 0.0);
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ the bar

const R1_MU: f64 = 0.02;
const R1_PRESS: f64 = 1.0e-5;
const R1_LENGTH: f64 = 110.0;

/// Half of a bar of height 2 squeezed between two floors, pulled at its end over a slip length of 100, then let go.
fn r1(o: &ContactOptions) -> ContactResult {
    let bar = body(ElementKind::Hex8, [220, 1, 2], |i, j, k| [0.5 * i, j, 0.5 * k]);
    let floor = body(ElementKind::Hex8, [4, 1, 1], |i, j, k| {
        [30.1 * i - 3.3, 3.0 * j - 1.0, k - 1.0]
    });
    let mesh = mesh(
        bar,
        floor,
        &[
            ("foot", true, &|x| near(x[2], 0.0)),
            ("middle", true, &|x| near(x[2], 1.0)),
            ("sides", true, &|x| near(x[1], 0.0) || near(x[1], 1.0)),
            ("end", true, &|x| near(x[0], R1_LENGTH)),
            ("floor", false, &|x| near(x[2], 0.0)),
        ],
    );
    let pulled = |stress: f64| {
        model(
            &mesh,
            0.0,
            &[("middle", 2, 0.0), ("sides", 1, 0.0)],
            &[("end", [stress, 0.0, 0.0])],
        )
    };
    let pressure = E * R1_PRESS;
    let (free, pull) = (pulled(0.0), pulled(R1_MU * pressure * 100.0));
    let stages = [Stage::new(&free, 1), Stage::new(&pull, 10), Stage::new(&free, 10)];
    let pair = pair(10.0 * E, R1_MU).offset(-R1_PRESS).tangential_penalty(100.0 * E);
    solve_stages(&stages, &[pair], o, None).unwrap()
}

/// The mean of `u_x` over the end face of the bar, by the node weights of a uniform traction.
fn end_displacement(u: &[f64]) -> f64 {
    // The first block's nodes: 221 along x, 2 along y, 3 along z.
    let node = |j: usize, k: usize| 220 + 221 * (j + 2 * k);
    let at = |k: usize| 0.5 * (u[3 * node(0, k)] + u[3 * node(1, k)]);
    0.25 * at(0) + 0.5 * at(1) + 0.25 * at(2)
}

#[test]
fn r1_n1_a_bar_on_a_floor_keeps_half_of_its_stretch() {
    let r = r1(&options(1e-12));
    say("R1", &r);
    let q = R1_MU * E * R1_PRESS;
    let force = 100.0 * q;
    let stretch = force * force / (2.0 * E * q);
    let pulled = end_displacement(&at_end(&r, 2).displacement);
    let left = end_displacement(&at_end(&r, 3).displacement);
    let mut c = Checks::new();
    c.at_most(
        "R1 end displacement after pulling",
        (pulled / stretch - 1.0).abs(),
        1e-3,
    );
    c.at_most(
        "R1 end displacement after release",
        (left / (stretch / 2.0) - 1.0).abs(),
        1e-3,
    );
    c.at_least("N1 without the release", (pulled / (stretch / 2.0) - 1.0).abs(), 1e-2);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ the belt

#[test]
fn t1_a_belt_on_a_quarter_drum() {
    const CELLS: usize = 90;
    let (mu, thickness, width, stress) = (0.3, 1e-3, 0.05, 1e-5 * E);
    let turn = PI / 2.0 / CELLS as f64;
    let polar = |r: f64, a: f64, y: f64| [r * a.cos(), y, r * a.sin()];
    let strip = body(ElementKind::Hex8, [CELLS, 1, 1], |i, j, k| {
        polar(1.0 + thickness * k, turn * i, width * j)
    });
    // A facet of the drum touches the circle at each node of the belt, so its normal there is the radius.
    let outer = 1.0 / (0.5 * turn).cos();
    let drum = body(ElementKind::Hex8, [CELLS + 1, 1, 1], |i, j, k| {
        polar(
            if k == 0.0 { 0.9 } else { outer },
            turn * (i - 0.5),
            2.0 * width * j - 0.5 * width,
        )
    });
    let radius = |x: Vec3| x[0].hypot(x[2]);
    let mesh = mesh(
        strip,
        drum,
        &[
            ("foot", true, &|x| near(radius(x), 1.0)),
            ("sides", true, &|x| near(x[1], 0.0) || near(x[1], width)),
            ("slack", true, &|x| near(x[2], 0.0)),
            ("taut", true, &|x| near(x[0], 0.0)),
            ("floor", false, &|x| near(radius(x), outer)),
        ],
    );
    let belt = model(
        &mesh,
        0.0,
        &[("sides", 1, 0.0)],
        &[("slack", [0.0, 0.0, -stress])],
    );
    // The end turns about the axis of the drum as it is drawn: a value for the whole end face alike would bend the belt
    // there and lift it off.
    let turned = |angle: f64| -> Vec<Prescribed> {
        let end = mesh.node_set("taut").unwrap().iter();
        end.map(|&v| Prescribed::new(v, 0, -angle * radius(mesh.nodes()[v])))
            .collect()
    };
    let stages = [
        Stage::new(&belt, 1).prescribed(turned(0.0)),
        Stage::new(&belt, 4).prescribed(turned(4e-3)),
    ];
    // The thin belt moves 4e-3 as a whole: rounding leaves up to 2e-9 of its forces.
    let mut o = options(1e-13);
    o.newton.residual_tolerance = 1e-8;
    let r = solve_stages(&stages, &[pair(10.0 * E, mu)], &o, None).unwrap();
    say("T1", &r);
    let last = r.steps.last().unwrap();
    let taut: f64 = mesh
        .node_set("taut")
        .unwrap()
        .iter()
        .map(|&v| -last.reactions[3 * v])
        .sum();
    let ratio = taut / (stress * thickness * width);
    let form = (mu * PI / 2.0).exp();
    println!("T1 T2/T1 {ratio:.9} closed form {form:.9}");
    let mut c = Checks::new();
    c.at_most("T1 T2/T1", (ratio / form - 1.0).abs(), 1e-3);
    let resting = last.friction.iter().filter(|f| !f.sliding).count();
    c.at_most("T1 nodes at rest", resting as f64, 0.0);
    c.finish();
}

// ------------------------------------------------------------------------------------------- the tangent, the bits, errors

#[test]
fn u1_the_coupled_tangent_gives_the_same_displacements() {
    let mut c = Checks::new();
    let o = options(1e-15);
    let (held, coupled) = (k2(&o, K2_MU), k2(&o.clone().coupled_friction(true), K2_MU));
    say("U1 K2 coupled", &coupled);
    c.at_most("U1 K2 displacements", apart(&coupled, &held), 1e-8);
    let o = options(1e-12);
    let (held, coupled) = (r1(&o), r1(&o.clone().coupled_friction(true)));
    say("U1 R1 coupled", &coupled);
    c.at_most("U1 R1 displacements", apart(&coupled, &held), 1e-8);
    c.finish();
}

#[test]
fn d1_without_friction_and_in_one_stage_the_bits_stay() {
    let mesh = block(ElementKind::Hex8);
    let m = model(
        &mesh,
        0.3,
        &[("top", 0, 1e-6), ("top", 1, 0.0)],
        &[("top", [0.0, 0.0, -K2_P])],
    );
    let o = ContactOptions::new(3, 1e-12);
    let plain = ContactPair::new("foot", Target::Surface("floor".into()), 10.0 * E);
    let want = solve(&m, &[], &[], std::slice::from_ref(&plain), &o).unwrap();
    let same = |r: &ContactResult| {
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        bits(&r.end.displacement) == bits(&want.end.displacement) && r.steps == want.steps
    };
    let none = plain.clone().friction(0.0).tangential_penalty(3.0 * E);
    let mut c = Checks::new();
    let coupled = o.clone().coupled_friction(true);
    let r = solve(&m, &[], &[], std::slice::from_ref(&none), &coupled).unwrap();
    c.at_most("D1 friction 0 differs", f64::from(!same(&r)), 0.0);
    let r = solve_stages(&[Stage::new(&m, 3)], &[plain], &o, None).unwrap();
    c.at_most("D1 one stage differs", f64::from(!same(&r)), 0.0);
    c.finish();
}

#[test]
fn a_path_cut_in_two_goes_on_from_its_end() {
    let mesh = block(ElementKind::Hex8);
    let moved = |d: f64| {
        model(
            &mesh,
            0.3,
            &[("top", 0, d), ("top", 1, 0.0)],
            &[("top", [0.0, 0.0, -K2_P])],
        )
    };
    let (press, there) = (moved(0.0), moved(4e-3));
    let (first, second) = (Stage::new(&press, 2), Stage::new(&there, 4));
    let (o, p) = (options(1e-15), [pair(10.0 * E, K2_MU)]);
    let whole = solve_stages(&[first.clone(), second.clone()], &p, &o, None).unwrap();
    let half = solve_stages(&[first], &p, &o, None).unwrap();
    let rest = solve_stages(&[second], &p, &o, Some(&half.end)).unwrap();
    let mut c = Checks::new();
    c.at_most("L0 displacements of the cut path", apart(&rest, &whole), 1e-8);
    c.finish();
}

#[test]
fn x0_refusals_of_the_library() {
    let mesh = block(ElementKind::Hex8);
    let m = model(&mesh, 0.3, &[("top", 0, 0.0)], &[("top", [0.0, 0.0, -K2_P])]);
    let other = model(&mesh, 0.3, &[("top", 1, 0.0)], &[]);
    let o = ContactOptions::new(1, 1e-12);
    let plane = Target::RigidPlane {
        point: [0.0; 3],
        normal: [0.0, 0.0, 1.0],
    };
    let good = pair(E, 0.2);
    let one = |p: ContactPair, o: &ContactOptions| solve(&m, &[], &[], &[p], o).map(|_| ());
    let path = |s: &[Stage], o: &ContactOptions| solve_stages(s, std::slice::from_ref(&good), o, None).map(|_| ());
    let rows = [
        ("friction", one(pair(E, -0.1), &o)),
        ("friction", one(pair(E, f64::NAN), &o)),
        ("tangential_penalty", one(good.clone().tangential_penalty(0.0), &o)),
        ("friction", one(ContactPair::new("foot", plane, E).friction(0.2), &o)),
        (
            "friction",
            one(good.clone(), &o.clone().kinematics(Kinematics::TotalLagrangian)),
        ),
        ("max_augmentations", one(good.clone(), &o.clone().max_augmentations(0))),
        ("no stage", path(&[], &o)),
        ("0 load steps", path(&[Stage::new(&m, 0)], &o)),
        (
            "other constrained unknowns",
            path(&[Stage::new(&m, 1), Stage::new(&other, 1)], &o),
        ),
    ];
    let mut missed = 0;
    for (word, r) in rows {
        let said = r.err().map(|e| e.to_string());
        let ok = said.as_ref().is_some_and(|s| s.contains(word));
        println!("X0 {word}: {} {said:?}", if ok { "met" } else { "MISSED" });
        missed += usize::from(!ok);
    }
    assert_eq!(missed, 0);
}
