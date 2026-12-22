//! F-1043 (ADR 1290): a sliding rotor zone whose walls deform (`rcfd_fv::sliding_deforming`,
//! `rcfd_fv::motion_mesh::DeformingRotorJoin`). Checks G (swept volumes), U (uniform flow), Z (zero displacement), T (zero
//! turning), B (the breathing cylinder of ADR 0931 D7), W (the walls), S1 and R (refusals, restart). Limits as registered in
//! ADR 1290 before this code ran; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions, set_rest_conditions};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{
    step_explicit, DeformingRotorJoin, FluidLoad, MeshTechnique, MotionSource, Pose, Prescribed, RigidMap, SlidingJoin,
    SlidingPair, StepData, Turn, WallDisplacement,
};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{fractional::FractionalSettings, PimpleSettings, PimpleSolver};
use rcfd_fv::sliding::{rotor_wall_conditions, sliding_step, SlidingStep};
use rcfd_fv::sliding_deforming::{deforming_sliding_step, deforming_wall_conditions, RotorDeformation};
use rcfd_fv::smoothing::{smooth_displacement, PatchClass, SmoothingMethod};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, annulus_sector, cylinder_ogrid, rectilinear_2d, Grading};
use rcfd_mesh::motion::{mat_vec, moved_mesh, rotation_matrix, swept_volumes};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_3, PI, TAU};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const SMOOTH: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};

/// PS of ADR 0216 with `n` non-orthogonal correctors.
fn settings(n: usize) -> PimpleSettings {
    let mut s = PimpleSettings::piso(0.1);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = n;
    s.momentum_solver = TIGHT;
    s.pressure_solver = TIGHT;
    s
}

/// P of ADR 0216.
fn pair() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

/// P3 of ADR 0216.
fn pair3() -> SlidingInterface {
    let a = annulus_3d(48, 4, 2, 1.0, 1.5, 0.4, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(40, 4, 3, 1.5, 2.0, 0.4, 0.0, Grading::Uniform).unwrap();
    SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, Z, 1e-8).unwrap()
}

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|x| x.to_string()).collect()
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn radial(x: Vec3) -> Vec3 {
    vec3::unit([x[0], x[1], 0.0])
}

/// The wavy wall: radial, tangential and (`axial`) axial displacement.
fn wavy(x: Vec3, t: f64, axial: f64) -> Vec3 {
    let (s, phi, r) = ((4.0 * t).sin(), x[1].atan2(x[0]), radial(x));
    let radially = vec3::scale(r, 0.1 * s * (1.0 + 0.5 * (3.0 * phi).cos()));
    let around = vec3::scale(vec3::cross(Z, r), 0.05 * s * (2.0 * phi).sin());
    let along = vec3::scale(Z, axial * s * (PI * x[2] / 0.4).sin() * phi.cos());
    vec3::add(radially, vec3::add(around, along))
}

fn wavy2(x: Vec3, t: f64) -> Vec3 {
    let d = wavy(x, t, 0.0);
    [d[0], d[1], 0.0]
}

/// The radius of the breathing cylinder.
fn a(t: f64) -> f64 {
    1.0 + 0.1 * (1.0 - (TAU * t).cos())
}

