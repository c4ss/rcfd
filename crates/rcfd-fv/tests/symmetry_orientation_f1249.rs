//! F-1249 (ADR 1573) in the library: `PimpleSettings::implicit_symmetry`. Two flows with an exact answer between symmetry planes,
//! upright and turned (E1, E2, NE), and the quarter of a duct with two planes, turned (B, BF, NB, BP, BL2).

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile, SlipLaw, SlipWall};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::{Bc, FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;

const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-17,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const DT: f64 = 0.05;

/// `v` turned about the axis (1, 2, 3) by `deg` degrees (Rodrigues).
fn turn(v: Vec3, deg: f64) -> Vec3 {
    let k = vec3::unit([1.0, 2.0, 3.0]);
    let (s, c) = deg.to_radians().sin_cos();
    let (kv, d) = (vec3::cross(k, v), vec3::dot(k, v) * (1.0 - c));
    [0, 1, 2].map(|i| c * v[i] + s * kv[i] + d * k[i])
}

fn turned(mesh: &Mesh, deg: f64) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(warp(mesh, |x| turn(x, deg)).unwrap())).unwrap())
}

fn settings(nu: f64, implicit: bool) -> PimpleSettings {
    let mut c = PimpleSettings::piso(nu);
    (c.momentum_solver, c.pressure_solver) = (TIGHT, TIGHT);
    c.component_diagonal = true;
    c.implicit_symmetry = implicit;
    c
}

fn largest(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

/// Largest `|a - b|` over the largest `|b|`.
fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    let d = a.iter().zip(b).map(|(x, y)| vec3::norm(vec3::sub(*x, *y)));
    largest(d) / largest(b.iter().map(|y| vec3::norm(*y)))
}

const NU: f64 = 0.01;
const STEPS: usize = 20;

/// The error after 20 steps of E1 (a layer set in motion by a force) or E2 (a decaying shear layer) between two planes.
fn exact(decay: bool, deg: f64, implicit: bool) -> f64 {
    let even = Grading::Uniform;
    let mut mesh = box_mesh([16, 4, 1], [1.0, 1.0, 0.1], [even, even, even]).unwrap();
    for (a, b) in [("xmin", "xmax"), ("xmax", "xmin"), ("ymin", "ymax"), ("ymax", "ymin")] {
        mesh.set_periodic(a, b).unwrap();
    }
    let shape: Vec<Vec3> = (mesh.cell_centres().iter())
        .map(|x| {
            let v = if decay {
                [0.0, (2.0 * PI * x[0]).sin(), 0.0]
            } else {
                [0.6, 0.8, 0.0]
            };
            turn(v, deg)
        })
        .collect();
    let geom = turned(&mesh, deg);
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for plane in ["zmin", "zmax"] {
        u.set_bc(&geom, plane, Box::new(Symmetry)).unwrap();
    }
    if decay {
        u.values.clone_from(&shape);
    }
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut s = PimpleSolver::new(geom.clone(), u, p, settings(NU, implicit));
    if !decay {
        s.body_force = Some(BodyForce::uniform(&geom, turn([0.6, 0.8, 0.0], deg)));
    }
    s.run_fixed(STEPS as f64 * DT, DT);
    assert!(s.diverged.is_none());
    let size = if decay {
        // the shape is an eigenvector of the central difference on 16 cells
        let rate = NU * 4.0 * (PI / 16.0).sin().powi(2) * 256.0;
        (1.0 + DT * rate).powi(-(STEPS as i32))
    } else {
        STEPS as f64 * DT
    };
    let want: Vec<Vec3> = shape.iter().map(|v| vec3::scale(*v, size)).collect();
    apart(&s.u.values, &want)
}

#[test]
fn e1_e2_the_upright_plane_is_right_and_the_turned_one_with_the_option() {
    let mut ok = true;
    for (name, decay) in [("E1", false), ("E2", true)] {
        for (deg, implicit) in [(0.0, false), (0.0, true), (40.0, true)] {
            let e = exact(decay, deg, implicit);
            println!("{name} turned {deg}, implicit {implicit}: error {e:.3e} (limit 1e-9)");
            ok &= e <= 1e-9;
        }
        let e = exact(decay, 40.0, false);
        println!("NE {name} turned 40, default: error {e:.3e} (at least 1e-3)");
        ok &= e >= 1e-3;
    }
    assert!(ok);
}

const PLANES: [&str; 2] = ["ymin", "zmin"];

