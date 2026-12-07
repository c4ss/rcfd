//! F-501 (ADR 0421): the early-state pressure modes of the single corrector, from a start without flow through the cylinder.
//!
//! ADR 0405 found one-step eigenvalues 1.77 to 1.91 at steps 16 to 20 for the first-order forcing F of DFG 2D-2 on M2 with
//! one PISO corrector at `dt = 1e-3`, 0.97 at step 100, and ten-step growth per step 1.88 for the bounded form B and 1.31 for
//! F, all from the start field of ADR 0249 (the inflow profile in every cell, through the body). Here the same linearisations
//! are repeated from that field with the solid cells set to zero and projected onto the fluid region with no flux through the
//! cylinder (D1, a discrete Helmholtz projection by Jacobi-preconditioned CG), and the bounded form is run from it (D3: its
//! stop, if any, located by the eigenvalue per step of the steps before it). Heavy records (`#[ignore]`, run once in
//! release): Q1 (F: R0, S1, S2, G0', A1, A2), Q2 (B: S1, S2, B1). Fast checks: U5 (the projection on M1), U6 (the rule and
//! the window), U3' (the k-step map from the projected start). The linear algebra, the DFG helpers, the state layout and the
//! analysis are copies of those of `immersed_multistep_linearisation_f494.rs` (that file is not edited).

use rcfd_core::vec3::Vec3;
use rcfd_fv::convection::{face_flux, ConvScheme};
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

// D1: the start without flow through the cylinder, projected onto the fluid region (ADR 0421)
// ---------------------------------------------------------------------------------------------------------------------------

/// D1 3: the projection of a face flux onto the fluid region (closed faces kept), by Jacobi-preconditioned CG on
/// `sum_f a_f (psi_P - psi_N) = -sum_f phi*_f`. Returns the corrected flux, `psi` and the CG iterations.
fn project_flux(geom: &FvGeometry, open: &OpenFaces, phi_star: &[f64]) -> (Vec<f64>, Vec<f64>, usize) {
    let nc = geom.n_cells();
    let mut diag = vec![0.0; nc];
    for &(_, o, n, a) in &open.internal {
        diag[o] += a;
        diag[n] += a;
    }
    for &(_, o, a) in &open.outlet {
        diag[o] += a;
    }
    // Cells without an open face (the solid ones) are decoupled: psi = 0.
    for d in diag.iter_mut() {
        if *d == 0.0 {
            *d = 1.0;
        }
    }
    let apply = |x: &[f64]| -> Vec<f64> {
        let mut y: Vec<f64> = x.iter().zip(&diag).map(|(a, b)| a * b).collect();
        for &(_, o, n, a) in &open.internal {
            y[o] -= a * x[n];
            y[n] -= a * x[o];
        }
        y
    };
    let div = divergence(geom, phi_star);
    let b: Vec<f64> = div.iter().map(|d| -d).collect();
    let nb = norm(&b);
    let mut psi = vec![0.0; nc];
    let mut iters = 0;
    if nb > 0.0 {
        let mut r = b.clone();
        let mut z: Vec<f64> = r.iter().zip(&diag).map(|(a, d)| a / d).collect();
        let mut p = z.clone();
        let mut rz = dot(&r, &z);
        loop {
            if norm(&r) <= 1e-13 * nb {
                break;
            }
            assert!(
                iters < 50000,
                "project_flux: CG did not converge ({:.3e})",
                norm(&r) / nb
            );
            let ap = apply(&p);
            let alpha = rz / dot(&p, &ap);
            for i in 0..nc {
                psi[i] += alpha * p[i];
                r[i] -= alpha * ap[i];
            }
            z = r.iter().zip(&diag).map(|(a, d)| a / d).collect();
            let rz_new = dot(&r, &z);
            let beta = rz_new / rz;
            rz = rz_new;
            for i in 0..nc {
                p[i] = z[i] + beta * p[i];
            }
            iters += 1;
        }
    }
    let mut phi = phi_star.to_vec();
    for &(f, o, n, a) in &open.internal {
        phi[f] -= a * (psi[n] - psi[o]);
    }
    for &(f, o, a) in &open.outlet {
        phi[f] += a * psi[o];
    }
    (phi, psi, iters)
}