fn breathe(x: Vec3, t: f64) -> Vec3 {
    let k = a(t) - 1.0;
    [k * x[0], k * x[1], 0.0]
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The points of the rotor block displaced by `d` on `wall`, formed here from the smoothing alone.
fn rotor_points(iface: &SlidingInterface, wall: &str, slip: &[&str], d: impl Fn(Vec3) -> Vec3) -> Vec<Vec3> {
    let m = iface.rotor();
    let g = geom_of(m);
    let mut presc = vec![vec3::ZERO; m.n_points()];
    for f in m.patch(wall).unwrap().faces() {
        for &p in m.face_points(f) {
            presc[p] = d(m.points()[p]);
        }
    }
    let class = |n: &str| match n {
        n if n == wall => PatchClass::Prescribed,
        n if slip.contains(&n) => PatchClass::Slip,
        _ => PatchClass::Fixed,
    };
    let classes: Vec<PatchClass> = m.patches().iter().map(|p| class(&p.name)).collect();
    let all = smooth_displacement(&g, &classes, &presc, SmoothingMethod::Laplacian, &SMOOTH).unwrap();
    let points = m.points().iter().zip(&all.displacement);
    points.map(|(x, d)| vec3::add(*x, *d)).collect()
}

fn turned(points: &[Vec3], angle: f64) -> Vec<Vec3> {
    let r = rotation_matrix(Z, angle);
    points.iter().map(|x| mat_vec(&r, *x)).collect()
}

/// Largest `abs(V1 - V0 - dt sum sigma m) / V1`.
fn gcl(m1: &Mesh, v0: &[f64], flux: &[f64], dt: f64) -> f64 {
    let mut s = vec![0.0; m1.n_cells()];
    for (f, x) in flux.iter().enumerate() {
        s[m1.owner()[f]] += x * dt;
        if f < m1.n_internal_faces() {
            s[m1.neighbour()[f]] -= x * dt;
        }
    }
    let mut e = 0.0;
    for (c, v1) in m1.cell_volumes().iter().enumerate() {
        worst(&mut e, (v1 - v0[c] - s[c]).abs() / v1);
    }
    e
}

/// The mesh and the mesh flux of a step.
fn data_of(d: &StepData) -> (Arc<FvGeometry>, &[f64]) {
    match d {
        StepData::Sliding(st, _) => (st.geom.clone(), &st.mesh_flux),
        StepData::Moved { geom, mesh_flux, .. } => (geom.clone(), mesh_flux),
        _ => panic!("another step than the technique's"),
    }
}

fn pose(angle: f64, speed: f64) -> Pose {
    Pose {
        turn: Some(Turn {
            angle,
            speed,
            acceleration: 0.0,
        }),
        map: RigidMap::AxisAngle {
            origin: vec3::ZERO,
            axis: Z,
            angle,
            translation: vec3::ZERO,
        },
    }
}

fn join_at(angle: f64, at_rest: bool) -> SlidingJoin {
    let iface = pair();
    let cur = iface.mesh_at(angle).unwrap();
    SlidingJoin::new(
        SlidingPair::Annulus { iface, cur },
        names(&["cylinder"]),
        at_rest,
        1.0,
        0.1,
    )
}

fn deforming(join: SlidingJoin, d: WallDisplacement) -> DeformingRotorJoin {
    let wall = names(&["cylinder"]);
    DeformingRotorJoin::new(join, wall, d, &[], SmoothingMethod::Laplacian, SMOOTH, 0.0).unwrap()
}

/// The solver on `mesh` from `start`, the wall at rest and a pressure outlet at the outer boundary.
fn solver(mesh: &Mesh, nonorth: usize, start: impl Fn(Vec3) -> Vec3) -> PimpleSolver {
    let g = geom_of(mesh);
    let mut u = VectorField::from_fn("U", &g, start);
    u.set_bc(&g, "cylinder", Box::new(FixedValue::vector(vec3::ZERO)))
        .unwrap();
    u.set_bc(&g, "farfield", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "farfield", Box::new(FixedValue::scalar(0.0))).unwrap();
    PimpleSolver::new(g, u, p, settings(nonorth))
}

/// A field without divergence, zero on both walls.
fn vortices(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = -0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn bits(s: &PimpleSolver) -> Vec<u64> {
    let u = s.u.values.iter().flatten();
    let wall = s.u.boundary_values(&s.geom);
    let points = s.geom.mesh.points().iter().flatten();
    u.chain(&s.p.values)
        .chain(&s.phi)
        .chain(wall.iter().flatten())
        .chain(points)
        .map(|x| x.to_bits())
        .collect()
}

fn steady(omega: f64, angle: f64) -> Prescribed {
    Prescribed::new(
        vec3::ZERO,
        Z,
        Box::new(move |t| angle + omega * t),
        Box::new(|_| vec3::ZERO),
    )
}

// ---------------------------------------------------------------- G, U: swept volumes, uniform flow

fn uniform_flow(name: &str, iface: SlidingInterface, wall: &str, slip: &[&str], axial: f64, u0: Vec3) -> bool {
    let d = |x: Vec3, t: f64| if axial == 0.0 { wavy2(x, t) } else { wavy(x, t, axial) };
    let rotor = RotorDeformation::new(
        iface.clone(),
        &names(&[wall]),
        &names(slip),
        SmoothingMethod::Laplacian,
        SMOOTH,
    )
    .unwrap();
    let mut cur = iface.mesh_at(0.0).unwrap();
    let mut shape = iface.clone();
    let g = geom_of(&cur.mesh);
    let mut u = VectorField::uniform("U", &g, u0);
    for p in g.mesh.patches().iter().filter(|p| !g.empty[p.start]) {
        u.set_bc(&g, &p.name, Box::new(FixedValue::vector(u0))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = PimpleSolver::new(g, u, p, settings(2));
    let (mut angle, mut points) = (0.0, iface.rotor().points().to_vec());
    let (mut eg, mut ew, mut eu, mut ep) = (0.0, 0.0, 0.0, 0.0);
    let mut compared = 0;
    for n in 0..60 {
        let dt = 0.01 * [1.0, 0.5, 1.5][n % 3];
        let (angle0, t1) = (angle, s.time + dt);
        angle += dt * [1.0, 2.0, -0.5, 1.5][n % 4];
        let next = rotor.displaced(|x| d(x, t1)).unwrap().unwrap();
        let new = next.mesh_at(angle).unwrap();
        let before = shape.mesh_at(angle).unwrap();
        let st = deforming_sliding_step(&s.geom, &cur, &new, &before, &s.phi, &s.u.values, dt).unwrap();
        worst(&mut eg, gcl(&st.geom.mesh, &st.vol_old, &st.mesh_flux, dt));
        // G2: the rotor block alone between the composed positions
        let points1 = rotor_points(&iface, wall, slip, |x| d(x, t1));
        let composed = [turned(&points, angle0), turned(&points1, angle)];
        let (e, k) = compare_swept(&new, iface.rotor(), &composed, angle0 - angle, &st, dt);
        worst(&mut ew, e);
        compared += k;
        s.step_sliding(dt, st, Vec::new()).unwrap();
        (cur, shape, points) = (new, next, points1);
        let mean = s.p.values.iter().sum::<f64>() / s.p.values.len() as f64;
        s.p.values.iter().for_each(|p| worst(&mut ep, (p - mean).abs()));
        for v in &s.u.values {
            worst(&mut eu, vec3::norm(vec3::sub(*v, u0)));
        }
    }
    assert!(compared > 0);
    let mut ok = met("G1", eg <= 1e-12, format!("{name}: GCL {eg:.2e} V_c (1e-12)"));
    ok &= met(
        "G2",
        ew <= 1e-12,
        format!("{name}: swept volumes of the rotor {ew:.2e} ({compared} faces, 1e-12)"),
    );
    ok &= met("U1", eu <= 1e-10, format!("{name}: velocity {eu:.2e} (1e-10)"));
    ok & met("U2", ep <= 1e-10, format!("{name}: pressure {ep:.2e} (1e-10)"))
}

/// The step's swept volumes against those between the positions `composed` of the points of the rotor block `block`, on the
/// faces whose cells do not touch the interface: largest difference over the largest volume, and the number of faces. The
/// positions are put into the numbering of the joined mesh, which decides the diagonal of a warped side quad; the other
/// points of the start are those of the end turned by `back`.
fn compare_swept(
    new: &SlidingMesh,
    block: &Mesh,
    composed: &[Vec<Vec3>; 2],
    back: f64,
    st: &SlidingStep,
    dt: f64,
) -> (f64, usize) {
    let m = &st.geom.mesh;
    let ni = m.n_internal_faces();
    let mut near = vec![false; m.n_cells()];
    for &f in &st.interface_faces {
        near[m.owner()[f]] = true;
        near[m.neighbour()[f]] = true;
    }
    let mut of_block = HashMap::new();
    for f in 0..block.n_internal_faces() {
        of_block.insert((block.owner()[f], block.neighbour()[f]), f);
    }
    let mut pairs = Vec::new();
    for f in (0..ni).filter(|&f| new.is_rotor_face(f)) {
        let (o, n) = (m.owner()[f], m.neighbour()[f]);
        if !near[o] && !near[n] {
            pairs.push((f, of_block[&(o, n)]));
        }
    }
    for p in m.patches() {
        for (k, f) in p.faces().enumerate() {
            if new.is_rotor_face(f) && !near[m.owner()[f]] {
                let g = block.patch(&p.name).unwrap().start + k;
                assert_eq!(block.owner()[g], m.owner()[f]);
                pairs.push((f, g));
            }
        }
    }
    let mut points = [turned(m.points(), back), m.points().to_vec()];
    for &(f, g) in &pairs {
        assert_eq!(m.face_points(f).len(), block.face_points(g).len());
        for (&p, &q) in m.face_points(f).iter().zip(block.face_points(g)) {
            points[0][p] = composed[0][q];
            points[1][p] = composed[1][q];
        }
    }
    let [from, to] = points;
    let w = swept_volumes(&moved_mesh(m, from).unwrap(), &to);
    pairs.retain(|x| !st.geom.empty[x.0]);
    let top = pairs.iter().fold(0.0f64, |a, x| a.max(w[x.0].abs()));
    let mut e = 0.0;
    for &(f, _) in &pairs {
        worst(&mut e, (st.mesh_flux[f] * dt - w[f]).abs() / top);
    }
    (e, pairs.len())
}

#[test]
fn u_uniform_flow_and_swept_volumes_of_the_composed_motion() {
    let mut ok = uniform_flow("P", pair(), "cylinder", &[], 0.0, [1.0, 0.5, 0.0]);
    ok &= uniform_flow("P3", pair3(), "inner", &["zmin", "zmax"], 0.03, [1.0, 0.5, 0.3]);
    assert!(ok);
}

// ---------------------------------------------------------------- Z: zero displacement

#[test]
fn z_zero_displacement_is_the_sliding_step() {
    let mut ok = true;
    for at_rest in [false, true] {
        let mut plain = join_at(0.0123, at_rest);
        let mut with = deforming(join_at(0.0123, at_rest), Box::new(|_, _| vec3::ZERO));
        let (mut s, mut z) = (solver(plain.mesh(), 2, vortices), solver(with.mesh(), 2, vortices));
        let (mut a, mut b) = (steady(2.0, 0.0123), steady(2.0, 0.0123));
        let mut same = true;
        for _ in 0..20 {
            step_explicit(&mut a, &mut plain, &mut s, 0.005).unwrap();
            step_explicit(&mut b, &mut with, &mut z, 0.005).unwrap();
            same &= bits(&s) == bits(&z);
        }
        ok &= met("Z1", same, format!("walls at rest {at_rest}: bits of 20 steps"));

        // Z2: the data of the composed step with the same rotor before and after, from the developed state
        let iface = pair();
        let [old, new] = [0.2123, 0.2223].map(|x| iface.mesh_at(x).unwrap());
        let g = s.geom.clone();
        let st = sliding_step(&g, &old, &new, &s.phi, &s.u.values, 0.005).unwrap();
        let sd = deforming_sliding_step(&g, &old, &new, &new, &s.phi, &s.u.values, 0.005).unwrap();
        let wall = names(&["cylinder"]);
        let (mut ua, mut ub) = (s.u.clone(), s.u.clone());
        let omega = if at_rest { 0.0 } else { 2.0 };
        let da = rotor_wall_conditions(&mut ua, &st, &g, &new, &wall, omega, 0.005).unwrap();
        let omega = (!at_rest).then_some(2.0);
        let db = deforming_wall_conditions(&mut ub, &sd, &g, &new, &new, &wall, &wall, omega, 0.005).unwrap();
        let flat = |st: &SlidingStep, u: &VectorField, d: &[f64]| -> Vec<u64> {
            let v = u.boundary_values(&st.geom);
            let fields = st.mesh_flux.iter().chain(&st.vol_old).chain(&st.phi_old);
            let all = fields.chain(&st.old_defect).chain(v.iter().flatten()).chain(d);
            all.map(|x| x.to_bits()).collect()
        };
        let same = flat(&st, &ua, &da) == flat(&sd, &ub, &db);
        ok &= met("Z2", same, format!("walls at rest {at_rest}: bits of the step data"));
    }
    assert!(ok);
}

// ---------------------------------------------------------------- T: zero turning

/// The pair P with the wavy wall at the time `t`, its rotor block displaced in the test.
fn wavy_pair(t: f64) -> SlidingInterface {
    let p = pair();
    let rotor = moved_mesh(p.rotor(), rotor_points(&p, "cylinder", &[], |x| wavy2(x, t))).unwrap();
    SlidingInterface::cylindrical(rotor, "farfield", p.stator().clone(), "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

fn largest(a: &[Vec3], b: &[Vec3]) -> (f64, f64) {
    let (mut e, mut top) = (0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        worst(&mut e, vec3::norm(vec3::sub(*x, *y)));
        worst(&mut top, vec3::norm(*y));
    }
    (e, top)
}

fn relative(a: &[f64], b: &[f64]) -> f64 {
    let (mut e, mut top) = (0.0, 0.0);
    for (x, y) in a.iter().zip(b).filter(|x| !(x.0.is_nan() && x.1.is_nan())) {
        worst(&mut e, (x - y).abs());
        worst(&mut top, y.abs());
    }
    e / top
}

/// The reference points at the reference solver's clock (`clock`, ADR 1290 amendment 1) or at `n dt` (as registered).
fn zero_turning(clock: bool) -> bool {
    let (angle, dt, wall) = (0.0123, 0.005, names(&["cylinder"]));
    let mut ok = true;
    for at_rest in [false, true] {
        let mut tech = deforming(join_at(angle, at_rest), Box::new(wavy2));
        let mut s = solver(tech.mesh(), 2, vortices);
        let mut r = solver(tech.mesh(), 2, vortices);
        let mut src = steady(0.0, angle);
        let (mut eu, mut ep) = (0.0, 0.0);
        for n in 1..=40 {
            step_explicit(&mut src, &mut tech, &mut s, dt).unwrap();
            let t1 = if clock { r.time + dt } else { n as f64 * dt };
            let points = wavy_pair(t1).mesh_at(angle).unwrap().mesh.points().to_vec();
            let st = move_mesh(&r.geom, points, dt).unwrap();
            let old = r.geom.mesh.clone();
            let dpdn = if at_rest {
                set_rest_conditions(&mut r.u, &st, &wall, dt).unwrap()
            } else {
                set_follow_conditions(&mut r.u, &st, &old, &wall, dt).unwrap()
            };
            r.step_ale_with_walls(dt, st.geom, st.mesh_flux, dpdn).unwrap();
            let (e, top) = largest(&s.u.values, &r.u.values);
            worst(&mut eu, e / top);
            worst(&mut ep, relative(&s.p.values, &r.p.values));
        }
        ok &= met(
            "T1",
            eu <= 1e-12 && ep <= 1e-12,
            format!("walls at rest {at_rest}: velocity {eu:.2e}, pressure {ep:.2e} (1e-12)"),
        );
    }
    ok
}

/// T1 of ADR 1290, its reference points at the time of the step (amendment 1).
#[test]
fn t1c_without_turning_it_is_the_deforming_mesh_step() {
    assert!(zero_turning(true));
}

/// T1 as registered: pressure 2.8e-12 against 1e-12, because the reference points were composed at `n dt` and the step's at
/// the solver's clock, and the wall's acceleration divides the rounding by `dt^2` (ADR 1290 amendment 1).
#[test]
#[ignore = "known miss: T1 pressure 2.8e-12 against 1e-12, a set-up defect (ADR 1290 amendment 1)"]
fn t1_without_turning_known_miss() {
    assert!(zero_turning(false));
}

#[test]
fn t2_the_sliding_data_at_zero_turn() {
    let (angle, dt, wall) = (0.0123, 0.005, names(&["cylinder"]));
    let mut ok = true;
    for at_rest in [false, true] {
        let state = || {
            let mut tech = deforming(join_at(angle, at_rest), Box::new(wavy2));
            let mut s = solver(tech.mesh(), 2, vortices);
            for _ in 0..10 {
                step_explicit(&mut steady(0.0, angle), &mut tech, &mut s, dt).unwrap();
            }
            s
        };
        let (mut s, mut r) = (state(), state());
        let (t0, t1) = (s.time, s.time + dt);
        let [old, new] = [t0, t1].map(|t| wavy_pair(t).mesh_at(angle).unwrap());
        let g = s.geom.clone();
        let sd = deforming_sliding_step(&g, &old, &new, &old, &s.phi, &s.u.values, dt).unwrap();
        let omega = (!at_rest).then_some(0.0);
        let da = deforming_wall_conditions(&mut s.u, &sd, &g, &new, &old, &wall, &wall, omega, dt).unwrap();
        let st = move_mesh(&g, new.mesh.points().to_vec(), dt).unwrap();
        let db = if at_rest {
            set_rest_conditions(&mut r.u, &st, &wall, dt).unwrap()
        } else {
            set_follow_conditions(&mut r.u, &st, &g.mesh, &wall, dt).unwrap()
        };
        let flux: Vec<f64> = (0..st.mesh_flux.len())
            .map(|f| if g.empty[f] { 0.0 } else { st.mesh_flux[f] })
            .collect();
        let em = relative(&sd.mesh_flux, &flux);
        let faces = sd.geom.mesh.patch("cylinder").unwrap().faces();
        let i = faces.start - sd.geom.n_internal..faces.end - sd.geom.n_internal;
        let (ua, ub) = (s.u.boundary_values(&sd.geom), r.u.boundary_values(&st.geom));
        let (e, top) = largest(&ua[i.clone()], &ub[i]);
        let ed = relative(&da, &db);
        ok &= met(
            "T2",
            em <= 1e-12 && e / top <= 1e-12 && ed <= 1e-12,
            format!(
                "walls at rest {at_rest}: mesh flux {em:.2e}, wall velocity {:.2e}, wall gradient {ed:.2e} (1e-12)",
                e / top
            ),
        );
        s.step_sliding(dt, sd, da).unwrap();
        r.step_ale_with_walls(dt, st.geom, st.mesh_flux, db).unwrap();
        let (e, top) = largest(&s.u.values, &r.u.values);
        println!(
            "T3: walls at rest {at_rest}: one step of the sliding path, velocity {:.2e}, pressure {:.2e} (recorded)",
            e / top,
            relative(&s.p.values, &r.p.values)
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- B: the breathing cylinder

struct Breathing {
    end: f64,
    mean: f64,
    swirl: f64,
    interface: f64,
    gcl: f64,
    /// The velocity of every step, the rotor's in the rotor frame.
    velocity: Vec<Vec<Vec3>>,
}

fn breathing(omega: f64) -> Breathing {
    let (dt, steps, scale) = (1.0 / 800.0, 480, 0.2 * PI);
    let mut tech = deforming(join_at(0.0, true), Box::new(breathe));
    let mut s = solver(tech.mesh(), 6, |_| vec3::ZERO);
    let mut src = steady(omega, 0.0);
    let n_rotor = pair().n_rotor_cells();
    let mut out = Breathing {
        end: 0.0,
        mean: 0.0,
        swirl: 0.0,
        interface: 0.0,
        gcl: 0.0,
        velocity: Vec::new(),
    };
    let (mut off, mut top): (f64, f64) = (0.0, 0.0);
    for n in 1..=steps {
        let (t0, t1) = ((n - 1) as f64 * dt, n as f64 * dt);
        let v0 = s.geom.mesh.cell_volumes().to_vec();
        let pose = src.trial(s.time, dt, FluidLoad::default()).unwrap();
        let data = tech.step_data(&mut s, &pose, dt).unwrap();
        let (g, flux) = data_of(&data);
        worst(&mut out.gcl, gcl(&g.mesh, &v0, flux, dt));
        data.run(&mut s, dt).unwrap();
        src.accept();
        tech.accept();
        let m = &s.geom.mesh;
        let wall: f64 = m.patch("cylinder").unwrap().faces().map(|f| s.phi[f]).sum();
        let through: f64 = tech.interface_faces().iter().map(|&f| s.phi[f]).sum();
        worst(&mut off, (wall + through).abs());
        worst(&mut top, wall.abs());
        let end = a(t1) * 0.1 * TAU * (TAU * t1).sin();
        let mean = (a(t1).powi(2) - a(t0).powi(2)) / (2.0 * dt);
        let back = rotation_matrix(Z, -omega * t1);
        let mut now = Vec::with_capacity(m.n_cells());
        for (c, (v, x)) in s.u.values.iter().zip(m.cell_centres()).enumerate() {
            let (e, r) = (radial(*x), x[0].hypot(x[1]));
            worst(&mut out.end, vec3::norm(vec3::sub(*v, vec3::scale(e, end / r))) / scale);
            worst(
                &mut out.mean,
                vec3::norm(vec3::sub(*v, vec3::scale(e, mean / r))) / scale,
            );
            worst(&mut out.swirl, vec3::dot(*v, vec3::cross(Z, e)).abs() / scale);
            now.push(if c < n_rotor { mat_vec(&back, *v) } else { *v });
        }
        out.velocity.push(now);
    }
    out.interface = off / top;
    out
}

#[test]
fn b_breathing_cylinder_with_and_without_rotation() {
    let runs = [0.0, 2.0].map(breathing);
    let mut ok = true;
    for (r, omega) in runs.iter().zip([0, 2]) {
        ok &= met(
            "B1",
            r.end <= 2e-2,
            format!("speed {omega}: a a'/r {:.3e} (2e-2)", r.end),
        );
        ok &= met(
            "B2",
            r.mean <= 1e-2,
            format!("speed {omega}: mean of a a'/r over the step {:.3e} (1e-2)", r.mean),
        );
        ok &= met(
            "B5",
            r.interface <= 1e-10,
            format!("speed {omega}: flux through the interface {:.2e} (1e-10)", r.interface),
        );
        ok &= met(
            "G1",
            r.gcl <= 1e-12,
            format!("speed {omega}: GCL {:.2e} V_c (1e-12)", r.gcl),
        );
    }
    println!("speed 0: swirl {:.3e} (no limit)", runs[0].swirl);
    ok &= met(
        "B4",
        runs[1].swirl <= 1e-2,
        format!("speed 2: swirl {:.3e} (1e-2)", runs[1].swirl),
    );
    let mut e = 0.0;
    for (x, y) in runs[0].velocity.iter().zip(&runs[1].velocity) {
        worst(&mut e, largest(x, y).0 / (0.2 * PI));
    }
    ok &= met("B3", e <= 1e-2, format!("speed 2 against speed 0: {e:.3e} (1e-2)"));
    assert!(ok);
}

// ---------------------------------------------------------------- W: the walls

#[test]
fn w1_the_velocity_of_a_turning_deforming_wall() {
    let (omega, dt, wall) = (2.0, 0.005, names(&["cylinder"]));
    let (t0, t1) = (0.1, 0.105);
    let (p0, p1) = (wavy_pair(t0), wavy_pair(t1));
    let (angle0, angle1) = (omega * t0, omega * t1);
    let old = p0.mesh_at(angle0).unwrap();
    let (new, before) = (p1.mesh_at(angle1).unwrap(), p0.mesh_at(angle1).unwrap());
    let mut s = solver(&old.mesh, 2, vortices);
    let g = s.geom.clone();
    let st = deforming_sliding_step(&g, &old, &new, &before, &s.phi, &s.u.values, dt).unwrap();
    deforming_wall_conditions(&mut s.u, &st, &g, &new, &before, &wall, &wall, Some(omega), dt).unwrap();
    let r1 = rotation_matrix(Z, angle1);
    let (m, ub) = (&st.geom.mesh, s.u.boundary_values(&st.geom));
    let (mut en, mut et, mut tn, mut tt) = (0.0, 0.0, 0.0, 0.0);
    let block = p0.rotor().patch("cylinder").unwrap().start;
    for (k, f) in m.patch("cylinder").unwrap().faces().enumerate() {
        let v = ub[f - st.geom.n_internal];
        let area = m.face_area_vectors()[f];
        worst(&mut en, (vec3::dot(v, area) - st.mesh_flux[f]).abs());
        worst(&mut tn, st.mesh_flux[f].abs());
        let [c0, c1] = [&p0, &p1].map(|p| p.rotor().face_centres()[block + k]);
        let along = mat_vec(&r1, vec3::scale(vec3::sub(c1, c0), 1.0 / dt));
        let want = vec3::add(vec3::scale(vec3::cross(Z, mat_vec(&r1, c1)), omega), along);
        let n = vec3::unit(area);
        let tangential = |v: Vec3| vec3::sub(v, vec3::scale(n, vec3::dot(v, n)));
        worst(&mut et, vec3::norm(vec3::sub(tangential(v), tangential(want))));
        worst(&mut tt, vec3::norm(tangential(want)));
    }
    let (en, et) = (en / tn, et / tt);
    assert!(met(
        "W1",
        en <= 1e-12 && et <= 1e-12,
        format!("normal flux {en:.2e}, tangential velocity {et:.2e} (1e-12)")
    ));
}

#[test]
fn w2_the_wall_gradient_of_the_breathing_cylinder() {
    let dt = 1.0 / 800.0;
    let mut tech = deforming(join_at(0.0, true), Box::new(breathe));
    let mut s = solver(tech.mesh(), 6, |_| vec3::ZERO);
    let mut src = steady(2.0, 0.0);
    step_explicit(&mut src, &mut tech, &mut s, dt).unwrap();
    let data = tech.step_data(&mut s, &pose(4.0 * dt, 2.0), dt).unwrap();
    let StepData::Sliding(st, dpdn) = data else {
        panic!("not a sliding step")
    };
    let v = |t1: f64| (PI / 144.0).cos() * (a(t1).powi(2) - a(t1 - dt).powi(2)) / (2.0 * a(t1) * dt);
    let want = (v(2.0 * dt) - v(dt)) / dt;
    let mut e = 0.0;
    for f in st.geom.mesh.patch("cylinder").unwrap().faces() {
        worst(&mut e, (dpdn[f - st.geom.n_internal] / want - 1.0).abs());
    }
    assert!(met("W2", e <= 1e-9, format!("wall gradient {want:.4}: {e:.2e} (1e-9)")));
}

// ---------------------------------------------------------------- S1, R: refusals and restart

fn refusal<T>(id: &str, r: Result<T, String>, parts: &[&str]) -> bool {
    let text = r.err().unwrap_or_else(|| "NOT REFUSED".into());
    met(id, parts.iter().all(|p| text.contains(p)), text)
}

fn build(join: SlidingJoin, walls: &[&str], d: WallDisplacement) -> Result<DeformingRotorJoin, String> {
    DeformingRotorJoin::new(join, names(walls), d, &[], SmoothingMethod::Laplacian, SMOOTH, 0.0)
}

#[test]
fn s1_sector_and_planar_pairs_are_refused() {
    let a = annulus_sector(24, 8, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    let b = annulus_sector(20, 8, 1.5, 2.0, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    let sector = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap();
    let at = |n: usize, from: f64, to: f64| -> Vec<f64> {
        (0..=n).map(|i| from + (to - from) * i as f64 / n as f64).collect()
    };
    let [a, b] = [(20, 0.5), (16, 0.0)].map(|(n, y)| {
        let mut m = rectilinear_2d(&at(n, 0.0, 1.0), &at(8, y, y + 0.5), 0.1).unwrap();
        m.set_periodic("xmin", "xmax").unwrap();
        m.set_periodic("xmax", "xmin").unwrap();
        m
    });
    let planar = PeriodicSlidingInterface::planar(a, "ymin", b, "ymax", [1.0, 0.0, 0.0], 1e-8).unwrap();
    let mut ok = true;
    for (iface, wall) in [(sector, "inner"), (planar, "ymax")] {
        let cur = iface.mesh_turned(0.01).unwrap();
        let coupled = false;
        let pair = SlidingPair::Sector { iface, cur, coupled };
        let join = SlidingJoin::new(pair, names(&[wall]), true, 1.0, 0.1);
        let said = build(join, &[wall], Box::new(breathe));
        ok &= refusal("S1", said, &["sector", "planar", "smoothing.rs:12", "cyclic"]);
    }
    assert!(ok);
}

/// A closure that only has to be there.
struct Idle;

impl SlidingClosure for Idle {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        Ok(vec![0.1; step.geom.mesh.n_faces()])
    }
    fn sweep(&mut self, _: &VectorField, flux: &[f64]) -> Vec<f64> {
        vec![0.1; flux.len()]
    }
    fn save(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn rewind(&mut self) -> Result<(), String> {
        Ok(())
    }
}

/// A motion that asks for the fluid load.
struct Solved(Prescribed);

impl MotionSource for Solved {
    fn moment_point(&self) -> Vec3 {
        vec3::ZERO
    }
    fn needs_load(&self) -> bool {
        true
    }
    fn trial(&mut self, t: f64, dt: f64, load: FluidLoad) -> Result<Pose, String> {
        self.0.trial(t, dt, load)
    }
    fn accept(&mut self) {}
}

#[test]
fn r1_refusals_by_name() {
    let still = || -> WallDisplacement { Box::new(breathe) };
    let wall = &["cylinder"];
    let join = || join_at(0.0, true);
    let shaft = names(&["farfield"]);
    let mut ok = true;
    let mut bdf2 = join();
    bdf2.set_bdf2(true).unwrap();
    ok &= refusal("R1", build(bdf2, wall, still()), &["BDF2"]);
    let turning = join().with_turning_walls(vec![("farfield".into(), vec3::ZERO, Z, 1.0)]);
    ok &= refusal("R1", build(turning, wall, still()), &["turning walls"]);
    ok &= refusal("R1", build(join().with_shaft_walls(shaft), wall, still()), &["shaft"]);
    let inlet = join().with_radial_inlet(Some(("cylinder".into(), 1.0)));
    ok &= refusal("R1", build(inlet, wall, still()), &["radial inlet"]);
    ok &= refusal("R1", build(join(), &["blade"], still()), &["'blade'"]);
    ok &= refusal("R1", build(join(), &[], still()), &["no deforming patch"]);
    // a wall of the join that the rotor does not have
    let iface = pair();
    let cur = iface.mesh_at(0.0).unwrap();
    let walls = names(&["cylinder", "hub"]);
    let odd = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, walls, true, 1.0, 0.1);
    ok &= refusal("R1", build(odd, &["hub"], still()), &["'hub'"]);
    ok &= refusal(
        "R1",
        build(join(), wall, Box::new(|_, _| [f64::NAN, 0.0, 0.0])),
        &["point", "finite"],
    );
    ok &= refusal(
        "R1",
        build(join(), wall, Box::new(|_, _| [0.0, 0.0, 0.1])),
        &["point", "plane"],
    );
    // the ends of P3 reach the interface
    let iface = pair3();
    let cur = iface.mesh_at(0.0).unwrap();
    let ends = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, names(&["zmin"]), true, 1.0, 0.1);
    let push: WallDisplacement = Box::new(|_, _| [0.0, 0.0, -0.01]);
    ok &= refusal("R1", build(ends, &["zmin"], push), &["point", "'outer'"]);

    // at the step
    let mut tech = deforming(join(), still());
    let mut s = solver(tech.mesh(), 2, vortices);
    let start = bits(&s);
    s.settings.time_scheme = TimeScheme::Bdf2;
    let mut step = |s: &mut PimpleSolver| tech.step_data(s, &pose(0.01, 2.0), 0.005).map(|_| ());
    ok &= refusal("R1", step(&mut s), &["BDF2"]);
    s.settings.time_scheme = TimeScheme::ImplicitEuler;
    s.settings.fractional = Some(FractionalSettings::default());
    ok &= refusal("R1", step(&mut s), &["fractional"]);
    s.settings.fractional = None;
    let said = s.with_sliding_closure(Box::new(Idle), &mut step);
    ok &= refusal("R1", said, &["turbulence", "wall distance"]);
    s.nu_face = Some(vec![0.1; s.geom.mesh.n_faces()]);
    ok &= refusal("R1", step(&mut s), &["turbulence", "wall distance"]);
    s.nu_face = None;
    let said = step_explicit(&mut Solved(steady(2.0, 0.0)), &mut tech, &mut s, 0.005);
    ok &= refusal("R1", said, &["solved rotation"]);
    ok &= met("R1", bits(&s) == start, "the solver after the refusals".into());
    assert!(ok);
}

#[test]
fn r2_a_step_that_inverts_a_cell() {
    let run = |fault: bool| {
        let on = Arc::new(AtomicBool::new(false));
        let far = on.clone();
        let d: WallDisplacement = Box::new(move |x, t| {
            if far.load(Ordering::Relaxed) {
                vec3::scale(radial(x), 0.6)
            } else {
                wavy2(x, t)
            }
        });
        let mut tech = deforming(join_at(0.0, false), d);
        let mut s = solver(tech.mesh(), 2, vortices);
        let mut src = steady(2.0, 0.0);
        let mut ok = true;
        for n in 0..7 {
            if fault && n == 4 {
                let before = bits(&s);
                on.store(true, Ordering::Relaxed);
                ok &= refusal("R2", step_explicit(&mut src, &mut tech, &mut s, 0.005), &["cell"]);
                on.store(false, Ordering::Relaxed);
                ok &= met("R2", bits(&s) == before, "the solver after the refused step".into());
            }
            step_explicit(&mut src, &mut tech, &mut s, 0.005).unwrap();
        }
        (ok, bits(&s))
    };
    let ((_, clean), (ok, after)) = (run(false), run(true));
    assert!(met("R2", clean == after, "the steps after it".into()) && ok);
}

#[test]
fn r3_step_data_built_twice() {
    let run = |times: usize| {
        let mut tech = deforming(join_at(0.0, false), Box::new(wavy2));
        let mut s = solver(tech.mesh(), 2, vortices);
        for n in 1..=5 {
            let p = pose(0.01 * n as f64, 2.0);
            // a trial at another angle in between, as a sub-iteration makes
            for k in 1..times {
                let u = s.u.clone();
                tech.step_data(&mut s, &pose(0.01 * n as f64 + 0.001 * k as f64, 2.0), 0.005)
                    .unwrap();
                s.u = u;
            }
            tech.step_data(&mut s, &p, 0.005).unwrap().run(&mut s, 0.005).unwrap();
            tech.accept();
        }
        bits(&s)
    };
    assert!(met("R3", run(1) == run(3), "bits of 5 steps".into()));
}
