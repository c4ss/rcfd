//! F-1276 (ADR 1455), library checks: the largest Courant number at which the order case of ADR 1286 with `nu = 1e-5` and two
//! pressure correctors stays bounded (L1, L2), what raises it (L3, B1), and the pressure-lag estimate on both sides of it, before
//! the run (S1) and inside a step (S3). Limits as registered in ADR 1455, amendment 1; each check prints its numbers and `met` or
//! `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::courant_numbers;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{LagAction, LagCheck, PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use std::f64::consts::TAU;
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
/// The pattern of the nodes of the two sides repeats every `Q`.
const Q: f64 = TAU / 720.0;
const EULER: TimeScheme = TimeScheme::ImplicitEuler;
const BDF2: TimeScheme = TimeScheme::Bdf2;
const NU: f64 = 1e-5;
const OMEGA: f64 = 2.0;

/// The steady flow between the cylinders and the field of the stream function `0.03 q^2 sin(3 theta)`.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// The order case, with a pseudo-random start pressure of size 1e-9.
struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
}

impl Run {
    fn new(scheme: TimeScheme, outer: usize, corr: usize, convection: ConvScheme) -> Run {
        let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
        let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let cur = iface.mesh_at(0.25 * Q).unwrap();
        let g = Arc::new(FvGeometry::new(Arc::new(cur.mesh.clone())).unwrap());
        let walls = vec!["cylinder".to_string()];
        let mut join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, walls, false, 1.0, NU);
        join.set_bdf2(scheme == BDF2).unwrap();
        let mut u = VectorField::from_fn("U", &g, start);
        let cf = g.mesh.face_centres();
        let turning = (g.mesh.patch("cylinder").unwrap().faces())
            .map(|f| vec3::scale(vec3::cross(Z, cf[f]), OMEGA))
            .collect();
        u.set_bc(&g, "cylinder", Box::new(FixedValue(Profile::PerFace(turning))))
            .unwrap();
        u.set_bc(&g, "farfield", Box::new(FixedValue::vector(vec3::ZERO)))
            .unwrap();
        let mut p = ScalarField::uniform("p", &g, 0.0);
        for (c, v) in p.values.iter_mut().enumerate() {
            *v = 1e-9 * ((c as f64 * 12.9898).sin() * 43758.5453).fract();
        }
        let mut st = PimpleSettings {
            n_outer: outer,
            ..PimpleSettings::piso(NU)
        };
        st.convection = convection;
        st.non_orth_correctors = 2;
        st.momentum_solver = TIGHT;
        st.pressure_solver = TIGHT;
        st.time_scheme = scheme;
        st.n_correctors = corr;
        Run {
            s: PimpleSolver::new(g, u, p, st),
            join,
        }
    }

    /// A step of the turning pair, or of its joined mesh at rest.
    fn step(&mut self, dt: f64, turning: bool) {
        if turning {
            let angle = Box::new(|t| 0.25 * Q + OMEGA * t);
            let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
            step_explicit(&mut src, &mut self.join, &mut self.s, dt).unwrap();
        } else {
            self.s.step(dt);
        }
    }

    /// The step with the largest Courant number `co` in the frame at rest.
    fn dt(&self, co: f64) -> f64 {
        co / largest(courant_numbers(&self.s.geom, &self.s.phi, 1.0).into_iter())
    }

    fn umax(&self) -> f64 {
        largest(self.s.u.values.iter().map(|v| vec3::norm(*v)))
    }
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

const CENTRAL: ConvScheme = ConvScheme::Central;
/// Twice the speed of the turning wall.
const BOUND: f64 = 4.0;
/// Scheme, outer iterations, turning pair or mesh at rest, the bounded and the growing Courant number.
type Setup = (TimeScheme, usize, bool, f64, f64);
const PISO_TURNING: Setup = (EULER, 1, true, 7.0, 7.5);
const PIMPLE_TURNING: Setup = (EULER, 3, true, 9.2, 9.6);
const PISO_AT_REST: Setup = (EULER, 1, false, 21.4, 24.5);
const PIMPLE_AT_REST: Setup = (EULER, 3, false, 23.0, 24.5);
const BDF2_SETUPS: [Setup; 4] = [
    (BDF2, 1, true, 0.45, 0.5),
    (BDF2, 3, true, 1.95, 2.2),
    (BDF2, 1, false, 0.26, 0.29),
    (BDF2, 3, false, 1.30, 1.45),
];

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The largest speed of 200 steps or 6 s, whichever is longer, and the steps made; a run ends when it passes `BOUND`.
fn peak(x: Setup, co: f64, corr: usize, convection: ConvScheme) -> (f64, usize) {
    let mut r = Run::new(x.0, x.1, corr, convection);
    let dt = r.dt(co);
    let steps = 200.max((6.0 / dt).ceil() as usize);
    let mut umax = 0.0f64;
    for n in 1..=steps {
        r.step(dt, x.2);
        umax = umax.max(r.umax());
        if umax > BOUND || r.s.diverged.is_some() {
            return (umax.max(1.0001 * BOUND), n);
        }
    }
    (umax, steps)
}