/// D1 1 to 4 for the solver `s` of set-up R (its start velocity, boundary conditions and forcing).
fn projected_start(geom: &FvGeometry, s: &PimpleSolver) -> Start {
    let solid = solid_cells(s.immersed.as_ref().expect("projected_start: no forcing"));
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut field = s.u.clone();
    for (c, v) in field.values.iter_mut().enumerate() {
        if solid[c] {
            *v = [0.0; 3];
        }
    }
    let bu = field.boundary_values(geom);
    let mut phi_star = face_flux(geom, &field.values, &bu);
    let mut into_solid = 0.0;
    for f in 0..geom.n_internal {
        let (so, sn) = (solid[own[f]], solid[nei[f]]);
        if so != sn {
            into_solid += phi_star[f].abs();
        }
        if so || sn {
            phi_star[f] = 0.0;
        }
    }
    let open = open_faces(geom, &solid);
    let (phi, psi, iters) = project_flux(geom, &open, &phi_star);
    // D1 4: the Gauss gradient of psi.
    let sf = mesh.face_area_vectors();
    let vol = mesh.cell_volumes();
    let mut g = vec![[0.0; 3]; geom.n_cells()];
    for f in 0..mesh.n_faces() {
        if geom.empty[f] {
            continue;
        }
        let o = own[f];
        if f < geom.n_internal {
            let n = nei[f];
            let (psi_o, psi_n) = match (solid[o], solid[n]) {
                (false, false) => {
                    let w = geom.weights[f];
                    let v = w * psi[o] + (1.0 - w) * psi[n];
                    (v, v)
                }
                _ => (psi[o], psi[n]),
            };
            for k in 0..3 {
                g[o][k] += psi_o * sf[f][k];
                g[n][k] -= psi_n * sf[f][k];
            }
        } else {
            let pf = if mesh.patch("xmax").unwrap().faces().contains(&f) {
                0.0
            } else {
                psi[o]
            };
            for k in 0..3 {
                g[o][k] += pf * sf[f][k];
            }
        }
    }
    let u: Vec<Vec3> = (0..geom.n_cells())
        .map(|c| {
            if solid[c] {
                [0.0; 3]
            } else {
                let x = field.values[c];
                [x[0] - g[c][0] / vol[c], x[1] - g[c][1] / vol[c], x[2]]
            }
        })
        .collect();
    Start {
        u,
        phi,
        solid,
        open,
        into_solid,
        iters,
    }
}

/// Put `s` at the projected start (D1 6) and return the start with S1's ratio.
fn start_new(label: &str, geom: &FvGeometry, s: &mut PimpleSolver) -> (Start, f64) {
    let st = projected_start(geom, s);
    let ratio = divergence_ratio(geom, &st.phi);
    let n_solid = st.solid.iter().filter(|&&b| b).count();
    println!(
        "{label}: projected start: {n_solid} solid cells, flux into the solid of the old start {:.6e}, CG iterations {}, S1 ratio {ratio:.3e}, S2 {}",
        st.into_solid,
        st.iters,
        solid_is_closed(geom, &st)
    );
    let p = vec![0.0; geom.n_cells()];
    s.reinitialise(st.u.clone(), p, Some(st.phi.clone()), 0.0).unwrap();
    (st, ratio)
}

// ---------------------------------------------------------------------------------------------------------------------------
// The attribution rule T and the window of a stop (ADR 0421)
// ---------------------------------------------------------------------------------------------------------------------------

/// The limit of A1 on the converged one-step Ritz values at steps 16 and 20.
const A1_LIMIT: f64 = 1.2;
/// The limit of A2 on the ten-step eigenvalue per step of F'.
const A2_LIMIT: f64 = 1.10;

/// T: the modes attributed to the start state (A1 and A2; `d16`, `d20` the largest converged one-step magnitudes, `g` the
/// ten-step value per step).
fn attributed(d16: f64, d20: f64, g: f64) -> bool {
    d16 <= A1_LIMIT && d20 <= A1_LIMIT && g <= A2_LIMIT
}

/// D3: the window `(n0, k)` before a stop at step `n_s`; `None` when it has no step.
fn stop_window(n_s: usize) -> Option<(usize, usize)> {
    let n0 = n_s.saturating_sub(11).max(2);
    if n_s < n0 + 2 {
        None
    } else {
        Some((n0, n_s - 1 - n0))
    }
}

/// The largest magnitude of a converged (true residual `<= 0.03`) Ritz value of magnitude at least one (0 if there is none).
fn largest_converged(a: &Analysis) -> f64 {
    a.big
        .iter()
        .filter(|(_, r)| *r <= 0.03)
        .map(|(t, _)| t.abs())
        .fold(0.0, f64::max)
}

