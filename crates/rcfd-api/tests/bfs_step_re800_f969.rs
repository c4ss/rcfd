//! F-969, ADR 1379: laminar backward-facing step, expansion ratio 2, Re_D 800: the reattachment length against the
//! published values 11.48 to 12.20 (rows S1 to S3), and against Erturk (2008) and the MFIX-Exa mesh study of Gartling's
//! problem, each with that source's own inlet (rows M1 to M4), with a scheme and an outlet study (L1, O1).
//!
//! Set-ups, limits and the rule that chooses the gate test are those of
//! docs/adr/1379-f969-registration-the-laminar-step-at-re-800-with-the-inlet-of-each-source.md. The ignored tests are
//! heavy records: `cargo test --release -p rcfd-api --test bfs_step_re800_f969 -- --ignored --nocapture <name>`.

mod validation_common;

use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver, SegregatedFixedPoint};
use rcfd_fv::simple::{Coupling, IterationInfo, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, VectorField, ZeroGradient};
use rcfd_mesh::gen::{backward_step, box_2d, StepSpec};
use std::sync::Arc;
use std::time::Instant;
use validation_common::*;

/// Kinematic viscosity: step height and mean inlet velocity 1, Re_h 400, Re_D = 2 Re_h = 800.
const NU: f64 = 1.0 / 400.0;
/// A run is steady below this value of `max(res_u, res_p)` (ADR 0060).
const STEADY: f64 = 1e-7;
const VAN_LEER: ConvScheme = ConvScheme::Tvd(TvdLimiter::VanLeer);
/// Erturk (2008), Tables 5 and 8; the MFIX-Exa tutorial, 2 x 6.097.
const ERTURK: f64 = 11.834;
const MFIX_GARTLING: f64 = 12.194;

/// How a steady state is reached.
#[derive(Clone, Copy)]
enum Path {
    /// The segregated solver with the defaults of the coupling, at most this many iterations.
    Segregated(Coupling, usize),
    /// The coupled solver at SIMPLEC's fixed point with this own relaxation, at most 300 outer iterations.
    Coupled(f64),
}

struct Run {
    n: usize,
    steady: bool,
    x_r: f64,
}

type Fields = (Arc<FvGeometry>, VectorField, ScalarField);

/// The step with `n` cells per step height, `dx = 4 dy`, an inlet channel of `l_in` step heights (0: the parabola on the
/// upper half of the plane of the step, zero below) and the outlet at `l_out`.
fn fields(n: usize, l_in: usize, l_out: usize) -> Fields {
    assert_eq!(n % 4, 0);
    let mesh = if l_in == 0 {
        box_2d(l_out * n / 4, 2 * n, l_out as f64, 2.0, false, false)
    } else {
        backward_step(StepSpec {
            l_in: l_in as f64,
            l_out: l_out as f64,
            h_in: 1.0,
            step: 1.0,
            depth: 0.1,
            n: [l_in * n / 4, l_out * n / 4, n, n],
        })
    };
    let (inlet, outlet, walls): (_, _, &[&str]) = if l_in == 0 {
        ("xmin", "xmax", &["ymin", "ymax"])
    } else {
        ("inlet", "outlet", &["walls"])
    };
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh.unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let prof: Vec<[f64; 3]> = geom
        .mesh
        .patch(inlet)
        .unwrap()
        .faces()
        .map(|f| {
            let s = geom.mesh.face_centres()[f][1] - 1.0;
            [(6.0 * s * (1.0 - s)).max(0.0), 0.0, 0.0]
        })
        .collect();
    u.set_bc(&geom, inlet, Box::new(FixedValue(Profile::PerFace(prof))))
        .unwrap();
    for w in walls {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&geom, outlet, Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, outlet, Box::new(FixedValue::scalar(0.0))).unwrap();
    (geom, u, p)
}

