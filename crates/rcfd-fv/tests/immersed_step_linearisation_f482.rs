//! F-482 (ADR 0392): the single-corrector mode of the bounded immersed forcing by a finite-difference linearisation of the
//! whole step.
//!
//! ADR 0374: DFG 2D-2 on M2 with `build_second_order_bounded` and one PISO corrector stops at step 34 at `dt = 1e-3` after a
//! growth that alternates from step to step at the body, and runs at `dt = 5e-4` and with two correctors. Here the whole step
//! (velocity, the velocity of the step before, pressure, face flux and the flux of the step before) is linearised about the state
//! of an early step by central finite differences, and the outer part of its spectrum is computed by Arnoldi (ADR 0392 D1 to
//! D4). Heavy records (`#[ignore]`, run once in release): K (the bounded form at `dt = 1e-3` after steps 5, 10, 15; E0, E1, R1)
//! and L (E2 at `dt = 5e-4`, E3 with two correctors, E4 the first-order forcing). Fast checks: U1 (the Hessenberg eigenvalues),
//! U2 (Arnoldi on a map with a known outlier), U3 (the map and its linearisation on M1). The DFG helpers are copies of those of
//! `immersed_single_corrector_f363.rs` (that file is not edited).

use rcfd_core::vec3::Vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::diffusion::uniform_gamma;
use rcfd_fv::immersed::{ImmersedBody, ImmersedForcing, ImmersedSettings, SolidShape};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver, PimpleState};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, VectorField, ZeroGradient};
use rcfd_mesh::gen::box_2d_coords;
use std::sync::Arc;
use std::time::Instant;

mod dfg_mesh;
use dfg_mesh::dfg_family;
mod immersed_common;
use immersed_common::*;

// ---------------------------------------------------------------------------------------------------------------------------
// Complex numbers (ADR 0392 D4)
// ---------------------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------------------
// Eigenvalues of a small Hessenberg matrix: single-shift complex QR (ADR 0392 D4)
// ---------------------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------------------
// Arnoldi (ADR 0392 D3)
// ---------------------------------------------------------------------------------------------------------------------------

/// A Ritz value, its coefficients in the basis and its estimated residual `|h_{m+1,m}| |y_m| / |y|`.
#[derive(Clone, Debug)]
struct Ritz {
    theta: C,
    y: Vec<C>,
    est: f64,
}

fn ritz(h: &[Vec<f64>], m: usize) -> Vec<Ritz> {
    let hm: Vec<Vec<f64>> = h[..m].iter().map(|r| r[..m].to_vec()).collect();
    hess_eigs(&hm)
        .into_iter()
        .map(|theta| {
            let y = inverse_iteration(&hm, theta);
            let est = h[m][m - 1].abs() * y[m - 1].abs() / theta.abs().max(1e-300);
            Ritz { theta, y, est }
        })
        .collect()
}

/// The Ritz value of smallest real part.
fn leftmost(r: &[Ritz]) -> &Ritz {
    r.iter().min_by(|a, b| a.theta.re.total_cmp(&b.theta.re)).unwrap()
}

