//! ADR 1353, F-1268: the steady and transient solvers and the sliding, periodic sliding, layering, smoothing and compressible
//! moving meshes give the same result however the mesh numbers its points and wherever the loops of its faces start, with the
//! opt-ins `SimpleSettings::rounded_symmetry`, `PimpleSettings::set_independent_of_numbering`,
//! `MovingMesh::set_independent_of_numbering` and `CompressibleSolver::edge_cut`. Rows S1, T1, TF1, P1, Q1, L1, M1, C1, their
//! controls X1 to X3, L0 and G, with the limits registered before this file existed, and V1 of amendment 6. The renumbering is that of
//! `sliding_point_numbering_f1044.rs` of rcfd-api (ADR 1297). The rows from a case file are in `numbering_case_f1268.rs` there.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh_cut, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, Profile, Symmetry, ZeroGradient};
use rcfd_fv::compressible::{CompSettings, CompressibleSolver};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::fsi::{strong_step, BodyCoupling, StrongCoupling, WallPressure};
use rcfd_fv::motion_mesh::{step_explicit, MovingMesh, Prescribed, RigidMap, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::fractional::FractionalSettings;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::riemann::{Gas, Prim};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::sixdof::{Body, BodySpec, BodyState, Integrator, Rotation};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, box_mesh, Grading};
use rcfd_mesh::layering::{remap, remap_face_flux, ExtrudedStack, Section};
use rcfd_mesh::motion::{moved_mesh, swept_volumes_cut, EdgeCut};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, PI};
use std::sync::Arc;

/// The limit of the acceptance and that of its controls.
const SAME: f64 = 1e-12;
const APART: f64 = 1e-9;
const NU: f64 = 0.1;
const DT: f64 = 0.02;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
const G: Grading = Grading::Uniform;

/// What of the opt-in a run has: the planes in the flow equations, the mean cut, the planes in the smoothing.
#[derive(Clone, Copy)]
struct Has {
    plane: bool,
    cut: bool,
    smoothing: bool,
}

const ALL: Has = Has {
    plane: true,
    cut: true,
    smoothing: true,
};
const NONE: Has = Has {
    plane: false,
    cut: false,
    smoothing: false,
};
const PLANE: Has = Has { plane: true, ..NONE };
const FLOW: Has = Has {
    smoothing: false,
    ..ALL
};

/// Fields of a run, the velocity (or the conserved variables) first, each as vectors.
type Fields = Vec<(&'static str, Vec<Vec<f64>>)>;

fn vectors(u: &[Vec3]) -> Vec<Vec<f64>> {
    u.iter().map(|v| v.to_vec()).collect()
}

fn scalars(p: &[f64]) -> Vec<Vec<f64>> {
    p.iter().map(|x| vec![*x]).collect()
}

/// The largest difference over the largest value of `b`; infinite with a NaN.
fn off(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    assert_eq!(a.len(), b.len(), "not the same number of values");
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let (mut d, mut top) = (0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        let e = norm(&x.iter().zip(y).map(|(x, y)| x - y).collect::<Vec<_>>());
        d = if e.is_nan() { f64::INFINITY } else { d.max(e) };
        top = top.max(norm(y));
    }
    assert!(top > 0.0, "a field without values");
    d / top
}

fn met(what: &str, ok: bool, value: f64, limit: f64) -> bool {
    let said = if ok { "met" } else { "MISSED" };
    println!("{what}: {value:.3e} (limit {limit:.0e}) {said}");
    ok
}

/// The row `id` and its control X1: with the opt-in two renumberings give every field of the first run, without it the first
/// field differs.
fn row(id: &str, run: impl Fn(Option<u64>, Has) -> Fields) {
    let (first, plain) = (run(None, ALL), run(None, NONE));
    let mut ok = true;
    for seed in [1, 2] {
        for ((name, a), (_, b)) in run(Some(seed), ALL).iter().zip(&first) {
            let d = off(a, b);
            ok &= met(&format!("{id}, order {seed}: {name}"), d <= SAME, d, SAME);
        }
        let d = off(&run(Some(seed), NONE)[0].1, &plain[0].1);
        ok &= met(
            &format!("{id} X1, order {seed}: without the opt-in"),
            d >= APART,
            d,
            APART,
        );
    }
    assert!(ok, "{id}");
}

/// The control X2 of the row `id`: with the planes alone the edges still tell two numberings apart.
fn edges_warp(id: &str, run: impl Fn(Option<u64>, Has) -> Fields) {
    let first = run(None, PLANE);
    let d = [1, 2].map(|seed| off(&run(Some(seed), PLANE)[0].1, &first[0].1));
    println!("{id} X2: {:.3e}, {:.3e}", d[0], d[1]);
    let d = d[0].max(d[1]);
    assert!(met(&format!("{id} X2, the planes alone"), d >= APART, d, APART));
}

// ---------------------------------------------------------------- the renumbering

/// A linear congruential generator, numbers in 0 to 1.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `mesh` with its points in another order and the loop of every face started at another corner, and the new number of every
/// point; the mesh itself without a seed.
fn renumbered(mesh: &Mesh, seed: Option<u64>) -> (Mesh, Vec<usize>) {
    let n = mesh.n_points();
    let mut to: Vec<usize> = (0..n).collect();
    let Some(seed) = seed else {
        return (mesh.clone(), to);
    };
    let mut r = Random(seed);
    for i in (1..n).rev() {
        to.swap(i, (r.next() * (i + 1) as f64) as usize);
    }
    let mut t = mesh.topology().clone();
    t.points = carried(mesh.points(), &to);
    for p in &mut t.face_points {
        *p = to[*p];
    }
    for f in 0..mesh.n_faces() {
        let one = &mut t.face_points[t.face_offsets[f]..t.face_offsets[f + 1]];
        one.rotate_left((r.next() * one.len() as f64) as usize);
    }
    (Mesh::from_topology(t).unwrap(), to)
}

/// The points `x` at their new numbers.
fn carried(x: &[Vec3], to: &[usize]) -> Vec<Vec3> {
    let mut out = vec![vec3::ZERO; x.len()];
    for (x, &i) in x.iter().zip(to) {
        out[i] = *x;
    }
    out
}

// ---------------------------------------------------------------- set-ups

fn control(tol_abs: f64) -> SolveControl {
    SolveControl {
        tol_abs,
        tol_rel: 1e-13,
        max_iter: 5000,
    }
}

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|x| x.to_string()).collect()
}

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