fn bounded(id: &str, x: Setup, co: f64, corr: usize, convection: ConvScheme) -> bool {
    let (u, n) = peak(x, co, corr, convection);
    let what = format!(
        "{x:?} at {co}, {corr} correctors, {convection:?}: largest speed {u:.2} in {n} steps (at most {BOUND})"
    );
    met(id, u <= BOUND, what)
}

fn grows(id: &str, x: Setup, co: f64, corr: usize) -> bool {
    let (u, n) = peak(x, co, corr, CENTRAL);
    let what = format!("{x:?} at {co}, {corr} correctors: largest speed {u:.2} at step {n} (above {BOUND})");
    met(id, u > BOUND, what)
}

/// L1, L2 and, for implicit Euler, L3 with a third corrector.
fn euler_limit(x: Setup) {
    let mut ok = bounded("L1", x, x.3, 2, CENTRAL);
    ok &= grows("L2", x, x.4, 2);
    ok &= bounded("L3", x, x.4, 3, CENTRAL);
    assert!(ok);
}

#[test]
fn l_piso_turning() {
    euler_limit(PISO_TURNING);
}

#[test]
#[ignore = "minutes: three outer iterations; run once in ADR 1455"]
fn l_pimple_turning() {
    euler_limit(PIMPLE_TURNING);
}

#[test]
#[ignore = "minutes; run once in ADR 1455"]
fn l_at_rest() {
    euler_limit(PISO_AT_REST);
    euler_limit(PIMPLE_AT_REST);
}

#[test]
#[ignore = "20 minutes; run once in ADR 1455"]
fn l_bdf2_grows_by_the_convection_and_not_by_the_pressure_lag() {
    let mut ok = true;
    for x in BDF2_SETUPS {
        ok &= bounded("L1", x, x.3, 2, CENTRAL);
        ok &= grows("L2", x, x.4, 2);
        ok &= bounded("L3", x, x.4, 2, ConvScheme::Upwind);
        ok &= grows("B1", x, x.4, 8);
    }
    assert!(ok);
}

/// The estimate of SV301 before the run at 0.7 and 1.4 times the bounded Courant number: below and at least the level 1.3.
fn s1(x: Setup) -> [bool; 2] {
    let r = Run::new(x.0, x.1, 2, CENTRAL);
    let rho = |f: f64| r.s.lag_preflight(r.dt(f * x.3), 60).unwrap().rho;
    let (low, high) = (rho(0.7), rho(1.4));
    [
        met(
            "S1-",
            low < 1.3,
            format!("{x:?} at {:.2}: {low:.3} (below 1.3)", 0.7 * x.3),
        ),
        met(
            "S1+",
            high >= 1.3,
            format!("{x:?} at {:.2}: {high:.3} (at least 1.3)", 1.4 * x.3),
        ),
    ]
}

#[test]
fn s1_the_estimate_before_the_run_on_the_turning_pair() {
    let (piso, pimple) = (s1(PISO_TURNING), s1(PIMPLE_TURNING));
    // S1+ for piso: see `s1_known_miss`
    assert!(piso[0] && pimple[0] && pimple[1]);
}

#[test]
#[ignore = "known miss, ADR 1455: before the run SV301 sees neither the turning mesh, nor the decay of the start flow, nor BDF2"]
fn s1_known_miss() {
    let mut ok = true;
    for x in [PISO_TURNING, PISO_AT_REST, PIMPLE_AT_REST]
        .into_iter()
        .chain(BDF2_SETUPS)
    {
        ok &= s1(x) == [true, true];
    }
    assert!(ok);
}

#[test]
fn s3_the_estimate_inside_a_step_tells_the_two_sides_apart() {
    let first = |co: f64, steps: usize| {
        let mut r = Run::new(EULER, 1, 2, CENTRAL);
        let dt = r.dt(co);
        let mut c = LagCheck::new(0, LagAction::Warn);
        r.s.settings.moving_mesh_lag = true;
        let mut out = Vec::new();
        for n in 1..=steps {
            c.start = n;
            r.s.settings.pressure_lag_check = [1, 3, 9, 27, 81].contains(&n).then_some(c);
            r.step(dt, true);
        }
        out.extend(r.s.lag_estimates.iter().map(|w| w.rho));
        out
    };
    let (low, high) = (first(7.0, 81), first(9.2, 27));
    let mut ok = met(
        "S3-",
        low.iter().all(|&x| x < 1.3),
        format!("at 7: {low:.3?} (below 1.3)"),
    );
    ok &= met(
        "S3+",
        high.iter().any(|&x| x >= 1.3),
        format!("at 9.2: {high:.3?} (one of at least 1.3)"),
    );
    assert!(ok);
}