/// Sign changes of u along the cell row next to the floor (`upper` false) or to the upper wall, downstream of the step:
/// the distances from the step where u becomes positive (`up` true) or negative, linearly interpolated.
fn crossings(geom: &FvGeometry, u: &VectorField, l_in: usize, upper: bool, up: bool) -> Vec<f64> {
    let cc = geom.mesh.cell_centres();
    let sign = if upper { 1.0 } else { -1.0 };
    let edge = cc.iter().map(|c| sign * c[1]).fold(f64::NEG_INFINITY, f64::max);
    let mut row: Vec<(f64, f64)> = (0..cc.len())
        .filter(|&c| (sign * cc[c][1] - edge).abs() < 1e-9 && cc[c][0] > l_in as f64)
        .map(|c| (cc[c][0] - l_in as f64, u.values[c][0]))
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    row.windows(2)
        .filter(|w| {
            if up {
                w[0].1 < 0.0 && w[1].1 >= 0.0
            } else {
                w[0].1 > 0.0 && w[1].1 <= 0.0
            }
        })
        .map(|w| w[0].0 - w[0].1 / (w[1].1 - w[0].1) * (w[1].0 - w[0].0))
        .collect()
}

/// The reattachment length: the last change to positive u above the floor (ADR 0060); NaN when there is none.
fn reattachment(geom: &FvGeometry, u: &VectorField, l_in: usize) -> f64 {
    crossings(geom, u, l_in, false, true)
        .last()
        .copied()
        .unwrap_or(f64::NAN)
}

fn run(n: usize, l_in: usize, l_out: usize, scheme: ConvScheme, path: Path) -> Run {
    let (geom, u, p) = fields(n, l_in, l_out);
    let t0 = Instant::now();
    let simplec_alpha_u = SimpleSettings::new(NU, Coupling::Simplec).alpha_u;
    match path {
        Path::Segregated(coupling, cap) => {
            let mut st = SimpleSettings::new(NU, coupling);
            st.convection = scheme;
            st.h_from_solution = true;
            let mut s = SimpleSolver::new(geom, u, p, st);
            let (it, steady) = drive(cap, l_in, &mut s, |s| s.iterate(), |s| (&s.geom, &s.u));
            report(n, l_in, l_out, it, steady, &s.geom, &s.u, t0)
        }
        Path::Coupled(alpha_u) => {
            let mut st = CoupledSettings::new(NU);
            st.convection = scheme;
            st.alpha_u = alpha_u;
            st.linear.tol_rel = 0.1;
            let mut s = CoupledSolver::new(geom, u, p, st).unwrap();
            s.segregated = Some(SegregatedFixedPoint {
                alpha_u: simplec_alpha_u,
                coupling: Coupling::Simplec,
            });
            let (it, steady) = drive(300, l_in, &mut s, |s| s.iterate(), |s| (&s.geom, &s.u));
            report(n, l_in, l_out, it, steady, &s.geom, &s.u, t0)
        }
    }
}

/// Iterate to the steady state or the cap. Prints x_r at every decade of the residual from 1e-4 on, and its range over the
/// last 1000 iterations when the run does not become steady.
fn drive<S>(
    cap: usize,
    l_in: usize,
    s: &mut S,
    iterate: impl Fn(&mut S) -> IterationInfo,
    state: impl Fn(&S) -> (&Arc<FvGeometry>, &VectorField),
) -> (usize, bool) {
    let mut decade = 1e-4;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for i in 1..=cap {
        let info = iterate(s);
        let res = info.res_u.max(info.res_p);
        let bad = !(info.res_u.is_finite() && info.res_p.is_finite()) || res > 1e8;
        let (g, u) = state(s);
        if !bad && res < decade {
            println!(
                "  {} cells, iteration {i}: residual {res:.2e}, max du {:.2e}, x_r/h {:.6}",
                g.n_cells(),
                info.max_du,
                reattachment(g, u, l_in)
            );
            while res < decade {
                decade /= 10.0;
            }
        }
        if !bad && res < STEADY {
            return (i, true);
        }
        if i + 1000 > cap {
            let x = reattachment(g, u, l_in);
            (lo, hi) = (lo.min(x), hi.max(x));
        }
        if bad || i == cap {
            println!(
                "  {} cells, NOT STEADY at iteration {i}: res_u {:.2e}, res_p {:.2e}, x_r/h over the last iterations {lo:.6} to {hi:.6}",
                g.n_cells(),
                info.res_u, info.res_p
            );
            return (i, false);
        }
    }
    unreachable!("the cap is positive")
}

