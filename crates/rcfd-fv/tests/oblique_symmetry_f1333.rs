//! F-1333 (ADR 1406) in the library: `VectorField::oblique_closed` in 3-D, on a curved patch, and on a thin wedge.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::pressure::oblique_open;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::varden::{DensityMode, IdealGas, Property, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::sync::Arc;

const NU: f64 = 0.1;
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-17,
    tol_rel: 1e-12,
    max_iter: 3000,
};

/// `v` turned about the axis (1, 2, 3) by `deg` degrees (Rodrigues).
fn turn(v: Vec3, deg: f64) -> Vec3 {
    let k = vec3::unit([1.0, 2.0, 3.0]);
    let (s, c) = deg.to_radians().sin_cos();
    let (kv, d) = (vec3::cross(k, v), vec3::dot(k, v) * (1.0 - c));
    [0, 1, 2].map(|i| c * v[i] + s * kv[i] + d * k[i])
}

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn no_slip() -> Box<FixedValue> {
    Box::new(FixedValue::vector([0.0; 3]))
}

struct Flow {
    geom: Arc<FvGeometry>,
    u: Vec<Vec3>,
    p: Vec<f64>,
    phi: Vec<f64>,
}

impl Flow {
    /// Largest flux through a face of `planes` over its area, and the sum over the boundary over `inflow`; the speed is 1.
    fn balance(&self, planes: &[&str], rho: f64, inflow: f64) -> (f64, f64) {
        let m = &self.geom.mesh;
        let faces = m
            .patches()
            .iter()
            .filter(|q| planes.contains(&q.name.as_str()))
            .flat_map(|q| q.faces());
        let worst = faces
            .map(|f| self.phi[f].abs() / (rho * vec3::norm(m.face_area_vectors()[f])))
            .fold(0.0, f64::max);
        let all: f64 = (m.n_internal_faces()..m.n_faces()).map(|f| self.phi[f]).sum();
        (worst, all.abs() / (rho * inflow))
    }
}

#[derive(Clone, Copy, Debug)]
enum Kernel {
    Simplec,
    Piso,
    VarDensity,
}

/// Runs to the steady flow: no velocity changes by more than 1e-11 in an iteration or step.
fn solve(kernel: Kernel, geom: Arc<FvGeometry>, u: VectorField, p: ScalarField) -> Flow {
    let change = |a: &[Vec3], b: &[Vec3]| {
        a.iter()
            .zip(b)
            .map(|(a, b)| vec3::norm(vec3::sub(*a, *b)))
            .fold(0.0, f64::max)
    };
    macro_rules! march {
        ($s:ident, $step:expr) => {{
            let mut left = 6000;
            loop {
                let old = $s.u.values.clone();
                $step;
                left -= 1;
                let d = change(&old, &$s.u.values);
                assert!(d.is_finite() && left > 0, "{kernel:?}: {d:e}, {left} left");
                if d < 1e-11 {
                    break;
                }
            }
            println!("{kernel:?}: {} steps", 6000 - left);
            Flow {
                geom,
                u: $s.u.values.clone(),
                p: $s.p.values.clone(),
                phi: $s.phi.clone(),
            }
        }};
    }
    match kernel {
        Kernel::Simplec => {
            let mut c = SimpleSettings::new(NU, Coupling::Simplec);
            (c.momentum_solver, c.pressure_solver) = (TIGHT, TIGHT);
            let mut s = SimpleSolver::new(geom.clone(), u, p, c);
            s.component_diag_correction = true;
            march!(s, s.iterate())
        }
        Kernel::Piso => {
            let mut c = PimpleSettings::piso(NU);
            (c.momentum_solver, c.pressure_solver) = (TIGHT, TIGHT);
            c.component_diagonal = true;
            let mut s = PimpleSolver::new(geom.clone(), u, p, c);
            march!(s, s.step(0.05))
        }
        Kernel::VarDensity => {
            let gas = IdealGas { r: 287.0, cp: 1005.0 };
            let (rho, t0) = (101_325.0 / (287.0 * 300.0), 300.0);
            let mu = NU * rho;
            let mut c = VdSettings::new(
                gas,
                Property::Constant(mu),
                Property::Constant(mu * 1005.0),
                Coupling::Simplec,
            );
            c.mode = DensityMode::LowMach;
            c.component_diag_correction = true;
            (c.momentum_solver, c.pressure_solver, c.energy_solver) = (TIGHT, TIGHT, TIGHT);
            let mut t = ScalarField::uniform("T", &geom, t0);
            for q in geom.mesh.patches() {
                let fixed = q.name == "xmin";
                let bc: Box<dyn rcfd_fv::Bc> = if fixed {
                    Box::new(FixedValue::scalar(t0))
                } else {
                    Box::new(ZeroGradient)
                };
                t.set_bc(&geom, &q.name, bc).unwrap();
            }
            let mut s = VarDensitySolver::new(geom.clone(), u, p, t, c).unwrap();
            march!(s, s.iterate())
        }
    }
}

