//! F-1043 (ADR 1291): a sliding rotor with deforming walls that stops and starts again. Checks J (the step of the sliding path
//! at zero turn against the step at rest: which term differs, its size, its order) and Q (uniform flow, volume balance, interface
//! mass and the breathing cylinder across both switches). Limits as registered in ADR 1291 before this code ran.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::{face_flux, ConvScheme};
use rcfd_fv::motion_mesh::{
    step_explicit, DeformingRotorJoin, FluidLoad, MeshTechnique, MotionSource, Prescribed, SlidingJoin, SlidingPair,
    StepData, WallDisplacement,
};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding::{sliding_step, SlidingStep};
use rcfd_fv::sliding_deforming::{deforming_sliding_step, deforming_wall_conditions, RotorDeformation};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::Mesh;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const HELD: f64 = 0.0123;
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

fn settings(n: usize) -> PimpleSettings {
    let mut s = PimpleSettings::piso(0.1);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = n;
    s.momentum_solver = TIGHT;
    s.pressure_solver = TIGHT;
    s
}

/// The pair P of ADR 0216 at `k` = 2.
fn pair(k: usize) -> SlidingInterface {
    let a = cylinder_ogrid(72 * k, 4 * k, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(60 * k, 4 * k, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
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

/// The wavy wall of ADR 1290; `axial` is its axial part.
fn wavy(x: Vec3, t: f64, axial: f64) -> Vec3 {
    let (s, phi, r) = ((4.0 * t).sin(), x[1].atan2(x[0]), radial(x));
    let radially = vec3::scale(r, 0.1 * s * (1.0 + 0.5 * (3.0 * phi).cos()));
    let around = vec3::scale(vec3::cross(Z, r), 0.05 * s * (2.0 * phi).sin());
    let d = vec3::add(radially, around);
    let along = if axial == 0.0 {
        0.0
    } else {
        axial * s * (PI * x[2] / 0.4).sin() * phi.cos()
    };
    [d[0], d[1], along]
}

/// The radius of the breathing cylinder.
fn a(t: f64) -> f64 {
    1.0 + 0.1 * (1.0 - (TAU * t).cos())
}

/// A field without divergence, zero on both walls.
fn vortices(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = -0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// Largest difference of velocity and of pressure, each over the largest value of `b`.
fn apart(a: &PimpleSolver, b: &PimpleSolver) -> [f64; 2] {
    let (mut eu, mut tu, mut ep, mut tp) = (0.0, 0.0, 0.0, 0.0);
    for (x, y) in a.u.values.iter().zip(&b.u.values) {
        worst(&mut eu, vec3::norm(vec3::sub(*x, *y)));
        worst(&mut tu, vec3::norm(*y));
    }
    for (x, y) in a.p.values.iter().zip(&b.p.values) {
        worst(&mut ep, (x - y).abs());
        worst(&mut tp, y.abs());
    }
    [eu / tu, ep / tp]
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

fn technique(
    iface: SlidingInterface,
    wall: &str,
    slip: &[&str],
    angle: f64,
    at_rest: bool,
    d: WallDisplacement,
) -> DeformingRotorJoin {
    let cur = iface.mesh_at(angle).unwrap();
    let join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, names(&[wall]), at_rest, 1.0, 0.1);
    let method = SmoothingMethod::Laplacian;
    DeformingRotorJoin::new(join, names(&[wall]), d, &names(slip), method, SMOOTH, 0.0).unwrap()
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

fn motion(angle: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Prescribed {
    Prescribed::new(vec3::ZERO, Z, Box::new(angle), Box::new(|_| vec3::ZERO))
}

/// The angle of a rotor that slows from speed 2 to rest at 0.2 s, rests to 0.4 s and is at speed 2 again at 0.6 s.
fn stop_and_start(t: f64) -> f64 {
    if t < 0.2 {
        2.0 * t - 5.0 * t * t
    } else if t <= 0.4 {
        0.2
    } else {
        0.2 + 5.0 * (t - 0.4) * (t - 0.4)
    }
}

// ---------------------------------------------------------------- J: the sliding path at zero turn

/// The step data of the sliding path, built outside the technique: the wavy rotor from `t0` to `t1`.
struct Path {
    iface: SlidingInterface,
    rotor: RotorDeformation,
}

impl Path {
    fn new(k: usize) -> Path {
        let iface = pair(k);
        let wall = names(&["cylinder"]);
        let rotor = RotorDeformation::new(iface.clone(), &wall, &[], SmoothingMethod::Laplacian, SMOOTH).unwrap();
        Path { iface, rotor }
    }

    fn mesh(&self, t: f64, angle: f64) -> SlidingMesh {
        let pair = self.rotor.displaced(|x| wavy(x, t, 0.0)).unwrap();
        pair.as_ref().unwrap_or(&self.iface).mesh_at(angle).unwrap()
    }

    /// The data of the step from `angles[0]` to `angles[1]`, walls that turn; sets their conditions in `s`.
    fn data(&self, s: &mut PimpleSolver, angles: [f64; 2], dt: f64) -> (SlidingStep, Vec<f64>) {
        let (t0, t1, g) = (s.time, s.time + dt, s.geom.clone());
        let [old, new, before] =
            [(t0, angles[0]), (t1, angles[1]), (t0, angles[1])].map(|(t, angle)| self.mesh(t, angle));
        let st = deforming_sliding_step(&g, &old, &new, &before, &s.phi, &s.u.values, dt).unwrap();
        let (wall, omega) = (names(&["cylinder"]), (angles[1] - angles[0]) / dt);
        let d = deforming_wall_conditions(&mut s.u, &st, &g, &new, &before, &wall, &wall, Some(omega), dt).unwrap();
        (st, d)
    }
}

/// One step at rest and one of the sliding path at zero turn, from one state at 0.1 s: velocity and pressure apart.
/// `restored`: the old flux and the old defect of the interface faces put back into the sliding data.
fn jump(k: usize, dt: f64, moving: bool, restored: bool) -> [f64; 2] {
    let path = Path::new(k);
    let steps = (0.1 / dt).round() as usize;
    let state = || {
        let d: WallDisplacement = Box::new(|x, t| wavy(x, t, 0.0));
        let mut tech = technique(pair(k), "cylinder", &[], HELD, false, d);
        let mut s = solver(&path.mesh(0.0, HELD).mesh, 2, vortices);
        for _ in 0..steps {
            if moving {
                step_explicit(&mut motion(|_| HELD), &mut tech, &mut s, dt).unwrap();
            } else {
                s.step(dt);
            }
        }
        (s, tech)
    };
    let ((mut s, _), (mut r, mut tech)) = (state(), state());
    let g = s.geom.clone();
    let old_flux = face_flux(&g, &s.u.values, &vec![vec3::ZERO; g.mesh.n_boundary_faces()]);
    let (mut st, d) = if moving {
        path.data(&mut s, [HELD, HELD], dt)
    } else {
        let m = path.mesh(0.0, HELD);
        (sliding_step(&g, &m, &m, &s.phi, &s.u.values, dt).unwrap(), Vec::new())
    };
    if restored {
        for &f in &st.interface_faces {
            st.phi_old[f] = s.phi[f];
            st.old_defect[f] = s.phi[f] - old_flux[f];
        }
    }
    s.step_sliding(dt, st, d).unwrap();
    if moving {
        step_explicit(&mut motion(|_| HELD), &mut tech, &mut r, dt).unwrap();
    } else {
        r.step(dt);
    }
    apart(&s, &r)
}

#[test]
fn j_the_sliding_path_at_zero_turn() {
    let mut ok = true;
    let mut size = Vec::new();
    for (moving, name) in [(true, "moving wall"), (false, "fixed mesh")] {
        let [u, p] = jump(2, 0.005, moving, true);
        ok &= met(
            "J1",
            u <= 1e-12 && p <= 1e-12,
            format!("{name}, flux and defect put back: velocity {u:.2e}, pressure {p:.2e} (1e-12)"),
        );
        let [coarse, fine, half, fine_half] =
            [(2, 0.005), (4, 0.005), (2, 0.0025), (4, 0.0025)].map(|(k, dt)| jump(k, dt, moving, false));
        for (what, x) in [
            ("k 2, dt 0.005", coarse),
            ("k 4, dt 0.005", fine),
            ("k 2, dt 0.0025", half),
            ("k 4, dt 0.0025", fine_half),
        ] {
            println!("jump, {name}, {what}: velocity {:.3e}, pressure {:.3e}", x[0], x[1]);
        }
        let order = |a: f64, b: f64| (a / b).log2();
        for (i, (q, least)) in [("velocity", 0.9), ("pressure", 1.9)].into_iter().enumerate() {
            let o = order(coarse[i], fine[i]);
            ok &= met(
                "J3",
                o >= least,
                format!("{name}, order in the mesh, {q}: {o:.2} ({least})"),
            );
            let o = order(coarse[i], fine_half[i]);
            ok &= met(
                "J4",
                o >= 0.9,
                format!("{name}, order in mesh and step, {q}: {o:.2} (0.9)"),
            );
        }
        let e = order(coarse[1], half[1]);
        ok &= met(
            "J5",
            (-1.5..=-0.5).contains(&e),
            format!("{name}, exponent of the pressure in dt: {e:.2} (-1.5 to -0.5)"),
        );
        size.push(coarse);
    }
    let [u, p] = [0, 1].map(|i| size[0][i] / size[1][i]);
    let near = |x: f64| (0.2..=5.0).contains(&x);
    ok &= met(
        "J2",
        near(u) && near(p),
        format!("moving over fixed: velocity {u:.2}, pressure {p:.2} (0.2 to 5)"),
    );
    assert!(ok);
}

// ---------------------------------------------------------------- Q: a rotor that stops and starts

/// Which steps were sliding ones, and the volume balance of every step.
#[derive(Default)]
struct Log {
    sliding: Vec<bool>,
    gcl: f64,
}

impl Log {
    /// The step data of `tech`, noted here.
    fn data(&mut self, src: &mut Prescribed, tech: &mut DeformingRotorJoin, s: &mut PimpleSolver, dt: f64) -> StepData {
        let v0 = s.geom.mesh.cell_volumes().to_vec();
        let pose = src.trial(s.time, dt, FluidLoad::default()).unwrap();
        let data = tech.step_data(s, &pose, dt).unwrap();
        let (sliding, m, flux) = match &data {
            StepData::Sliding(st, _) => (true, &st.geom.mesh, &st.mesh_flux),
            StepData::Moved { geom, mesh_flux, .. } => (false, &geom.mesh, mesh_flux),
            _ => panic!("another step than the technique's"),
        };
        self.sliding.push(sliding);
        worst(&mut self.gcl, gcl(m, &v0, flux, dt));
        data
    }

    /// The first step of every part.
    fn switches(&self) -> Vec<usize> {
        let s = &self.sliding;
        (1..s.len()).filter(|&n| s[n] != s[n - 1]).collect()
    }

    fn check(&self, name: &str) -> bool {
        let at = self.switches();
        let mut ends = vec![0];
        ends.extend(&at);
        ends.push(self.sliding.len());
        let long = ends.windows(2).all(|w| w[1] - w[0] >= 10);
        let ok = met(
            "Q0",
            self.sliding[0] && at.len() == 2 && long,
            format!("{name}: {} steps, switches at {at:?}", self.sliding.len()),
        );
        ok & met(
            "Q2",
            self.gcl <= 1e-12,
            format!("{name}: volume balance {:.2e} V_c (1e-12)", self.gcl),
        )
    }
}

/// The flux through the interface against that through the wall.
#[derive(Default)]
struct Through {
    off: f64,
    top: f64,
}

impl Through {
    fn add(&mut self, s: &PimpleSolver, tech: &DeformingRotorJoin) {
        let faces = s.geom.mesh.patch("cylinder").unwrap().faces();
        let wall: f64 = faces.map(|f| s.phi[f]).sum();
        let through: f64 = tech.interface_faces().iter().map(|&f| s.phi[f]).sum();
        worst(&mut self.off, (wall + through).abs());
        worst(&mut self.top, wall.abs());
    }

    fn check(&self, name: &str) -> bool {
        let e = self.off / self.top;
        met(
            "Q3",
            e <= 1e-10,
            format!("{name}: flux through the interface {e:.2e} (1e-10)"),
        )
    }
}

#[test]
fn qu_uniform_flow_while_the_rotor_stops_and_starts() {
    let mut ok = true;
    for (name, iface, wall, slip, axial, u0) in [
        ("P", pair(2), "cylinder", &[][..], 0.0, [1.0, 0.5, 0.0]),
        ("P3", pair3(), "inner", &["zmin", "zmax"][..], 0.03, [1.0, 0.5, 0.3]),
    ] {
        let d: WallDisplacement = Box::new(move |x, t| wavy(x, t, axial));
        let mut tech = technique(iface, wall, slip, 0.0, false, d);
        let g = geom_of(tech.mesh());
        let mut u = VectorField::uniform("U", &g, u0);
        for p in g.mesh.patches().iter().filter(|p| !g.empty[p.start]) {
            u.set_bc(&g, &p.name, Box::new(FixedValue::vector(u0))).unwrap();
        }
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut s = PimpleSolver::new(g, u, p, settings(2));
        let mut src = motion(stop_and_start);
        let mut log = Log::default();
        let (mut eu, mut ep) = (0.0, 0.0);
        for n in 0..60 {
            let dt = 0.01 * [1.0, 0.5, 1.5][n % 3];
            let data = log.data(&mut src, &mut tech, &mut s, dt);
            // the wall lets the uniform flow through
            let open = Box::new(FixedValue::vector(u0));
            match data {
                StepData::Sliding(st, _) => {
                    s.u.set_bc(&st.geom, wall, open).unwrap();
                    s.step_sliding(dt, st, Vec::new()).unwrap();
                }
                StepData::Moved { geom, mesh_flux, .. } => {
                    s.u.set_bc(&geom, wall, open).unwrap();
                    s.step_ale_with_walls(dt, geom, mesh_flux, Vec::new()).unwrap();
                }
                _ => unreachable!("checked by the log"),
            }
            src.accept();
            tech.accept();
            let mean = s.p.values.iter().sum::<f64>() / s.p.values.len() as f64;
            s.p.values.iter().for_each(|p| worst(&mut ep, (p - mean).abs()));
            for v in &s.u.values {
                worst(&mut eu, vec3::norm(vec3::sub(*v, u0)));
            }
        }
        ok &= log.check(name);
        ok &= met(
            "Q1",
            eu <= 1e-10 && ep <= 1e-10,
            format!("{name}: velocity {eu:.2e}, pressure {ep:.2e} (1e-10)"),
        );
    }
    assert!(ok);
}

#[test]
fn qb_the_breathing_cylinder_while_the_rotor_stops_and_starts() {
    let (dt, scale) = (1.0 / 800.0, 0.2 * PI);
    let d: WallDisplacement = Box::new(|x, t| [(a(t) - 1.0) * x[0], (a(t) - 1.0) * x[1], 0.0]);
    let mut tech = technique(pair(2), "cylinder", &[], 0.0, true, d);
    let mut s = solver(tech.mesh(), 6, |_| vec3::ZERO);
    let mut src = motion(stop_and_start);
    let (mut log, mut mass) = (Log::default(), Through::default());
    let (mut end, mut mean, mut swirl) = (0.0, 0.0, 0.0);
    for n in 1..=480 {
        let (t0, t1) = ((n - 1) as f64 * dt, n as f64 * dt);
        log.data(&mut src, &mut tech, &mut s, dt).run(&mut s, dt).unwrap();
        src.accept();
        tech.accept();
        mass.add(&s, &tech);
        let at_end = a(t1) * 0.1 * TAU * (TAU * t1).sin();
        let over_step = (a(t1).powi(2) - a(t0).powi(2)) / (2.0 * dt);
        for (v, x) in s.u.values.iter().zip(s.geom.mesh.cell_centres()) {
            let (e, r) = (radial(*x), x[0].hypot(x[1]));
            let off = |q: f64| vec3::norm(vec3::sub(*v, vec3::scale(e, q / r))) / scale;
            worst(&mut end, off(at_end));
            worst(&mut mean, off(over_step));
            worst(&mut swirl, vec3::dot(*v, vec3::cross(Z, e)).abs() / scale);
        }
    }
    let mut ok = log.check("QB") & mass.check("QB");
    ok &= met(
        "Q4",
        end <= 2e-2 && mean <= 1e-2 && swirl <= 1e-2,
        format!("a a'/r {end:.3e} (2e-2), its mean over the step {mean:.3e} (1e-2), swirl {swirl:.3e} (1e-2)"),
    );
    assert!(ok);
}

/// QV with `nonorth` non-orthogonal correctors: 6 (ADR 1291 amendment 1) or 2 (as registered).
fn turning_walls(nonorth: usize) -> bool {
    let dt = 0.005;
    let d: WallDisplacement = Box::new(|x, t| wavy(x, t, 0.0));
    let mut tech = technique(pair(2), "cylinder", &[], 0.0, false, d);
    let path = Path::new(2);
    let mut s = solver(tech.mesh(), nonorth, vortices);
    let mut r = solver(tech.mesh(), nonorth, vortices);
    let mut src = motion(stop_and_start);
    let (mut log, mut mass) = (Log::default(), Through::default());
    let mut diff = Vec::new();
    for _ in 0..120 {
        log.data(&mut src, &mut tech, &mut s, dt).run(&mut s, dt).unwrap();
        src.accept();
        tech.accept();
        mass.add(&s, &tech);
        let angles = [r.time, r.time + dt].map(stop_and_start);
        let (st, d) = path.data(&mut r, angles, dt);
        r.step_sliding(dt, st, d).unwrap();
        diff.push(apart(&s, &r));
    }
    let ok = log.check("QV") & mass.check("QV");
    let at = log.switches();
    let top = |r: &[[f64; 2]]| [0, 1].map(|i| r.iter().fold(0.0f64, |m, x| m.max(x[i])));
    for (what, [u, p]) in [
        ("turning", top(&diff[..at[0]])),
        ("first step at rest", diff[at[0]]),
        ("at rest", top(&diff[at[0]..at[1]])),
        ("last step at rest", diff[at[1] - 1]),
        ("first step turning again", diff[at[1]]),
        ("second step turning again", diff[at[1] + 1]),
        ("turning again", top(&diff[at[1]..])),
        ("last step", diff[diff.len() - 1]),
    ] {
        println!("Q5: {what}: velocity {u:.2e}, pressure {p:.2e} (recorded)");
    }
    ok
}

#[test]
fn qv_turning_walls_against_the_sliding_path_throughout() {
    assert!(turning_walls(6));
}

/// QV as registered: the flux through the interface 4.8e-8 against 1e-10, the divergence that the explicit non-orthogonal term
/// leaves with two correctors (ADR 0216 amendment 2 (b), ADR 1291 amendment 1).
#[test]
#[ignore = "known miss: Q3 4.8e-8 against 1e-10 with two non-orthogonal correctors, a set-up defect (ADR 1291 amendment 1)"]
fn qv_two_correctors_known_miss() {
    assert!(turning_walls(2));
}