#[allow(clippy::too_many_arguments)]
fn report(
    n: usize,
    l_in: usize,
    l_out: usize,
    iterations: usize,
    steady: bool,
    g: &FvGeometry,
    u: &VectorField,
    t0: Instant,
) -> Run {
    let x_r = reattachment(g, u, l_in);
    println!(
        "RUN N {n}, inlet {l_in} h, outlet {l_out} h, {} cells: {iterations} iterations, steady {steady}, x_r/h {x_r:.6}, \
         upper wall: separation {:.4?}, reattachment {:.4?}, {:.0} s",
        g.n_cells(),
        crossings(g, u, l_in, true, false),
        crossings(g, u, l_in, true, true),
        t0.elapsed().as_secs_f64()
    );
    Run { n, steady, x_r }
}

/// The mesh study of one set-up on 16, 32 and 64 cells per step height.
struct Study {
    fine: f64,
    p: f64,
    gci: f64,
    /// Richardson value, with the order limited to 1 to 2 as in `gci_fine`.
    limit: f64,
}

/// `parallel` runs the three meshes at the same time (the heavy records); the gate test runs them one after another.
fn study(name: &str, c: &mut Checks, parallel: bool, run: impl Fn(usize) -> Run + Sync) -> Study {
    let run = &run;
    let r: Vec<Run> = if parallel {
        std::thread::scope(|s| {
            let h = [16, 32, 64].map(|n| s.spawn(move || run(n)));
            h.map(|h| h.join().unwrap()).into()
        })
    } else {
        [16, 32, 64].into_iter().map(run).collect()
    };
    for m in &r {
        c.is_true(
            &format!("{name} N {} steady", m.n),
            m.steady,
            &format!("x_r/h {:.4}", m.x_r),
        );
    }
    let (f1, f2, fine) = (r[0].x_r, r[1].x_r, r[2].x_r);
    let p = observed_order(f1, f2, fine, 2.0);
    let gci = gci_fine(f2, fine, p, 2.0);
    let limited = if p.is_finite() { p.clamp(1.0, 2.0) } else { 1.0 };
    let limit = fine + (fine - f2) / (2f64.powf(limited) - 1.0);
    println!(
        "STUDY {name}: x_r/h {f1:.4}, {f2:.4}, {fine:.4}; p {p:.3}; GCI {:.3} %; Richardson {limit:.4}; mesh error of N 64 {:+.4}",
        100.0 * gci,
        fine - limit
    );
    Study { fine, p, gci, limit }
}

/// The ends of the published range, from the ten values of arXiv:2507.16509, Table 2.
fn published() -> (usize, f64, f64) {
    let v: Vec<f64> = read_rows(&reference_dir().join("bfs_er2_re800_xr_literature.csv"))
        .iter()
        .map(|r| r[1].parse().unwrap())
        .collect();
    let (lo, hi) = v
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
    (v.len(), lo, hi)
}

fn in_band(x: f64) -> bool {
    let (_, lo, hi) = published();
    (lo..=hi).contains(&x)
}

/// S1 to S3 on the acceptance geometry (inlet channel 2 h, outlet 40 h, van Leer).
fn s1_to_s3(path: Path) {
    let t0 = Instant::now();
    let mut c = Checks::default();
    let s = study("S3 V", &mut c, false, |n| run(n, 2, 40, VAN_LEER, path));
    c.is_true(
        "S1 x_r/h at N 64 in the published range",
        in_band(s.fine),
        &format!("{:.4}", s.fine),
    );
    c.at_least("S2 observed order", s.p, 0.9);
    c.at_most("S2 GCI", s.gci, 0.03);
    println!("TIME {:.0} s", t0.elapsed().as_secs_f64());
    c.finish();
}

#[test]
#[ignore = "known miss (ADR 1379, K1): not steady within 300 outer iterations on N 16 (res_u 2.0e-2) and N 32 (8.4e-6)"]
fn k1_s1_to_s3_by_the_coupled_solver_known_miss() {
    s1_to_s3(Path::Coupled(1.0));
}

#[test]
#[ignore = "known miss (ADR 1379, K2): not steady on any of the three meshes (res_u 3e-2 to 6e-2)"]
fn k2_s1_to_s3_by_the_relaxed_coupled_solver_known_miss() {
    s1_to_s3(Path::Coupled(0.9));
}

