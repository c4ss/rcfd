//! F-1823 (ADR 1879, part 2): holds by the mean of a set, by library calls. A free ring under a balanced load (A), a moment
//! and a force that the hold bears (B), the helper spring of the factorisation (C), condensed bodies (D), the row by itself
//! (E), a ring in a seat that grows and moves (F), and the refusals of the library (K).

use rcfd_core::vec3::{add, cross, dot, norm, sub, Vec3};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::contact::condense::Condense;
use rcfd_fem::contact::friction::{solve_stages, Stage};
use rcfd_fem::contact::holds::{HoldOf, HoldSet, MeanHold};
use rcfd_fem::contact::{solve, ContactOptions, ContactPair, ContactResult, Target};
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

const YOUNG: f64 = 2.0e11;
const EXPANSION: f64 = 1.2e-5;
/// The centre of the rings.
const CENTRE: Vec3 = [0.7, -0.4, 0.2];
const MIDDLE: f64 = 0.03;
const HEIGHT: f64 = 0.01;
const MU: f64 = 0.15;
const OVERLAP: f64 = 1.0e-5;

fn at_most(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:.0e})");
    // not met by a value that is no number
    assert!(value <= limit, "{what}: {value:e} above {limit:e}");
}

/// The larger of two; a value that is no number stays.
fn worse(m: f64, v: f64) -> f64 {
    if m.is_nan() || v <= m {
        m
    } else {
        v
    }
}

/// A ring of bricks about the z axis through [`CENTRE`], with the surfaces `inner`, `outer`, `low`, `high` and the set `all`.
/// The cells round it have uneven lengths with `uneven`.
fn ring(radii: [f64; 2], n: [usize; 3], uneven: f64) -> SolidMesh {
    let [nr, nt, nz] = n;
    let index = |i: usize, j: usize, k: usize| i + (nr + 1) * (j % nt + nt * k);
    let mut nodes = Vec::new();
    for k in 0..=nz {
        for j in 0..nt {
            let t = 2.0 * PI * j as f64 / nt as f64;
            let t = t + uneven * t.sin();
            for i in 0..=nr {
                let r = radii[0] + (radii[1] - radii[0]) * i as f64 / nr as f64;
                let z = HEIGHT * (k as f64 / nz as f64 - 0.5);
                nodes.push(add(CENTRE, [r * t.cos(), r * t.sin(), z]));
            }
        }
    }
    let mut cells = Vec::new();
    for k in 0..nz {
        for j in 0..nt {
            for i in 0..nr {
                for l in [k, k + 1] {
                    cells.extend([
                        index(i, j, l),
                        index(i + 1, j, l),
                        index(i + 1, j + 1, l),
                        index(i, j + 1, l),
                    ]);
                }
            }
        }
    }
    let count = nr * nt * nz;
    let mut m = SolidMesh::new(nodes.clone()).unwrap();
    m.add_block(ElementKind::Hex8, cells).unwrap();
    m.add_element_set("all", (0..count).collect()).unwrap();
    let radius = |v: usize| {
        let d = sub(nodes[v], CENTRE);
        d[0].hypot(d[1])
    };
    let height = |v: usize| nodes[v][2] - CENTRE[2];
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    type On<'a> = (&'a str, Box<dyn Fn(usize) -> bool + 'a>);
    let sets: [On; 4] = [
        ("inner", Box::new(|v| near(radius(v), radii[0]))),
        ("outer", Box::new(|v| near(radius(v), radii[1]))),
        ("low", Box::new(|v| near(height(v), -0.5 * HEIGHT))),
        ("high", Box::new(|v| near(height(v), 0.5 * HEIGHT))),
    ];
    for (name, on) in &sets {
        let faces = (0..count).flat_map(|element| (0..6).map(move |face| FaceRef { element, face }));
        let own: Vec<FaceRef> = faces.filter(|&f| m.face_nodes(f).iter().all(|&v| on(v))).collect();
        m.add_surface_set(name, own).unwrap();
    }
    m
}

fn elastic(mesh: SolidMesh) -> SolidModel {
    let mut model = SolidModel::new(mesh);
    let steel = Material::isotropic_elastic(YOUNG, 0.3, 7800.0, EXPANSION).unwrap();
    model.add_material("all", steel).unwrap();
    model
}

fn all() -> HoldSet {
    HoldSet::Elements("all".into())
}

fn axis(c: usize) -> Vec3 {
    let mut e = [0.0; 3];
    e[c] = 1.0;
    e
}

/// The six holds of a body in space.
fn six(set: &HoldSet) -> Vec<MeanHold> {
    let of = |c: usize| [HoldOf::Displacement(axis(c)), HoldOf::Rotation(axis(c))];
    (0..3).flat_map(of).map(|o| MeanHold::new(o, set.clone())).collect()
}

