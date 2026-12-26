//! F-1440 (ADR 1575): the fluid participant [`FlowWall`] in a rotating frame, on a closed box that vibrates in the frame with
//! all of its fluid. The discrete problem has the exact force `-M [dV/dt + 2 W x V - W^2 r]`: checks T1 to T3 and the
//! negative controls N1 to N3, one for every term. Every value is printed.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{FlowWall, Fluid, MeshMotion};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::sources::RotatingFrame;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::edit::merge_patches;
use rcfd_mesh::gen::box_2d;
use std::f64::consts::TAU;
use std::sync::Arc;

const RHO: f64 = 1.3;
const NU: f64 = 0.01;
const Q0: f64 = 0.05;
const STEPS: usize = 100;
const DT: f64 = 1.0 / STEPS as f64;
const SPEED: f64 = 2.0;

fn shift(n: i32) -> f64 {
    Q0 * (TAU * f64::from(n) * DT).sin()
}

fn velocity(n: i32) -> f64 {
    (shift(n) - shift(n - 1)) / DT
}

/// The box; its fluid starts with the velocity of the step before the first.
fn closed_box(speed: Option<f64>) -> FlowWall {
    let mesh = box_2d(8, 8, 1.0, 1.0, false, false).unwrap();
    let mesh = merge_patches(&mesh, &["xmin", "xmax", "ymin", "ymax"], "box").unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let start = [velocity(0), 0.0, 0.0];
    let mut u = VectorField::uniform("U", &geom, start);
    u.set_bc(&geom, "box", Box::new(FixedValue::vector(start))).unwrap();
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut s = PimpleSettings::piso(NU);
    let tight = SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-13,
        max_iter: 5000,
    };
    s.convection = ConvScheme::Central;
    s.n_outer = 8;
    s.momentum_solver = tight;
    s.pressure_solver = tight;
    let points = mesh.points().to_vec();
    let motion: MeshMotion = Box::new(move |d| Ok(points.iter().map(|p| vec3::add(*p, d[0])).collect()));
    let mut wall = FlowWall::new(PimpleSolver::new(geom, u, p, s), "box", &mesh, RHO, NU, motion).unwrap();
    if let Some(omega) = speed {
        let frame = RotatingFrame {
            origin: vec3::ZERO,
            axis: [0.0, 0.0, 1.0],
            omega,
            centrifugal: true,
        };
        wall.set_acceleration(Box::new(move |g, u| {
            let mut force = BodyForce::uniform(g, vec3::ZERO);
            let everywhere = vec![true; g.n_cells()];
            frame.add_force(g, &u.values, &u.boundary_values(g), &everywhere, &mut force);
            force
        }));
    }
    wall
}

/// The forces of one cycle and the largest difference of a cell velocity from the box's.
fn run(speed: Option<f64>) -> (Vec<Vec3>, f64) {
    let mut wall = closed_box(speed);
    let n_points = wall.point_coordinates().len();
    let (mut forces, mut apart) = (Vec::new(), 0.0f64);
    for n in 1..=STEPS as i32 {
        let faces = wall.advance(DT, &vec![[shift(n), 0.0, 0.0]; n_points]).unwrap();
        forces.push(faces.into_iter().fold(vec3::ZERO, vec3::add));
        for v in &wall.flow.u.values {
            apart = apart.max(vec3::norm(vec3::sub(*v, [velocity(n), 0.0, 0.0])));
        }
    }
    (forces, apart)
}

/// `-M [a dV/dt + 2 b W x V - c W^2 r]` with the factors `a, b, c` of the three terms.
fn exact(speed: f64, [a, b, c]: [f64; 3]) -> Vec<Vec3> {
    let mass = RHO / 8.0;
    (1..=STEPS as i32)
        .map(|n| {
            let v = velocity(n);
            let vibration = a * (v - velocity(n - 1)) / DT;
            let centrifugal = c * speed * speed;
            [
                -mass * (vibration - centrifugal * (0.5 + shift(n))),
                -mass * (2.0 * b * speed * v - centrifugal * 0.5),
                0.0,
            ]
        })
        .collect()
}

/// The largest difference over the largest force of `b`.
fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    let largest = b.iter().map(|f| vec3::norm(*f)).fold(0.0, f64::max);
    let d = a.iter().zip(b).map(|(x, y)| vec3::norm(vec3::sub(*x, *y)));
    d.fold(0.0, f64::max) / largest
}

#[test]
fn t_a_closed_box_that_vibrates_in_the_frame_has_the_exact_force() {
    let (forces, velocity_error) = run(Some(SPEED));
    let error = apart(&forces, &exact(SPEED, [1.0; 3]));
    let relative = velocity_error / (Q0 * TAU);
    println!("T1: force {error:.3e} of the largest; T2: velocity {relative:.3e}");
    // the controls: a term left out or counted twice is seen
    for (id, term) in [("N1 vibration", 0), ("N2 Coriolis", 1), ("N3 centrifugal", 2)] {
        for factor in [0.0, 2.0] {
            let mut factors = [1.0; 3];
            factors[term] = factor;
            let seen = apart(&forces, &exact(SPEED, factors));
            println!("{id} times {factor}: {seen:.3e}");
            assert!(seen >= 1e-2, "{id} times {factor}: {seen:e}");
        }
    }
    assert!(error <= 1e-8, "T1: the force is {error:e} from the exact one");
    assert!(relative <= 1e-8, "T2: the velocity is {relative:e} from the box's");
}

#[test]
fn t3_an_acceleration_of_zero_changes_nothing() {
    let (with, without) = (run(Some(0.0)).0, run(None).0);
    let (between, error) = (apart(&with, &without), apart(&without, &exact(0.0, [1.0; 3])));
    println!("T3: {between:.3e} between the two, {error:.3e} from the exact force");
    assert!(between <= 1e-12, "T3: {between:e}");
}