/// The Ritz vector `V_m y` as its real and imaginary parts; for a real Ritz value the phase is turned so that the largest
/// coefficient is real and the imaginary part is dropped. Normalised.
fn ritz_vector(v: &[Vec<f64>], r: &Ritz) -> (Vec<f64>, Option<Vec<f64>>) {
    let n = v[0].len();
    let mut y = r.y.clone();
    let real = is_real(r.theta);
    if real {
        let k = (0..y.len()).max_by(|&i, &j| y[i].abs().total_cmp(&y[j].abs())).unwrap();
        let ph = y[k].conj().scale(1.0 / y[k].abs());
        y.iter_mut().for_each(|c| *c = *c * ph);
    }
    let mut zr = vec![0.0; n];
    let mut zi = vec![0.0; n];
    for (yj, vj) in y.iter().zip(v) {
        for i in 0..n {
            zr[i] += yj.re * vj[i];
            zi[i] += yj.im * vj[i];
        }
    }
    if real {
        let nz = norm(&zr);
        zr.iter_mut().for_each(|x| *x /= nz);
        (zr, None)
    } else {
        let nz = (dot(&zr, &zr) + dot(&zi, &zi)).sqrt();
        zr.iter_mut().for_each(|x| *x /= nz);
        zi.iter_mut().for_each(|x| *x /= nz);
        (zr, Some(zi))
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// U1, U2: the tools on matrices with known spectra
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0392 U1: the Hessenberg eigenvalues of two 6 x 6 matrices `Q T Q` with known spectra.
#[test]
fn u1_hessenberg_eigenvalues_of_known_matrices() {
    let (a, b) = (0.5, 0.3);
    let (r, ang) = (1.15, 0.9 * std::f64::consts::PI);
    let cases: Vec<(Vec<Entry>, Vec<C>)> = vec![
        (
            vec![
                (0, 0, -1.15),
                (1, 1, 0.9),
                (2, 2, a),
                (2, 3, b),
                (3, 2, -b),
                (3, 3, a),
                (4, 4, 0.1),
                (5, 5, -0.4),
            ],
            vec![
                C::new(-1.15, 0.0),
                C::new(0.9, 0.0),
                C::new(a, b),
                C::new(a, -b),
                C::new(0.1, 0.0),
                C::new(-0.4, 0.0),
            ],
        ),
        (
            vec![
                (0, 0, r * ang.cos()),
                (0, 1, -r * ang.sin()),
                (1, 0, r * ang.sin()),
                (1, 1, r * ang.cos()),
                (2, 2, 0.95),
                (3, 3, 0.3),
                (4, 4, -0.2),
                (5, 5, 0.05),
            ],
            vec![
                C::new(r * ang.cos(), r * ang.sin()),
                C::new(r * ang.cos(), -r * ang.sin()),
                C::new(0.95, 0.0),
                C::new(0.3, 0.0),
                C::new(-0.2, 0.0),
                C::new(0.05, 0.0),
            ],
        ),
    ];
    for (ci, (entries, expected)) in cases.iter().enumerate() {
        let mut t = vec![vec![0.0; 6]; 6];
        // Block upper triangular: the blocks, and entries above them so that the matrix is not normal.
        for (i, row) in t.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate().skip(i + 1) {
                *x = 0.1 * (i + j) as f64;
            }
        }
        for &(i, j, v) in entries {
            t[i][j] = v;
        }
        let mut apply = |x: &[f64]| householder(&matvec(&t, &householder(x)));
        let (_, h) = arnoldi(&mut apply, lcg_vector(6, 7), 6);
        let hm: Vec<Vec<f64>> = h[..6].to_vec();
        let got = hess_eigs(&hm);
        let d = match_eigs(expected, &got);
        println!("U1 case {ci}: eigenvalues {got:?}, largest distance {d:.3e}");
        assert!(d <= 1e-10, "U1 case {ci}: distance {d:.3e}");
    }
}

/// ADR 0392 U2: Arnoldi with 40 vectors on a map of dimension 400 with a real outlier (-1.15) and with a complex pair
/// (`1.15 exp(+-0.9 pi i)`).
#[test]
fn u2_arnoldi_separates_a_real_outlier_from_a_complex_pair() {
    let n = 400;
    let (r, ang) = (1.15, 0.9 * std::f64::consts::PI);
    for case in 0..2 {
        let d: Vec<f64> = (0..n).map(|i| 0.05 + 0.9 * i as f64 / 399.0).collect();
        let mut apply = |x: &[f64]| {
            let mut y = householder(x);
            let (y0, y1) = (y[0], y[1]);
            for i in 2..n {
                y[i] *= d[i];
            }
            if case == 0 {
                y[0] = -1.15 * y0;
                y[1] = 0.7 * y1;
            } else {
                y[0] = r * ang.cos() * y0 - r * ang.sin() * y1;
                y[1] = r * ang.sin() * y0 + r * ang.cos() * y1;
            }
            householder(&y)
        };
        let (v, h) = arnoldi(&mut apply, lcg_vector(n, 482), 40);
        let rz = ritz(&h, 40);
        let l = leftmost(&rz).clone();
        let (zr, zi) = ritz_vector(&v, &l);
        let (res, _) = true_residual(&mut apply, l.theta, &zr, zi.as_deref());
        println!(
            "U2 case {case}: leftmost {:?}, real {}, estimated residual {:.3e}, true residual {:.3e}",
            l.theta,
            is_real(l.theta),
            l.est,
            res
        );
        if case == 0 {
            assert!(is_real(l.theta), "U2 (i): not real: {:?}", l.theta);
            assert!((l.theta - C::new(-1.15, 0.0)).abs() <= 1e-8, "U2 (i): {:?}", l.theta);
            assert!(l.est <= 1e-8, "U2 (i): estimated residual {:.3e}", l.est);
            assert!(res <= 1e-8, "U2 (i): true residual {res:.3e}");
        } else {
            let lam = C::new(r * ang.cos(), r * ang.sin());
            assert!(!is_real(l.theta), "U2 (ii): classified real: {:?}", l.theta);
            assert!(
                (l.theta - lam).abs() <= 1e-8 || (l.theta - lam.conj()).abs() <= 1e-8,
                "U2 (ii): {:?}",
                l.theta
            );
            let partner = l.theta.conj();
            assert!(
                rz.iter().any(|q| (q.theta - partner).abs() <= 1e-8),
                "U2 (ii): no conjugate partner"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// DFG channel (ADR 0218), copied from immersed_single_corrector_f363.rs
// ---------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Forcing {
    /// `build`, `theta_min = 0.01`.
    F,
    /// `build_second_order_bounded`, `theta_min = 0.01`.
    B,
}

fn forcing(geom: &FvGeometry, bodies: &[ImmersedBody], f: Forcing) -> ImmersedForcing {
    let gamma = uniform_gamma(geom, NU);
    let mut s = ImmersedSettings::new(K_DFG);
    s.theta_min = 1e-2;
    let mut ib = match f {
        Forcing::F => ImmersedForcing::build(geom, bodies, s, &gamma),
        Forcing::B => ImmersedForcing::build_second_order_bounded(geom, bodies, s, &gamma),
    }
    .unwrap();
    ib.flux_weight_check = false;
    ib
}

fn dfg_body() -> ImmersedBody {
    ImmersedBody::fixed(
        "cylinder",
        SolidShape::Cylinder {
            centre: CENTRE,
            axis: [0.0, 0.0, 1.0],
            radius: 0.5 * DIAM,
        },
    )
}

fn dfg_fields(xs: &[f64], ys: &[f64], um: f64) -> (Arc<FvGeometry>, VectorField, ScalarField) {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d_coords(xs, ys, DZ).unwrap())).unwrap());
    let mut u = VectorField::from_fn("U", &geom, |c| [inflow_point(um, c[1]), 0.0, 0.0]);
    let cf = geom.mesh.face_centres();
    let prof: Vec<Vec3> = geom
        .mesh
        .patch("xmin")
        .unwrap()
        .faces()
        .map(|f| {
            let y = cf[f][1];
            let j = ys.partition_point(|&v| v < y) - 1;
            [inflow_mean(um, ys[j], ys[j + 1]), 0.0, 0.0]
        })
        .collect();
    u.set_bc(&geom, "xmin", FixedValue(Profile::PerFace(prof))).unwrap();
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, FixedValue::vector([0.0; 3])).unwrap();
    }
    u.set_bc(&geom, "xmax", ZeroGradient).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", FixedValue::scalar(0.0)).unwrap();
    (geom, u, p)
}

