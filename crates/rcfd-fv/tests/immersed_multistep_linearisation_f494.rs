//! F-494 (ADR 0405): the single-corrector growth of the bounded immersed forcing over several steps.
//!
//! ADR 0392 linearised one step of DFG 2D-2 on M2 with one PISO corrector at `dt = 1e-3`: both the bounded form B (which stops
//! at step 34) and the first-order forcing F (which runs) have one-step eigenvalues above one. Here the product of `k`
//! consecutive step Jacobians along the trajectory is linearised by central finite differences of the `k`-step map, and its
//! dominant eigenvalue per step `abs(mu)^(1/k)` is computed by Arnoldi (ADR 0405 D1 to D3); the one-step eigenvalues above one
//! of F are measured against the channel without the cylinder and a later state (D4). Heavy records (`#[ignore]`, run once in
//! release): P1 (B, one and two correctors; G0, G1, G4, R1), P2 (F over 10 and 20 steps; G0, G2, G3, R2), X (X1 to X4). Fast
//! checks: U1, U2 (the copied tools), U3 (the k-step map on M1), U4 (Arnoldi on exact products). The linear algebra, the DFG
//! helpers and the state layout are copies of those of `immersed_step_linearisation_f482.rs` (that file is not edited).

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
// The k-step map along the trajectory and its linearisation (ADR 0405 D1, D2)
// ---------------------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------------------
// U3, U4: the k-step map on M1 and Arnoldi on exact products
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0405 U3 on DFG M1, B, one corrector, `dt = 1e-3`, the state after step 2, `k = 3`: (a) the k-step map at zero is the
/// trajectory; (b) its linearisation with `e = 1e-4` against `1e-5`; (c) the product along the trajectory is the composition
/// of the one-step products about the states of the trajectory; (d) printed: the difference to the third power of `J_1`.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn u3_the_k_step_map_and_its_linearisation_on_m1() {
    let dt = 1e-3;
    let k = 3;
    let (geom, mut s) = r_solver(1, Forcing::B, 1);
    run_to("U3", &mut s, dt, 2, 0);
    let base = s.snapshot();
    for _ in 0..k {
        s.step(dt);
        assert!(s.diverged.is_none());
    }
    let direct = s.snapshot();
    let lay = Layout::new(&geom);
    let (_, mut t) = r_solver(1, Forcing::B, 1);
    let zero = vec![0.0; lay.len()];
    let _ = k_step_map(&mut t, &lay, &lay.perturbed(&base, &zero), dt, k);
    let bits = |st: &PimpleState| -> Vec<u64> {
        st.u.iter()
            .flat_map(|v| v.iter().map(|x| x.to_bits()))
            .chain(st.p.iter().map(|x| x.to_bits()))
            .chain(st.phi.iter().map(|x| x.to_bits()))
            .collect()
    };
    assert!(
        bits(&t.snapshot()) == bits(&direct),
        "U3 (a): the k-step map at zero is not the trajectory"
    );
    tighten(&mut t);
    let v = lcg_vector(lay.len(), 482);
    let p4 = pkv(&mut t, &lay, &base, dt, k, &v, 1e-4);
    let p5 = pkv(&mut t, &lay, &base, dt, k, &v, 1e-5);
    let d45: Vec<f64> = p4.iter().zip(&p5).map(|(a, b)| a - b).collect();
    let rel_b = norm(&d45) / norm(&p4);
    // (c): the states of the converged trajectory from step 2.
    t.restore(&base).unwrap();
    let mut states = vec![base.clone()];
    for _ in 1..k {
        t.step(dt);
        assert!(t.diverged.is_none());
        states.push(t.snapshot());
    }
    let mut w = v.clone();
    for st in &states {
        w = jv(&mut t, &lay, st, dt, &w, 1e-4);
    }
    let dc: Vec<f64> = p4.iter().zip(&w).map(|(a, b)| a - b).collect();
    let rel_c = norm(&dc) / norm(&p4);
    // (d): the power of the Jacobian at the first state.
    let mut q = v.clone();
    for _ in 0..k {
        q = jv(&mut t, &lay, &base, dt, &q, 1e-4);
    }
    let dd: Vec<f64> = p4.iter().zip(&q).map(|(a, b)| a - b).collect();
    let rel_d = norm(&dd) / norm(&p4);
    println!(
        "U3: dimension {}, |P v| {:.5}, (b) |P4 v - P5 v| / |P4 v| = {rel_b:.3e}, (c) |P v - J3 J2 J1 v| / |P v| = {rel_c:.3e}, (d) |P v - J1^3 v| / |P v| = {rel_d:.3e}",
        lay.len(),
        norm(&p4)
    );
    assert!(rel_b <= 1e-3, "U3 (b): {rel_b:.3e}");
    assert!(rel_c <= 1e-3, "U3 (c): {rel_c:.3e}");
}

