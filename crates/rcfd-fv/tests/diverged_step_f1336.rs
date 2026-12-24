//! F-1336 (ADR 1410): a moving step whose flow has diverged is an error that names the step, the time and the divergence. Checks
//! E1 to E4 (`step_explicit` on every technique), I1 (`step_implicit`), I2 (the strong coupling of a body, the flow wall of the
//! solid coupling) and the control. The flow trips the guard by a small Courant limit, with finite fields, or diverges by itself.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{coupled_step, AtCap, CouplingSettings, FlowWall, Fluid, InterfaceMap, Participant, SprungWall};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fsi::{strong_step, BodyCoupling, Relaxation, StrongCoupling, WallPressure};
use rcfd_fv::motion_coupling::{step_implicit, RotationCoupling};
use rcfd_fv::motion_mesh::{
    step_explicit, DeformingRotorJoin, MeshTechnique, MotionSource, MovingMesh, Prescribed, SlidingJoin, SlidingPair,
    SolvedRotation, SolvedSource,
};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver, PimpleState, StepInfo};
use rcfd_fv::region_dof::{DofSpec, DofSystem, MotionSpec};
use rcfd_fv::sixdof::{Body, BodySpec, BodyState, Integrator};
use rcfd_fv::smoothing::SmoothingMethod;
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
/// A Courant limit that every flow exceeds.
const TRIP: f64 = 1e-30;
/// The good steps before the trip.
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

#[allow(clippy::large_enum_variant)]
enum Technique {
    Join(SlidingJoin),
    Deforming(DeformingRotorJoin),
    Moving(MovingMesh),
}

#[allow(clippy::large_enum_variant)]
enum Source {
    Prescribed(Prescribed),
    Solved(SolvedRotation),
}

/// A flow, a technique and a motion.
struct Set {
    s: PimpleSolver,
    technique: Technique,
    source: Source,
}

/// The solver of a caller's own copy.
struct Copy {
    geom: Arc<FvGeometry>,
    u: VectorField,
    state: PimpleState,
    history: Vec<StepInfo>,
}

fn bits<'a>(xs: impl IntoIterator<Item = &'a f64>) -> Vec<u64> {
    xs.into_iter().map(|x| x.to_bits()).collect()
}

impl Set {
    fn step(&mut self, dt: f64) -> Result<StepInfo, String> {
        let technique: &mut dyn MeshTechnique = match &mut self.technique {
            Technique::Join(t) => t,
            Technique::Deforming(t) => t,
            Technique::Moving(t) => t,
        };
        let source: &mut dyn MotionSource = match &mut self.source {
            Source::Prescribed(x) => x,
            Source::Solved(x) => x,
        };
        step_explicit(source, technique, &mut self.s, dt)
    }

    fn implicit(&mut self, cap: usize) -> Result<usize, String> {
        let (Technique::Join(join), Source::Solved(source)) = (&mut self.technique, &mut self.source) else {
            panic!("a solved rotation on the join");
        };
        let c = RotationCoupling {
            relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
            tolerance: 1e-8,
            torque_scale: 0.0,
            max_iterations: cap,
        };
        step_implicit(source, join, &mut self.s, DT, &c).map(|r| r.iterations)
    }

    /// What the caller holds beside the solver: the technique's mesh and image, the wall gradients it accepted, the motion.
    fn held(&self) -> (Vec<u64>, String) {
        let (mesh, image) = match &self.technique {
            Technique::Join(t) => (bits(t.mesh().points().iter().flatten()), t.image()),
            Technique::Deforming(t) => (bits(t.mesh().points().iter().flatten()), None),
            Technique::Moving(t) => (bits(&t.wall_dpdn), None),
        };
        let motion = match &self.source {
            Source::Prescribed(_) => String::new(),
            Source::Solved(x) => format!("{:?}", x.state()),
        };
        (mesh, format!("{image:?} {motion} t = {:?}", self.s.time))
    }

    fn copy(&self) -> Copy {
        Copy {
            geom: self.s.geom.clone(),
            u: self.s.u.clone(),
            state: self.s.snapshot(),
            history: self.s.history.clone(),
        }
    }

    fn put_back(&mut self, c: &Copy) {
        self.s.geom = c.geom.clone();
        self.s.u = c.u.clone();
        self.s.restore(&c.state).unwrap();
        self.s.history.clone_from(&c.history);
    }

