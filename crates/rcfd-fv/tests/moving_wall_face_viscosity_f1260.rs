//! F-1260 (ADR 1351): the load of a moving wall takes the face viscosity of the flow when one is set, with the explicit step
//! (A1) and with the strong coupling (A2), and the strong coupling puts a lent turbulence closure back to the start of the
//! step in every iteration (A3), after a failure (A4), or refuses it (A5). AN is the negative control of A1 and A2.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::fsi::{strong_step_motion, BodyCoupling, CouplingStep, StrongCoupling, WallPressure};
use rcfd_fv::motion_mesh::{MeshTechnique, MovingMesh};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sixdof::{patch_force_moment, patch_force_moment_face_viscosity, Integrator};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use std::sync::{Arc, Mutex};

const RHO: f64 = 1.2;
const NU: f64 = 0.1;
const DT: f64 = 0.05;
/// Mass of the wall [kg] and its speed at the start [m/s].
const MASS: f64 = 0.5;
const SPEED: f64 = 0.2;
const ABOUT: Vec3 = [0.3, -0.2, 0.1];

fn wall() -> Vec<String> {
    vec!["ymin".to_string()]
}

/// A viscosity of 2 to 4 times `NU` that differs from face to face and grows with `state`.
fn viscosity(state: f64, n_faces: usize) -> Vec<f64> {
    (0..n_faces)
        .map(|f| NU * (2.0 + 0.5 * (f % 5) as f64) * (1.0 + 0.1 * state))
        .collect()
}

fn tight() -> SolveControl {
    SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-13,
        max_iter: 5000,
    }
}