fn free_ring(loads: Vec<Load>, holds: Vec<MeanHold>) -> ContactResult {
    let mut model = elastic(ring([0.02, MIDDLE], [2, 24, 2], 0.2));
    for l in loads {
        model.add_load(l).unwrap();
    }
    solve(&model, &[], &[], &[], &ContactOptions::new(1, 0.0).holds(holds)).unwrap()
}

/// Forces round the outer surface whose moment about the axis is `moment`, and whose sum is 0.
fn torque(mesh: &SolidMesh, moment: f64) -> Load {
    let nodes = mesh.surface_set_nodes("outer").unwrap();
    // equal and opposite pairs: the mesh is uneven, so each node has its own arm
    let arms: f64 = nodes.iter().map(|&v| norm(flat(mesh, v)).powi(2)).sum();
    let mean = nodes.iter().fold([0.0; 3], |s, &v| add(s, flat(mesh, v)));
    let mean = mean.map(|s| s / nodes.len() as f64);
    let square = nodes.len() as f64 * dot(mean, mean);
    let one = |&v: &usize| {
        let f = cross(axis(2), sub(flat(mesh, v), mean));
        (v, f.map(|c| c * moment / (arms - square)))
    };
    Load::nodal_forces(nodes.iter().map(one).collect())
}

fn flat(mesh: &SolidMesh, v: usize) -> Vec3 {
    let d = sub(mesh.nodes()[v], CENTRE);
    [d[0], d[1], 0.0]
}

/// The largest difference of two fields over the largest value of the first.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    let most = a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let off = a.iter().zip(b).fold(0.0f64, |m, (a, b)| worse(m, (a - b).abs()));
    off / most
}

/// A: a pressure on every face of a free ring gives that pressure everywhere.
#[test]
fn a_free_ring_under_a_balanced_load() {
    const P: f64 = 1.0e7;
    let loads = ["inner", "outer", "low", "high"].map(|s| Load::pressure(s, P)).to_vec();
    let r = free_ring(loads.clone(), six(&all()));
    let mut model = elastic(ring([0.02, MIDDLE], [2, 24, 2], 0.2));
    for l in loads {
        model.add_load(l).unwrap();
    }
    let stress = IntegrationPointField::from_result(&model, &r.result).unwrap();
    let off = stress.stress().iter().flat_map(|s| {
        let want = [-P, -P, -P, 0.0, 0.0, 0.0];
        (0..6).map(move |c| (s[c] - want[c]).abs() / P)
    });
    at_most("A stress", off.fold(0.0, worse), 1e-8);
    let area = 2.0 * PI * MIDDLE * HEIGHT;
    for (k, f) in r.holds[0].iter().enumerate() {
        let of = if k % 2 == 0 { P * area } else { P * area * MIDDLE };
        at_most(&format!("A hold {k}"), f.abs() / of, 1e-8);
    }
}

/// B: the holds bear what acts.
#[test]
fn b_the_hold_bears_the_moment_and_the_force() {
    const M: f64 = 25.0;
    const F: f64 = 400.0;
    let mesh = ring([0.02, MIDDLE], [2, 24, 2], 0.2);
    for set in [all(), HoldSet::Surface("inner".into())] {
        let r = free_ring(vec![torque(&mesh, M)], six(&set));
        println!("B moment {:?}", r.holds[0]);
        for (k, f) in r.holds[0].iter().enumerate() {
            let want = if k == 5 { -M } else { 0.0 };
            at_most(&format!("B moment, hold {k}"), (f - want).abs() / M, 1e-8);
        }
        // the force of the same size at each node of the inner surface: its moment about the centroid of the set is not 0
        let inner = mesh.surface_set_nodes("inner").unwrap();
        let each = F / inner.len() as f64;
        let load = Load::nodal_forces(inner.iter().map(|&v| (v, [0.0, each, 0.0])).collect());
        let holds = six(&set);
        let centroid = holds[0].centroid(&elastic(mesh.clone())).unwrap();
        let moment = inner.iter().fold([0.0; 3], |s, &v| {
            add(s, cross(sub(mesh.nodes()[v], centroid), [0.0, each, 0.0]))
        });
        let r = free_ring(vec![load], holds);
        println!("B force {:?}", r.holds[0]);
        let want = [0.0, -moment[0], -F, -moment[1], 0.0, -moment[2]];
        for (k, (f, w)) in r.holds[0].iter().zip(want).enumerate() {
            let of = if k % 2 == 0 { F } else { F * MIDDLE };
            at_most(&format!("B force, hold {k}"), (f - w).abs() / of, 1e-8);
        }
    }
}

