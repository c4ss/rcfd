//! ADR 1195 (F-127): diagnosis of the thin-angle divergence of ADR 1194's wedge pipe flow W. Candidates: R the
//! face-to-cell reconstruction, A the wedge angle, E the end columns, X the explicit transposed viscous stress, D the
//! averaged momentum diagonal; and (b) a single-phase control on the variable-density solver. Measured only; no library
//! file is changed. The limits are those registered in ADR 1195 before any code.

use rcfd_fv::convection::{convection, ConvScheme};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::pressure::face_interpolate;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::f64::consts::PI;
use std::sync::Arc;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const NR: usize = 8;
const F_AXIS: f64 = 0.01;
const RHO: f64 = 1000.0;
const MU: f64 = 1.0;
const U_PIPE: f64 = 0.01;
const DT: f64 = 0.01;
const N_STEPS: usize = 200;
/// `8 mu U L / R^2`, the Poiseuille pressure drop over the pipe (E2's inlet pressure).
const DP_PIPE: f64 = 8.0 * MU * U_PIPE * L / (R * R);

/// Centred wedge of angle `theta_deg`, ADR 1193's builder (`phi = (s_z - 1/2) theta`, nr 8, `f = 0.01`).
fn wedge(theta_deg: f64) -> Arc<FvGeometry> {
    let theta = theta_deg * PI / 180.0;
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let b = box_mesh([NX, NR, 1], [L, 1.0, 1.0], g).unwrap();
    let m = warp(&b, |p| {
        let r = R * (F_AXIS + (1.0 - F_AXIS) * p[1]);
        let phi = (p[2] - 0.5) * theta;
        [p[0], r * phi.cos(), r * phi.sin()]
    })
    .unwrap();
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

fn r_axis(c: [f64; 3]) -> f64 {
    c[1].hypot(c[2])
}

fn prof(r: f64) -> f64 {
    2.0 * U_PIPE * (1.0 - r * r / (R * R))
}

fn exact_on(g: &FvGeometry, patch: &str) -> Profile {
    let fc = g.mesh.face_centres();
    Profile::PerFace(
        g.mesh
            .patch(patch)
            .unwrap()
            .faces()
            .map(|f| [prof(r_axis(fc[f])), 0.0, 0.0])
            .collect(),
    )
}

/// Largest absolute value, infinite if any value is not finite.
fn nmax(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

// ---------------------------------------------------------------- the VOF set-up P (ADR 1194's row W)

#[derive(Clone, Copy, PartialEq)]
enum Ends {
    /// P: inlet profile fixed, `p_rgh` fixed 0 on `xmax`.
    Base,
    /// E2: velocity zero-gradient at both ends, `p_rgh` 80 Pa on `xmin` and 0 on `xmax`.
    Pressure,
}

#[derive(Clone, Copy, PartialEq)]
enum Sides {
    Sym,
    /// ADR 1193's Sa: `FixedValue` of the exact velocity on `zmin`, `zmax`.
    Exact,
}

fn vof(g: &Arc<FvGeometry>, ends: Ends, sides: Sides, tweak: impl FnOnce(&mut VofSettings)) -> VofSolver {
    let mut u = VectorField::from_fn("U", g, |c| [prof(r_axis(c)), 0.0, 0.0]);
    if ends == Ends::Base {
        u.set_bc(g, "xmin", Box::new(FixedValue(exact_on(g, "xmin")))).unwrap();
    }
    u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(g, "ymin", Box::new(Symmetry)).unwrap();
    for p in ["zmin", "zmax"] {
        match sides {
            Sides::Sym => u.set_bc(g, p, Box::new(Symmetry)).unwrap(),
            Sides::Exact => u.set_bc(g, p, Box::new(FixedValue(exact_on(g, p)))).unwrap(),
        }
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", g, 0.0);
    p_rgh.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    if ends == Ends::Pressure {
        p_rgh.set_bc(g, "xmin", Box::new(FixedValue::scalar(DP_PIPE))).unwrap();
    }
    let alpha = ScalarField::uniform("alpha", g, 1.0);
    let mut s = VofSettings::new([RHO, RHO], [MU, MU]);
    s.n_correctors = 3;
    s.amg_pressure = false;
    s.cavitation = None;
    s.oblique_symmetry_flux = true;
    tweak(&mut s);
    let mut v = VofSolver::new(g.clone(), u, p_rgh, alpha, s).unwrap();
    // equal phase properties: alpha cannot change u or p, so one sub-step is a pure cost knob (ADR 1193)
    v.transport.courant_max = f64::INFINITY;
    v
}

fn finite(s: &VofSolver) -> bool {
    s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())) && s.p.iter().all(|p| p.is_finite())
}

/// `u_r / (2U)` of every cell.
fn radial(s: &VofSolver) -> Vec<f64> {
    let cc = s.geom.mesh.cell_centres();
    (0..s.geom.n_cells())
        .map(|c| {
            let (x, v) = (cc[c], s.u.values[c]);
            (x[1] * v[1] + x[2] * v[2]) / r_axis(x) / (2.0 * U_PIPE)
        })
        .collect()
}

/// `n` steps of `dt`: the first non-finite step and the largest host Courant number of the new flux (NaN-aware); with
/// `e1`, ADR 1195's E1 location printed for the steps before the first non-finite one (at most 20).
fn run(mut s: VofSolver, dt: f64, n: usize, e1: bool) -> (VofSolver, Option<usize>, f64) {
    let (mut bad, mut co): (Option<usize>, f64) = (None, 0.0);
    let mut first_located = false;
    for k in 1..=n {
        s.step(dt).unwrap();
        let c = s.transport.courant(&s.phi, dt);
        co = if c.is_finite() { co.max(c) } else { f64::INFINITY };
        if bad.is_none() && !finite(&s) {
            bad = Some(k);
        }
        if e1 && bad.is_none() && k <= 20 {
            let ur = radial(&s);
            let (cmax, vmax) = ur
                .iter()
                .enumerate()
                .fold((0, 0.0f64), |a, (c, &v)| if v.abs() > a.1 { (c, v.abs()) } else { a });
            let end = nmax((0..ur.len()).filter(|c| c % NX == 0 || c % NX == NX - 1).map(|c| ur[c]));
            let inner = nmax((0..ur.len()).filter(|c| c % NX != 0 && c % NX != NX - 1).map(|c| ur[c]));
            println!(
                "E1 step {k}: largest |u_r|/(2U) {vmax:.4e} in cell {cmax} (column {}, row {}); end columns {end:.4e}, other columns {inner:.4e}",
                cmax % NX,
                (cmax / NX) % NR
            );
            if !first_located && vmax > 1e-9 {
                first_located = true;
                let at_end = cmax % NX == 0 || cmax % NX == NX - 1;
                println!("E1 first step above 1e-9: step {k}, located at the ends: {at_end}");
            }
        }
    }
    (s, bad, co)
}

fn w_limit(row: &str, bad: Option<usize>, co: f64) -> bool {
    let met = bad.is_none() && co <= 1.0;
    println!(
        "{row}: first non-finite step {bad:?}; largest Courant number of the new flux {co:.4e}; W limit (finite, Courant <= 1): {}",
        if met { "met" } else { "MISSED" }
    );
    met
}

// ---------------------------------------------------------------- R: the reconstruction (vof.rs, copied)

fn is_side(g: &FvGeometry, f: usize) -> bool {
    ["zmin", "zmax"]
        .iter()
        .any(|p| g.mesh.patch(p).unwrap().faces().any(|x| x == f))
}

/// `T = sum_f S S / |S|` per cell over the non-empty faces, as `reconstruction_tensors` (vof.rs lines 1977 to 1998).
fn tensors(g: &FvGeometry) -> Vec<[[f64; 3]; 3]> {
    let mesh = &g.mesh;
    let sf = mesh.face_area_vectors();
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut t = vec![[[0.0; 3]; 3]; g.n_cells()];
    for f in 0..mesh.n_faces() {
        if g.empty[f] {
            continue;
        }
        let a = norm(sf[f]);
        let mut rows = vec![own[f]];
        if f < g.n_internal {
            rows.push(nei[f]);
        }
        for row in rows {
            for p in 0..3 {
                for q in 0..3 {
                    t[row][p][q] += sf[f][p] * sf[f][q] / a;
                }
            }
        }
    }
    t
}

/// `invert3` of vof.rs lines 2015 to 2029.
fn invert3(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let c = |r: usize, s: usize| {
        let (r1, r2) = ((r + 1) % 3, (r + 2) % 3);
        let (s1, s2) = ((s + 1) % 3, (s + 2) % 3);
        m[r1][s1] * m[r2][s2] - m[r1][s2] * m[r2][s1]
    };
    let det = m[0][0] * c(0, 0) + m[0][1] * c(0, 1) + m[0][2] * c(0, 2);
    let mut inv = [[0.0; 3]; 3];
    for (i, row) in inv.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = c(j, i) / det;
        }
    }
    inv
}

