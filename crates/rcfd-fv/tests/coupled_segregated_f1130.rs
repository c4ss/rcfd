//! F-1130, ADR 1097 (rows V1 and V2): the coupled solve with `segregated` set has the fixed point of the segregated
//! SIMPLE/SIMPLEC solver.
//!
//! The cases, the stopping rules and the limits are those registered in
//! docs/adr/1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md before this file was written.
//! Measured values are printed (`--nocapture`).

use rcfd_fv::bc::{Profile, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver, SegregatedFixedPoint};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d, cavity_2d, warp};
use rcfd_mesh::Mesh;
use std::sync::Arc;

const NU: f64 = 0.01;

type Fields = (Arc<FvGeometry>, VectorField, ScalarField);
type Solution = (Vec<[f64; 3]>, Vec<f64>);

fn cavity(mesh: Mesh) -> Fields {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    u.set_bc(&geom, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
        .unwrap();
    let p = ScalarField::uniform("p", &geom, 0.0);
    (geom, u, p)
}

/// Case (b): the channel behind a step, inlet profile on the upper half of `xmin`, fixed pressure on `xmax`.
fn step() -> Fields {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(48, 8, 6.0, 1.0, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for wall in ["ymin", "ymax"] {
        u.set_bc(&geom, wall, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let inlet = geom.mesh.patch("xmin").unwrap();
    let prof: Vec<[f64; 3]> = inlet
        .faces()
        .map(|f| {
            let y = geom.mesh.face_centres()[f][1];
            [(24.0 * (y - 0.5) * (1.0 - y)).max(0.0), 0.0, 0.0]
        })
        .collect();
    u.set_bc(&geom, "xmin", Box::new(FixedValue(Profile::PerFace(prof))))
        .unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    (geom, u, p)
}

/// The segregated solver with the defaults of its coupling, to `res_u`, `res_p` < 1e-12 or 20000 iterations.
fn segregated((geom, u, p): Fields, coupling: Coupling) -> (Solution, f64) {
    let mut s = SimpleSettings::new(NU, coupling);
    s.convection = ConvScheme::LinearUpwind;
    let alpha_u = s.alpha_u;
    let mut sol = SimpleSolver::new(geom, u, p, s);
    let mut last = (f64::NAN, f64::NAN);
    for _ in 0..20000 {
        let i = sol.iterate();
        last = (i.res_u, i.res_p);
        if i.res_u < 1e-12 && i.res_p < 1e-12 {
            break;
        }
    }
    eprintln!(
        "  segregated {coupling:?}: {} iterations, res_u {:e}, res_p {:e}",
        sol.history.len(),
        last.0,
        last.1
    );
    ((sol.u.values.clone(), sol.p.values.clone()), alpha_u)
}

/// The coupled solver at the segregated fixed point: own `alpha_u = 1`, linear tolerance 0.1, to 1e-12 or 300 iterations.
fn coupled((geom, u, p): Fields, alpha_u: f64, coupling: Coupling) -> Solution {
    let mut s = CoupledSettings::new(NU);
    s.convection = ConvScheme::LinearUpwind;
    s.alpha_u = 1.0;
    s.linear.tol_rel = 0.1;
    let mut sol = CoupledSolver::new(geom, u, p, s).unwrap();
    sol.segregated = Some(SegregatedFixedPoint { alpha_u, coupling });
    let mut last = (f64::NAN, f64::NAN);
    for _ in 0..300 {
        let i = sol.iterate();
        last = (i.res_u, i.res_p);
        if i.res_u < 1e-12 && i.res_p < 1e-12 {
            break;
        }
    }
    eprintln!(
        "  coupled: {} outer iterations, {} linear, res_u {:e}, res_p {:e}",
        sol.iterations(),
        sol.linear_iterations,
        last.0,
        last.1
    );
    (sol.u.values.clone(), sol.p.values.clone())
}

/// The measure `m(a, b)` of ADR 1097: the largest relative maximum difference over `ux`, `uy` and `p - mean(p)`.
fn measure(a: &Solution, b: &Solution) -> f64 {
    let rel = |x: Vec<f64>, y: Vec<f64>| {
        let num = x.iter().zip(&y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        num / y.iter().map(|q| q.abs()).fold(0.0, f64::max)
    };
    let comp = |s: &Solution, k: usize| s.0.iter().map(|v| v[k]).collect::<Vec<f64>>();
    let centred = |s: &Solution| {
        let mean = s.1.iter().sum::<f64>() / s.1.len() as f64;
        s.1.iter().map(|p| p - mean).collect::<Vec<f64>>()
    };
    rel(comp(a, 0), comp(b, 0))
        .max(rel(comp(a, 1), comp(b, 1)))
        .max(rel(centred(a), centred(b)))
}

fn v1(name: &str, setup: impl Fn() -> Fields, coupling: Coupling) {
    eprintln!("V1 {name}");
    let (seg, alpha_u) = segregated(setup(), coupling);
    let cpl = coupled(setup(), alpha_u, coupling);
    let m = measure(&cpl, &seg);
    eprintln!("  m(coupled, segregated) = {m:e} (limit 1e-8)");
    assert!(m <= 1e-8, "V1 {name}: m = {m:e} above 1e-8");
}

#[test]
fn v1a_cavity_simple() {
    v1(
        "(a) cavity 32 x 32, SIMPLE",
        || cavity(cavity_2d(32, 1.0).unwrap()),
        Coupling::Simple,
    );
}

#[test]
fn v1b_step_simplec() {
    v1("(b) step channel 48 x 8, SIMPLEC", step, Coupling::Simplec);
}

#[test]
fn v1c_sheared_cavity_simple() {
    let sheared = || cavity(warp(&cavity_2d(24, 1.0).unwrap(), |x| [x[0] + 0.3 * x[1], x[1], x[2]]).unwrap());
    v1("(c) sheared cavity 24 x 24, SIMPLE", sheared, Coupling::Simple);
}

/// V2, the negative control of V1: the wrong factor 0.9 in place of the segregated 0.7 must be seen.
#[test]
fn v2_wrong_factor_is_seen() {
    let setup = || cavity(cavity_2d(32, 1.0).unwrap());
    let (seg, alpha_u) = segregated(setup(), Coupling::Simple);
    assert_eq!(alpha_u, 0.7);
    let cpl = coupled(setup(), 0.9, Coupling::Simple);
    let m = measure(&cpl, &seg);
    eprintln!("V2: m with the factor 0.9 = {m:e} (limit >= 1e-5)");
    assert!(m >= 1e-5, "V2: m = {m:e} below 1e-5");
}