/// ADR 0405 U4: Arnoldi with 40 vectors on exact products of ten maps `Q D_j Q` of dimension 400: (i) a real outlier whose
/// per-step value is the geometric mean of the one-step values; (ii) two coordinates alternating 1.5 and 0.5, so that every
/// map has spectral radius 1.5 and the product `0.75^5` per coordinate (per step 0.8660254).
#[test]
fn u4_arnoldi_on_exact_products_gives_the_eigenvalue_per_step() {
    let n = 400;
    let k = 10;
    for case in 0..2 {
        let diag = |j: usize| -> Vec<f64> {
            let mut d: Vec<f64> = (0..n).map(|i| 0.05 + 0.55 * i as f64 / 399.0).collect();
            if case == 0 {
                d[0] = -(1.1 + 0.02 * j as f64);
                d[1] = 0.7;
            } else if j % 2 == 0 {
                d[0] = 1.5;
                d[1] = 0.5;
            } else {
                d[0] = 0.5;
                d[1] = 1.5;
            }
            d
        };
        let ds: Vec<Vec<f64>> = (0..k).map(diag).collect();
        let radius = ds
            .iter()
            .map(|d| d.iter().fold(0.0f64, |a, x| a.max(x.abs())))
            .fold(f64::INFINITY, f64::min);
        let mut apply = |x: &[f64]| {
            let mut y = x.to_vec();
            for d in &ds {
                let mut z = householder(&y);
                z.iter_mut().zip(d).for_each(|(a, b)| *a *= b);
                y = householder(&z);
            }
            y
        };
        let (_, h) = arnoldi(&mut apply, lcg_vector(n, 482), M_ARNOLDI);
        let mut rz = ritz(&h, M_ARNOLDI);
        rz.sort_by(|a, b| b.theta.abs().total_cmp(&a.theta.abs()));
        let mu = rz[0].theta;
        let g = per_step(mu, k);
        let sig = sigma_max(&h, M_ARNOLDI);
        let expected = if case == 0 {
            (0..k).map(|j| 1.1 + 0.02 * j as f64).product::<f64>().powf(0.1)
        } else {
            0.75f64.sqrt()
        };
        println!(
            "U4 case {case}: mu {:?}, per step {g:.10} (expected {expected:.10}), smallest one-step spectral radius {radius:.3}, sigma per step {:.10}",
            mu,
            sig.powf(0.1)
        );
        assert!(
            (g - expected).abs() <= 1e-8,
            "U4 case {case}: per step {g:.10} against {expected:.10}"
        );
        if case == 0 {
            assert!(is_real(mu) && mu.re > 0.0, "U4 (i): mu {mu:?} not real positive");
        } else {
            assert!(g < 1.0 && radius >= 1.5, "U4 (ii): {g} {radius}");
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// The channel without the cylinder (ADR 0405 D4)
// ---------------------------------------------------------------------------------------------------------------------------

/// The set-up R without the cylinder (`immersed = None`) at the inflow `um`.
fn channel_solver(level: usize, um: f64) -> (Arc<FvGeometry>, PimpleSolver) {
    let (xs, ys) = dfg_family(level);
    let (geom, mut u, p) = dfg_fields(&xs, &ys, um);
    two_d_two_start(&geom, &mut u, um);
    let mut st = PimpleSettings::piso(NU);
    st.n_correctors = 1;
    st.time_scheme = TimeScheme::Bdf2;
    st.convection = ConvScheme::LinearUpwind;
    st.amg_pressure = true;
    st.momentum_solver.tol_rel = 1e-6;
    st.pressure_solver.tol_rel = 1e-6;
    let s = PimpleSolver::new(geom.clone(), u, p, st);
    (geom, s)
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
// One linearisation of k steps (D3) and its report
// ---------------------------------------------------------------------------------------------------------------------------

#[allow(dead_code)]
struct Analysis {
    ritz: Vec<Ritz>,
    mu: C,
    mu_res: f64,
    g: f64,
    /// Ritz values with `abs(theta)^(1/k) >= 1` (conjugate partners once) with their true residuals.
    big: Vec<(C, f64)>,
    /// Ritz values with `abs(theta)^(1/k) >= 1` whose residual was not computed (above the cap for `k > 1`).
    unchecked: usize,
    g0: Option<f64>,
    cmax: f64,
}

/// Linearise `k` steps of `s` from its present state at `dt` (D1 to D3); the state and settings are restored afterwards. With
/// `g0` the linearity check G0 on the dominant vector; for `k > 1` the nonlinear propagation is printed.
fn analyse(label: &str, geom: &FvGeometry, s: &mut PimpleSolver, dt: f64, k: usize, g0: bool) -> Analysis {
    let t0 = Instant::now();
    let base = s.snapshot();
    let saved = s.settings.clone();
    let lay = Layout::new(geom);
    for kk in 0..3 {
        for c in 0..lay.nc {
            assert_eq!(
                base.hist_u[kk].old[c].to_bits(),
                base.u[c][kk].to_bits(),
                "{label}: hist_u old is not u"
            );
        }
    }
    let (cmax, ccell) = c_max(geom, s, dt);
    let xc = geom.mesh.cell_centres()[ccell];
    println!(
        "{label}: C_max {cmax:.5} in cell {ccell} at ({:.5}, {:.5}), distance to the surface {:.5}",
        xc[0],
        xc[1],
        surface_distance(xc)
    );
    let x0 = lay.pack(&base);
    let s_r = k_step_map(s, &lay, &base, dt, k);
    tighten(s);
    let s_0 = k_step_map(s, &lay, &base, dt, k);
    let dstep: Vec<f64> = s_0.iter().zip(&x0).map(|(a, b)| a - b).collect();
    let dtol: Vec<f64> = s_r.iter().zip(&s_0).map(|(a, b)| a - b).collect();
    println!(
        "{label}: k = {k}, state dimension {}, |S_R(0) - S(0)| / |S(0) - x_0| = {:.3e}",
        lay.len(),
        norm(&dtol) / norm(&dstep)
    );
    let mut apply = |v: &[f64]| pkv(s, &lay, &base, dt, k, v, EPS);
    let (v, h) = arnoldi(&mut apply, lcg_vector(lay.len(), 482), M_ARNOLDI);
    let mut rz = ritz(&h, M_ARNOLDI);
    rz.sort_by(|a, b| b.theta.abs().total_cmp(&a.theta.abs()));
    println!("{label}: Ritz values (theta, |theta|, per step, estimated residual), the twelve largest and all with per step > 0.9:");
    for (i, r) in rz.iter().enumerate() {
        if i < 12 || per_step(r.theta, k) > 0.9 {
            println!(
                "{label}:   {:+.6e} {:+.6e}i  |{:.6e}|  per step {:.6}  est {:.3e}",
                r.theta.re,
                r.theta.im,
                r.theta.abs(),
                per_step(r.theta, k),
                r.est
            );
        }
    }
    let sig = sigma_max(&h, M_ARNOLDI);
    println!(
        "{label}: s_max(Hbar) {sig:.6e}, per step {:.6} (a lower bound of the largest singular value of P_k in the scaled norm)",
        sig.powf(1.0 / k as f64)
    );
    let dom = rz[0].clone();
    let (zr, zi) = ritz_vector(&v, &dom);
    let (res, pz) = true_residual(&mut apply, dom.theta, &zr, zi.as_deref());
    let g = per_step(dom.theta, k);
    println!(
        "{label}: dominant mu {:+.6e} {:+.6e}i (|{:.6e}|), per step g = {g:.6}, real {}, true residual {res:.3e}",
        dom.theta.re,
        dom.theta.im,
        dom.theta.abs(),
        is_real(dom.theta)
    );
    let cap = if k == 1 { usize::MAX } else { 6 };
    let mut big = Vec::new();
    let mut unchecked = 0;
    for r in rz.iter().filter(|r| per_step(r.theta, k) >= 1.0) {
        if r.theta == dom.theta {
            big.push((r.theta, res));
            continue;
        }
        if r.theta.im < 0.0 && rz.iter().any(|q| q.theta == r.theta.conj()) {
            continue;
        }
        if big.len() >= cap {
            unchecked += 1;
            continue;
        }
        let (a, b) = ritz_vector(&v, r);
        let (rr, _) = true_residual(&mut apply, r.theta, &a, b.as_deref());
        big.push((r.theta, rr));
    }
    for (t, r) in &big {
        println!(
            "{label}: per step >= 1: {:+.6e} {:+.6e}i (|{:.6e}|, per step {:.6}), true residual {:.3e}",
            t.re,
            t.im,
            t.abs(),
            per_step(*t, k),
            r
        );
    }
    if unchecked > 0 {
        println!("{label}: {unchecked} further Ritz values with per step >= 1 not checked (cap {cap})");
    }
    let g0v = if g0 {
        let p5 = pkv(s, &lay, &base, dt, k, &zr, 1e-5);
        let d: Vec<f64> = pz.iter().zip(&p5).map(|(a, b)| a - b).collect();
        let r = norm(&d) / norm(&pz);
        println!("{label}: G0 |P_1e-4 z - P_1e-5 z| / |P_1e-4 z| = {r:.3e}");
        Some(r)
    } else {
        None
    };
    // The parts of the dominant vector.
    let nk = lay.comps.len();
    let blocks = lay.blocks();
    let sq = |i: usize| zr[i] * zr[i] + zi.as_ref().map_or(0.0, |z| z[i] * z[i]);
    let cell_u = |c: usize| (0..nk).map(|j| sq(blocks[0].start + c * nk + j)).sum::<f64>();
    let total: f64 = (0..lay.len()).map(sq).sum();
    let shares: Vec<f64> = blocks.iter().map(|b| b.clone().map(sq).sum::<f64>() / total).collect();
    let mode_cell = (0..lay.nc).max_by(|&a, &b| cell_u(a).total_cmp(&cell_u(b))).unwrap();
    let pcell = (0..lay.nc)
        .max_by(|&a, &b| sq(blocks[2].start + a).total_cmp(&sq(blocks[2].start + b)))
        .unwrap();
    let cc = geom.mesh.cell_centres();
    let (xm, xp) = (cc[mode_cell], cc[pcell]);
    let (fluid, first) = match s.immersed.as_ref() {
        Some(ib) => fluid_cells(geom, ib),
        None => (vec![true; lay.nc], vec![false; lay.nc]),
    };
    println!(
        "{label}: dominant shares of |z|^2: u_n {:.4}, u_n-1 {:.4}, p {:.4}, phi_n {:.4}, phi_n-1 {:.4}",
        shares[0], shares[1], shares[2], shares[3], shares[4]
    );
    println!(
        "{label}: dominant mode cell (u) {mode_cell} at ({:.5}, {:.5}), fluid {}, first fluid {}, distance to the surface {:.5}; largest |p| cell {pcell} at ({:.5}, {:.5}), fluid {}, distance to the surface {:.5}, distance to the C_max cell {:.5}",
        xm[0],
        xm[1],
        fluid[mode_cell],
        first[mode_cell],
        surface_distance(xm),
        xp[0],
        xp[1],
        fluid[pcell],
        surface_distance(xp),
        (xp[0] - xc[0]).hypot(xp[1] - xc[1])
    );
    s.settings = saved;
    if k > 1 {
        // The nonlinear propagation of e v_1 with the settings of R (printed).
        let e = 1e-4;
        let v1 = lcg_vector(lay.len(), 482);
        let pert: Vec<f64> = v1.iter().map(|x| e * x).collect();
        let mut xs_base = Vec::with_capacity(k);
        s.restore(&base).unwrap();
        for _ in 0..k {
            s.step(dt);
            assert!(s.diverged.is_none());
            xs_base.push(lay.pack(&s.snapshot()));
        }
        s.restore(&lay.perturbed(&base, &pert)).unwrap();
        let mut line = String::new();
        for (j, xb) in xs_base.iter().enumerate() {
            s.step(dt);
            assert!(s.diverged.is_none());
            let xq = lay.pack(&s.snapshot());
            let d: Vec<f64> = xq.iter().zip(xb).map(|(a, b)| a - b).collect();
            line.push_str(&format!(" {}:{:.4e}", j + 1, norm(&d) / e));
        }
        println!("{label}: nonlinear propagation |x'_n - x_n| / e by step:{line}");
    }
    println!("{label}: wall time {:.1} s", t0.elapsed().as_secs_f64());
    s.restore(&base).unwrap();
    Analysis {
        ritz: rz,
        mu: dom.theta,
        mu_res: res,
        g,
        big,
        unchecked,
        g0: g0v,
        cmax,
    }
}

/// G2 to G4: the dominant converged and below one per step.
fn below_one(label: &str, a: &Analysis) -> Option<String> {
    if a.mu_res <= 0.03 && a.g < 1.0 {
        None
    } else {
        Some(format!(
            "{label}: dominant {:?}, per step {:.6}, true residual {:.3e}",
            a.mu, a.g, a.mu_res
        ))
    }
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record P1: the bounded form, one corrector (PB: G0, G1, R1) and two correctors (PC: G4)
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0405 record P1. Heavy (several minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0405 (PB, PC; G0, G1, G4, R1): run once in release"]
fn record_p1_bounded_one_and_two_correctors() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let mut misses = Vec::new();
    {
        let (geom, mut s) = r_solver(2, Forcing::B, 1);
        run_to("PB", &mut s, dt, 15, 0);
        let pb = analyse("PB", &geom, &mut s, dt, 10, true);
        let mut stop = None;
        for n in 16..=200 {
            s.step(dt);
            if let Some(d) = &s.diverged {
                stop = Some((n, d.step, d.quantity, d.value));
                break;
            }
            println!("PB: step {n} max |u| {:.5}", max_abs_u(&s));
        }
        println!("R1: stop {stop:?}");
        if !matches!(stop, Some((34, 34, "courant", _))) {
            misses.push(format!("R1: stop {stop:?}, registered step 34 by the Courant guard"));
        }
        let g0 = pb.g0.unwrap();
        if g0 > 1e-3 {
            misses.push(format!("G0 PB: {g0:.3e} > 1e-3"));
        }
        if pb.mu_res > 0.03 {
            misses.push(format!("G1 a: true residual {:.3e} > 0.03", pb.mu_res));
        }
        if pb.g <= 1.0 {
            misses.push(format!("G1 b: per step {:.6} <= 1", pb.g));
        }
    }
    {
        let (geom, mut s) = r_solver(2, Forcing::B, 2);
        run_to("PC", &mut s, dt, 15, 0);
        let pc = analyse("PC", &geom, &mut s, dt, 10, false);
        misses.extend(below_one("G4 PC", &pc));
    }
    println!("P1: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record P1: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record P2: the first-order forcing over 10 and 20 steps (PF: G0, G2; PF20: G3; R2)
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0405 record P2. Heavy (several minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0405 (PF, PF20; G0, G2, G3, R2): run once in release"]
fn record_p2_first_order_ten_and_twenty_steps() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let mut misses = Vec::new();
    let (geom, mut s) = r_solver(2, Forcing::F, 1);
    run_to("PF", &mut s, dt, 15, 0);
    let pf = analyse("PF", &geom, &mut s, dt, 10, true);
    let g0 = pf.g0.unwrap();
    if g0 > 1e-3 {
        misses.push(format!("G0 PF: {g0:.3e} > 1e-3"));
    }
    misses.extend(below_one("G2 PF", &pf));
    let pf20 = analyse("PF20", &geom, &mut s, dt, 20, false);
    misses.extend(below_one("G3 PF20", &pf20));
    let mut stopped = None;
    for n in 16..=200 {
        s.step(dt);
        if let Some(d) = &s.diverged {
            stopped = Some((n, d.quantity));
            break;
        }
        if n % 10 == 0 {
            println!("PF: step {n} max |u| {:.5}", max_abs_u(&s));
        }
    }
    let u200 = max_abs_u(&s);
    println!("R2: stop {stopped:?}, max |u| at step 200 {u200:.5}");
    if stopped.is_some() || (u200 - 2.210).abs() > 0.01 {
        misses.push(format!(
            "R2: stop {stopped:?}, max |u| {u200:.5} (registered: runs, 2.210 within 0.01)"
        ));
    }
    println!("P2: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record P2: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record X: the one-step eigenvalues above one of F (X1 the channel, X2 the channel at the Courant number of F, X3 a later
// state, X4 printed along the window)
// ---------------------------------------------------------------------------------------------------------------------------

/// X2, X3: some converged Ritz value with `abs > 1` and positive real part.
fn has_converged_above_one(a: &Analysis) -> bool {
    a.big.iter().any(|(t, r)| t.abs() > 1.0 && t.re > 0.0 && *r <= 0.03)
}

/// ADR 0405 record X. Heavy (a few minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0405 (X1 to X4): run once in release"]
fn record_x_channel_courant_and_state() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let mut misses = Vec::new();
    // X1: the channel without the cylinder at U_m = 1.5.
    let c0 = {
        let (geom, mut s) = channel_solver(2, 1.5);
        run_to("X1", &mut s, dt, 15, 0);
        let x1 = analyse("X1", &geom, &mut s, dt, 1, false);
        let bad: Vec<_> = x1.big.iter().filter(|(_, r)| *r <= 0.03).collect();
        if !bad.is_empty() {
            misses.push(format!("X1: converged Ritz values with |theta| >= 1: {bad:?}"));
        }
        x1.cmax
    };
    // X4 and X3: F along the window and at step 100.
    let cf = {
        let (geom, mut s) = r_solver(2, Forcing::F, 1);
        run_to("XF", &mut s, dt, 15, 0);
        let (cf, cell) = c_max(&geom, &s, dt);
        println!("XF: C_F {cf:.5} (cell {cell}) after step 15");
        for (from, to) in [(15, 16), (16, 20), (20, 25)] {
            run_to("XF", &mut s, dt, to, from);
            let _ = analyse(&format!("X4 F{to}"), &geom, &mut s, dt, 1, false);
        }
        run_to("XF", &mut s, dt, 100, 25);
        let x3 = analyse("X3 F100", &geom, &mut s, dt, 1, false);
        if !has_converged_above_one(&x3) {
            misses.push(format!(
                "X3: no converged Ritz value above one of positive real part: {:?}",
                x3.big
            ));
        }
        cf
    };
    // X2: the channel at the matched inflow.
    let um = 1.5 * cf / c0;
    println!("X2: C_F {cf:.5}, C_0 {c0:.5}, U_m' = {um:.5}");
    {
        let (geom, mut s) = channel_solver(2, um);
        run_to("X2", &mut s, dt, 15, 0);
        let x2 = analyse("X2", &geom, &mut s, dt, 1, false);
        if !has_converged_above_one(&x2) {
            misses.push(format!(
                "X2: no converged Ritz value above one of positive real part: {:?}",
                x2.big
            ));
        }
    }
    println!("X: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record X: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Known misses (ADR 0405 addendum 1): the registered limits kept, the measured numbers recorded; not run again (each repeats a
// registered record)
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0405 G4 (record P1, run once): for B with two correctors over steps 16 to 25 the dominant Ritz value of `P_10`,
/// 0.925388 +- 0.104328i (per step 0.992903), has the true residual 0.245 against `<= 0.03`: not converged. Limit unchanged.
#[test]
#[ignore = "known miss of ADR 0405 G4 (record P1): two correctors, dominant per step 0.9929 not converged (residual 0.245)"]
fn g4_two_correctors_below_one_per_step_known_miss() {
    record_p1_bounded_one_and_two_correctors();
}

/// ADR 0405 G2 and G3 (record P2, run once): for F with one corrector the dominant eigenvalue of the product is converged and
/// above one per step: -3.856 -+ 14.519i over steps 16 to 25 (per step 1.311215, true residual 2.1e-7) and -3.596 +- 9.255i
/// over steps 16 to 35 (per step 1.121620, 8.8e-7). Limits unchanged.
#[test]
#[ignore = "known miss of ADR 0405 G2, G3 (record P2): first-order forcing per step 1.3112 (k 10) and 1.1216 (k 20)"]
fn g2_g3_first_order_forcing_below_one_per_step_known_miss() {
    record_p2_first_order_ten_and_twenty_steps();
}

/// ADR 0405 X2 and X3 (record X, run once): the channel without the cylinder at `U_m' = 2.906` (`C_max` 1.168) has no
/// converged Ritz value above one (the largest, -1.108 +- 0.069i, true residual 0.059, of negative real part); F after step
/// 100 (`C_max` 1.155) has none of magnitude one or more (dominant -0.970777). Limits unchanged.
#[test]
#[ignore = "known miss of ADR 0405 X2, X3 (record X): no converged positive mode above one at the matched Courant number or at step 100"]
fn x2_x3_courant_hypothesis_known_miss() {
    record_x_channel_courant_and_state();
}