fn norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// `reconstruct` of vof.rs lines 1636 to 1657 with the inverse tensors of `tensors`.
fn reconstruct(g: &FvGeometry, q: &[f64]) -> Vec<[f64; 3]> {
    let mesh = &g.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let sf = mesh.face_area_vectors();
    let mut sum = vec![[0.0; 3]; g.n_cells()];
    for (f, &qf) in q.iter().enumerate() {
        if g.empty[f] || qf == 0.0 {
            continue;
        }
        let a = norm(sf[f]);
        for k in 0..3 {
            sum[own[f]][k] += qf * sf[f][k] / a;
            if f < g.n_internal {
                sum[nei[f]][k] += qf * sf[f][k] / a;
            }
        }
    }
    sum.iter()
        .zip(tensors(g))
        .map(|(s, t)| {
            let t = invert3(t);
            [0, 1, 2].map(|i| t[i][0] * s[0] + t[i][1] * s[1] + t[i][2] * s[2])
        })
        .collect()
}

/// The face fluxes `S . g` of a uniform `g`; with `uncounted_sides` zero on `zmin`, `zmax` (the step's fixed-flux faces).
fn fluxes(g: &FvGeometry, v: [f64; 3], uncounted_sides: bool) -> Vec<f64> {
    let sf = g.mesh.face_area_vectors();
    (0..g.mesh.n_faces())
        .map(|f| {
            if uncounted_sides && is_side(g, f) {
                0.0
            } else {
                sf[f][0] * v[0] + sf[f][1] * v[1] + sf[f][2] * v[2]
            }
        })
        .collect()
}