/// The quarter of a duct: planes `ymin` and `zmin`, a wall `zmax`, a lid `ymax` that moves along the duct.
fn corner(kernel: Kernel, deg: f64) -> Flow {
    let even = Grading::Uniform;
    let mesh = box_mesh([8, 5, 4], [2.0, 1.0, 1.0], [even, even, even]).unwrap();
    let geom = geometry(warp(&mesh, |x| turn(x, deg)).unwrap());
    let along = turn([1.0, 0.0, 0.0], deg);
    let mut u = VectorField::uniform("U", &geom, along);
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    u.oblique_closed = true;
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector(along))).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    u.set_bc(&geom, "ymax", Box::new(FixedValue::vector(along.map(|v| 2.0 * v))))
        .unwrap();
    u.set_bc(&geom, "zmax", no_slip()).unwrap();
    for plane in ["ymin", "zmin"] {
        u.set_bc(&geom, plane, Box::new(Symmetry)).unwrap();
    }
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    solve(kernel, geom, u, p)
}

fn t2(kernel: Kernel) {
    let rho = if matches!(kernel, Kernel::VarDensity) {
        101_325.0 / (287.0 * 300.0)
    } else {
        1.0
    };
    let (right, tilted) = (corner(kernel, 0.0), corner(kernel, 40.0));
    for f in [&right, &tilted] {
        let (worst, all) = f.balance(&["ymin", "zmin"], rho, 1.0);
        println!("Z {kernel:?}: largest flux {worst:.1e}, balance {all:.1e}");
        assert!(worst <= 1e-14 && all <= 1e-9, "{worst:e} {all:e}");
    }
    let rel = |a: f64, b: f64| (a / b).sqrt();
    let du: f64 = tilted
        .u
        .iter()
        .zip(&right.u)
        .map(|(a, b)| vec3::norm(vec3::sub(turn(*a, -40.0), *b)).powi(2))
        .sum();
    let dp: f64 = tilted.p.iter().zip(&right.p).map(|(a, b)| (a - b).powi(2)).sum();
    let du = rel(du, right.u.iter().map(|b| vec3::dot(*b, *b)).sum());
    let dp = rel(dp, right.p.iter().map(|b| b * b).sum());
    println!("T2 {kernel:?}: U {du:.1e} p {dp:.1e}");
    assert!(du <= 1e-7 && dp <= 1e-7, "{du:e} {dp:e}");
}

#[test]
fn t2_simplec() {
    t2(Kernel::Simplec);
}

#[test]
fn t2_piso() {
    t2(Kernel::Piso);
}

#[test]
fn t2_variable_density() {
    t2(Kernel::VarDensity);
}

