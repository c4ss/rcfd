//! F-1192, ADR 1528 (row V1): the preconditioner kept across outer iterations (D2) leaves the fixed point of the coupled
//! route of ADR 1097 where it was, with fewer preconditioner builds than outer iterations.
//!
//! The cases (those (a) and (b) of ADR 1097's V1), the stopping rule and the limits are those of
//! docs/adr/1528-f1192-registration-cost-of-an-outer-iteration-of-the-coupled-route.md. Measured values are printed (`--nocapture`).

use rcfd_fv::bc::{Profile, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver, SegregatedFixedPoint};
use rcfd_fv::simple::Coupling;
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d, cavity_2d};
use std::sync::Arc;

const NU: f64 = 0.01;

type Fields = (Arc<FvGeometry>, VectorField, ScalarField);
type Solution = (Vec<[f64; 3]>, Vec<f64>);
type Case = (&'static str, fn() -> Fields, SegregatedFixedPoint);

/// Case (a): the lid-driven cavity 32 x 32.
fn cavity() -> Fields {
    let geom = Arc::new(FvGeometry::new(Arc::new(cavity_2d(32, 1.0).unwrap())).unwrap());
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

/// The coupled route of ADR 1097 (own `alpha_u = 1`, linear tolerance 0.1) with the given `preconditioner_growth`, to
/// `res_u`, `res_p` < 1e-12 or 300 outer iterations. Returns the solution, the outer iterations and the builds.
fn coupled((geom, u, p): Fields, seg: SegregatedFixedPoint, growth: Option<f64>) -> (Solution, usize, usize) {
    let mut s = CoupledSettings::new(NU);
    s.convection = ConvScheme::LinearUpwind;
    s.alpha_u = 1.0;
    s.linear.tol_rel = 0.1;
    let mut sol = CoupledSolver::new(geom, u, p, s).unwrap();
    sol.segregated = Some(seg);
    sol.preconditioner_growth = growth;
    let mut last = (f64::NAN, f64::NAN);
    for _ in 0..300 {
        let i = sol.iterate();
        last = (i.res_u, i.res_p);
        if i.res_u < 1e-12 && i.res_p < 1e-12 {
            break;
        }
    }
    eprintln!(
        "  growth {growth:?}: {} outer iterations, {} preconditioner builds, {} linear, res_u {:e}, res_p {:e}",
        sol.iterations(),
        sol.preconditioner_builds,
        sol.linear_iterations,
        last.0,
        last.1
    );
    (
        (sol.u.values.clone(), sol.p.values.clone()),
        sol.iterations(),
        sol.preconditioner_builds,
    )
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

/// V1: in (a) and (b), `m(reuse, none) <= 1e-8`, the reuse run builds fewer preconditioners than its outer iterations,
/// and the run with `None` builds one per outer iteration.
#[test]
fn reuse_keeps_the_fixed_point_with_fewer_builds() {
    let cases: [Case; 2] = [
        (
            "(a) cavity 32 x 32, SIMPLE at 0.7",
            cavity,
            SegregatedFixedPoint {
                alpha_u: 0.7,
                coupling: Coupling::Simple,
            },
        ),
        (
            "(b) step channel 48 x 8, SIMPLEC at 0.9",
            step,
            SegregatedFixedPoint {
                alpha_u: 0.9,
                coupling: Coupling::Simplec,
            },
        ),
    ];
    let mut missed = Vec::new();
    for (name, setup, seg) in cases {
        eprintln!("V1 {name}");
        let (reuse, it_r, builds_r) = coupled(setup(), seg, Some(2.0));
        let (none, it_n, builds_n) = coupled(setup(), seg, None);
        let m = measure(&reuse, &none);
        eprintln!("  m(reuse, none) = {m:e} (limit 1e-8)");
        if m.is_nan() || m > 1e-8 {
            missed.push(format!("{name}: m = {m:e} above 1e-8"));
        }
        if builds_r >= it_r {
            missed.push(format!("{name}: reuse built {builds_r} times in {it_r} iterations"));
        }
        if builds_n != it_n {
            missed.push(format!("{name}: None built {builds_n} times in {it_n} iterations"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}
