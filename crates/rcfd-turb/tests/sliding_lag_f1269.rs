//! F-1269 (ADR 1311), library checks: a uniform flow at a large viscosity on the turning annulus stays uniform with two pressure
//! correctors (A) and diverges with one (C), on a fixed ring too (R), at the rate of the pressure-lag estimate of ADR 0073 (G),
//! on the two sides of its limit (L) and not below the closed-form step (S). Limits as registered in ADR 1311 before the
//! registered run; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{LagAction, LagCheck, PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::Mesh;
use rcfd_turb::KOmegaSst;
use std::f64::consts::TAU;
use std::sync::{Arc, Mutex};

const Z: Vec3 = [0.0, 0.0, 1.0];
const U0: Vec3 = [1.0, 0.5, 0.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};
const Q: f64 = TAU / 720.0;
const EULER: TimeScheme = TimeScheme::ImplicitEuler;
const BDF2: TimeScheme = TimeScheme::Bdf2;
/// The laminar viscosity: that of the k-omega SST runs, 1e-3 + 1/2.
const NU: f64 = 0.501;
const PATCHES: [&str; 2] = ["cylinder", "farfield"];

struct Lent(Arc<Mutex<KOmegaSst>>);

impl SlidingClosure for Lent {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        let mut m = self.0.lock().unwrap();
        m.move_to(step).map_err(|e| e.to_string())?;
        Ok(m.nu_face())
    }
    fn sweep(&mut self, u: &VectorField, relative_flux: &[f64]) -> Vec<f64> {
        let mut m = self.0.lock().unwrap();
        m.update(u, relative_flux);
        m.nu_face()
    }
    fn save(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
    fn rewind(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
}

fn ring(n: usize, r0: f64, r1: f64) -> Mesh {
    cylinder_ogrid(n, 8, r0, r1, Grading::Uniform, 0.1).unwrap()
}

/// The uniform flow on `g`: 3 outer iterations without relaxation, `corr` correctors, the estimate at the first step of
/// `scheme`, and a pseudo-random start pressure of size `seed`.
fn flow(g: &Arc<FvGeometry>, nu: f64, scheme: TimeScheme, corr: usize, seed: f64) -> PimpleSolver {
    let mut u = VectorField::uniform("U", g, U0);
    for p in PATCHES {
        u.set_bc(g, p, Box::new(FixedValue::vector(U0))).unwrap();
    }
    let mut p = ScalarField::uniform("p", g, 0.0);
    for (c, v) in p.values.iter_mut().enumerate() {
        *v = seed * ((c as f64 * 12.9898).sin() * 43758.5453).fract();
    }
    let mut st = PimpleSettings::pimple(nu, 3);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 2;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.n_correctors = corr;
    st.time_scheme = scheme;
    st.moving_mesh_lag = true;
    let mut c = LagCheck::new(0, LagAction::Warn);
    c.start = if scheme == BDF2 { 2 } else { 1 };
    st.pressure_lag_check = Some(c);
    PimpleSolver::new(g.clone(), u, p, st)
}

/// The largest velocity error over the cells.
fn err(s: &PimpleSolver) -> f64 {
    (s.u.values.iter())
        .map(|v| vec3::norm(vec3::sub(*v, U0)))
        .fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

/// The annulus pair of ADR 1286 F1, laminar, or k-omega SST with k = 1 and omega = 2.
struct Pair {
    s: PimpleSolver,
    join: SlidingJoin,
    model: Option<Arc<Mutex<KOmegaSst>>>,
    omega: f64,
}

impl Pair {
    fn new(sst: bool, scheme: TimeScheme, corr: usize, seed: f64, omega: f64) -> Pair {
        let (a, b) = (ring(144, 1.0, 1.5), ring(120, 1.5, 2.0));
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let mut cur = iface.mesh_at(0.25 * Q).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        let g = Arc::new(FvGeometry::new(Arc::new(cur.mesh.clone())).unwrap());
        let nu = if sst { 1e-3 } else { NU };
        let model = sst.then(|| {
            let mut m = KOmegaSst::new(g.clone(), nu, &PATCHES, 1.0, 2.0).unwrap();
            m.solver = TIGHT;
            for p in PATCHES {
                m.omega.set_bc(&g, p, Box::new(ZeroGradient)).unwrap();
                m.k.set_bc(&g, p, Box::new(ZeroGradient)).unwrap();
            }
            Arc::new(Mutex::new(m))
        });
        let mut join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, vec![], false, 1.0, nu);
        join.set_bdf2(scheme == BDF2).unwrap();
        Pair {
            s: flow(&g, nu, scheme, corr, seed),
            join,
            model,
            omega,
        }
    }

    fn step(&mut self, dt: f64) -> f64 {
        let omega = self.omega;
        let angle = Box::new(move |t| 0.25 * Q + omega * t);
        let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
        let join = &mut self.join;
        match &self.model {
            None => step_explicit(&mut src, join, &mut self.s, dt).unwrap(),
            Some(m) => {
                m.lock().unwrap().begin_step(dt, self.s.settings.time_scheme);
                let lent = Box::new(Lent(m.clone()));
                (self.s)
                    .with_sliding_closure(lent, |s| step_explicit(&mut src, join, s, dt))
                    .unwrap()
            }
        };
        err(&self.s)
    }
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The four recorded runs of ADR 1304 amendment 2.
const RECORDED: [(&str, TimeScheme, [f64; 3]); 4] = [
    ("Euler, steps in turn", EULER, [0.005, 0.0025, 0.0075]),
    ("BDF2, steps in turn", BDF2, [0.005, 0.0025, 0.0075]),
    ("Euler, 0.0075", EULER, [0.0075; 3]),
    ("BDF2, 0.0075", BDF2, [0.0075; 3]),
];

#[test]
fn a_two_correctors_keep_the_flow_uniform() {
    let mut ok = true;
    for (name, scheme, dt) in RECORDED {
        let mut run = Pair::new(true, scheme, 2, 0.0, 1.0);
        let worst = (0..100).map(|i| run.step(dt[i % 3])).fold(0.0, f64::max);
        ok &= met("A", worst <= 1e-10, format!("{name}: {worst:.2e} (1e-10)"));
    }
    assert!(ok);
}

#[test]
fn c_one_corrector_diverges() {
    let mut ok = true;
    for (name, scheme, dt) in RECORDED {
        let mut run = Pair::new(true, scheme, 1, 0.0, 1.0);
        let at = (0..100).find(|i| run.step(dt[i % 3]) > 1e-2);
        ok &= met(
            "C",
            at.is_some(),
            format!("{name}: above 1e-2 at step {:?}", at.map(|i| i + 1)),
        );
    }
    assert!(ok);
}

#[test]
fn r_it_is_not_the_sliding_step() {
    let mut rest = Pair::new(false, EULER, 1, 1e-9, 0.0);
    let e: Vec<f64> = (0..6).map(|_| rest.step(0.0075)).collect();
    let mut ok = met(
        "R",
        e[5] / e[4] >= 10.0,
        format!("rotor at rest: growth {:.1} (10)", e[5] / e[4]),
    );
    let g = Arc::new(FvGeometry::new(Arc::new(ring(144, 1.0, 1.5))).unwrap());
    let fixed = |corr: usize| {
        let mut s = flow(&g, NU, EULER, corr, 1e-9);
        let one = |_| {
            s.step(0.0075);
            err(&s)
        };
        (0..8).map(one).collect::<Vec<f64>>()
    };
    let e = fixed(1);
    ok &= met(
        "R",
        e[5] / e[4] >= 10.0,
        format!("fixed ring: growth {:.1} (10)", e[5] / e[4]),
    );
    let e = fixed(2);
    ok &= met(
        "R",
        e[7] <= e[0],
        format!("fixed ring, two correctors: err(8)/err(1) {:.2e} (1)", e[7] / e[0]),
    );
    assert!(ok);
}

/// `steps` seeded laminar steps with one corrector: the errors and the estimate.
fn seeded(scheme: TimeScheme, dt: f64, steps: usize) -> (Vec<f64>, f64) {
    let mut run = Pair::new(false, scheme, 1, 1e-9, 1.0);
    let e = (0..steps).map(|_| run.step(dt)).collect();
    (e, run.s.lag_estimates[0].rho)
}

#[test]
fn g_the_growth_is_that_of_the_estimate() {
    let mut ok = true;
    for (name, scheme, dt) in [("Euler", EULER, 0.003), ("BDF2", BDF2, 0.0045)] {
        let (e, rho) = seeded(scheme, dt, 12);
        let growth = (e[11] / e[7]).powf(0.25);
        ok &= met(
            "G",
            (growth / rho - 1.0).abs() <= 0.1,
            format!("{name} {dt}: growth {growth:.3}, estimate {rho:.3} (10 %)"),
        );
    }
    assert!(ok);
}

#[test]
fn l_the_limit_from_both_sides() {
    let mut ok = true;
    for (name, scheme, below, above) in [("Euler", EULER, 0.0015, 0.0020), ("BDF2", BDF2, 0.00225, 0.0030)] {
        let (e, rho) = seeded(scheme, below, 100);
        ok &= met(
            "L-",
            rho < 1.0 && e[99] <= e[0],
            format!(
                "{name} {below}: estimate {rho:.3}, err(100)/err(1) {:.2e} (1)",
                e[99] / e[0]
            ),
        );
        let (e, rho) = seeded(scheme, above, 40);
        ok &= met(
            "L+",
            rho >= 1.0 && e[39] >= 10.0 * e[9],
            format!(
                "{name} {above}: estimate {rho:.3}, err(40)/err(10) {:.2e} (10)",
                e[39] / e[9]
            ),
        );
    }
    assert!(ok);
}

#[test]
fn s_the_closed_form_step_is_below_the_limit() {
    // the largest sum over the faces of a cell of nu |S| / (d V)
    let g = Pair::new(false, EULER, 1, 0.0, 1.0).s.geom.clone();
    let m = &g.mesh;
    let (own, nei, cc, cf) = (m.owner(), m.neighbour(), m.cell_centres(), m.face_centres());
    let mut a = vec![0.0; g.n_cells()];
    for (f, s) in m.face_area_vectors().iter().enumerate() {
        if g.empty[f] {
            continue;
        }
        let inside = f < g.n_internal;
        let to = if inside { cc[nei[f]] } else { cf[f] };
        let c = NU * vec3::norm(*s) / vec3::norm(vec3::sub(to, cc[own[f]]));
        a[own[f]] += c / m.cell_volumes()[own[f]];
        if inside {
            a[nei[f]] += c / m.cell_volumes()[nei[f]];
        }
    }
    let dt = 1.0 / a.iter().copied().fold(0.0, f64::max);
    let (e, rho) = seeded(EULER, dt, 100);
    assert!(met(
        "S",
        rho < 1.0 && e[99] <= e[0],
        format!(
            "step {dt:.3e}: estimate {rho:.3} (1), err(100)/err(1) {:.2e} (1)",
            e[99] / e[0]
        ),
    ));
}
