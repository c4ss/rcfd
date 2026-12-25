//! F-1358 (ADR 1437) L1: a sub-iterated or strongly coupled step whose flow is not finite keeps the guard's record of the trial;
//! the solver is put back as before, and the next good step clears the record.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fsi::{strong_step, BodyCoupling, Relaxation, StrongCoupling};
use rcfd_fv::motion_coupling::{step_implicit, RotationCoupling};
use rcfd_fv::motion_mesh::{SlidingJoin, SlidingPair, SolvedRotation};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::region_dof::{DofSpec, DofSystem, MotionSpec};
use rcfd_fv::sixdof::{Body, BodySpec, BodyState, Integrator};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, annulus_sector, box_mesh, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::FRAC_PI_3;
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const DT: f64 = 0.01;
const NU: f64 = 0.01;
/// The good steps before the bad one.
const GOOD: usize = 3;
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn settings(scheme: TimeScheme) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(NU, 3);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 6;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.time_scheme = scheme;
    st
}

/// A steady flow between cylinders and waves around.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (6.0 * t).cos();
    let ut = 2.0 * (4.0 / (3.0 * r) - r / 3.0) - 0.06 * q * r * (5.0 - 2.0 * r * r) * (6.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn rotor_flow(mesh: &Mesh, scheme: TimeScheme) -> PimpleSolver {
    let g = geom_of(mesh);
    let mut u = VectorField::from_fn("U", &g, start);
    for (wall, speed) in [("inner", 2.0), ("outer", 0.0)] {
        let cf = g.mesh.face_centres();
        let v = g.mesh.patch(wall).unwrap().faces();
        let v = v.map(|f| vec3::scale(vec3::cross(Z, cf[f]), speed)).collect();
        u.set_bc(&g, wall, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    PimpleSolver::new(g, u, p, settings(scheme))
}

fn pair(sector: bool) -> SlidingPair {
    if sector {
        let a = annulus_sector(24, 8, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
        let b = annulus_sector(20, 8, 1.5, 2.0, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap();
        let cur = iface.mesh_turned(0.0).unwrap();
        SlidingPair::Sector {
            iface,
            cur,
            coupled: true,
        }
    } else {
        let a = annulus_3d(72, 6, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
        let b = annulus_3d(60, 6, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
        let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, Z, 1e-8).unwrap();
        let cur = iface.mesh_at(0.0).unwrap();
        SlidingPair::Annulus { iface, cur }
    }
}

/// The piston of ADR 0250, moved as a whole with its channel.
fn channel() -> (Mesh, PimpleSolver) {
    let mesh = box_mesh([20, 2, 2], [1.0, 0.2, 0.2], [Grading::Uniform; 3]).unwrap();
    let g = geom_of(&mesh);
    let mut u = VectorField::uniform("U", &g, vec3::ZERO);
    for name in ["ymin", "ymax", "zmin", "zmax"] {
        u.set_bc(&g, name, Box::new(ZeroGradient)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = settings(TimeScheme::ImplicitEuler);
    st.non_orth_correctors = 0;
    (mesh, PimpleSolver::new(g, u, p, st))
}

/// The points of the channel with its wall at `x`, the open end at rest.
fn squeezed(mesh: &Mesh, x: f64) -> Vec<Vec3> {
    mesh.points()
        .iter()
        .map(|p| [p[0] + x * (1.0 - p[0]), p[1], p[2]])
        .collect()
}

/// Three good steps, one with a viscosity that is not a number, and a good one: what the solver keeps after each.
fn keeps_the_record(what: &str, s: &mut PimpleSolver, step: &mut dyn FnMut(&mut PimpleSolver) -> Result<(), String>) {
    for _ in 0..GOOD {
        step(s).unwrap();
        assert!(s.trial_divergence.is_none(), "{what}: after a good step");
    }
    let state = |s: &PimpleSolver| {
        let points = s.geom.mesh.points().iter().flatten();
        let u = s.u.values.iter().flatten();
        let bits = u.chain(&s.p.values).chain(&s.phi).chain(points).map(|x| x.to_bits());
        (bits.collect::<Vec<_>>(), s.time.to_bits(), s.history.len())
    };
    let before = state(s);
    s.settings.nu = f64::NAN;
    let e = step(s).expect_err(what);
    let d = s
        .trial_divergence
        .clone()
        .unwrap_or_else(|| panic!("{what}: no record; {e}"));
    println!("{what}: {e}; {}", d.message(None));
    assert!(d.step == GOOD + 1 && !d.value.is_finite(), "{what}: {d:?}");
    assert!(
        s.diverged.is_none() && state(s) == before,
        "{what}: the solver is put back"
    );
    s.settings.nu = NU;
    step(s).unwrap();
    assert!(s.trial_divergence.is_none(), "{what}: the next step clears it");
}

#[test]
fn l1_the_implicit_step() {
    for sector in [false, true] {
        let mut join = SlidingJoin::new(pair(sector), vec!["inner".into()], false, 1.0, NU);
        let motion = MotionSpec {
            name: "rotor".into(),
            region: None,
            dofs: vec![DofSpec::rotation("spin", Z, vec3::ZERO, 1.0).starting(0.0, 2.0)],
        };
        let system = DofSystem::new(vec![motion], vec![]).unwrap();
        let sectors = if sector { 6 } else { 1 };
        let mut source = SolvedRotation::new(system, "rotor", "spin", Integrator::Rk4, sectors).unwrap();
        let mut s = rotor_flow(join.mesh(), TimeScheme::ImplicitEuler);
        let c = RotationCoupling {
            relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
            tolerance: 1e-8,
            torque_scale: 0.0,
            max_iterations: 20,
        };
        keeps_the_record(&format!("implicit, sector {sector}"), &mut s, &mut |s| {
            step_implicit(&mut source, &mut join, s, DT, &c).map(drop)
        });
    }
}

#[test]
fn l1_the_strong_coupling_of_a_body() {
    let (mesh, mut flow) = channel();
    let wall = || vec!["xmin".to_string()];
    let mut spec = BodySpec::new(0.04, [1.0; 3]);
    spec.translation_locked = [false, true, true];
    spec.stiffness = [3.0, 0.0, 0.0];
    let mut body = Body::new(spec, BodyState::at([0.0; 3])).unwrap();
    body.state.v = [0.5, 0.0, 0.0];
    let coupling = BodyCoupling {
        rho: 1.0,
        nu: NU,
        force_patches: wall(),
        follow_patches: wall(),
        integrator: Integrator::Rk4,
    };
    let strong = StrongCoupling {
        relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
        tolerance: 1e-8,
        force_scale: 1e-3,
        moment_scale: 0.0,
        max_iterations: 30,
    };
    keeps_the_record("strong", &mut flow, &mut |s| {
        let points = &mut |b: &Body| Ok(squeezed(&mesh, b.state.x[0]));
        strong_step(s, &mut body, DT, &coupling, &strong, points).map(drop)
    });
}
