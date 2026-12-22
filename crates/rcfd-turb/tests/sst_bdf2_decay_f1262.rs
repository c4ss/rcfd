//! F-1262 (ADR 1304), library checks of k-omega SST in the BDF2 step of a sliding mesh: V (a uniform decaying k and omega with
//! variable steps against the recurrence of one cell) and O (the order case of ADR 1286 S1 with a limit on its ratios). The
//! runs are those of `sliding_bdf2_sst_f1047.rs`. Limits as registered in ADR 1304 before the registered run; each test prints
//! its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_turb::KOmegaSst;
use std::f64::consts::TAU;
use std::sync::{Arc, Mutex};

const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};
const Q: f64 = TAU / 720.0;
const BDF2: TimeScheme = TimeScheme::Bdf2;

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

/// The pair of the order case with the rotor turned by `0.25 Q`, its walls turning at `omega` or, with `None`, a uniform flow.
struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    model: Arc<Mutex<KOmegaSst>>,
    omega: f64,
}

/// The start of the order case.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = 2.0 * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

impl Run {
    fn new(uniform: Option<Vec3>, nu: f64, (k, w): (f64, f64), scheme: TimeScheme) -> Run {
        let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
        let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let mut cur = iface.mesh_at(0.25 * Q).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        let g = Arc::new(FvGeometry::new(Arc::new(cur.mesh.clone())).unwrap());
        let mut u = VectorField::from_fn("U", &g, |x| uniform.unwrap_or_else(|| start(x)));
        let cf = g.mesh.face_centres();
        let wall = |f: usize| uniform.unwrap_or(vec3::scale(vec3::cross(Z, cf[f]), 2.0));
        let v = g.mesh.patch("cylinder").unwrap().faces().map(wall).collect();
        u.set_bc(&g, "cylinder", Box::new(FixedValue(Profile::PerFace(v))))
            .unwrap();
        u.set_bc(
            &g,
            "farfield",
            Box::new(FixedValue::vector(uniform.unwrap_or(vec3::ZERO))),
        )
        .unwrap();
        let mut st = PimpleSettings::pimple(nu, 3);
        st.convection = ConvScheme::Central;
        st.non_orth_correctors = 2;
        st.momentum_solver = TIGHT;
        st.pressure_solver = TIGHT;
        st.alpha_u = 1.0;
        st.alpha_p = 1.0;
        st.time_scheme = scheme;
        let mut m = KOmegaSst::new(g.clone(), nu, &["cylinder", "farfield"], k, w).unwrap();
        m.solver = TIGHT;
        for patch in ["cylinder", "farfield"] {
            if uniform.is_some() {
                m.omega.set_bc(&g, patch, Box::new(ZeroGradient)).unwrap();
                m.k.set_bc(&g, patch, Box::new(ZeroGradient)).unwrap();
            } else {
                m.k.set_bc(&g, patch, Box::new(FixedValue::scalar(0.0))).unwrap();
            }
        }
        let walls = if uniform.is_some() {
            vec![]
        } else {
            vec!["cylinder".to_string()]
        };
        let mut join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, walls, false, 1.0, nu);
        join.set_bdf2(scheme == BDF2).unwrap();
        let p = ScalarField::uniform("p", &g, 0.0);
        Run {
            s: PimpleSolver::new(g, u, p, st),
            join,
            model: Arc::new(Mutex::new(m)),
            omega: if uniform.is_some() { 1.0 } else { 2.0 },
        }
    }

    fn advance(&mut self, steps: usize, dt: f64) {
        let omega = self.omega;
        let angle = Box::new(move |t| 0.25 * Q + omega * t);
        let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
        for _ in 0..steps {
            self.model.lock().unwrap().begin_step(dt, self.s.settings.time_scheme);
            let (join, lent) = (&mut self.join, Box::new(Lent(self.model.clone())));
            self.s
                .with_sliding_closure(lent, |s| step_explicit(&mut src, join, s, dt))
                .unwrap();
        }
    }
}

fn rms(a: &[f64], b: &[f64]) -> f64 {
    (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / a.len() as f64).sqrt()
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The set-up of ADR 1304 amendment 2.
#[test]
fn v_decay_with_variable_steps_is_one_cell() {
    assert!(decay([0.003, 0.0015, 0.0045], 0.95));
}

/// Measured 6.1e-2 against 1e-12: the flow diverges at the step 0.0075, with Euler too and before F-1262.
#[test]
#[ignore = "record of ADR 1304 amendment 2: defective set-up"]
fn v_first_setup() {
    assert!(decay([0.005, 0.0025, 0.0075], 1.15));
}

fn decay(steps: [f64; 3], speed: f64) -> bool {
    let u0 = [1.0, 0.5, 0.0];
    let mut run = Run::new(Some(u0), 1e-3, (1.0, 2.0), BDF2);
    run.omega = speed;
    // [k, omega] of one cell at the last two levels
    let (mut now, mut old) = ([1.0, 2.0], [1.0, 2.0]);
    let (mut dt_old, mut worst) = (None, 0.0f64);
    for n in 0..24 {
        let dt = steps[n % 3];
        run.advance(1, dt);
        let (c0, rhs) = match dt_old {
            None => (1.0, now),
            Some(d) => {
                let r: f64 = dt / d;
                let (c1, c2) = (1.0 + r, r * r / (1.0 + r));
                ((1.0 + 2.0 * r) / (1.0 + r), [0, 1].map(|i| c1 * now[i] - c2 * old[i]))
            }
        };
        (old, dt_old) = (now, Some(dt));
        for _ in 0..3 {
            let w = now[1];
            now = [rhs[0] / (c0 + 0.09 * w * dt), rhs[1] / (c0 + 0.075 * w * dt)];
        }
        let m = run.model.lock().unwrap();
        for (v, want) in [(&m.k.values, now[0]), (&m.omega.values, now[1])] {
            for x in v {
                let e = (x / want - 1.0).abs();
                worst = if e.is_nan() { f64::INFINITY } else { worst.max(e) };
            }
        }
    }
    assert!(now[0] < 0.995);
    let du = (run.s.u.values.iter())
        .map(|v| vec3::norm(vec3::sub(*v, u0)))
        .fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) });
    met(
        "V",
        worst <= 1e-12 && du <= 1e-10,
        format!("largest difference {worst:.2e} (1e-12), velocity {du:.2e} (1e-10)"),
    )
}

#[test]
fn o_order_in_time() {
    let run = |m: f64| {
        let mut r = Run::new(None, 0.01, (0.01, 5.0), BDF2);
        r.advance((128.0 / m) as usize, m * Q / 2.0);
        let model = r.model.lock().unwrap();
        let flat: Vec<f64> = r.s.u.values.iter().flatten().copied().collect();
        [flat, model.k.values.clone(), model.omega.values.clone()]
    };
    let (a, b, c) = (run(4.0), run(2.0), run(0.5));
    let mut ok = true;
    for (i, name) in ["velocity", "k", "omega"].iter().enumerate() {
        let e = [rms(&a[i], &c[i]), rms(&b[i], &c[i])];
        let ratio = e[0] / e[1];
        ok &= met(
            "O",
            ratio >= 3.5,
            format!("{name}: {:.4e}, {:.4e}, ratio {ratio:.3} (3.5)", e[0], e[1]),
        );
    }
    assert!(ok);
}