/// Largest `|rec - g| / |g|` over the cells, or over the axis layer (row 0) only.
fn recon_error(g: &FvGeometry, v: [f64; 3], uncounted_sides: bool, axis_only: bool) -> f64 {
    let rec = reconstruct(g, &fluxes(g, v, uncounted_sides));
    nmax(
        (0..g.n_cells())
            .filter(|&c| !axis_only || c < NX)
            .map(|c| norm([rec[c][0] - v[0], rec[c][1] - v[1], rec[c][2] - v[2]]) / norm(v)),
    )
}

#[test]
fn r1_reconstruction_exact_with_every_face_counted() {
    let g0 = [0.3, 1.0, -0.2];
    let mut worst: f64 = 0.0;
    for th in [2.0, 10.0, 30.0] {
        let e = recon_error(&wedge(th), g0, false, false);
        println!("R1 {th} deg: max |rec - g| / |g| over all cells {e:.4e} (limit <= 1e-9)");
        worst = if e.is_finite() { worst.max(e) } else { f64::INFINITY };
    }
    assert!(worst <= 1e-9, "R1 {worst:e}");
}

#[test]
fn r2_r3_reconstruction_side_faces_uncounted_and_conditioning() {
    let fro = |m: [[f64; 3]; 3]| m.iter().flatten().map(|x| x * x).sum::<f64>().sqrt();
    let mut r2 = Vec::new();
    let mut k2 = 0.0;
    for th in [2.0, 10.0, 30.0] {
        let g = wedge(th);
        let e = recon_error(&g, [0.0, 1.0, 0.0], true, true);
        let t = tensors(&g);
        let kappa = nmax((0..NX).map(|c| fro(t[c]) * fro(invert3(t[c]))));
        println!("R2 {th} deg: sides uncounted, g = e_y, largest axis-layer relative error {e:.4e}");
        println!("R3 {th} deg: largest ||T||_F ||T^-1||_F on the axis layer {kappa:.4e}");
        r2.push(e);
        if th == 2.0 {
            k2 = kappa;
        }
    }
    println!(
        "R2 decision input: 2 deg {:.4e} against 30 deg {:.4e}: not above: {}; R3 at 2 deg {k2:.4e} (limit <= 4.5e7)",
        r2[0],
        r2[2],
        r2[0] <= r2[2]
    );
    assert!(k2 <= 4.5e7, "R3 {k2:e}");
}

#[test]
fn nc_r_uncounted_side_faces_seen_by_the_measure() {
    let e = recon_error(&wedge(30.0), [0.3, 1.0, -0.2], true, false);
    println!("NC-R 30 deg: R1's measure with the sides uncounted {e:.4e} (must exceed 1e-9)");
    assert!(e > 1e-9, "NC-R {e:e}");
}

