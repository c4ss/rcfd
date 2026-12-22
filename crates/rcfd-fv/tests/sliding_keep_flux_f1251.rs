//! F-1251 (ADR 1292): `SlidingJoin::set_keep_interface_flux`. Checks H (a rotor held at an angle is the frozen join, Euler and
//! BDF2, annulus and sector), DR (a deforming rotor whose displacement is zero, moves and is zero again) and DS (the sliding
//! step of a moving wall at zero turn). Limits as registered in ADR 1292 before this code ran; each test prints its numbers and
//! `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, DeformingRotorJoin, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding_deforming::{deforming_sliding_step, deforming_wall_conditions, RotorDeformation};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, PI};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const HELD: f64 = 0.0123;
const DT: f64 = 0.005;

fn tight(tol_rel: f64) -> SolveControl {
    SolveControl {
        tol_abs: 1e-16,
        tol_rel,
        max_iter: 5000,
    }
}

/// The pair P of ADR 0216.
fn annulus() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

fn sector() -> PeriodicSlidingInterface {
    let a = annulus_sector(24, 8, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    let b = annulus_sector(20, 8, 1.5, 2.0, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap()
}

/// A field without divergence with `m` waves around, zero on both walls.
fn vortices(x: Vec3, m: f64) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.03 * m * q * q / r * (m * t).cos();
    let ut = -0.12 * q * r * (5.0 - 2.0 * r * r) * (m * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// `piso` with six non-orthogonal correctors (ADR 0216) on `mesh`: the inner wall at rest, a pressure outlet outside.
fn solver(mesh: &Mesh, [inner, outer]: [&str; 2], waves: f64, scheme: TimeScheme) -> PimpleSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let mut u = VectorField::from_fn("U", &g, |x| vortices(x, waves));
    let at_rest = Box::new(FixedValue::vector(vec3::ZERO));
    u.set_bc(&g, inner, at_rest).unwrap();
    u.set_bc(&g, outer, Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, outer, Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSettings::piso(0.1);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = 6;
    s.momentum_solver = tight(1e-13);
    s.pressure_solver = tight(1e-13);
    s.time_scheme = scheme;
    PimpleSolver::new(g, u, p, s)
}

fn held() -> Prescribed {
    Prescribed::new(vec3::ZERO, Z, Box::new(|_| HELD), Box::new(|_| vec3::ZERO))
}

fn names(n: &[&str]) -> Vec<String> {
    n.iter().map(|x| x.to_string()).collect()
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

/// The larger of `e` and the difference of velocity and of pressure, each over the largest value of `b`.
fn apart(a: &PimpleSolver, b: &PimpleSolver, e: &mut [f64; 2]) {
    let (mut du, mut u, mut dp, mut p) = (0.0, 0.0, 0.0, 0.0);
    for (x, y) in a.u.values.iter().zip(&b.u.values) {
        worst(&mut du, vec3::norm(vec3::sub(*x, *y)));
        worst(&mut u, vec3::norm(*y));
    }
    for (x, y) in a.p.values.iter().zip(&b.p.values) {
        worst(&mut dp, (x - y).abs());
        worst(&mut p, y.abs());
    }
    worst(&mut e[0], du / u);
    worst(&mut e[1], dp / p);
}

fn met(id: &str, name: &str, [u, p]: [f64; 2], also: bool) -> bool {
    let ok = u <= 1e-12 && p <= 1e-12 && also;
    let word = if ok { "met" } else { "MISSED" };
    println!("{id}: {name}: velocity {u:.2e}, pressure {p:.2e} (1e-12) -> {word}");
    ok
}

#[test]
fn h_a_held_rotor_is_the_frozen_join() {
    let mut ok = true;
    for (name, scheme) in [("Euler", TimeScheme::ImplicitEuler), ("BDF2", TimeScheme::Bdf2)] {
        for periodic in [false, true] {
            let (pair, walls, waves) = if periodic {
                let iface = sector();
                let cur = iface.mesh_turned(HELD).unwrap();
                assert!(!cur.report.wrap_pairs.is_empty());
                let coupled = false;
                (SlidingPair::Sector { iface, cur, coupled }, ["inner", "outer"], 6.0)
            } else {
                let iface = annulus();
                let cur = iface.mesh_at(HELD).unwrap();
                (SlidingPair::Annulus { iface, cur }, ["cylinder", "farfield"], 3.0)
            };
            let mut join = SlidingJoin::new(pair, names(&walls[..1]), false, 1.0, 0.1);
            join.set_keep_interface_flux(true);
            join.set_bdf2(scheme == TimeScheme::Bdf2).unwrap();
            let mut s = solver(join.mesh(), walls, waves, scheme);
            let mut r = solver(join.mesh(), walls, waves, scheme);
            let (mut src, mut e, mut kept) = (held(), [0.0; 2], 0);
            for _ in 0..10 {
                step_explicit(&mut src, &mut join, &mut s, DT).unwrap();
                r.step(DT);
                kept += usize::from(join.kept_interface_flux());
                apart(&s, &r, &mut e);
            }
            let pair = if periodic { "sector" } else { "annulus" };
            ok &= met(
                "H",
                &format!("{name}, {pair}, kept in {kept} of 10 steps"),
                e,
                kept == 10,
            );
        }
    }
    assert!(ok);
}

/// ADR 1290's wavy wall between 0.05 s and 0.15 s, no displacement before and after.
fn bump(x: Vec3, t: f64) -> Vec3 {
    if t <= 0.05 || t >= 0.15 {
        return vec3::ZERO;
    }
    let s = (PI * (t - 0.05) / 0.1).sin().powi(2);
    let (phi, r) = (x[1].atan2(x[0]), vec3::unit([x[0], x[1], 0.0]));
    let radially = vec3::scale(r, 0.1 * s * (1.0 + 0.5 * (3.0 * phi).cos()));
    let around = vec3::scale(vec3::cross(Z, r), 0.05 * s * (2.0 * phi).sin());
    vec3::add(radially, around)
}

/// The held join with the wall displaced as at the time `t`.
struct Displaced {
    pair: SlidingInterface,
    rotor: RotorDeformation,
}

impl Displaced {
    fn new() -> Displaced {
        let (pair, wall) = (annulus(), names(&["cylinder"]));
        let rotor = RotorDeformation::new(pair.clone(), &wall, &[], SmoothingMethod::Laplacian, tight(1e-14)).unwrap();
        Displaced { pair, rotor }
    }

    fn at(&self, t: f64) -> SlidingMesh {
        let pair = self.rotor.displaced(|x| bump(x, t)).unwrap();
        pair.as_ref().unwrap_or(&self.pair).mesh_at(HELD).unwrap()
    }

    /// A deforming-mesh step of `r`.
    fn moving_step(&self, r: &mut PimpleSolver) {
        let points = self.at(r.time + DT).mesh.points().to_vec();
        let st = move_mesh(&r.geom, points, DT).unwrap();
        let old = r.geom.mesh.clone();
        let dpdn = set_follow_conditions(&mut r.u, &st, &old, &names(&["cylinder"]), DT).unwrap();
        r.step_ale_with_walls(DT, st.geom, st.mesh_flux, dpdn).unwrap();
    }

    fn solver(&self) -> PimpleSolver {
        solver(
            &self.at(0.0).mesh,
            ["cylinder", "farfield"],
            3.0,
            TimeScheme::ImplicitEuler,
        )
    }
}

#[test]
fn dr_a_deforming_rotor_at_rest_with_the_opt_in() {
    let (iface, wall, d) = (annulus(), names(&["cylinder"]), Displaced::new());
    let cur = iface.mesh_at(HELD).unwrap();
    let mut join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, wall.clone(), false, 1.0, 0.1);
    join.set_keep_interface_flux(true);
    let method = SmoothingMethod::Laplacian;
    let mut tech = DeformingRotorJoin::new(join, wall, Box::new(bump), &[], method, tight(1e-14), 0.0).unwrap();
    let (mut s, mut r, mut src) = (d.solver(), d.solver(), held());
    let mut parts = [[0.0; 2]; 3];
    for n in 0..40 {
        step_explicit(&mut src, &mut tech, &mut s, DT).unwrap();
        d.moving_step(&mut r);
        apart(&s, &r, &mut parts[usize::from(n >= 10) + usize::from(n >= 30)]);
    }
    let mut ok = true;
    for (name, e) in ["no displacement yet", "the wall moves", "no displacement again"]
        .iter()
        .zip(parts)
    {
        ok &= met("DR", name, e, true);
    }
    assert!(ok);
}

#[test]
fn ds_the_sliding_step_of_a_moving_wall_at_zero_turn() {
    let (d, wall) = (Displaced::new(), names(&["cylinder"]));
    let state = || {
        let mut s = d.solver();
        while s.time < 0.05 - 0.5 * DT {
            d.moving_step(&mut s);
        }
        s
    };
    let (mut s, mut r) = (state(), state());
    let g = s.geom.clone();
    let [old, new] = [s.time, s.time + DT].map(|t| d.at(t));
    let mut st = deforming_sliding_step(&g, &old, &new, &old, &s.phi, &s.u.values, DT).unwrap();
    let kept = st.keep_interface_flux(&g, &s.phi, &s.u.values);
    let dpdn = deforming_wall_conditions(&mut s.u, &st, &g, &new, &old, &wall, &wall, Some(0.0), DT).unwrap();
    s.step_sliding(DT, st, dpdn).unwrap();
    d.moving_step(&mut r);
    let mut e = [0.0; 2];
    apart(&s, &r, &mut e);
    assert!(met("DS", "the wall starts to move, one step", e, kept));
}
