//! F-1391 (ADR 1497): BDF2 with the central convection in the matrix loses its order in time on a periodic box, because the
//! periodic faces lack the time term of the Rhie-Chow flux; `PimpleSettings::coupled_ddt_correction` (F-754, ADR 0675) gives it
//! to them. D1, D2: one switch at a time. D3: the order. D4: with it the seam cannot be seen. D5: stability. Limits as
//! registered in ADR 1497.

use rcfd_core::vec3::Vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use std::f64::consts::TAU;
use std::sync::Arc;

const N: usize = 32;
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

/// Central convection in the matrix, BDF2, two correctors.
fn settings(nu: f64, outer: usize) -> PimpleSettings {
    PimpleSettings {
        n_outer: outer,
        convection: ConvScheme::Central,
        time_scheme: TimeScheme::Bdf2,
        momentum_solver: TIGHT,
        pressure_solver: TIGHT,
        central_implicit: true,
        periodic_partner_extrapolated: true,
        ..PimpleSettings::piso(nu)
    }
}

fn seam(set: PimpleSettings) -> PimpleSettings {
    PimpleSettings {
        coupled_ddt_correction: true,
        ..set
    }
}

/// The vortices in a uniform flow, started `shift` cells further in x and y on the periodic box.
fn solver(set: &PimpleSettings, shift: usize) -> PimpleSolver {
    let mut m = box_mesh([N, N, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    for (a, b) in [("xmin", "xmax"), ("ymin", "ymax")] {
        m.set_periodic(a, b).unwrap();
        m.set_periodic(b, a).unwrap();
    }
    let g = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
    let s = shift as f64 / N as f64;
    let u = VectorField::from_fn("U", &g, |x| {
        let ((sx, cx), (sy, cy)) = ((TAU * (x[0] - s)).sin_cos(), (TAU * (x[1] - s)).sin_cos());
        [0.5 + sx * cy, 0.25 - cx * sy, 0.0]
    });
    PimpleSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), set.clone())
}

fn run(set: &PimpleSettings, shift: usize, steps: usize, dt: f64) -> Vec<Vec3> {
    let mut s = solver(set, shift);
    for _ in 0..steps {
        s.step(dt);
    }
    assert!(s.diverged.is_none());
    s.u.values
}

/// The orders from five runs to `t`, the step halved each time, from 1/32.
fn orders(set: &PimpleSettings, t: f64) -> Vec<f64> {
    let runs: Vec<_> = (0..5)
        .map(|k| 0.03125 / (1 << k) as f64)
        .map(|dt| run(set, 0, (t / dt).round() as usize, dt))
        .collect();
    let d: Vec<f64> = runs
        .windows(2)
        .map(|w| {
            let e = w[0].iter().flatten().zip(w[1].iter().flatten());
            e.map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt()
        })
        .collect();
    d.windows(2).map(|w| (w[0] / w[1]).log2()).collect()
}

fn last_order(id: &str, what: &str, set: &PimpleSettings, t: f64) -> f64 {
    let o = orders(set, t);
    println!("{id} {what}, t {t}: orders {o:.3?}");
    o[2]
}

#[test]
fn d1_d2_the_time_term_at_the_periodic_faces_is_the_cause() {
    let one = last_order("D1", "as it is, 1 outer iteration", &settings(1e-5, 1), 0.25);
    let base = last_order("D1", "as it is, 3 outer iterations", &settings(1e-5, 3), 0.25);
    let s = || settings(1e-5, 3);
    let cause = last_order("D2", "(a) time term on the periodic faces", &seam(s()), 0.25);
    let none = PimpleSettings {
        ddt_correction: false,
        ..s()
    };
    last_order("D2", "(b) time term on no face", &none, 0.25);
    let others = [
        (
            "(c) step-consistent face coefficient",
            PimpleSettings {
                rhie_chow_step_consistent: true,
                ..s()
            },
        ),
        ("(d) four correctors", PimpleSettings { n_correctors: 4, ..s() }),
        (
            "(e) partner value not extrapolated",
            PimpleSettings {
                periodic_partner_extrapolated: false,
                ..s()
            },
        ),
    ]
    .map(|(what, set)| last_order("D2", what, &set, 0.25));
    assert!([one, base].iter().all(|o| (1.4..=1.8).contains(o)), "D1");
    assert!(cause >= 1.9, "D2 (a)");
    assert!(others.iter().all(|o| (o - base).abs() < 0.05), "D2 (c) to (e)");
}

#[test]
fn d3_second_order_with_the_time_term_at_the_periodic_faces() {
    let mut worst = f64::INFINITY;
    for nu in [1e-5, 1e-3] {
        for t in [0.25, 0.5] {
            for outer in [1, 3] {
                let what = format!("nu {nu}, {outer} outer iterations");
                worst = worst.min(last_order("D3", &what, &seam(settings(nu, outer)), t));
            }
        }
    }
    println!("D3 lowest last order {worst:.3} (1.9)");
    assert!(worst >= 1.9);
}

/// Largest velocity difference between a flow and the same flow started half a box further, moved back.
fn seen(set: &PimpleSettings) -> f64 {
    let (a, b) = (run(set, 0, 32, 0.0078125), run(set, N / 2, 32, 0.0078125));
    let h = N / 2;
    let mut worst = 0.0f64;
    for j in 0..N {
        for i in 0..N {
            let (p, q) = (a[j * N + i], b[(j + h) % N * N + (i + h) % N]);
            worst = (0..3).map(|k| (p[k] - q[k]).abs()).fold(worst, f64::max);
        }
    }
    worst
}

#[test]
fn d4_the_seam_cannot_be_seen() {
    let (without, with) = (seen(&settings(1e-5, 3)), seen(&seam(settings(1e-5, 3))));
    println!(
        "D4 flow started half a box further: as it is {without:.2e} (>= 1e-6), with the term {with:.2e} (<= 1e-10)"
    );
    assert!(without >= 1e-6 && with <= 1e-10);
}

#[test]
fn d5_bounded_at_a_courant_number_of_one() {
    let largest = |s: &PimpleSolver| {
        let v = s.u.values.iter().map(|v| v[0].hypot(v[1]));
        v.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
    };
    for outer in [1, 3] {
        let mut s = solver(&seam(settings(1e-5, outer)), 0);
        let first = largest(&s);
        let mut peak = first;
        for _ in 0..400 {
            s.step(1.0 / N as f64 / 1.75);
            peak = peak.max(largest(&s));
        }
        println!(
            "D5 {outer} outer iterations: largest speed {:.3} times the first (1.5)",
            peak / first
        );
        assert!(peak <= 1.5 * first);
    }
}
