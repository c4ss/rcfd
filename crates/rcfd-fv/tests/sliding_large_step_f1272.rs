//! F-1272 (ADR 1315), library checks: the sliding order case of ADR 1286 diverges at steps of 8 q720 with one pressure corrector, on
//! the mesh at rest too (C), and is stable with two (A); the limit of the pressure-lag estimate of ADR 0073 from both sides (L);
//! the closed-form step with the convective part of the momentum diagonal (S) and without it (N). Limits as registered in ADR
//! 1315 before the registered run; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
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
const NU: f64 = 0.01;
const OMEGA: f64 = 2.0;

/// The steady flow between the cylinders and the field of the stream function `0.03 q^2 sin(3 theta)`.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// The order case with `corr` correctors, the estimate at the first step of `scheme`, and a pseudo-random start pressure of
/// size `seed`.
struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    n_rotor: usize,
}

impl Run {
    fn new(scheme: TimeScheme, corr: usize, seed: f64) -> Run {
        let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
        let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let cur = iface.mesh_at(0.25 * Q).unwrap();
        let n_rotor = cur.n_rotor_cells();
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
            *v = seed * ((c as f64 * 12.9898).sin() * 43758.5453).fract();
        }
        let mut st = PimpleSettings::pimple(NU, 3);
        st.convection = ConvScheme::Central;
        st.non_orth_correctors = 2;
        st.momentum_solver = TIGHT;
        st.pressure_solver = TIGHT;
        st.alpha_u = 1.0;
        st.alpha_p = 1.0;
        st.time_scheme = scheme;
        st.n_correctors = corr;
        st.moving_mesh_lag = true;
        let mut c = LagCheck::new(0, LagAction::Warn);
        c.start = if scheme == BDF2 { 2 } else { 1 };
        st.pressure_lag_check = Some(c);
        Run {
            s: PimpleSolver::new(g, u, p, st),
            join,
            n_rotor,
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

    fn umax(&self) -> f64 {
        largest(self.s.u.values.iter().map(|v| vec3::norm(*v)))
    }
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

/// What two runs whose start pressures differ by 1e-9 did.
struct Twin {
    /// The largest velocity difference after each step.
    d: Vec<f64>,
    umax: f64,
    rho: f64,
}

/// `steps` steps, fewer when the velocity passes 20.
fn twin(scheme: TimeScheme, corr: usize, dt: f64, turning: bool, steps: usize) -> Twin {
    let (mut a, mut b) = (Run::new(scheme, corr, 0.0), Run::new(scheme, corr, 1e-9));
    let (mut d, mut umax) = (Vec::new(), 0.0f64);
    while d.len() < steps && umax <= 20.0 {
        a.step(dt, turning);
        b.step(dt, turning);
        d.push(largest(
            (a.s.u.values.iter().zip(&b.s.u.values)).map(|(x, y)| vec3::norm(vec3::sub(*x, *y))),
        ));
        umax = umax.max(a.umax());
    }
    let rho = a.s.lag_estimates.first().map_or(f64::NAN, |w| w.rho);
    Twin { d, umax, rho }
}

/// The step that turns the rotor by `m Q`.
fn dt(m: f64) -> f64 {
    m * Q / OMEGA
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

const LARGE: [(&str, TimeScheme, f64, bool); 3] = [
    ("Euler 8 q720, turning", EULER, 8.0, true),
    ("Euler 8 q720, mesh at rest", EULER, 8.0, false),
    ("BDF2 12 q720, turning", BDF2, 12.0, true),
];

#[test]
fn a_two_correctors_are_stable() {
    let mut ok = true;
    for (name, scheme, m, turning) in LARGE {
        let t = twin(scheme, 2, dt(m), turning, 100);
        let decay = t.d[t.d.len() - 1] / t.d[0];
        ok &= met(
            "A",
            t.d.len() == 100 && t.umax <= 4.0 && decay <= 1.0,
            format!("{name}: umax {:.3} (4), d(100)/d(1) {decay:.2e} (1)", t.umax),
        );
    }
    assert!(ok);
}

#[test]
fn c_one_corrector_diverges() {
    let mut ok = true;
    for (name, scheme, m, turning) in LARGE {
        let t = twin(scheme, 1, dt(m), turning, 24);
        ok &= met(
            "C",
            t.umax > 20.0,
            format!("{name}: umax {:.1e} after {} steps (above 20)", t.umax, t.d.len()),
        );
    }
    assert!(ok);
}

fn below(id: &str, name: &str, scheme: TimeScheme, dt: f64) -> bool {
    let t = twin(scheme, 1, dt, true, 40);
    let decay = t.d[t.d.len() - 1] / t.d[0];
    met(
        id,
        t.rho < 1.0 && t.d.len() == 40 && decay <= 1.0,
        format!("{name}: estimate {:.3} (below 1), d(40)/d(1) {decay:.2e} (1)", t.rho),
    )
}

#[test]
fn l_the_limit_from_both_sides() {
    let mut ok = below("L-", "Euler 5 q720", EULER, dt(5.0));
    ok &= below("L-", "BDF2 7.5 q720", BDF2, dt(7.5));
    for (name, scheme, m) in [("Euler 7 q720", EULER, 7.0), ("BDF2 11 q720", BDF2, 11.0)] {
        let t = twin(scheme, 1, dt(m), true, 30);
        let grown = t.d.len() == 30 && t.d[29] >= 10.0 * t.d[9];
        ok &= met(
            "L+",
            t.rho >= 1.0 && (grown || t.umax > 20.0),
            format!(
                "{name}: estimate {:.3} (at least 1), {} steps, umax {:.2}, d(end)/d(10) {:.2e} (10)",
                t.rho,
                t.d.len(),
                t.umax,
                t.d[t.d.len() - 1] / t.d[9.min(t.d.len() - 1)]
            ),
        );
    }
    assert!(ok);
}

#[test]
fn s_the_closed_form_step_needs_the_convective_part() {
    // per cell and volume: the viscous coefficients, and the outflow relative to the mesh
    let r = Run::new(EULER, 1, 0.0);
    let g = &r.s.geom;
    let m = &g.mesh;
    let (own, nei, cc, cf, vol) = (
        m.owner(),
        m.neighbour(),
        m.cell_centres(),
        m.face_centres(),
        m.cell_volumes(),
    );
    let (mut viscous, mut both) = (vec![0.0; g.n_cells()], vec![0.0; g.n_cells()]);
    for (f, s) in m.face_area_vectors().iter().enumerate() {
        if g.empty[f] {
            continue;
        }
        let inside = f < g.n_internal;
        let to = if inside { cc[nei[f]] } else { cf[f] };
        let c = NU * vec3::norm(*s) / vec3::norm(vec3::sub(to, cc[own[f]]));
        // the faces of rotor cells alone turn; the interface has no mesh flux
        let mesh = if own[f] < r.n_rotor && (!inside || nei[f] < r.n_rotor) {
            vec3::dot(vec3::scale(vec3::cross(Z, cf[f]), OMEGA), *s)
        } else {
            0.0
        };
        let flux = r.s.phi[f] - mesh;
        viscous[own[f]] += c / vol[own[f]];
        both[own[f]] += (c + flux.max(0.0)) / vol[own[f]];
        if inside {
            viscous[nei[f]] += c / vol[nei[f]];
            both[nei[f]] += (c + (-flux).max(0.0)) / vol[nei[f]];
        }
    }
    let [viscous, both] = [viscous, both].map(|a| 1.0 / largest(a.into_iter()));
    let name = format!("step {both:.4}, {:.2} q720", both * OMEGA / Q);
    let mut ok = below("S", &name, EULER, both);
    ok &= met(
        "N",
        viscous >= dt(8.0),
        format!(
            "viscous part alone: step {viscous:.4} (at least {:.4}, which diverges)",
            dt(8.0)
        ),
    );
    assert!(ok);
}