/// E: the row by itself on a part of a ring with uneven cells.
#[test]
fn e_the_row_sees_the_turn_and_nothing_else() {
    let mut mesh = ring([0.02, MIDDLE], [2, 24, 2], 0.3);
    mesh.add_element_set("part", (0..17).chain(50..71).collect()).unwrap();
    let nodes = mesh.nodes().to_vec();
    let model = elastic(mesh);
    let n: Vec3 = [0.48, -0.6, 0.64];
    let across = cross(n, axis(0));
    let far = [-30.0, 12.0, 5.0];
    for set in [
        all(),
        HoldSet::Elements("part".into()),
        HoldSet::Surface("outer".into()),
        HoldSet::Surface("low".into()),
    ] {
        let row = MeanHold::new(HoldOf::Rotation(n), set.clone()).row(&model).unwrap();
        // the value of the row for a motion, with what it would be without any of it cancelled
        let seen = |u: &dyn Fn(Vec3) -> Vec3| {
            let terms = || row.iter().map(|&(v, c)| dot(c, u(nodes[v])));
            (terms().sum::<f64>(), terms().map(f64::abs).sum::<f64>())
        };
        let turn = |w: Vec3, at: Vec3| move |x: Vec3| cross(w, sub(x, at)).map(|c| 1e-3 * c);
        let (value, size) = seen(&turn(n, CENTRE));
        at_most(&format!("E {set:?} turn"), (value - 1e-3).abs() / size, 1e-12);
        let (value, size) = seen(&turn(n, far));
        at_most(
            &format!("E {set:?} turn about a far point"),
            (value - 1e-3).abs() / size,
            1e-12,
        );
        let (value, size) = seen(&turn(across, CENTRE));
        at_most(&format!("E {set:?} turn across"), value.abs() / size, 1e-12);
        let (value, size) = seen(&|_| [1e-3, 2e-3, -3e-3]);
        at_most(&format!("E {set:?} shift"), value.abs() / size, 1e-12);
        let (value, size) = seen(&|x| sub(x, far).map(|c| 1e-3 * c));
        at_most(
            &format!("E {set:?} growth about a far point"),
            value.abs() / size,
            1e-12,
        );
        let row = MeanHold::new(HoldOf::Displacement(n), set.clone()).row(&model).unwrap();
        let value: f64 = row.iter().map(|&(_, c)| dot(c, n)).sum();
        at_most(&format!("E {set:?} displacement"), (value - 1.0).abs(), 1e-12);
    }
}

/// A ring in a seat with friction, both heated evenly, the outside of the seat moved as the heat would move it about a far
/// point, and by a shift.
fn pressed(holds: Vec<MeanHold>, condense: Condense, moment: f64) -> (SolidModel, ContactResult) {
    let inner = ring([0.02, MIDDLE], [2, 24, 2], 0.0);
    let seat = ring([MIDDLE, 0.045], [3, 24, 2], 0.0);
    let mesh = assemble_parts(&[("ring", &inner), ("seat", &seat)]).unwrap();
    let mut mesh = mesh;
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    let outside = mesh.surface_set_nodes("seat.outer").unwrap();
    let nodes = mesh.nodes().to_vec();
    let cold = elastic(mesh);
    let mut warm = cold.clone();
    warm.add_load(Load::temperature(vec![80.0; nodes.len()], 0.0)).unwrap();
    if moment != 0.0 {
        let load = torque_of_part(&warm, moment);
        warm.add_load(load).unwrap();
    }
    let far = [-2.0, 1.0, 0.0];
    let moved = |on: f64| -> Vec<Prescribed> {
        let of = |&v: &usize| {
            let d = add(sub(nodes[v], far).map(|c| 80.0 * EXPANSION * c), [3e-5, -2e-5, 1e-5]);
            (0..3).map(move |c| Prescribed::new(v, c, on * d[c]))
        };
        outside.iter().flat_map(of).collect()
    };
    let pair = ContactPair::new(
        "ring.outer",
        Target::Surface("seat.inner".into()),
        100.0 * YOUNG / 0.003,
    )
    .offset(-OVERLAP)
    .friction(MU);
    let stages = [
        Stage::new(&cold, 1).prescribed(moved(0.0)),
        Stage::new(&warm, 2).prescribed(moved(1.0)),
    ];
    let mut options = ContactOptions::new(1, 1e-10)
        .max_augmentations(400)
        .max_cycles(200)
        .small_sliding(true)
        .condense(condense)
        .holds(holds);
    options.newton = options.newton.max_iterations(100);
    let r = solve_stages(&stages, &[pair], &options, None).unwrap();
    println!("holds {:?}, condensation {:?}", r.holds, r.condensation);
    (warm, r)
}