    fn flow_bits(&self) -> Vec<u64> {
        let s = &self.s;
        let points = s.geom.mesh.points().iter().flatten();
        bits(
            s.u.values
                .iter()
                .flatten()
                .chain(&s.p.values)
                .chain(&s.phi)
                .chain(points),
        )
    }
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

fn turning() -> Source {
    Source::Prescribed(Prescribed::new(
        vec3::ZERO,
        Z,
        Box::new(|t| 2.0 * t),
        Box::new(|_| vec3::ZERO),
    ))
}

fn solved(sectors: usize) -> Source {
    let motion = MotionSpec {
        name: "rotor".into(),
        region: None,
        dofs: vec![DofSpec::rotation("spin", Z, vec3::ZERO, 1.0).starting(0.0, 2.0)],
    };
    let system = DofSystem::new(vec![motion], vec![]).unwrap();
    Source::Solved(SolvedRotation::new(system, "rotor", "spin", Integrator::Rk4, sectors).unwrap())
}

fn join(sector: bool, scheme: TimeScheme, source: Source) -> Set {
    let mut join = SlidingJoin::new(pair(sector), vec!["inner".into()], false, 1.0, NU);
    join.set_bdf2(scheme == TimeScheme::Bdf2).unwrap();
    Set {
        s: rotor_flow(join.mesh(), scheme),
        technique: Technique::Join(join),
        source,
    }
}

fn deforming() -> Set {
    let join = SlidingJoin::new(pair(false), vec!["inner".into()], false, 1.0, NU);
    let swell = Box::new(|x: Vec3, t: f64| vec3::scale([x[0], x[1], 0.0], 0.05 * t));
    let wall = vec!["inner".into()];
    let method = SmoothingMethod::Laplacian;
    let join = DeformingRotorJoin::new(join, wall, swell, &[], method, TIGHT, 0.0).unwrap();
    Set {
        s: rotor_flow(join.mesh(), TimeScheme::ImplicitEuler),
        technique: Technique::Deforming(join),
        source: turning(),
    }
}

/// A box with an inflow that moves up and down as a whole.
fn moving() -> Set {
    let mesh = box_mesh([12, 6, 1], [1.0, 0.5, 0.1], [Grading::Uniform; 3]).unwrap();
    let g = geom_of(&mesh);
    let mut u = VectorField::uniform("U", &g, [1.0, 0.0, 0.0]);
    u.set_bc(&g, "xmax", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let names = |n: &[&str]| n.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let technique = MovingMesh::new(
        mesh.clone(),
        FvGeometry::new(Arc::new(mesh)).unwrap(),
        true,
        names(&["ymin"]),
        names(&["ymin"]),
        Vec::new(),
        Vec::new(),
        SmoothingMethod::Laplacian,
        TIGHT,
        names(&["ymin"]),
        1.0,
        NU,
        WallPressure::Extrapolated,
    );
    let source = Prescribed::new(
        vec3::ZERO,
        Z,
        Box::new(|_| 0.0),
        Box::new(|t| [0.0, 0.05 * (8.0 * t).sin(), 0.0]),
    );
    Set {
        s: PimpleSolver::new(g, u, p, settings(TimeScheme::ImplicitEuler)),
        technique: Technique::Moving(technique),
        source: Source::Prescribed(source),
    }
}

type Make = fn() -> Set;

const SETS: [(&str, Make); 8] = [
    ("annulus", || join(false, TimeScheme::ImplicitEuler, turning())),
    ("annulus, BDF2", || join(false, TimeScheme::Bdf2, turning())),
    ("sector", || join(true, TimeScheme::ImplicitEuler, turning())),
    ("sector, BDF2", || join(true, TimeScheme::Bdf2, turning())),
    ("annulus, solved", || join(false, TimeScheme::ImplicitEuler, solved(1))),
    ("sector, solved, BDF2", || join(true, TimeScheme::Bdf2, solved(6))),
    ("deforming rotor", deforming),
    ("moved mesh", moving),
];

/// Whether `e` names the step `n` of `s`, its two times and the guard's whole message.
fn names_the_step(what: &str, e: &str, s: &PimpleSolver, n: usize, dt: f64) {
    println!("{what}: {e}");
    let d = s.diverged.as_ref().expect("the record stays");
    assert_eq!(d.step, n, "{what}");
    assert!(
        e.contains(&format!("step {n} (t = {} to {} s) diverged: ", s.time, s.time + dt)),
        "{what}"
    );
    assert!(e.contains(&d.message(Some(s.geom.mesh.cell_centres()))), "{what}");
}

#[test]
fn e1_to_e4_a_tripped_step_is_an_error_and_the_caller_stays_at_the_last_good_step() {
    for (what, make) in SETS {
        let mut a = make();
        for _ in 0..GOOD {
            a.step(DT).unwrap();
        }
        let (held, copy) = (a.held(), a.copy());
        let limit = std::mem::replace(&mut a.s.settings.divergence_courant_limit, TRIP);
        let e = a.step(DT).expect_err(what);
        names_the_step(what, &e, &a.s, GOOD + 1, DT);
        assert!(a.held() == held, "{what}: E2, the caller's mesh or motion moved");
        assert_eq!(a.step(DT).expect_err(what), e, "{what}: E3");
        assert!(a.held() == held, "{what}: E3");

        a.s.settings.divergence_courant_limit = limit;
        a.put_back(&copy);
        let mut b = make();
        for _ in 0..GOOD {
            b.step(DT).unwrap();
        }
        assert!(a.flow_bits() == b.flow_bits(), "{what}: E4, the copy");
        for _ in 0..3 {
            a.step(DT).unwrap();
            b.step(DT).unwrap();
        }
        assert!(a.flow_bits() == b.flow_bits() && a.held() == b.held(), "{what}: E4");
    }
}

/// One corrector at a step far too large: the flow grows until the guard stops it, and the mesh is that of the step before.
#[test]
fn e1_e2_a_flow_that_diverges_by_itself() {
    let mut a = join(true, TimeScheme::ImplicitEuler, turning());
    a.s.settings.n_correctors = 1;
    a.s.settings.n_outer = 1;
    let dt = 0.08;
    let mut held = a.held();
    for n in 1..=200 {
        match a.step(dt) {
            Ok(i) => assert_eq!(i.step, n),
            Err(e) => {
                names_the_step("by itself", &e, &a.s, n, dt);
                assert!(n > 1 && a.held() == held);
                return;
            }
        }
        held = a.held();
    }
    panic!("the flow did not diverge");
}

#[test]
fn i1_the_implicit_step() {
    for sector in [false, true] {
        for cap in [1, 30] {
            let what = format!("sector {sector}, at most {cap} iterations");
            let mut a = join(sector, TimeScheme::ImplicitEuler, solved(if sector { 6 } else { 1 }));
            for _ in 0..GOOD {
                let n = a.implicit(cap).unwrap();
                assert!(n > 1 || cap == 1, "{what}: {n} iterations");
            }
            let (held, copy, before) = (a.held(), a.copy(), a.flow_bits());
            let limit = std::mem::replace(&mut a.s.settings.divergence_courant_limit, TRIP);
            let e = a.implicit(cap).expect_err(&what);
            names_the_step(&what, &e, &a.s, GOOD + 1, DT);
            assert!(a.held() == held, "{what}");
            assert_eq!(a.implicit(cap).expect_err(&what), e, "{what}");
            a.s.settings.divergence_courant_limit = limit;
            a.put_back(&copy);

            // not finite: the error of ADR 1274 and the solver put back
            a.s.settings.nu = f64::NAN;
            let e = a.implicit(cap).expect_err(&what);
            println!("{what}: {e}");
            assert!(a.held() == held, "{what}");
            if cap > 1 {
                assert!(e.starts_with("rotation coupling: step 4 (t = "), "{what}: {e}");
                assert!(e.ends_with("iteration 1: the flow step gave a velocity or a torque that is not finite"));
                assert!(a.s.diverged.is_none() && a.flow_bits() == before, "{what}");
            } else {
                names_the_step(&what, &e, &a.s, GOOD + 1, DT);
                a.put_back(&copy);
            }
            a.s.settings.nu = NU;
            a.implicit(cap).unwrap();
        }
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

const MASS: f64 = 0.04;
const SPRING: f64 = 3.0;

fn wall() -> Vec<String> {
    vec!["xmin".into()]
}

#[test]
fn i2_the_strong_coupling_of_a_body() {
    let (mesh, mut flow) = channel();
    let mut spec = BodySpec::new(MASS, [1.0; 3]);
    spec.translation_locked = [false, true, true];
    spec.stiffness = [SPRING, 0.0, 0.0];
    let mut body = Body::new(spec, BodyState::at([0.0; 3])).unwrap();
    body.state.v = [0.5, 0.0, 0.0];
    let coupling = BodyCoupling {
        rho: 1.0,
        nu: NU,
        force_patches: wall(),
        follow_patches: wall(),
        integrator: Integrator::Rk4,
    };
    let mut strong = StrongCoupling {
        relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
        tolerance: 1e-8,
        force_scale: 1e-3,
        moment_scale: 0.0,
        max_iterations: 30,
    };
    let step = |flow: &mut PimpleSolver, body: &mut Body, strong: &StrongCoupling| {
        let points = &mut |b: &Body| Ok(squeezed(&mesh, b.state.x[0]));
        strong_step(flow, body, DT, &coupling, strong, points)
    };
    for _ in 0..GOOD {
        assert!(step(&mut flow, &mut body, &strong).unwrap().converged);
    }
    flow.settings.divergence_courant_limit = TRIP;
    let before = format!("{:?}", body.state);
    let e = step(&mut flow, &mut body, &strong).expect_err("strong");
    names_the_step("strong", &e, &flow, GOOD + 1, DT);
    assert_eq!(format!("{:?}", body.state), before);
    assert_eq!(step(&mut flow, &mut body, &strong).expect_err("strong"), e);

    // the iterate that is kept at the cap
    let (_, mut flow) = channel();
    flow.settings.divergence_courant_limit = TRIP;
    strong.max_iterations = 1;
    let e = step(&mut flow, &mut body, &strong).expect_err("at the cap");
    names_the_step("strong, at the cap", &e, &flow, 1, DT);
    assert_eq!(format!("{:?}", body.state), before);
}

#[test]
fn i2_the_flow_wall_of_the_solid_coupling() {
    let (mesh, flow) = channel();
    let reference = mesh.clone();
    let motion = Box::new(move |d: &[Vec3]| Ok(squeezed(&mesh, d[0][0])));
    let mut fluid = FlowWall::new(flow, "xmin", &reference, 1.0, NU, motion).unwrap();
    let nodes = vec![[0.0, 0.1, 0.1]];
    let mut solid = SprungWall::new(nodes, [1.0, 0.0, 0.0], vec![MASS], vec![SPRING], vec![0.05]).unwrap();
    let rows = vec![vec![(0, 1.0)]; fluid.point_coordinates().len()];
    let map = InterfaceMap::new(rows, 1, fluid.face_points()).unwrap();
    let c = CouplingSettings {
        relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
        tolerance: 1e-8,
        force_scale: 1e-3,
        max_iterations: 30,
        at_cap: AtCap::Stop,
    };
    solid.q = vec![0.0];
    solid.v = vec![0.5];
    for _ in 0..GOOD {
        assert!(coupled_step(&mut fluid, &mut solid, &map, DT, &c).unwrap().converged);
    }
    let flow = |f: &FlowWall| {
        bits(
            f.flow
                .u
                .values
                .iter()
                .flatten()
                .chain(&f.flow.p.values)
                .chain(&f.flow.phi),
        )
    };
    let (before, q, v, t) = (flow(&fluid), solid.q.clone(), solid.v.clone(), solid.t);
    fluid.flow.settings.divergence_courant_limit = TRIP;
    let e = coupled_step(&mut fluid, &mut solid, &map, DT, &c).expect_err("coupled");
    println!("coupled: {e:?}");
    assert_eq!(e.participant, "fluid");
    let step = format!("flow wall: step {} (t = ", GOOD + 1);
    assert!(
        e.message.starts_with(&step) && e.message.contains("maximum Courant number"),
        "{}",
        e.message
    );
    assert!(flow(&fluid) == before && (solid.q, solid.v, solid.t) == (q, v, t));

    // a participant without the coupler, as the service hosts it
    fluid.checkpoint().unwrap();
    let still = fluid
        .point_coordinates()
        .iter()
        .map(|_| [0.05, 0.0, 0.0])
        .collect::<Vec<_>>();
    let e = fluid.advance(DT, &still).expect_err("alone");
    names_the_step("alone", &e, &fluid.flow, GOOD + 1, DT);
    fluid.restore().unwrap();
    fluid.flow.settings.divergence_courant_limit = 1e6;
    fluid.advance(DT, &still).unwrap();
}

/// The control: under the usual limit the same steps are made without an error.
#[test]
fn n_the_same_steps_under_the_usual_limit() {
    for (what, make) in SETS {
        let mut a = make();
        for n in 1..=GOOD + 2 {
            assert_eq!(a.step(DT).unwrap().step, n, "{what}");
            assert!(a.s.undiverged().is_ok(), "{what}");
        }
    }
}