/// The set-up R of ADR 0374 on `dfg_family(level)` with `n_correctors` correctors and the forcing `f` (check off).
fn r_solver(level: usize, f: Forcing, n_correctors: usize) -> (Arc<FvGeometry>, PimpleSolver) {
    let (xs, ys) = dfg_family(level);
    let um = 1.5;
    let (geom, mut u, p) = dfg_fields(&xs, &ys, um);
    two_d_two_start(&geom, &mut u, um);
    let mut st = PimpleSettings::piso(NU);
    st.n_correctors = n_correctors;
    st.time_scheme = TimeScheme::Bdf2;
    st.convection = ConvScheme::LinearUpwind;
    st.amg_pressure = true;
    st.momentum_solver.tol_rel = 1e-6;
    st.pressure_solver.tol_rel = 1e-6;
    let mut s = PimpleSolver::new(geom.clone(), u, p, st);
    s.immersed = Some(forcing(&geom, &[dfg_body()], f));
    (geom, s)
}

fn max_abs_u(s: &PimpleSolver) -> f64 {
    s.u.values.iter().map(|v| v[0].hypot(v[1])).fold(0.0, f64::max)
}

// ---------------------------------------------------------------------------------------------------------------------------
// The state vector, the step map and its linearisation (ADR 0392 D1, D2)
// ---------------------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------------------
// The geometry of the body
// ---------------------------------------------------------------------------------------------------------------------------

fn surface_distance(x: Vec3) -> f64 {
    ((x[0] - CENTRE[0]).hypot(x[1] - CENTRE[1]) - 0.5 * DIAM).abs()
}

// ---------------------------------------------------------------------------------------------------------------------------
// One linearisation (D3) and its report
// ---------------------------------------------------------------------------------------------------------------------------

#[allow(dead_code)]
struct Outcome {
    ritz: Vec<Ritz>,
    lam_l: C,
    lam_l_res: f64,
    lam_l_real: bool,
    mode_cell: usize,
    mode_first_fluid: bool,
    /// Ritz values with `Re < 0` and `|theta| >= 1`, with their true residuals.
    big_left: Vec<(C, f64)>,
    /// `J z` (`e = 1e-4`) and the vector `z` of `lambda_L` when it is real.
    jz: Vec<f64>,
    z: Vec<f64>,
}