/// The channel with a sheared flow; `ymin` is the wall that moves along x.
fn channel() -> PimpleSolver {
    let mesh = box_mesh([8, 6, 1], [2.0, 1.0, 0.25], [Grading::Uniform; 3]).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &g, vec3::ZERO);
    for (v, x) in u.values.iter_mut().zip(g.mesh.cell_centres()) {
        *v = [x[1] * (2.0 - x[1]), 0.02 * x[0], 0.0];
    }
    for (name, v) in [
        ("xmin", [0.7, 0.0, 0.0]),
        ("ymax", [1.0, 0.0, 0.0]),
        ("ymin", vec3::ZERO),
    ] {
        u.set_bc(&g, name, Box::new(FixedValue::vector(v))).unwrap();
    }
    for name in ["xmax", "zmin", "zmax"] {
        u.set_bc(&g, name, Box::new(ZeroGradient)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    for (v, x) in p.values.iter_mut().zip(g.mesh.cell_centres()) {
        *v = 0.3 * (2.0 - x[0]) + 0.1 * x[1];
    }
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut settings = PimpleSettings::piso(NU);
    settings.n_outer = 2;
    settings.momentum_solver = tight();
    settings.pressure_solver = tight();
    PimpleSolver::new(g, u, p, settings)
}

fn bits(x: impl IntoIterator<Item = f64>) -> Vec<u64> {
    x.into_iter().map(f64::to_bits).collect()
}

fn load_bits((f, m): (Vec3, Vec3)) -> Vec<u64> {
    bits(f.into_iter().chain(m))
}

/// Everything of the flow that a step changes.
fn flow_bits(s: &PimpleSolver) -> Vec<u64> {
    let mut v = bits(s.u.values.iter().flatten().copied());
    v.extend(bits(s.p.values.iter().chain(&s.phi).copied()));
    v.extend(bits(s.geom.mesh.points().iter().flatten().copied()));
    v.extend(bits(s.nu_face.iter().flatten().copied()));
    v.push(s.time.to_bits());
    v
}

fn molecular(s: &PimpleSolver) -> (Vec3, Vec3) {
    patch_force_moment(&s.geom, &s.u, &s.p, RHO, NU, &wall(), ABOUT).unwrap()
}

fn effective(s: &PimpleSolver) -> (Vec3, Vec3) {
    let nu = s.nu_face.as_ref().unwrap();
    patch_force_moment_face_viscosity(&s.geom, &s.u, &s.p, RHO, nu, &wall(), ABOUT).unwrap()
}

/// `|a - b| / |b|` of the force along the wall.
fn apart(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> f64 {
    ((a.0[0] - b.0[0]) / b.0[0]).abs()
}

fn coupling() -> BodyCoupling {
    BodyCoupling {
        rho: RHO,
        nu: NU,
        force_patches: wall(),
        follow_patches: wall(),
        integrator: Integrator::Rk4,
    }
}

fn strong(max_iterations: usize) -> StrongCoupling {
    StrongCoupling {
        tolerance: 1e-9,
        max_iterations,
        ..StrongCoupling::aitken(1.0)
    }
}

/// The points of the channel moved by `dx` along x.
fn shifted(s: &PimpleSolver, dx: f64) -> Vec<Vec3> {
    s.geom.mesh.points().iter().map(|p| [p[0] + dx, p[1], p[2]]).collect()
}

fn step_with(
    s: &mut PimpleSolver,
    cap: usize,
    trial: &mut dyn FnMut(Vec3, Vec3) -> Result<(Vec<Vec3>, Vec3), String>,
) -> Result<CouplingStep, String> {
    let pressure = WallPressure::Extrapolated;
    strong_step_motion(
        s,
        ABOUT,
        DT,
        &coupling(),
        &strong(cap),
        pressure,
        &mut Vec::new(),
        trial,
    )
}

/// The shift of the wall in a step under the force `f` held over it.
fn shift(f: Vec3) -> f64 {
    SPEED * DT + 0.5 * f[0] / MASS * DT * DT
}

/// A closure whose state is the number of its sweeps.
struct Counting {
    state: Arc<Mutex<f64>>,
    saved: Option<f64>,
    keeps: bool,
    n_faces: usize,
}

impl SlidingClosure for Counting {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        assert_eq!(step.geom.mesh.n_faces(), self.n_faces);
        Ok(viscosity(*self.state.lock().unwrap(), self.n_faces))
    }
    fn sweep(&mut self, _u: &VectorField, _relative_flux: &[f64]) -> Vec<f64> {
        let mut state = self.state.lock().unwrap();
        *state += 1.0;
        viscosity(*state, self.n_faces)
    }
    fn save(&mut self) -> Result<(), String> {
        if !self.keeps {
            return Err("the model cannot keep its state".into());
        }
        self.saved = Some(*self.state.lock().unwrap());
        Ok(())
    }
    fn rewind(&mut self) -> Result<(), String> {
        *self.state.lock().unwrap() = self.saved.ok_or("nothing saved")?;
        Ok(())
    }
}

/// The channel with the closure's viscosity at its state 3, that state, and the closure.
fn turbulent(keeps: bool) -> (PimpleSolver, Arc<Mutex<f64>>, Box<Counting>) {
    let mut s = channel();
    let n_faces = s.geom.mesh.n_faces();
    let state = Arc::new(Mutex::new(3.0));
    s.nu_face = Some(viscosity(3.0, n_faces));
    let closure = Counting {
        state: state.clone(),
        saved: None,
        keeps,
        n_faces,
    };
    (s, state, Box::new(closure))
}

#[test]
fn a1_the_load_of_the_explicit_step() {
    let mut s = channel();
    let mesh = (*s.geom.mesh).clone();
    let technique = MovingMesh::new(
        mesh.clone(),
        FvGeometry::new(Arc::new(mesh)).unwrap(),
        true,
        wall(),
        wall(),
        Vec::new(),
        Vec::new(),
        SmoothingMethod::Laplacian,
        tight(),
        wall(),
        RHO,
        NU,
        WallPressure::Extrapolated,
    );
    let load = |s: &PimpleSolver| {
        let l = technique.load(s, ABOUT).unwrap();
        (l.force, l.moment)
    };
    assert_eq!(
        load_bits(load(&s)),
        load_bits(molecular(&s)),
        "A1 without a face viscosity"
    );
    s.nu_face = Some(viscosity(0.0, s.geom.mesh.n_faces()));
    let e = apart(load(&s), molecular(&s));
    println!("AN explicit: {e:.3e} (limit >= 1e-2)");
    assert_eq!(
        load_bits(load(&s)),
        load_bits(effective(&s)),
        "A1 with a face viscosity"
    );
    assert!(e >= 1e-2, "AN {e}");
}

#[test]
fn a2_the_load_of_the_strong_coupling() {
    for set in [false, true] {
        let mut s = channel();
        if set {
            s.nu_face = Some(viscosity(0.0, s.geom.mesh.n_faces()));
        }
        let want = if set { effective(&s) } else { molecular(&s) };
        let e = apart(want, molecular(&s));
        let start = shifted(&s, 0.0);
        let mut held = None;
        let out = step_with(&mut s, 1, &mut |f, m| {
            held = Some((f, m));
            let dx = shift(f);
            Ok((start.iter().map(|p| [p[0] + dx, p[1], p[2]]).collect(), ABOUT))
        })
        .unwrap();
        assert_eq!(load_bits(held.unwrap()), load_bits(want), "A2, face viscosity {set}");
        assert_eq!(load_bits((out.force, out.moment)), load_bits(want), "A2, the record");
        // the load of the end of the step, from the residual
        let end = if set { effective(&s) } else { molecular(&s) };
        let r = vec3::sub(end.0, want.0);
        assert_eq!(bits(out.force_residuals[0]), bits(r), "A2, the end of the step");
        if set {
            println!("AN strong: {e:.3e} (limit >= 1e-2)");
            assert!(e >= 1e-2, "AN {e}");
        }
    }
}

#[test]
fn a3_the_closure_takes_one_step_however_many_iterations() {
    let (mut s, state, closure) = turbulent(true);
    let start = shifted(&s, 0.0);
    let mut last = 0.0;
    let out = s
        .with_sliding_closure(closure, |s| {
            step_with(s, 40, &mut |f, _| {
                last = shift(f);
                Ok((start.iter().map(|p| [p[0] + last, p[1], p[2]]).collect(), ABOUT))
            })
        })
        .unwrap();
    println!("A3: {} iterations, residuals {:?}", out.iterations, out.residuals);
    assert!(out.converged && out.iterations > 1, "A3: {out:?}");

    // the last iteration alone
    let (mut once, state_once, closure) = turbulent(true);
    let points = shifted(&once, last);
    once.with_sliding_closure(closure, |s| step_with(s, 1, &mut |_, _| Ok((points.clone(), ABOUT))))
        .unwrap();
    let (a, b) = (*state.lock().unwrap(), *state_once.lock().unwrap());
    println!("A3: {a} sweeps against {b}, from 3");
    assert!(b > 3.0, "A3: the closure was not swept");
    assert_eq!(a.to_bits(), b.to_bits(), "A3: the state of the closure");
    assert!(flow_bits(&s) == flow_bits(&once), "A3: the flow");
}

#[test]
fn a4_a_failed_step_leaves_everything_as_it_was() {
    let (mut s, state, closure) = turbulent(true);
    let before = flow_bits(&s);
    let start = shifted(&s, 0.0);
    let seen = state.clone();
    let mut calls = 0;
    let e = s
        .with_sliding_closure(closure, |s| {
            step_with(s, 40, &mut |f, _| {
                calls += 1;
                if calls == 2 {
                    // back at the start of the step
                    assert_eq!(*seen.lock().unwrap(), 3.0, "A4: the second iteration starts elsewhere");
                    return Err("no pose".into());
                }
                let dx = shift(f);
                Ok((start.iter().map(|p| [p[0] + dx, p[1], p[2]]).collect(), ABOUT))
            })
        })
        .unwrap_err();
    assert!(e.contains("no pose (iteration 2)"), "{e}");
    assert_eq!(*state.lock().unwrap(), 3.0, "A4: the state of the closure");
    assert!(flow_bits(&s) == before, "A4: the flow");

    // a failure right after a flow step: the load of the end of the step is not finite
    let (mut s, state, closure) = turbulent(true);
    s.with_sliding_closure(closure, |s| {
        step_with(s, 40, &mut |f, _| {
            let dx = shift(f);
            let points = start.iter().map(|p| [p[0] + dx, p[1], p[2]]).collect();
            Ok((points, [f64::NAN; 3]))
        })
    })
    .unwrap_err();
    assert_eq!(*state.lock().unwrap(), 3.0, "A4: the state after a flow step");
    assert!(flow_bits(&s) == before, "A4: the flow after a flow step");
}

#[test]
fn a5_a_closure_that_cannot_keep_its_state_is_refused() {
    let (mut s, state, closure) = turbulent(false);
    let before = flow_bits(&s);
    let e = s
        .with_sliding_closure(closure, |s| {
            step_with(s, 40, &mut |_, _| panic!("A5: the step was begun"))
        })
        .unwrap_err();
    assert!(e.contains("cannot keep its state"), "{e}");
    assert_eq!(*state.lock().unwrap(), 3.0);
    assert!(flow_bits(&s) == before, "A5");
}