/// R: every chord of the outer cylinder has its own normal. The layer is 1 high: 0.1 high, `simplec` runs away between the end
/// planes with a plain wall outside as well (ADR 1406, results).
#[test]
fn z1_a_curved_patch_is_closed_face_by_face() {
    let geom = geometry(annulus_3d(24, 6, 1, 0.5, 1.0, 1.0, 0.0, Grading::Uniform).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let p = ScalarField::uniform("p", &geom, 0.0);
    let inner = geom.mesh.patches().iter().find(|q| q.name == "inner").unwrap().faces();
    let spin = inner.map(|f| {
        let n = geom.normal(f);
        [-n[1], n[0], 0.0]
    });
    u.set_bc(&geom, "inner", Box::new(FixedValue(Profile::PerFace(spin.collect()))))
        .unwrap();
    for plane in ["outer", "zmin", "zmax"] {
        u.set_bc(&geom, plane, Box::new(Symmetry)).unwrap();
    }
    let open = oblique_open(&geom, &u, &p);
    assert_eq!(open.len(), 1, "{open:?}");
    assert!(
        open[0].open >= 20 && open[0].faces == 24 && open[0].tilt > 30.0,
        "{open:?}"
    );
    u.oblique_closed = true;
    assert!(oblique_open(&geom, &u, &p).is_empty());
    for kernel in [Kernel::Simplec, Kernel::Piso] {
        let f = solve(kernel, geom.clone(), u.clone(), p.clone());
        let (worst, all) = f.balance(&["outer", "zmin", "zmax"], 1.0, 0.5 * std::f64::consts::TAU);
        println!("R {kernel:?}: largest flux {worst:.1e}, balance {all:.1e}");
        assert!(worst <= 1e-14 && all <= 1e-9, "{worst:e} {all:e}");
        assert!(f.u.iter().any(|v| vec3::norm(*v) > 0.1), "nothing moves");
    }
}

/// W: how long a wedge of 2 degrees runs, by the diffusion number across it.
#[test]
fn w1_a_thin_wedge() {
    let even = Grading::Uniform;
    let mesh = box_mesh([8, 5, 1], [2.0, 0.5, 1.0], [even, even, even]).unwrap();
    let wedge = |x: Vec3| {
        let (s, c) = (2.0 * (x[2] - 0.5)).to_radians().sin_cos();
        [x[0], (0.5 + x[1]) * c, (0.5 + x[1]) * s]
    };
    let geom = geometry(warp(&mesh, wedge).unwrap());
    let h = 0.75 * 2.0_f64.to_radians();
    let run = |number: f64, closed: bool| {
        let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        u.oblique_closed = closed;
        u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
            .unwrap();
        u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
        p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
        u.set_bc(&geom, "ymin", no_slip()).unwrap();
        u.set_bc(&geom, "ymax", no_slip()).unwrap();
        u.set_bc(&geom, "zmin", Box::new(Symmetry)).unwrap();
        u.set_bc(&geom, "zmax", Box::new(Symmetry)).unwrap();
        let mut c = PimpleSettings::piso(NU);
        c.component_diagonal = true;
        let mut s = PimpleSolver::new(geom.clone(), u, p, c);
        let fast = |s: &PimpleSolver| {
            s.u.values
                .iter()
                .map(|v| vec3::norm(*v))
                .fold(0.0, |m: f64, v| if v.is_nan() { v } else { m.max(v) })
        };
        let mut n = 0;
        while n < 200 && fast(&s).is_finite() {
            s.step(number * h * h / NU);
            n += 1;
        }
        println!(
            "W1 diffusion number {number} closed {closed}: {n} steps, largest speed {:.3e}",
            fast(&s)
        );
        (n, fast(&s))
    };
    for number in [0.1, 10.0, 1000.0] {
        run(number, false);
        let (n, fastest) = run(number, true);
        if number == 0.1 {
            assert!(n == 200 && fastest < 10.0, "{n} {fastest}");
        }
    }
}
