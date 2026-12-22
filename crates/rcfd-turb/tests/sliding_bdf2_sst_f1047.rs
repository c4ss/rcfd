//! F-1047 (ADR 1286): k-omega SST in the BDF2 step of a sliding mesh. S1 (the order case of `sliding_bdf2_f1047.rs` with
//! SST: the ratios are reported) and F1 (a decaying uniform k and omega against ADR 1273's closed form). Limits as registered
//! in ADR 1286 before this code ran; each test prints its numbers.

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
    tol_rel: 1e-13,
    max_iter: 5000,
};
const Q: f64 = TAU / 720.0;
const EULER: TimeScheme = TimeScheme::ImplicitEuler;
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

#[test]
fn s1_ratio_of_the_order_case_with_sst() {
    for scheme in [BDF2, EULER] {
        let run = |m: f64| {
            let mut r = Run::new(None, 0.01, (0.01, 5.0), scheme);
            r.advance((128.0 / m) as usize, m * Q / 2.0);
            let model = r.model.lock().unwrap();
            let flat: Vec<f64> = r.s.u.values.iter().flatten().copied().collect();
            [flat, model.k.values.clone(), model.omega.values.clone()]
        };
        let (a, b, c) = (run(4.0), run(2.0), run(0.5));
        for (i, name) in ["velocity", "k", "omega"].iter().enumerate() {
            let e = [rms(&a[i], &c[i]), rms(&b[i], &c[i])];
            println!(
                "S1 {scheme:?} {name}: {:.4e}, {:.4e}, ratio {:.3} (reported)",
                e[0],
                e[1],
                e[0] / e[1]
            );
            assert!(e.iter().all(|x| x.is_finite()));
        }
    }
}

#[test]
fn f1_decay_of_a_uniform_k_and_omega() {
    let mut worst = [0.0f64; 2];
    for (i, scheme) in [BDF2, EULER].into_iter().enumerate() {
        let mut r = Run::new(Some([1.0, 0.5, 0.0]), 1e-3, (1.0, 2.0), scheme);
        r.advance(40, 0.005);
        let a = 1.0 + 0.075 * 2.0 * 0.2;
        let (k, w) = (f64::powf(a, -0.09 / 0.075), 2.0 / a);
        let m = r.model.lock().unwrap();
        let e = |v: &[f64], x: f64| v.iter().fold(0.0f64, |t, y| t.max((y / x - 1.0).abs()));
        let (ek, ew) = (e(&m.k.values, k), e(&m.omega.values, w));
        println!("F1 {scheme:?}: k {ek:.3e}, omega {ew:.3e} (BDF2: 1e-5)");
        worst[i] = if ek.is_nan() || ew.is_nan() {
            f64::INFINITY
        } else {
            ek.max(ew)
        };
    }
    assert!(worst[0] <= 1e-5, "F1 missed: {:.3e}", worst[0]);
}