// ---------------------------------------------------------------- A: the wedge angle (A2 also E1)

#[test]
fn a2_two_degree_wedge_fails_the_w_limit() {
    let (_, bad, co) = run(vof(&wedge(2.0), Ends::Base, Sides::Sym, |_| {}), DT, N_STEPS, true);
    let met = w_limit("A2 (P on W2)", bad, co);
    println!("A2 registered as the miss of ADR 1194's row W (non-finite from step 16)");
    assert!(!met, "A2 met the W limit");
}

#[test]
fn a10_ten_degree_wedge_reported() {
    let (_, bad, co) = run(vof(&wedge(10.0), Ends::Base, Sides::Sym, |_| {}), DT, N_STEPS, false);
    w_limit("A10 (P on W10, reported)", bad, co);
}

#[test]
fn a30_thirty_degree_wedge_meets_the_w_limit() {
    let (_, bad, co) = run(vof(&wedge(30.0), Ends::Base, Sides::Sym, |_| {}), DT, N_STEPS, false);
    assert!(w_limit("A30 (P on W30)", bad, co), "A30 {bad:?} {co}");
}

// ---------------------------------------------------------------- E2, X, D2

#[test]
#[ignore = "known miss (ADR 1195 addendum 1): non-finite from step 17, largest Courant 1.629e62, against finite at every step and <= 1"]
fn e2_pressure_driven_ends_meet_the_w_limit_known_miss() {
    let off = run(
        vof(&wedge(2.0), Ends::Pressure, Sides::Sym, |s| {
            s.oblique_symmetry_flux = false
        }),
        DT,
        N_STEPS,
        false,
    );
    w_limit("E2 option off (reported)", off.1, off.2);
    let (_, bad, co) = run(vof(&wedge(2.0), Ends::Pressure, Sides::Sym, |_| {}), DT, N_STEPS, false);
    assert!(w_limit("E2 (pressure-driven ends on W2)", bad, co), "E2 {bad:?} {co}");
}

#[test]
#[ignore = "known miss (ADR 1195 addendum 1): non-finite from step 20, largest Courant 2.536e51, against finite at every step and <= 1"]
fn x_without_the_transposed_stress_meets_the_w_limit_known_miss() {
    let s = vof(&wedge(2.0), Ends::Base, Sides::Sym, |s| s.full_viscous_stress = false);
    let (_, bad, co) = run(s, DT, N_STEPS, false);
    assert!(w_limit("X (W2, full_viscous_stress off)", bad, co), "X {bad:?} {co}");
}

#[test]
fn d2_small_step_meets_the_w_limit() {
    let (_, bad, co) = run(vof(&wedge(2.0), Ends::Base, Sides::Sym, |_| {}), 2e-7, N_STEPS, false);
    assert!(w_limit("D2 (W2, dt 2e-7 s)", bad, co), "D2 {bad:?} {co}");
}

// ---------------------------------------------------------------- D1: the momentum diagonals (library builders)

/// Largest `a_p / min(a_xx, a_yy)` over the axis layer and over all cells, at the initial state of P, the matrices
/// built as vof.rs lines 1793 to 1797 build them (upwind convection, Laplacian, `rho V / dt`).
fn diagonal_ratio(g: &Arc<FvGeometry>, sides: Sides) -> (f64, f64) {
    let s = vof(g, Ends::Base, sides, |_| {});
    let n = g.n_cells();
    let vol = g.mesh.cell_volumes();
    let mu_f = face_interpolate(g, &vec![MU; n]);
    let rho_phi: Vec<f64> = s.phi.iter().map(|x| RHO * x).collect();
    let diag: Vec<Vec<f64>> = (0..3)
        .map(|k| {
            let cells: Vec<f64> = s.u.values.iter().map(|v| v[k]).collect();
            let bc = s.u.boundary_coeffs(g, k);
            let mut m = convection(g, &rho_phi, &cells, &bc, ConvScheme::Upwind, None);
            m.add(&laplacian(g, &mu_f, &bc, None));
            (0..n).map(|c| m.a.diag[c] + RHO * vol[c] / DT).collect()
        })
        .collect();
    let ratio = |c: usize| (diag[0][c] + diag[1][c] + diag[2][c]) / 3.0 / diag[0][c].min(diag[1][c]);
    (nmax((0..NX).map(ratio)), nmax((0..n).map(ratio)))
}