/// A moment on the inner surface of the ring in the seat.
fn torque_of_part(model: &SolidModel, moment: f64) -> Load {
    let nodes = model.mesh().surface_set_nodes("ring.inner").unwrap();
    let arms: f64 = nodes.iter().map(|&v| norm(flat(model.mesh(), v)).powi(2)).sum();
    let one = |&v: &usize| (v, cross(axis(2), flat(model.mesh(), v)).map(|c| c * moment / arms));
    Load::nodal_forces(nodes.iter().map(one).collect())
}

fn relative() -> MeanHold {
    MeanHold::new(HoldOf::Rotation(axis(2)), HoldSet::Elements("ring.all".into()))
        .relative_to(HoldSet::Elements("seat.all".into()))
}

/// The moment that friction can bear, N m.
fn bearable(r: &ContactResult) -> f64 {
    r.steps.last().unwrap().friction.iter().map(|f| f.limit).sum::<f64>() * MIDDLE
}

/// F: growth and a shift of both bodies leave a hold between them without a moment.
#[test]
fn f_growth_and_a_shift_load_no_relative_hold() {
    let (_, r) = pressed(vec![relative()], Condense::Off, 0.0);
    for (k, h) in r.holds.iter().enumerate() {
        at_most(&format!("F step {}", k + 1), h[0].abs() / bearable(&r), 1e-6);
    }
}

/// C: the node and the stiffness of the helper spring leave the result alone.
#[test]
fn c_the_helper_spring_is_taken_out() {
    let mut model = elastic(ring([0.02, MIDDLE], [2, 24, 2], 0.2));
    model.add_load(torque(model.mesh(), 25.0)).unwrap();
    let mesh = model.mesh().clone();
    let free = |node: usize, factor: f64| {
        let mut holds = six(&all());
        holds[5] = holds[5].clone().helper(node, factor);
        solve(&model, &[], &[], &[], &ContactOptions::new(1, 0.0).holds(holds)).unwrap()
    };
    let outer = mesh.surface_set_nodes("outer").unwrap();
    let inner = mesh.surface_set_nodes("inner").unwrap();
    let first = free(outer[3], 1.0);
    for (node, factor) in [(outer[3], 100.0), (inner[20], 1.0), (inner[20], 100.0)] {
        let off = apart(
            first.result.displacement_values(),
            free(node, factor).result.displacement_values(),
        );
        at_most(&format!("C free ring, node {node}, times {factor}"), off, 1e-9);
    }
    // with friction, and a moment that loads the hold
    let (model, first) = pressed(vec![relative()], Condense::Off, 40.0);
    let inner = model.mesh().surface_set_nodes("ring.inner").unwrap();
    for (node, factor) in [(inner[4], 1.0), (inner[4], 100.0), (inner[31], 1.0), (inner[31], 100.0)] {
        let (_, r) = pressed(vec![relative().helper(node, factor)], Condense::Off, 40.0);
        let off = apart(first.result.displacement_values(), r.result.displacement_values());
        at_most(&format!("C pressed ring, node {node}, times {factor}"), off, 1e-9);
    }
}

/// D: condensed bodies, without and with a moment.
#[test]
fn d_condensed_bodies_give_the_same() {
    for moment in [0.0, 40.0] {
        let (_, whole) = pressed(vec![relative()], Condense::Off, moment);
        let (_, r) = pressed(vec![relative()], Condense::On, moment);
        let told = r.condensation.as_ref().unwrap();
        assert!(told.refused.is_none(), "{told:?}");
        let off = apart(whole.result.displacement_values(), r.result.displacement_values());
        at_most(&format!("D {moment} N m: displacement"), off, 1e-7);
        let forces = |r: &ContactResult| r.nodes.iter().map(|s| s.force).collect::<Vec<_>>();
        at_most(
            &format!("D {moment} N m: contact forces"),
            apart(&forces(&whole), &forces(&r)),
            1e-7,
        );
        let holds = (whole.holds.last().unwrap()[0] - r.holds.last().unwrap()[0]).abs();
        at_most(&format!("D {moment} N m: hold"), holds / bearable(&whole), 1e-7);
    }
}

/// K: what the library refuses.
#[test]
fn k_refusals() {
    let model = elastic(ring([0.02, MIDDLE], [2, 24, 2], 0.0));
    let said = |holds: Vec<MeanHold>| {
        let r = solve(&model, &[], &[], &[], &ContactOptions::new(1, 0.0).holds(holds));
        r.expect_err("refused").to_string()
    };
    let m = said(vec![MeanHold::new(HoldOf::Rotation([0.0; 3]), all())]);
    assert!(m.contains("has no length"), "{m}");
    let m = said(vec![MeanHold::new(
        HoldOf::Rotation(axis(2)),
        HoldSet::Elements("none".into()),
    )]);
    assert!(m.contains("none"), "{m}");
    let mut twice = six(&all());
    twice.push(twice[5].clone());
    let m = said(twice);
    assert!(m.contains("two of them say the same"), "{m}");
}