#[test]
#[ignore = "heavy record (ADR 1379, K3): S1 to S3 met, but 2607 s and 3170 s hosted against 1800 s for the gate"]
fn k3_s1_to_s3_by_simplec() {
    s1_to_s3(Path::Segregated(Coupling::Simplec, 8000));
}

/// M1, M2: the Richardson value with the inlet of the source, against the source; M3, M4 on the way.
fn against_source(name: &str, l_in: usize, source: f64) {
    let mut c = Checks::default();
    let s = study(&format!("M4 {name}"), &mut c, true, |n| {
        run(n, l_in, 60, VAN_LEER, Path::Segregated(Coupling::Simplec, 20000))
    });
    c.at_most(
        &format!(
            "{name}: Richardson value {:.4} against {source}, relative error",
            s.limit
        ),
        (s.limit / source - 1.0).abs(),
        5e-3,
    );
    c.at_least("M3 observed order", s.p, 0.9);
    c.at_most("M3 GCI", s.gci, 0.03);
    c.finish();
}

#[test]
#[ignore = "heavy record (ADR 1379, M1, M3, M4)"]
fn m1_with_an_inlet_channel_of_20_h_against_erturk() {
    against_source("M1", 20, ERTURK);
}

#[test]
#[ignore = "heavy record (ADR 1379, M2, M3, M4)"]
fn m2_without_an_inlet_channel_against_mfix_exa_and_gartling() {
    against_source("M2", 0, MFIX_GARTLING);
}

#[test]
#[ignore = "heavy record (ADR 1379, L1, M4)"]
fn l1_linear_upwind_and_van_leer_agree_within_their_mesh_uncertainty() {
    let mut c = Checks::default();
    let l = study("M4 L", &mut c, true, |n| {
        run(
            n,
            2,
            40,
            ConvScheme::LinearUpwind,
            Path::Segregated(Coupling::Simple, 20000),
        )
    });
    c.at_most("L1 GCI of linear upwind", l.gci, 0.03);
    // The three values of van Leer on the same meshes: SIMPLEC, run here again so that the row stands alone.
    let v = study("V", &mut c, true, |n| {
        run(n, 2, 40, VAN_LEER, Path::Segregated(Coupling::Simplec, 20000))
    });
    c.at_most(
        "L1 distance of the two values at N 64 against the sum of their uncertainties",
        (l.fine - v.fine).abs(),
        l.gci * l.fine + v.gci * v.fine,
    );
    c.finish();
}

#[test]
#[ignore = "heavy record (ADR 1379, O1)"]
fn o1_the_outlet_at_40_or_60_h_does_not_move_the_reattachment() {
    let mut c = Checks::default();
    let r: Vec<Run> = [40, 60, 80]
        .into_iter()
        .map(|l| run(32, 2, l, VAN_LEER, Path::Segregated(Coupling::Simplec, 20000)))
        .collect();
    for (m, l) in r.iter().zip([40, 60, 80]) {
        c.is_true(
            &format!("O1 outlet {l} h steady"),
            m.steady,
            &format!("x_r/h {:.4}", m.x_r),
        );
        c.at_most(
            &format!("O1 outlet {l} h against 80 h, relative difference"),
            (m.x_r / r[2].x_r - 1.0).abs(),
            5e-3,
        );
    }
    c.finish();
}

#[test]
fn f1_the_coarse_step_gives_the_recorded_reattachment_length() {
    let r = run(16, 2, 40, VAN_LEER, Path::Segregated(Coupling::Simplec, 8000));
    let mut c = Checks::default();
    c.is_true("F1 steady", r.steady, &format!("x_r/h {:.6}", r.x_r));
    c.at_most("F1 |x_r/h - 11.2393| (ADR 0060)", (r.x_r - 11.2393).abs(), 1e-4);
    c.finish();
}

#[test]
fn n1_the_band_is_the_published_range_and_refuses_values_outside_it() {
    assert_eq!(published(), (10, 11.48, 12.20));
    for x in [11.47, 12.21, f64::NAN, 11.2393] {
        assert!(!in_band(x), "{x} is taken");
    }
    for x in [11.48, 11.84, 12.20] {
        assert!(in_band(x), "{x} is refused");
    }
}