// ---------------------------------------------------------------------------------------------------------------------------
// Fast checks U5, U6, U3'
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0421 U5: the projection D1 on DFG M1 with F.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn u5_the_projected_start_on_m1() {
    let dt = 1e-3;
    let (geom, mut s) = r_solver(1, Forcing::F, 1);
    let (st, ratio) = start_new("U5", &geom, &mut s);
    assert!(ratio <= 1e-10, "U5 (a): divergence ratio {ratio:.3e}");
    assert!(solid_is_closed(&geom, &st), "U5 (b): flow in the solid");
    let (again, _, it2) = project_flux(&geom, &st.open, &st.phi);
    let pmax = st.phi.iter().fold(0.0f64, |a, x| a.max(x.abs()));
    let dmax = again.iter().zip(&st.phi).fold(0.0f64, |a, (x, y)| a.max((x - y).abs()));
    println!(
        "U5: (c) re-projection changes phi by {:.3e} of max |phi| ({it2} CG iterations)",
        dmax / pmax
    );
    assert!(dmax <= 1e-10 * pmax, "U5 (c): {:.3e}", dmax / pmax);
    assert!(st.into_solid > 0.0, "U5 (d): no flux into the solid of the old start");
    for n in 1..=2 {
        s.step(dt);
        assert!(s.diverged.is_none(), "U5 (d): stopped at step {n}");
    }
    println!("U5: two steps from the projected start, max |u| {:.5}", max_abs_u(&s));
}

/// ADR 0421 U6: the attribution rule on the registered limits and the window of a stop.
#[test]
fn u6_the_attribution_rule_and_the_stop_window() {
    assert!(!attributed(1.767, 1.911, 1.311), "U6 (i)");
    assert!(attributed(0.97, 0.98, 0.99), "U6 (ii)");
    assert!(!attributed(1.19, 1.19, 1.11), "U6 (iii) a");
    assert!(attributed(1.19, 1.19, 1.09), "U6 (iii) b");
    assert!(!attributed(1.21, 1.0, 1.0), "U6 (iii) c");
    assert_eq!(stop_window(34), Some((23, 10)));
    assert_eq!(stop_window(13), Some((2, 10)));
    assert_eq!(stop_window(5), Some((2, 2)));
    assert_eq!(stop_window(3), None);
}