/// B: the box whose lines across it are tilted and whose sides stay planes.
fn tilted_box() -> Mesh {
    let m = box_mesh([8, 6, 5], [2.0, 1.0, 0.8], [G; 3]).unwrap();
    let tilt = |&[x, y, z]: &Vec3| {
        let s = z / 0.8;
        [x + 0.3 * (PI * x / 2.0).sin() * s, y + 0.1 * (PI * y).sin() * s, z]
    };
    moved_mesh(&m, m.points().iter().map(tilt).collect()).unwrap()
}

/// The conditions of B: a shear inflow, an outflow, a wall and three symmetry planes.
fn box_fields(g: &FvGeometry) -> (VectorField, ScalarField) {
    let mut u = VectorField::uniform("U", g, [1.0, 0.0, 0.0]);
    let cf = g.mesh.face_centres();
    let inflow = |f: usize| [1.0 + 0.5 * cf[f][1] * (PI * cf[f][2] / 0.8).cos(), 0.0, 0.0];
    let v = g.mesh.patch("xmin").unwrap().faces().map(inflow).collect();
    u.set_bc(g, "xmin", Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
    u.set_bc(g, "xmax", Box::new(ZeroGradient)).unwrap();
    u.set_bc(g, "ymin", Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    for side in ["ymax", "zmin", "zmax"] {
        u.set_bc(g, side, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", g, 0.0);
    p.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    (u, p)
}

fn transient(has: Has) -> PimpleSettings {
    let mut s = PimpleSettings::piso(NU);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = 2;
    s.momentum_solver = control(1e-14);
    s.pressure_solver = control(1e-16);
    if has.plane && has.cut {
        s.set_independent_of_numbering(true);
    } else {
        s.rounded_symmetry = has.plane;
        s.edge_cut = if has.cut { EdgeCut::Mean } else { EdgeCut::ByNumber };
    }
    s
}

fn flow(s: &PimpleSolver) -> Fields {
    vec![("velocity", vectors(&s.u.values)), ("pressure", scalars(&s.p.values))]
}

// ---------------------------------------------------------------- S, T: no mesh motion

#[test]
fn s_the_steady_solver_on_a_tilted_mesh() {
    row("S1", |seed, has| {
        let g = geometry(renumbered(&tilted_box(), seed).0);
        let (u, p) = box_fields(&g);
        let mut set = SimpleSettings::new(NU, Coupling::Simple);
        set.convection = ConvScheme::LinearUpwind;
        set.non_orth_correctors = 2;
        set.momentum_solver = control(1e-14);
        set.pressure_solver = control(1e-16);
        set.rounded_symmetry = has.plane;
        let mut s = SimpleSolver::new(g, u, p, set);
        for _ in 0..60 {
            s.iterate();
        }
        vec![("velocity", vectors(&s.u.values)), ("pressure", scalars(&s.p.values))]
    });
}

fn static_run(seed: Option<u64>, has: Has, fractional: bool) -> Fields {
    let g = geometry(renumbered(&tilted_box(), seed).0);
    let (u, p) = box_fields(&g);
    let mut set = transient(has);
    set.fractional = fractional.then(FractionalSettings::default);
    let mut s = PimpleSolver::new(g, u, p, set);
    for _ in 0..20 {
        s.step(DT);
    }
    flow(&s)
}

#[test]
fn t_the_transient_solver_on_a_tilted_mesh() {
    row("T1", |seed, has| static_run(seed, has, false));
}

#[test]
fn tf_the_fractional_step_on_a_tilted_mesh() {
    row("TF1", |seed, has| static_run(seed, has, true));
}

// ---------------------------------------------------------------- P, Q: sliding rotors with inclined edges

/// The rotor block `m`, 1 to 1.5 in radius and 0.4 high, twisted about its axis: nothing at the interface, 0.2 rad at the
/// inner end of the upper plane.
fn twisted(m: &Mesh) -> Mesh {
    let turn = |&[x, y, z]: &Vec3| {
        let (s, c) = (0.2 * (z / 0.4) * (1.5 - x.hypot(y)) / 0.5).sin_cos();
        [c * x - s * y, s * x + c * y, z]
    };
    moved_mesh(m, m.points().iter().map(turn).collect()).unwrap()
}

/// P, or Q with `sector`: 25 steps of 2.5 `q` from a quarter of `q` off a coincidence of nodes. Also the worst balance.
fn sliding(seed: Option<u64>, has: Has, sector: bool) -> (Fields, f64) {
    let order = |m: Mesh| renumbered(&m, seed).0;
    let (pair, q, start) = if sector {
        let block = |n: [usize; 3], a, b| annulus_3d_sector(n[0], n[1], n[2], a, b, 0.4, FRAC_PI_3, G).unwrap();
        let a = order(twisted(&block([8, 4, 2], 1.0, 1.5)));
        let b = order(block([7, 4, 3], 1.5, 2.0));
        let iface =
            PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, AXIS, FRAC_PI_3, 1e-8).unwrap();
        let q = PI / 168.0;
        let cur = iface.mesh_turned(42.25 * q).unwrap();
        let coupled = false;
        (SlidingPair::Sector { iface, cur, coupled }, q, 42.25 * q)
    } else {
        let block = |n: [usize; 3], a, b| annulus_3d(n[0], n[1], n[2], a, b, 0.4, 0.0, G).unwrap();
        let a = order(twisted(&block([48, 4, 2], 1.0, 1.5)));
        let b = order(block([40, 4, 3], 1.5, 2.0));
        let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, AXIS, 1e-8).unwrap();
        let q = PI / 120.0;
        let cur = iface.mesh_at(0.25 * q).unwrap();
        (SlidingPair::Annulus { iface, cur }, q, 0.25 * q)
    };
    let mut join = SlidingJoin::new(pair, names(&["inner"]), false, 1.0, NU);
    let g = geometry(join.mesh().clone());
    let mut u = VectorField::from_fn("U", &g, |x| {
        if sector {
            vec3::ZERO
        } else {
            [0.5 * x[0], -0.5 * x[1], 0.0]
        }
    });
    u.set_bc(&g, "inner", Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    u.set_bc(&g, "outer", Box::new(ZeroGradient)).unwrap();
    for end in ["zmin", "zmax"] {
        u.set_bc(&g, end, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "outer", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSolver::new(g, u, p, transient(has));
    let speed = 2.5 * q / DT;
    let mut source = Prescribed::new(
        vec3::ZERO,
        AXIS,
        Box::new(move |t| start + speed * t),
        Box::new(|_| vec3::ZERO),
    );
    let mut worst = 0.0f64;
    for _ in 0..25 {
        step_explicit(&mut source, &mut join, &mut s, DT).unwrap();
        worst = worst.max(join.record().unwrap().gcl);
    }
    assert_eq!(join.image(), sector.then_some(1), "the re-imaging");
    (flow(&s), worst)
}

fn sliding_rows(id: &str, sector: bool) {
    let gcl = sliding(None, ALL, sector).1;
    assert!(met(&format!("G {id}: balance"), gcl <= SAME, gcl, SAME));
    row(id, |seed, has| sliding(seed, has, sector).0);
}

#[test]
fn p_plain_sliding_with_inclined_edges() {
    sliding_rows("P1", false);
}

#[test]
fn p_the_edges_warp() {
    edges_warp("P1", |seed, has| sliding(seed, has, false).0);
}

#[test]
fn q_periodic_sliding_with_inclined_edges() {
    sliding_rows("Q1", true);
}

#[test]
fn q_the_edges_warp() {
    edges_warp("Q1", |seed, has| sliding(seed, has, true).0);
}

// ---------------------------------------------------------------- L: layering

/// L: the loop of ADR 0213 on a stack over a tilted section of triangles. The mesh of every topology is renumbered anew.
fn layering(seed: Option<u64>, has: Has) -> Fields {
    let mut section = Section::rect_triangles([4, 3], [1.0, 0.8]).unwrap();
    for q in &mut section.points {
        let [y, z] = *q;
        *q = [y + 0.1 * (PI * y).sin() * z / 0.8, z + 0.05 * (PI * z / 0.8).sin() * y];
    }
    let mut stack = ExtrudedStack::uniform(section, 8, 1.0, 0.4, 1.6).unwrap();
    // the stack's own mesh, whose point numbers its face map reads
    let mut own = stack.mesh().unwrap();
    let (mesh, mut to) = renumbered(&own, seed);
    let g = geometry(mesh);
    let mut u = VectorField::from_fn("U", &g, |[_, y, z]| {
        let ((sy, cy), (sz, cz)) = ((PI * y).sin_cos(), (PI * z / 0.8).sin_cos());
        [0.0, 0.5 * sy * cz, -0.4 * cy * sz]
    });
    u.set_bc(&g, "xmin", Box::new(ZeroGradient)).unwrap();
    for side in ["ymin", "ymax", "zmin", "zmax"] {
        u.set_bc(&g, side, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmin", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSolver::new(g, u, p, transient(has));
    let (dt, mut inert) = (0.01, 0.0f64);
    for k in 1..=22 {
        stack.set_piston(1.0 - dt * k as f64).unwrap();
        let points = carried(&stack.points(), &to);
        let old = s.geom.mesh.clone();
        let mean = old.total_volume() / old.n_cells() as f64;
        let [a, b] = [EdgeCut::ByNumber, EdgeCut::Mean].map(|c| swept_volumes_cut(&old, &points, None, c));
        inert = a.iter().zip(&b).fold(inert, |m, (a, b)| m.max((a - b).abs() / mean));
        let st = move_mesh_cut(&s.geom, points, dt, s.settings.edge_cut).unwrap();
        let walls = set_follow_conditions(&mut s.u, &st, &old, &names(&["xmax"]), dt).unwrap();
        s.step_ale_with_walls(dt, st.geom, st.mesh_flux, walls).unwrap();
        let Some(change) = stack.adjust() else { continue };
        let next = stack.mesh().unwrap();
        let sources = stack.face_sources(&change, &own, &next).unwrap();
        let (mesh, new_to) = renumbered(&next, seed.map(|x| x + k));
        let g = geometry(mesh);
        let (vo, vn) = (s.geom.mesh.cell_volumes(), g.mesh.cell_volumes());
        let u = remap(&change, &s.u.values, vo, vn);
        let p: Vec<[f64; 1]> = s.p.values.iter().map(|x| [*x]).collect();
        let p = remap(&change, &p, vo, vn).into_iter().map(|x| x[0]).collect();
        let phi = remap_face_flux(&sources, &s.phi, &g.mesh);
        s.replace_mesh(g, u, p, phi).unwrap();
        (own, to) = (next, new_to);
    }
    assert_eq!(stack.n_layers(), 6, "two layers are removed");
    assert!(met("L0 the two cuts agree", inert <= SAME, inert, SAME));
    flow(&s)
}

#[test]
fn l_layering_on_a_tilted_section() {
    row("L1", layering);
}

// ---------------------------------------------------------------- M: smoothing

/// B renumbered with its wall `ymin` to be moved and the points between smoothed: its technique, its solver at the start and
/// the new number of every point.
fn moving_wall(seed: Option<u64>, has: Has) -> (MovingMesh, PimpleSolver, Vec<usize>) {
    let (mesh, to) = renumbered(&tilted_box(), seed);
    let g = geometry(mesh.clone());
    let (u, p) = box_fields(&g);
    let class = |name: &str| {
        if name == "ymin" {
            PatchClass::Prescribed
        } else {
            PatchClass::Slip
        }
    };
    let classes = mesh.patches().iter().map(|p| class(&p.name)).collect();
    let wall = || names(&["ymin"]);
    let mut tech = MovingMesh::new(
        mesh,
        (*g).clone(),
        false,
        wall(),
        wall(),
        Vec::new(),
        classes,
        SmoothingMethod::Laplacian,
        control(1e-16),
        wall(),
        1.0,
        NU,
        WallPressure::Extrapolated,
    );
    tech.set_independent_of_numbering(has.smoothing);
    (tech, PimpleSolver::new(g, u, p, transient(has)), to)
}

/// Velocity, pressure and the points of the last mesh at their first numbers.
fn flow_and_points(s: &PimpleSolver, to: &[usize]) -> Fields {
    let x = s.geom.mesh.points();
    let points: Vec<Vec3> = to.iter().map(|&i| x[i]).collect();
    let mut out = flow(s);
    out.push(("points", vectors(&points)));
    out
}

/// M: the wall turns about an axis in it.
fn smoothing(seed: Option<u64>, has: Has) -> Fields {
    let (mut tech, mut s, to) = moving_wall(seed, has);
    let angle = Box::new(|t: f64| 0.1 * (4.0 * t).sin());
    let mut source = Prescribed::new([1.0, 0.0, 0.0], AXIS, angle, Box::new(|_| vec3::ZERO));
    for _ in 0..20 {
        step_explicit(&mut source, &mut tech, &mut s, DT).unwrap();
    }
    flow_and_points(&s, &to)
}

/// V: the wall is a hinged body turned by a torsion spring, strongly coupled to the flow (amendment 6).
fn strongly_coupled(seed: Option<u64>, has: Has) -> Fields {
    let (tech, mut s, to) = moving_wall(seed, has);
    let pivot = [1.0, 0.0, 0.0];
    let mut spec = BodySpec::new(1000.0, [1000.0; 3]);
    spec.rotation = Rotation::Hinge {
        point: pivot,
        axis: AXIS,
    };
    spec.torsion_stiffness = 40000.0;
    spec.rest_angle = 0.1;
    let mut body = Body::new(spec, BodyState::at(pivot)).unwrap();
    let coupling = BodyCoupling {
        rho: 1.0,
        nu: NU,
        force_patches: names(&["ymin"]),
        follow_patches: names(&["ymin"]),
        integrator: Integrator::Rk4,
    };
    let strong = StrongCoupling {
        force_scale: 1.0,
        moment_scale: 1.0,
        ..StrongCoupling::aitken(1.0)
    };
    let mut points = |b: &Body| tech.points(&RigidMap::Body(b.placement()));
    for _ in 0..10 {
        strong_step(&mut s, &mut body, DT, &coupling, &strong, &mut points).unwrap();
    }
    flow_and_points(&s, &to)
}

#[test]
fn m_a_smoothed_mesh() {
    row("M1", smoothing);
}

#[test]
fn v_the_strong_step() {
    row("V1", strongly_coupled);
}

/// X3: the smoothing equation has planes of its own.
#[test]
fn m_the_smoothing_needs_the_planes_too() {
    let first = smoothing(None, FLOW);
    let mut ok = true;
    for seed in [1, 2] {
        let d = off(&smoothing(Some(seed), FLOW)[2].1, &first[2].1);
        ok &= met(&format!("M1 X3, order {seed}: points"), d >= APART, d, APART);
    }
    assert!(ok);
}

// ---------------------------------------------------------------- C: the compressible step

/// C: a box of gas whose points all move at random.
fn compressible(seed: Option<u64>, has: Has) -> Fields {
    let first = box_mesh([5, 4, 3], [1.0, 0.8, 0.6], [G; 3]).unwrap();
    let (mesh, to) = renumbered(&first, seed);
    let start = |x: Vec3| Prim {
        rho: 1.0,
        u: [0.1 * x[1], 0.1 * x[0], 0.0],
        p: 1.0,
    };
    let g = FvGeometry::new(Arc::new(mesh)).unwrap();
    let mut s = CompressibleSolver::new(g, Gas { gamma: 1.4 }, CompSettings::default(), start).unwrap();
    if has.cut {
        s.edge_cut = EdgeCut::Mean;
    }
    let mut r = Random(7);
    for _ in 0..20 {
        let mut any = || 0.006 * (r.next() - 0.5);
        let points: Vec<Vec3> = first
            .points()
            .iter()
            .map(|x| vec3::add(*x, [any(), any(), any()]))
            .collect();
        let new = moved_mesh(&s.geom.mesh, carried(&points, &to)).unwrap();
        s.step_ale(FvGeometry::new(Arc::new(new)).unwrap(), 0.02).unwrap();
    }
    vec![("conserved variables", s.u.iter().map(|c| c.to_vec()).collect())]
}

#[test]
fn c_the_compressible_step_on_a_moving_mesh() {
    row("C1", compressible);
    edges_warp("C1", compressible);
}