/// B: the quarter of a duct with planes `ymin` and `zmin`, a wall `zmax` and a lid `ymax` that moves along the duct.
fn duct(deg: f64, plane: &dyn Bc, c: PimpleSettings) -> PimpleSolver {
    let even = Grading::Uniform;
    let geom = turned(&box_mesh([8, 5, 4], [2.0, 1.0, 1.0], [even, even, even]).unwrap(), deg);
    let along = turn([1.0, 0.0, 0.0], deg);
    let mut u = VectorField::uniform("U", &geom, along);
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    let lid = FixedValue::vector(vec3::scale(along, 2.0));
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector(along))).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    u.set_bc(&geom, "ymax", Box::new(lid)).unwrap();
    u.set_bc(&geom, "zmax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    for q in PLANES {
        u.set_bc(&geom, q, plane.clone_box()).unwrap();
    }
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSolver::new(geom, u, p, c);
    for _ in 0..10 {
        s.step(DT);
    }
    assert!(s.diverged.is_none());
    s
}

/// The differences of the velocity and the pressure of the turned duct against the upright one.
fn compare(name: &str, up: &PimpleSolver, tilted: &PimpleSolver) -> bool {
    let back: Vec<Vec3> = tilted.u.values.iter().map(|v| turn(*v, -40.0)).collect();
    let du = apart(&back, &up.u.values);
    let dp =
        largest(tilted.p.values.iter().zip(&up.p.values).map(|(a, b)| a - b)) / largest(up.p.values.iter().copied());
    println!("{name}: U {du:.3e}, p {dp:.3e} (limit 1e-8)");
    du <= 1e-8 && dp <= 1e-8
}

#[test]
fn b_two_planes_at_any_angle() {
    let slip = |law| SlipWall {
        law,
        wall_velocity: Profile::Uniform([0.0; 3]),
        stress: Profile::Uniform([0.0; 3]),
    };
    let kinds: [(&str, Box<dyn Bc>); 3] = [
        ("symmetry", Box::new(Symmetry)),
        ("shear", Box::new(slip(SlipLaw::Shear))),
        ("partial slip", Box::new(slip(SlipLaw::Navier(0.1)))),
    ];
    let mut ok = true;
    for (name, plane) in &kinds {
        let run = |deg| duct(deg, plane.as_ref(), settings(0.1, true));
        let (up, tilted) = (run(0.0), run(40.0));
        ok &= compare(&format!("B {name}"), &up, &tilted);
        let m = &tilted.geom.mesh;
        let faces = m
            .patches()
            .iter()
            .filter(|q| PLANES.contains(&q.name.as_str()))
            .flat_map(|q| q.faces());
        let flux = largest(faces.map(|f| tilted.phi[f] / vec3::norm(m.face_area_vectors()[f])));
        println!("BF {name}: largest flux {flux:.3e} (limit 1e-14)");
        ok &= flux <= 1e-14;
    }
    let run = |deg| duct(deg, &Symmetry, settings(0.1, false));
    let (up, tilted) = (run(0.0), run(40.0));
    let back: Vec<Vec3> = tilted.u.values.iter().map(|v| turn(*v, -40.0)).collect();
    let d = apart(&back, &up.u.values);
    println!("NB default: U {d:.3e} (at least 1e-6)");
    assert!(ok && d >= 1e-6);
}

/// The relative difference of the lag amplification of the turned duct against the upright one.
fn lag(plane: &dyn Bc, implicit: bool, iterations: usize) -> f64 {
    let rho = |deg| {
        let s = duct(deg, plane, settings(0.1, implicit));
        s.lag_trial(DT, iterations, 2).unwrap().rho
    };
    let (a, b) = (rho(0.0), rho(40.0));
    println!("lag amplification after {iterations} iterations: {a:.9} and {b:.9}");
    (b - a).abs() / a.abs()
}

#[test]
fn bl2_the_lag_estimate_of_the_turned_duct() {
    let d = lag(&Symmetry, true, 2000);
    println!("BL2: relative {d:.3e} (limit 1e-6)");
    let w = lag(&FixedValue::vector([0.0; 3]), false, 20);
    println!("BLW: walls for the planes, option off: relative {w:.3e} (must exceed 1e-6)");
    assert!(d <= 1e-6 && w > 1e-6);
}

#[test]
#[ignore = "defective set-up of ADR 1573 (BL): the estimate starts from a vector that depends on the axes, see amendment 1"]
fn bl_twenty_iterations_known_miss() {
    let d = lag(&Symmetry, true, 20);
    println!("BL: relative {d:.3e} (limit 1e-6)");
    assert!(d <= 1e-6);
}

#[test]
fn bp_with_relaxed_outer_iterations() {
    let run = |deg| {
        let mut c = settings(0.1, true);
        (c.n_outer, c.alpha_u, c.alpha_p) = (3, 0.7, 0.5);
        duct(deg, &Symmetry, c)
    };
    assert!(compare("BP", &run(0.0), &run(40.0)));
}