/// Linearise the step of `s` (its present state) at `dt`; the solver's state and settings are restored afterwards.
fn linearise(label: &str, geom: &FvGeometry, s: &mut PimpleSolver, dt: f64) -> Outcome {
    let t0 = Instant::now();
    let base = s.snapshot();
    let saved = s.settings.clone();
    let lay = Layout::new(geom);
    for k in 0..3 {
        for c in 0..lay.nc {
            assert_eq!(
                base.hist_u[k].old[c].to_bits(),
                base.u[c][k].to_bits(),
                "{label}: hist_u old is not u"
            );
        }
    }
    assert!(
        base.phi_hist
            .old
            .iter()
            .zip(&base.phi)
            .all(|(a, b)| a.to_bits() == b.to_bits()),
        "{label}: phi_hist old is not phi"
    );
    let x0 = lay.pack(&base);
    // Base step with the settings of R and with the converged solves.
    let s_r = step_map(s, &lay, &base, dt);
    tighten(s);
    let s_0 = step_map(s, &lay, &base, dt);
    let dstep: Vec<f64> = s_0.iter().zip(&x0).map(|(a, b)| a - b).collect();
    let dtol: Vec<f64> = s_r.iter().zip(&s_0).map(|(a, b)| a - b).collect();
    println!(
        "{label}: state dimension {}, |S_R(0) - S(0)| / |S(0) - x_0| = {:.3e}",
        lay.len(),
        norm(&dtol) / norm(&dstep)
    );
    let mut apply = |v: &[f64]| jv(s, &lay, &base, dt, v, EPS);
    let (v, h) = arnoldi(&mut apply, lcg_vector(lay.len(), 482), M_ARNOLDI);
    let mut rz = ritz(&h, M_ARNOLDI);
    rz.sort_by(|a, b| b.theta.abs().total_cmp(&a.theta.abs()));
    println!("{label}: the twelve Ritz values of largest magnitude (theta, |theta|, estimated residual):");
    for r in rz.iter().take(12) {
        println!(
            "{label}:   {:+.6} {:+.6}i  |{:.6}|  est {:.3e}",
            r.theta.re,
            r.theta.im,
            r.theta.abs(),
            r.est
        );
    }
    println!(
        "{label}: overall dominant {:+.6} {:+.6}i (|{:.6}|)",
        rz[0].theta.re,
        rz[0].theta.im,
        rz[0].theta.abs()
    );
    let l = leftmost(&rz).clone();
    let (zr, zi) = ritz_vector(&v, &l);
    let (res, jz) = true_residual(&mut apply, l.theta, &zr, zi.as_deref());
    let mut big_left = Vec::new();
    for r in rz.iter().filter(|r| r.theta.re < 0.0 && r.theta.abs() >= 1.0) {
        if r.theta == l.theta {
            big_left.push((r.theta, res));
            continue;
        }
        if r.theta.im < 0.0 && rz.iter().any(|q| q.theta == r.theta.conj()) {
            // The conjugate partner has the same residual; computed once.
            continue;
        }
        let (a, b) = ritz_vector(&v, r);
        let (rr, _) = true_residual(&mut apply, r.theta, &a, b.as_deref());
        big_left.push((r.theta, rr));
    }
    // The mode cell and the parts of the mode.
    let ib = s.immersed.as_ref().unwrap();
    let (fluid, first) = fluid_cells(geom, ib);
    let nk = lay.comps.len();
    let blocks = lay.blocks();
    let sq = |i: usize| zr[i] * zr[i] + zi.as_ref().map_or(0.0, |z| z[i] * z[i]);
    let cell_u = |c: usize| (0..nk).map(|j| sq(blocks[0].start + c * nk + j)).sum::<f64>();
    let mode_cell = (0..lay.nc).max_by(|&a, &b| cell_u(a).total_cmp(&cell_u(b))).unwrap();
    let total: f64 = (0..lay.len()).map(sq).sum();
    let shares: Vec<f64> = blocks.iter().map(|b| b.clone().map(sq).sum::<f64>() / total).collect();
    let u_total: f64 = (0..lay.nc).map(cell_u).sum();
    let u_first: f64 = (0..lay.nc).filter(|&c| first[c]).map(cell_u).sum();
    let x = geom.mesh.cell_centres()[mode_cell];
    println!(
        "{label}: lambda_L {:+.6} {:+.6}i (|{:.6}|), real {}, true residual {:.3e}, estimated {:.3e}",
        l.theta.re,
        l.theta.im,
        l.theta.abs(),
        is_real(l.theta),
        res,
        l.est
    );
    println!(
        "{label}: mode cell {mode_cell} at ({:.5}, {:.5}), fluid {}, first fluid {}, distance to the surface {:.5}",
        x[0],
        x[1],
        fluid[mode_cell],
        first[mode_cell],
        surface_distance(x)
    );
    println!(
        "{label}: shares of |z|^2: u_n {:.4}, u_n-1 {:.4}, p {:.4}, phi_n {:.4}, phi_n-1 {:.4}; u_n share in first fluid cells {:.4} ({} cells)",
        shares[0],
        shares[1],
        shares[2],
        shares[3],
        shares[4],
        u_first / u_total,
        first.iter().filter(|&&b| b).count()
    );
    for (t, r) in &big_left {
        println!(
            "{label}: Re < 0 and |theta| >= 1: {:+.6} {:+.6}i (|{:.6}|), true residual {:.3e}",
            t.re,
            t.im,
            t.abs(),
            r
        );
    }
    println!("{label}: wall time {:.1} s", t0.elapsed().as_secs_f64());
    s.settings = saved;
    s.restore(&base).unwrap();
    Outcome {
        lam_l: l.theta,
        lam_l_res: res,
        lam_l_real: is_real(l.theta),
        ritz: rz,
        mode_cell,
        mode_first_fluid: first[mode_cell],
        big_left,
        jz,
        z: zr,
    }
}