/// ADR 0421 U3': the copied k-step map on M1 from the projected start (F, after step 2, `k = 3`) is the trajectory to the bit.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn u3p_the_k_step_map_from_the_projected_start_on_m1() {
    let dt = 1e-3;
    let k = 3;
    let (geom, mut s) = r_solver(1, Forcing::F, 1);
    let _ = start_new("U3'", &geom, &mut s);
    run_to("U3'", &mut s, dt, 2, 0);
    let base = s.snapshot();
    run_to("U3'", &mut s, dt, 2 + k, 2);
    let direct = s.snapshot();
    let lay = Layout::new(&geom);
    let (_, mut t) = r_solver(1, Forcing::F, 1);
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
        "U3': the k-step map at zero is not the trajectory"
    );
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record Q1: F from the old start (R0) and from the projected start (S, PF', XF', RF')
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0421 record Q1. Heavy (several minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0421 (R0, S1, S2, G0', A1, A2; F' on to step 200 printed): run once in release"]
fn record_q1_first_order_from_the_projected_start() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let mut misses = Vec::new();
    {
        let (geom, mut s) = r_solver(2, Forcing::F, 1);
        run_to("R0", &mut s, dt, 16, 0);
        let r0 = analyse("R0 F16 old", &geom, &mut s, dt, 1, false);
        let rel = (r0.mu.abs() - 1.767).abs() / 1.767;
        println!("R0: dominant |mu| {:.6}, relative to 1.767 {rel:.3e}", r0.mu.abs());
        if rel > 1e-3 {
            misses.push(format!("R0: {:.6} against 1.767 (relative {rel:.3e})", r0.mu.abs()));
        }
    }
    let (geom, mut s) = r_solver(2, Forcing::F, 1);
    let (st, ratio) = start_new("S F", &geom, &mut s);
    if ratio > 1e-10 {
        misses.push(format!("S1 F: {ratio:.3e}"));
    }
    if !solid_is_closed(&geom, &st) {
        misses.push("S2 F: flow in the solid".into());
    }
    run_to("F'", &mut s, dt, 15, 0);
    let pf = analyse("PF'", &geom, &mut s, dt, 10, true);
    let g0 = pf.g0.unwrap();
    if g0 > 1e-3 {
        misses.push(format!("G0' PF': {g0:.3e} > 1e-3"));
    }
    let mut d = Vec::new();
    for (from, to) in [(15, 16), (16, 20), (20, 25)] {
        run_to("F'", &mut s, dt, to, from);
        let a = analyse(&format!("XF' F{to}"), &geom, &mut s, dt, 1, false);
        d.push(largest_converged(&a));
    }
    println!(
        "A: largest converged one-step |theta| >= 1 (0 = none): step 16 {:.6}, step 20 {:.6}, step 25 {:.6} (old 1.767, 1.911, 1.358)",
        d[0], d[1], d[2]
    );
    if d[0] > A1_LIMIT || d[1] > A1_LIMIT {
        misses.push(format!(
            "A1: {:.6} (step 16), {:.6} (step 20) against {A1_LIMIT}",
            d[0], d[1]
        ));
    }
    if pf.mu_res > 0.03 || pf.g > A2_LIMIT {
        misses.push(format!(
            "A2: PF' per step {:.6}, true residual {:.3e} (limit {A2_LIMIT}, 0.03)",
            pf.g, pf.mu_res
        ));
    }
    let reading_b = (d[0] >= 1.5 || d[1] >= 1.5) && pf.g >= 1.2;
    println!(
        "T: attributed {} (A1 and A2), reading B {reading_b}; PF' per step {:.6} (old 1.311)",
        attributed(d[0], d[1], pf.g) && pf.mu_res <= 0.03,
        pf.g
    );
    let mut stopped = None;
    for n in 26..=200 {
        s.step(dt);
        if let Some(dv) = &s.diverged {
            stopped = Some((n, dv.quantity, dv.value));
            break;
        }
        if n % 10 == 0 {
            println!("F': step {n} max |u| {:.5}", max_abs_u(&s));
        }
        if n == 100 {
            let _ = analyse("XF' F100", &geom, &mut s, dt, 1, false);
        }
    }
    println!(
        "RF': stop {stopped:?}, max |u| at the end {:.5} (F from the old start: 2.210 at step 200)",
        max_abs_u(&s)
    );
    println!("Q1: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record Q1: {misses:?}");
}

// ---------------------------------------------------------------------------------------------------------------------------
// Record Q2: the bounded form from the projected start (S, RB', LB', PB')
// ---------------------------------------------------------------------------------------------------------------------------

/// ADR 0421 record Q2. Heavy (several minutes in release): run once.
#[test]
#[ignore = "heavy record of ADR 0421 (S1, S2, B1; PB' printed): run once in release"]
fn record_q2_bounded_from_the_projected_start() {
    let t0 = Instant::now();
    let dt = 1e-3;
    let mut misses = Vec::new();
    let n_s = {
        let (geom, mut s) = r_solver(2, Forcing::B, 1);
        let (st, ratio) = start_new("S B", &geom, &mut s);
        if ratio > 1e-10 {
            misses.push(format!("S1 B: {ratio:.3e}"));
        }
        if !solid_is_closed(&geom, &st) {
            misses.push("S2 B: flow in the solid".into());
        }
        let mut stop = None;
        for n in 1..=200 {
            s.step(dt);
            if let Some(dv) = &s.diverged {
                stop = Some((n, dv.step, dv.quantity, dv.value));
                break;
            }
            println!("RB': step {n} max |u| {:.5}", max_abs_u(&s));
        }
        println!("RB': stop {stop:?} (B from the old start: step 34, Courant guard)");
        stop.map(|x| x.0)
    };
    match n_s {
        None => println!("B1: B' runs 200 steps from the projected start"),
        Some(n_s) => match stop_window(n_s) {
            None => misses.push(format!("B1: stop at step {n_s}, no window before it")),
            Some((n0, k)) => {
                let (geom, mut s) = r_solver(2, Forcing::B, 1);
                let _ = start_new("LB'", &geom, &mut s);
                run_to("LB'", &mut s, dt, n0, 0);
                let lb = analyse(&format!("LB' steps {}-{}", n0 + 1, n0 + k), &geom, &mut s, dt, k, false);
                println!(
                    "B1: stop at step {n_s}, window from step {n0}, k = {k}: per step {:.6}, true residual {:.3e}",
                    lb.g, lb.mu_res
                );
                if lb.mu_res > 0.03 || lb.g <= 1.0 {
                    misses.push(format!(
                        "B1: stop at step {n_s} not located: per step {:.6}, true residual {:.3e}",
                        lb.g, lb.mu_res
                    ));
                }
            }
        },
    }
    if n_s.is_none_or(|n| n > 25) {
        let (geom, mut s) = r_solver(2, Forcing::B, 1);
        let _ = start_new("PB'", &geom, &mut s);
        run_to("PB'", &mut s, dt, 15, 0);
        let pb = analyse("PB'", &geom, &mut s, dt, 10, false);
        println!("PB': per step {:.6} (old 1.881), true residual {:.3e}", pb.g, pb.mu_res);
    }
    println!("Q2: wall time {:.1} s", t0.elapsed().as_secs_f64());
    assert!(misses.is_empty(), "record Q2: {misses:?}");
}