#[test]
fn d1_averaged_diagonal_ratio_reported() {
    for (name, th, sides) in [
        ("W2", 2.0, Sides::Sym),
        ("W10", 10.0, Sides::Sym),
        ("W30", 30.0, Sides::Sym),
        ("Sa", 2.0, Sides::Exact),
    ] {
        let (axis, all) = diagonal_ratio(&wedge(th), sides);
        println!("D1 {name}: largest a_p / min(a_xx, a_yy) on the axis layer {axis:.4e}, over all cells {all:.4e}");
    }
}

// ---------------------------------------------------------------- (b) the single-phase control (variable density)

fn varden(g: &Arc<FvGeometry>) -> VarDensitySolver {
    let mut u = VectorField::from_fn("U", g, |c| [prof(r_axis(c)), 0.0, 0.0]);
    u.set_bc(g, "xmin", Box::new(FixedValue(exact_on(g, "xmin")))).unwrap();
    u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    for p in ["ymin", "zmin", "zmax"] {
        u.set_bc(g, p, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", g, 0.0);
    p.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let t = ScalarField::uniform("T", g, 300.0);
    // low-Mach density P_th / (R T) = 101325 / (R 300) = 1000 kg/m^3
    let gas = IdealGas {
        r: 101_325.0 / (RHO * 300.0),
        cp: 1000.0,
    };
    let mut s = VdSettings::new(gas, Property::Constant(MU), Property::Constant(1e-3), Coupling::Simplec);
    s.mode = DensityMode::LowMach;
    s.transient = Some(TransientSettings::new(TimeScheme::ImplicitEuler));
    VarDensitySolver::new(g.clone(), u, p, t, s).unwrap()
}

/// The host's Courant formula (vof.rs lines 170 to 191) on the volume flux `phi / rho_owner`.
fn varden_courant(s: &VarDensitySolver, dt: f64) -> f64 {
    let g = &s.geom;
    let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
    let mut out = vec![0.0; g.n_cells()];
    for f in 0..g.mesh.n_faces() {
        if g.empty[f] {
            continue;
        }
        let q = s.phi[f] / s.rho[own[f]];
        if f < g.n_internal {
            if q >= 0.0 {
                out[own[f]] += q;
            } else {
                out[nei[f]] -= q;
            }
        } else if q > 0.0 {
            out[own[f]] += q;
        }
    }
    let vol = g.mesh.cell_volumes();
    dt * nmax((0..out.len()).map(|c| out[c] / vol[c]))
}

fn varden_run(g: &Arc<FvGeometry>, dt: f64, n: usize) -> (VarDensitySolver, Option<usize>, f64) {
    let mut s = varden(g);
    let (mut bad, mut co): (Option<usize>, f64) = (None, 0.0);
    for k in 1..=n {
        s.advance(dt).unwrap();
        let c = varden_courant(&s, dt);
        co = if c.is_finite() { co.max(c) } else { f64::INFINITY };
        let fin =
            s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())) && s.p.values.iter().all(|x| x.is_finite());
        if bad.is_none() && !fin {
            bad = Some(k);
        }
    }
    (s, bad, co)
}

fn b_row(row: &str, th: f64) -> bool {
    let (s, bad, co) = varden_run(&wedge(th), DT, N_STEPS);
    let cc = s.geom.mesh.cell_centres();
    let e8 = nmax(
        (0..s.geom.n_cells())
            .filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07)
            .map(|c| (s.u.values[c][0] - prof(r_axis(cc[c]))) / (2.0 * U_PIPE)),
    );
    println!("{row}: E(8) {e8:.4e} (reported)");
    w_limit(row, bad, co)
}

#[test]
#[ignore = "known miss (ADR 1195 addendum 1): non-finite from step 6, Courant infinite, against finite at every step and <= 1"]
fn b2_single_phase_control_two_degrees_known_miss() {
    assert!(b_row("B2 (variable-density solver on W2)", 2.0), "B2");
}

#[test]
#[ignore = "known miss (ADR 1195 addendum 1): non-finite from step 6, Courant infinite, against finite at every step and <= 1"]
fn b10_single_phase_control_ten_degrees_known_miss() {
    assert!(b_row("B10 (variable-density solver on W10)", 10.0), "B10");
}

#[test]
fn nc_b_single_phase_control_large_step_fails() {
    let (_, bad, co) = varden_run(&wedge(2.0), 1.0, 2);
    println!(
        "NC-B (W2, dt 1 s, 2 steps): first non-finite step {bad:?}; largest Courant number {co:.4e} (must exceed 1)"
    );
    assert!(co > 1.0, "NC-B {co}");
}