/// Run `s` on to step `k` (no stop allowed), printing the largest `abs(u)` of every step.
fn run_to(label: &str, s: &mut PimpleSolver, dt: f64, k: usize, from: usize) {
    for n in from + 1..=k {
        s.step(dt);
        assert!(s.diverged.is_none(), "{label}: stopped at step {n}: {:?}", s.diverged);
        println!("{label}: step {n} max |u| {:.5}", max_abs_u(s));
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// U3: the map and its linearisation on M1
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0392 U3 on DFG M1, B, one corrector, `dt = 1e-3`, the state after step 2: (a) the map at zero is the step; (b) the
/// linearisation with `e = 1e-4` against `1e-5`; (c) the shift of the history is exact.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn u3_the_step_map_and_its_linearisation_on_m1() {
    let dt = 1e-3;
    let (geom, mut s) = r_solver(1, Forcing::B, 1);
    run_to("U3", &mut s, dt, 2, 0);
    let base = s.snapshot();
    s.step(dt);
    assert!(s.diverged.is_none());
    let direct = s.snapshot();
    let lay = Layout::new(&geom);
    // (a): a fresh solver, restored from the perturbation zero, one step with the settings of R.
    let (_, mut t) = r_solver(1, Forcing::B, 1);
    let zero = vec![0.0; lay.len()];
    t.restore(&lay.perturbed(&base, &zero)).unwrap();
    t.step(dt);
    assert!(t.diverged.is_none());
    let bits = |st: &PimpleState| -> Vec<u64> {
        st.u.iter()
            .flat_map(|v| v.iter().map(|x| x.to_bits()))
            .chain(st.p.iter().map(|x| x.to_bits()))
            .chain(st.phi.iter().map(|x| x.to_bits()))
            .collect()
    };
    assert!(
        bits(&t.snapshot()) == bits(&direct),
        "U3 (a): the map at zero is not the step"
    );
    // (b), (c): the linearisation with the converged solves.
    tighten(&mut t);
    let v = lcg_vector(lay.len(), 482);
    let j4 = jv(&mut t, &lay, &base, dt, &v, 1e-4);
    let j5 = jv(&mut t, &lay, &base, dt, &v, 1e-5);
    let diff: Vec<f64> = j4.iter().zip(&j5).map(|(a, b)| a - b).collect();
    let rel = norm(&diff) / norm(&j4);
    let bl = lay.blocks();
    let shift_u = bl[1]
        .clone()
        .zip(bl[0].clone())
        .map(|(o, i)| (j4[o] - v[i]).abs())
        .fold(0.0, f64::max);
    let shift_f = bl[4]
        .clone()
        .zip(bl[3].clone())
        .map(|(o, i)| (j4[o] - v[i]).abs())
        .fold(0.0, f64::max);
    let vmax = v.iter().fold(0.0f64, |a, x| a.max(x.abs()));
    println!(
        "U3: dimension {}, |J4 v - J5 v| / |J4 v| = {rel:.3e}, history shift error u {:.3e}, phi {:.3e} (max |v| {vmax:.3e}), |J v| {:.4}",
        lay.len(),
        shift_u,
        shift_f,
        norm(&j4)
    );
    assert!(rel <= 1e-3, "U3 (b): {rel:.3e}");
    assert!(
        shift_u <= 1e-9 && shift_f <= 1e-9,
        "U3 (c): shift errors {shift_u:.3e} {shift_f:.3e}"
    );
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record K: the bounded form, one corrector, dt 1e-3 (K5, K10, K15; E0, E1, R1)
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0392 record K. Heavy (about two minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0392 (K5, K10, K15, E0, E1, R1): run once in release"]
fn record_k_bounded_one_corrector_dt_1e3() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let (geom, mut s) = r_solver(2, Forcing::B, 1);
    run_to("K", &mut s, dt, 5, 0);
    let _k5 = linearise("K5", &geom, &mut s, dt);
    run_to("K", &mut s, dt, 10, 5);
    let _k10 = linearise("K10", &geom, &mut s, dt);
    run_to("K", &mut s, dt, 15, 10);
    let k15 = linearise("K15", &geom, &mut s, dt);
    // E0: J z with e = 1e-5 against e = 1e-4 (z the real vector of lambda_L).
    let e0 = {
        let base = s.snapshot();
        let saved = s.settings.clone();
        let lay = Layout::new(&geom);
        tighten(&mut s);
        let j5 = jv(&mut s, &lay, &base, dt, &k15.z, 1e-5);
        s.settings = saved;
        s.restore(&base).unwrap();
        let d: Vec<f64> = k15.jz.iter().zip(&j5).map(|(a, b)| a - b).collect();
        norm(&d) / norm(&k15.jz)
    };
    println!(
        "E0: |J_1e-4 z - J_1e-5 z| / |J_1e-4 z| = {e0:.3e} (z real: {})",
        k15.lam_l_real
    );
    // R1: on with the settings of R to the stop.
    let mut stop = None;
    for n in 16..=200 {
        s.step(dt);
        if let Some(d) = &s.diverged {
            stop = Some((n, d.step, d.quantity, d.value));
            break;
        }
        println!("K: step {n} max |u| {:.5}", max_abs_u(&s));
    }
    println!("R1: stop {stop:?}");
    println!("K: wall time {:.1} s", t0.elapsed().as_secs_f64());
    let others = k15
        .ritz
        .iter()
        .filter(|r| r.theta != k15.lam_l)
        .map(|r| r.theta.abs())
        .fold(0.0, f64::max);
    let mut misses = Vec::new();
    if !matches!(stop, Some((34, 34, "courant", _))) {
        misses.push(format!("R1: stop {stop:?}, registered step 34 by the Courant guard"));
    }
    let e0_ok = e0 <= 1e-3;
    if !e0_ok {
        misses.push(format!("E0: {e0:.3e} > 1e-3"));
    }
    let e1a_ok = k15.lam_l_res <= 0.03;
    if !e1a_ok {
        misses.push(format!("E1 a: true residual {:.3e} > 0.03", k15.lam_l_res));
    }
    if !(k15.lam_l_real && k15.lam_l.re < -1.0) {
        misses.push(format!("E1 b: lambda_L {:?} not real below -1", k15.lam_l));
    }
    let e1c_ok = k15.lam_l.abs() > others;
    if !e1c_ok {
        misses.push(format!(
            "E1 c: |lambda_L| {:.6} not above the other Ritz values ({others:.6})",
            k15.lam_l.abs()
        ));
    }
    if !k15.mode_first_fluid {
        misses.push(format!("E1 d: mode cell {} not a first fluid cell", k15.mode_cell));
    }
    assert!(misses.is_empty(), "record K: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record L: dt 5e-4 (E2), two correctors (E3), the first-order forcing (E4)
// ---------------------------------------------------------------------------------------------------------------------------

/// E2 to E4: no converged Ritz value of the left half plane of magnitude 1 or more, and `lambda_L` converged inside the circle.
fn left_half_plane_inside(label: &str, o: &Outcome) -> Option<String> {
    let bad: Vec<_> = o.big_left.iter().filter(|(_, r)| *r <= 0.03).collect();
    if !bad.is_empty() {
        return Some(format!(
            "{label}: converged Ritz values with Re < 0 and |theta| >= 1: {bad:?}"
        ));
    }
    let inside = o.lam_l_res <= 0.03 && o.lam_l.abs() < 1.0;
    if !inside {
        return Some(format!(
            "{label}: lambda_L {:?} (|{:.6}|), true residual {:.3e}",
            o.lam_l,
            o.lam_l.abs(),
            o.lam_l_res
        ));
    }
    None
}

/// ADR 0392 record L. Heavy (about two minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0392 (H30, C15, F15; E2, E3, E4): run once in release"]
fn record_l_smaller_step_two_correctors_first_order() {
    let t0 = Instant::now();
    let mut misses = Vec::new();
    {
        let dt = 5e-4;
        let (geom, mut s) = r_solver(2, Forcing::B, 1);
        run_to("H", &mut s, dt, 30, 0);
        let o = linearise("H30", &geom, &mut s, dt);
        misses.extend(left_half_plane_inside("E2", &o));
    }
    {
        let dt = 1e-3;
        let (geom, mut s) = r_solver(2, Forcing::B, 2);
        run_to("C", &mut s, dt, 15, 0);
        let o = linearise("C15", &geom, &mut s, dt);
        misses.extend(left_half_plane_inside("E3", &o));
    }
    {
        let dt = 1e-3;
        let (geom, mut s) = r_solver(2, Forcing::F, 1);
        run_to("F", &mut s, dt, 15, 0);
        let o = linearise("F15", &geom, &mut s, dt);
        misses.extend(left_half_plane_inside("E4", &o));
    }
    println!("L: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record L: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record M (ADR 0392 amendment 1): the solid share of the modes (S1), the fluid part of the step (P3), the pressure in the run
// (P2)
// ---------------------------------------------------------------------------------------------------------------------------

/// The state entries of the solid cells (`u_n`, `u_{n-1}`, `p`); the face fluxes are not solid entries.
fn solid_entries(lay: &Layout, fluid: &[bool]) -> Vec<bool> {
    let nk = lay.comps.len();
    let b = lay.blocks();
    let mut m = vec![false; lay.len()];
    for c in (0..lay.nc).filter(|&c| !fluid[c]) {
        for j in 0..nk {
            m[b[0].start + c * nk + j] = true;
            m[b[1].start + c * nk + j] = true;
        }
        m[b[2].start + c] = true;
    }
    m
}

fn masked(v: &[f64], solid: &[bool]) -> Vec<f64> {
    v.iter().zip(solid).map(|(x, &s)| if s { 0.0 } else { *x }).collect()
}

/// Ritz vector as its real part and, for a complex value, its imaginary part.
type RitzVector = (Vec<f64>, Option<Vec<f64>>);

/// Shares of a Ritz vector: in the solid entries, of the pressure block in the solid cells, and the cell of the largest
/// pressure entry. Returns the solid share.
fn solid_report(label: &str, what: &str, geom: &FvGeometry, lay: &Layout, fluid: &[bool], z: &RitzVector) -> f64 {
    let solid = solid_entries(lay, fluid);
    let (zr, zi) = z;
    let sq = |i: usize| zr[i] * zr[i] + zi.as_ref().map_or(0.0, |w| w[i] * w[i]);
    let total: f64 = (0..lay.len()).map(sq).sum();
    let s: f64 = (0..lay.len()).filter(|&i| solid[i]).map(sq).sum::<f64>() / total;
    let bp = lay.blocks()[2].clone();
    let p_total: f64 = bp.clone().map(sq).sum();
    let p_solid: f64 = (0..lay.nc).filter(|&c| !fluid[c]).map(|c| sq(bp.start + c)).sum();
    let pc = (0..lay.nc)
        .max_by(|&a, &b| sq(bp.start + a).total_cmp(&sq(bp.start + b)))
        .unwrap();
    let x = geom.mesh.cell_centres()[pc];
    println!(
        "{label} {what}: solid share {s:.4}, pressure block share in the solid cells {:.4}, largest |p| in cell {pc} at ({:.5}, {:.5}), solid {}, distance to the surface {:.5}",
        p_solid / p_total,
        x[0],
        x[1],
        !fluid[pc],
        surface_distance(x)
    );
    s
}

/// The result of one linearisation of record M.
struct MOut {
    lam_l: C,
    lam_l_res: f64,
    mode_first_fluid: bool,
    big_left: Vec<(C, f64)>,
    dominant_solid_share: f64,
}

/// One linearisation of record M: `J` (`fluid_part = false`, S1) or `J_f = P J P` (`fluid_part = true`, P3).
fn linearise_m(label: &str, geom: &FvGeometry, s: &mut PimpleSolver, dt: f64, fluid_part: bool) -> MOut {
    let t0 = Instant::now();
    let base = s.snapshot();
    let saved = s.settings.clone();
    let lay = Layout::new(geom);
    let (fluid, first) = fluid_cells(geom, s.immersed.as_ref().unwrap());
    let solid = solid_entries(&lay, &fluid);
    tighten(s);
    let mut apply = |v: &[f64]| {
        if fluid_part {
            masked(&jv(s, &lay, &base, dt, &masked(v, &solid), EPS), &solid)
        } else {
            jv(s, &lay, &base, dt, v, EPS)
        }
    };
    let start = if fluid_part {
        let mut v = masked(&lcg_vector(lay.len(), 482), &solid);
        let nv = norm(&v);
        v.iter_mut().for_each(|x| *x /= nv);
        v
    } else {
        lcg_vector(lay.len(), 482)
    };
    let (v, h) = arnoldi(&mut apply, start, M_ARNOLDI);
    let mut rz = ritz(&h, M_ARNOLDI);
    rz.sort_by(|a, b| b.theta.abs().total_cmp(&a.theta.abs()));
    println!("{label}: the twelve Ritz values of largest magnitude (theta, |theta|, estimated residual):");
    for r in rz.iter().take(12) {
        println!(
            "{label}:   {:+.6} {:+.6}i  |{:.6}|  est {:.3e}",
            r.theta.re,
            r.theta.im,
            r.theta.abs(),
            r.est
        );
    }
    let l = leftmost(&rz).clone();
    let zl = ritz_vector(&v, &l);
    let (res, _) = true_residual(&mut apply, l.theta, &zl.0, zl.1.as_deref());
    let mut big_left = Vec::new();
    for r in rz.iter().filter(|r| r.theta.re < 0.0 && r.theta.abs() >= 1.0) {
        if r.theta == l.theta {
            big_left.push((r.theta, res));
            continue;
        }
        if r.theta.im < 0.0 && rz.iter().any(|q| q.theta == r.theta.conj()) {
            continue;
        }
        let (a, b) = ritz_vector(&v, r);
        let (rr, _) = true_residual(&mut apply, r.theta, &a, b.as_deref());
        big_left.push((r.theta, rr));
    }
    let zd = ritz_vector(&v, &rz[0]);
    let nk = lay.comps.len();
    let blocks = lay.blocks();
    let sq = |i: usize| zl.0[i] * zl.0[i] + zl.1.as_ref().map_or(0.0, |w| w[i] * w[i]);
    let cell_u = |c: usize| (0..nk).map(|j| sq(blocks[0].start + c * nk + j)).sum::<f64>();
    let mode_cell = (0..lay.nc).max_by(|&a, &b| cell_u(a).total_cmp(&cell_u(b))).unwrap();
    let total: f64 = (0..lay.len()).map(sq).sum();
    let shares: Vec<f64> = blocks.iter().map(|b| b.clone().map(sq).sum::<f64>() / total).collect();
    let x = geom.mesh.cell_centres()[mode_cell];
    println!(
        "{label}: overall dominant {:+.6} {:+.6}i (|{:.6}|); lambda_L {:+.6} {:+.6}i (|{:.6}|), real {}, true residual {:.3e}",
        rz[0].theta.re,
        rz[0].theta.im,
        rz[0].theta.abs(),
        l.theta.re,
        l.theta.im,
        l.theta.abs(),
        is_real(l.theta),
        res
    );
    println!(
        "{label}: lambda_L mode cell {mode_cell} at ({:.5}, {:.5}), fluid {}, first fluid {}, distance {:.5}; shares u_n {:.4}, u_n-1 {:.4}, p {:.4}, phi_n {:.4}, phi_n-1 {:.4}",
        x[0],
        x[1],
        fluid[mode_cell],
        first[mode_cell],
        surface_distance(x),
        shares[0],
        shares[1],
        shares[2],
        shares[3],
        shares[4]
    );
    let dominant_solid_share = solid_report(label, "overall dominant", geom, &lay, &fluid, &zd);
    solid_report(label, "lambda_L", geom, &lay, &fluid, &zl);
    for (t, r) in &big_left {
        println!(
            "{label}: Re < 0 and |theta| >= 1: {:+.6} {:+.6}i (|{:.6}|), true residual {:.3e}",
            t.re,
            t.im,
            t.abs(),
            r
        );
    }
    println!("{label}: wall time {:.1} s", t0.elapsed().as_secs_f64());
    s.settings = saved;
    s.restore(&base).unwrap();
    MOut {
        lam_l: l.theta,
        lam_l_res: res,
        mode_first_fluid: first[mode_cell],
        big_left,
        dominant_solid_share,
    }
}

/// P2: the largest `abs(p)` over the solid and over the fluid cells.
fn p_maxima(s: &PimpleSolver) -> (f64, f64) {
    let ib = s.immersed.as_ref().unwrap();
    let (mut ps, mut pf) = (0.0f64, 0.0f64);
    for (c, p) in s.p.values.iter().enumerate() {
        if ib.body_of_cell[c].is_some() {
            ps = ps.max(p.abs());
        } else {
            pf = pf.max(p.abs());
        }
    }
    (ps, pf)
}

/// ADR 0392 record M (amendment 1). Heavy (about a minute in release): run once.
#[test]
#[ignore = "heavy record of ADR 0392 amendment 1 (S1, P3, P2): run once in release"]
fn record_m_solid_share_and_fluid_part() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let mut misses = Vec::new();
    for (f, label, last) in [(Forcing::B, "MB", 200), (Forcing::F, "MF", 34)] {
        let (geom, mut s) = r_solver(2, f, 1);
        for n in 1..=15 {
            s.step(dt);
            assert!(s.diverged.is_none(), "{label}: stopped at step {n}");
            let (ps, pf) = p_maxima(&s);
            println!("P2 {label}: step {n} max |p| solid {ps:.5e} fluid {pf:.5e}");
        }
        let full = linearise_m(&format!("{label}15 J"), &geom, &mut s, dt, false);
        let part = linearise_m(&format!("{label}15 J_f"), &geom, &mut s, dt, true);
        for n in 16..=last {
            s.step(dt);
            if let Some(d) = &s.diverged {
                println!("P2 {label}: stop at step {} ({})", d.step, d.quantity);
                break;
            }
            let (ps, pf) = p_maxima(&s);
            println!("P2 {label}: step {n} max |p| solid {ps:.5e} fluid {pf:.5e}");
        }
        let s1_ok = full.dominant_solid_share >= 0.9;
        if !s1_ok {
            misses.push(format!(
                "S1 {label}: solid share of the overall dominant {:.4} < 0.9 (lambda_L of J {:?})",
                full.dominant_solid_share, full.lam_l
            ));
        }
        if f == Forcing::B {
            let a_ok = part.lam_l_res <= 0.03;
            if !a_ok {
                misses.push(format!("P3 a: true residual {:.3e} > 0.03", part.lam_l_res));
            }
            if !(is_real(part.lam_l) && part.lam_l.re < -1.0) {
                misses.push(format!("P3 b: lambda_L of J_f {:?} not real below -1", part.lam_l));
            }
            if !part.mode_first_fluid {
                misses.push("P3 c: the mode cell of J_f is not a first fluid cell".into());
            }
        } else {
            let bad: Vec<_> = part.big_left.iter().filter(|(_, r)| *r <= 0.03).collect();
            if !bad.is_empty() {
                misses.push(format!(
                    "P3 d: converged Ritz values of J_f with Re < 0 and |theta| >= 1: {bad:?}"
                ));
            }
        }
    }
    println!("M: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record M: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Known misses (ADR 0392 addendum 1): the registered limits kept, the measured numbers recorded; not run again (each repeats a
// registered record)
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0392 E1 b, c, d (record K, run once): at the state of step 15 of B with one corrector at `dt = 1e-3` the Ritz value of
/// smallest real part is the complex pair -1.102973 +- 0.345949i (`|.|` 1.155954, true residual 3.7e-3), not real; the largest
/// Ritz value is 1.867930 +- 0.479943i (`|.|` 1.928602), so `lambda_L` is not dominant; its mode cell 13258 lies 0.0110 from the
/// surface, not a first fluid cell. Limits unchanged.
#[test]
#[ignore = "known miss of ADR 0392 E1 b to d (record K): measured -1.103 +- 0.346i, dominant |1.929|, mode 0.011 from the surface"]
fn e1_period_two_eigenvalue_real_dominant_at_the_first_fluid_cells_known_miss() {
    record_k_bounded_one_corrector_dt_1e3();
}

/// ADR 0392 E4 (record L, run once): at the state of step 15 of the first-order forcing F with one corrector at `dt = 1e-3`
/// (a setting that runs 200 steps) the converged real Ritz value -1.024233 (true residual 7.7e-3) lies outside the unit
/// circle. Limit unchanged.
#[test]
#[ignore = "known miss of ADR 0392 E4 (record L): F at step 15 has the converged Ritz value -1.0242"]
fn e4_first_order_forcing_inside_the_unit_circle_known_miss() {
    record_l_smaller_step_two_correctors_first_order();
}

/// ADR 0392 amendment 1 S1 and P3 c (record M, run once): the solid share of the overall dominant Ritz vector is 0.1309 (B)
/// and 0.1539 (F) against `>= 0.9`; the mode cell of `lambda_L` of the fluid part `J_f` of B (-1.138536, real, true residual
/// 9.5e-4) is cell 13259, 0.0117 from the surface, not a first fluid cell. Limits unchanged.
#[test]
#[ignore = "known miss of ADR 0392 S1 and P3 c (record M): solid shares 0.131 and 0.154, J_f mode 0.0117 from the surface"]
fn s1_p3_solid_pressure_modes_and_fluid_part_mode_cell_known_miss() {
    record_m_solid_share_and_fluid_part();
}
