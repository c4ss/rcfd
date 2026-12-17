//! ADR 1193 (F-127): diagnosis of the thin axisymmetric wedge of ADR 1192 on small meshes (160 cells). Three candidates
//! for its uniform-flow miss, V2's phase-fraction Courant number and its cost: C1 the sliver cells of the axis strip, C2
//! `Symmetry` on planes whose normals are not along a coordinate axis, C3 the pressure solver. Measured only through
//! what the library exposes; no library file is changed. The limits are those registered in ADR 1193 before any code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::pressure::pressure_bc;
use rcfd_fv::vof::{VofSettings, VofSolver, VofStepInfo};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const NR: usize = 8;
const RHO: f64 = 1000.0;
const U_UNI: f64 = 1.0;
const U_PIPE: f64 = 0.01;
const MU_PIPE: f64 = 1.0;
const LIMIT: f64 = 1e-6;
const ROT_LIMIT: f64 = 1e-8;
const CAP: usize = 5000;

#[derive(Clone, Copy)]
enum Mesh {
    /// Planar box `[0, L] x [0, R] x [0, 3.5e-4]`, every plane along an axis.
    Box,
    /// Wedge of angle `theta_deg`; `phi0_deg = None` is ADR 1192's centred wedge, `phi = (s_z - 1/2) theta`.
    Wedge {
        theta_deg: f64,
        phi0_deg: Option<f64>,
        f: f64,
    },
}

const W: Mesh = Mesh::Wedge {
    theta_deg: 2.0,
    phi0_deg: None,
    f: 0.01,
};
const SB: Mesh = Mesh::Wedge {
    theta_deg: 2.0,
    phi0_deg: None,
    f: 0.1,
};
const QA: Mesh = Mesh::Wedge {
    theta_deg: 90.0,
    phi0_deg: Some(0.0),
    f: 0.01,
};
const QR: Mesh = Mesh::Wedge {
    theta_deg: 90.0,
    phi0_deg: Some(-45.0),
    f: 0.01,
};
const Q90: Mesh = Mesh::Wedge {
    theta_deg: 90.0,
    phi0_deg: Some(90.0),
    f: 0.01,
};

#[derive(Clone, Copy, PartialEq)]
enum Flow {
    /// ADR 1192's V1: free-slip pipe, `U = 1 m/s` from rest, 20 steps of 1e-3 s.
    Uniform,
    /// ADR 1192's V2 at nr 8: Poiseuille, `U = 0.01 m/s`, `mu = 1`, 200 steps of 0.01 s.
    Pipe,
}

#[derive(Clone, Copy)]
enum Sides {
    Sym,
    /// `FixedValue` of the exact velocity: impermeable (fixed-flux) side planes.
    Exact,
    NoSlip,
}

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let mesh = match m {
        Mesh::Box => box_mesh([NX, NR, 1], [L, R, 3.5e-4], g).unwrap(),
        Mesh::Wedge { theta_deg, phi0_deg, f } => {
            let theta = theta_deg * PI / 180.0;
            let b = box_mesh([NX, NR, 1], [L, 1.0, 1.0], g).unwrap();
            warp(&b, |p| {
                let r = R * (f + (1.0 - f) * p[1]);
                let phi = match phi0_deg {
                    None => (p[2] - 0.5) * theta,
                    Some(d) => d * PI / 180.0 + p[2] * theta,
                };
                [p[0], r * phi.cos(), r * phi.sin()]
            })
            .unwrap()
        }
    };
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn r_axis(c: [f64; 3]) -> f64 {
    c[1].hypot(c[2])
}

fn prof(r: f64) -> f64 {
    2.0 * U_PIPE * (1.0 - r * r / (R * R))
}

fn exact(flow: Flow, x: [f64; 3]) -> [f64; 3] {
    match flow {
        Flow::Uniform => [U_UNI, 0.0, 0.0],
        Flow::Pipe => [prof(r_axis(x)), 0.0, 0.0],
    }
}

fn exact_on(g: &FvGeometry, patch: &str, flow: Flow) -> Profile {
    if flow == Flow::Uniform {
        return Profile::Uniform([U_UNI, 0.0, 0.0]);
    }
    let fc = g.mesh.face_centres();
    Profile::PerFace(
        g.mesh
            .patch(patch)
            .unwrap()
            .faces()
            .map(|f| exact(flow, fc[f]))
            .collect(),
    )
}

fn solver(g: &Arc<FvGeometry>, flow: Flow, sides: Sides, tweak: impl FnOnce(&mut VofSettings)) -> VofSolver {
    solver_from(g, flow, sides, false, tweak)
}

/// `start_exact`: the uniform flow starts from `u = U e_x` in every cell (amendment 1); the pipe flow always does.
fn solver_from(
    g: &Arc<FvGeometry>,
    flow: Flow,
    sides: Sides,
    start_exact: bool,
    tweak: impl FnOnce(&mut VofSettings),
) -> VofSolver {
    let pipe = flow == Flow::Pipe;
    let mut u = VectorField::from_fn("U", g, |c| if pipe || start_exact { exact(flow, c) } else { [0.0; 3] });
    u.set_bc(g, "xmin", Box::new(FixedValue(exact_on(g, "xmin", flow))))
        .unwrap();
    if pipe {
        u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    } else {
        u.set_bc(g, "ymax", Box::new(Symmetry)).unwrap();
    }
    u.set_bc(g, "ymin", Box::new(Symmetry)).unwrap();
    for p in ["zmin", "zmax"] {
        match sides {
            Sides::Sym => u.set_bc(g, p, Box::new(Symmetry)).unwrap(),
            Sides::Exact => u.set_bc(g, p, Box::new(FixedValue(exact_on(g, p, flow)))).unwrap(),
            Sides::NoSlip => u.set_bc(g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap(),
        }
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", g, 0.0);
    p_rgh.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let alpha = ScalarField::uniform("alpha", g, 1.0);
    let mu = if pipe { MU_PIPE } else { 1e-3 };
    let mut s = VofSettings::new([RHO, RHO], [mu, mu]);
    s.n_correctors = 3;
    s.amg_pressure = false;
    s.cavitation = None;
    tweak(&mut s);
    let mut v = VofSolver::new(g.clone(), u, p_rgh, alpha, s).unwrap();
    if pipe {
        // equal phase properties: alpha cannot change u or p, so one sub-step is a pure cost knob (ADR 1193)
        v.transport.courant_max = f64::INFINITY;
    }
    v
}

fn run(m: Mesh, flow: Flow, sides: Sides, tweak: impl FnOnce(&mut VofSettings)) -> (VofSolver, Vec<VofStepInfo>) {
    let g = geometry(m);
    let mut s = solver(&g, flow, sides, tweak);
    let (n, dt) = match flow {
        Flow::Uniform => (20, 1e-3),
        Flow::Pipe => (200, 0.01),
    };
    let infos = (0..n).map(|_| s.step(dt).unwrap()).collect();
    (s, infos)
}

/// ADR 1192's V1 measure: `E_u = max |u - U e_x|_inf / U`, `E_p = max |p| / (rho U^2 / 2)`.
fn uniform_errors(s: &VofSolver) -> (f64, f64) {
    let du =
        s.u.values
            .iter()
            .map(|v| (v[0] - U_UNI).abs().max(v[1].abs()).max(v[2].abs()))
            .fold(0.0, f64::max);
    let dp = s.p.iter().map(|p| p.abs()).fold(0.0, f64::max) / (0.5 * RHO * U_UNI * U_UNI);
    (du, dp)
}

/// ADR 1192's `E(nr)` over `0.03 <= x <= 0.07`.
fn pipe_error(s: &VofSolver) -> f64 {
    let cc = s.geom.mesh.cell_centres();
    (0..s.geom.n_cells())
        .filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07)
        .map(|c| (s.u.values[c][0] - prof(r_axis(cc[c]))).abs() / (2.0 * U_PIPE))
        .fold(0.0, f64::max)
}

fn rot(b: f64, v: [f64; 3]) -> [f64; 3] {
    let (sn, cs) = b.sin_cos();
    [v[0], v[1] * cs - v[2] * sn, v[1] * sn + v[2] * cs]
}

/// Rotation residual of `b` = `a` rotated by `beta_deg` about `x`: `(D_u, D_p)`.
fn rotation_residual(a: &VofSolver, b: &VofSolver, beta_deg: f64, u_scale: f64) -> (f64, f64) {
    let back = |v: [f64; 3]| rot(-beta_deg * PI / 180.0, v);
    let (ca, cb) = (a.geom.mesh.cell_centres(), b.geom.mesh.cell_centres());
    let dx = (0..ca.len())
        .map(|c| {
            let x = back(cb[c]);
            (0..3).map(|k| (x[k] - ca[c][k]).abs()).fold(0.0, f64::max)
        })
        .fold(0.0, f64::max);
    assert!(dx <= 1e-12 * R, "cell centres do not correspond: {dx:e}");
    let du = (0..ca.len())
        .map(|c| {
            let v = back(b.u.values[c]);
            (0..3).map(|k| (v[k] - a.u.values[c][k]).abs()).fold(0.0, f64::max)
        })
        .fold(0.0, f64::max)
        / u_scale;
    let dp = a.p.iter().zip(&b.p).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / (0.5 * RHO * u_scale * u_scale);
    (du, dp)
}

fn side_faces(g: &FvGeometry) -> Vec<usize> {
    ["zmin", "zmax"]
        .iter()
        .flat_map(|p| g.mesh.patch(p).unwrap().faces())
        .collect()
}

/// Side leak `L_s = max |phi_f| / (U |S_f|)` over the side planes.
fn side_leak(s: &VofSolver, u: f64) -> f64 {
    let sf = s.geom.mesh.face_area_vectors();
    side_faces(&s.geom)
        .iter()
        .map(|&f| s.phi[f].abs() / (u * sf[f].iter().map(|x| x * x).sum::<f64>().sqrt()))
        .fold(0.0, f64::max)
}

fn print_steps(tag: &str, infos: &[VofStepInfo]) {
    for i in infos {
        println!(
            "{tag} step {}: p_iters {}, res_p {:.3e}, continuity {:.3e}, alpha Courant {:.4e}, n_sub {}",
            i.step, i.p_iters, i.res_p, i.continuity, i.alpha_courant, i.n_sub
        );
    }
}

fn uniform_row(row: &str, m: Mesh, sides: Sides) -> (f64, f64) {
    let (s, infos) = run(m, Flow::Uniform, sides, |_| {});
    let (du, dp) = uniform_errors(&s);
    print_steps(row, &infos);
    let met = du <= LIMIT && dp <= LIMIT;
    println!(
        "{row}: E_u {du:.4e}, E_p {dp:.4e} (limit each <= 1e-6): {}",
        if met { "met" } else { "MISSED" }
    );
    (du, dp)
}

// ---------------------------------------------------------------- W0, B0

#[test]
fn w0_reproduces_adr_1192_v1() {
    let (du, dp) = uniform_row("W0", W, Sides::Sym);
    let four = |x: f64| format!("{x:.3e}");
    println!("W0 against ADR 1192 addendum 1: 1.128e-2 and 5.343e-2 at 4 significant digits");
    assert_eq!((four(du), four(dp)), ("1.128e-2".to_string(), "5.343e-2".to_string()));
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): E_u 7.381e-3, E_p 2.279e-2 against 1e-6"]
fn b0_uniform_flow_on_a_planar_box_known_miss() {
    let (du, dp) = uniform_row("B0", Mesh::Box, Sides::Sym);
    assert!(du <= LIMIT && dp <= LIMIT, "B0 {du:e} {dp:e}");
}

// ---------------------------------------------------------------- C1: the sliver cells

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): E_u 6.474e-3, E_p 1.465e-2 against 1e-6"]
fn c1a_sliver_wedge_impermeable_sides_f_0_01_known_miss() {
    let (du, dp) = uniform_row("C1a", W, Sides::Exact);
    assert!(du <= LIMIT && dp <= LIMIT, "C1a {du:e} {dp:e}");
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): E_u 6.540e-3, E_p 1.464e-2 against 1e-6"]
fn c1b_sliver_wedge_impermeable_sides_f_0_1_known_miss() {
    let (du, dp) = uniform_row("C1b", SB, Sides::Exact);
    assert!(du <= LIMIT && dp <= LIMIT, "C1b {du:e} {dp:e}");
}

#[test]
fn nc1_sliver_wedge_no_slip_sides_fails() {
    let (du, _) = uniform_row("NC1", W, Sides::NoSlip);
    assert!(du > LIMIT, "NC1 {du:e} (must exceed 1e-6)");
}

// ---------------------------------------------------------------- C2: Symmetry on oblique planes

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): D_u 5.932e-5, D_p 1.520e-4 against 1e-8"]
fn c2a_rotation_by_45_degrees_uniform_flow_known_miss() {
    let (a, _) = run(QA, Flow::Uniform, Sides::Sym, |_| {});
    let (b, _) = run(QR, Flow::Uniform, Sides::Sym, |_| {});
    let (du, dp) = rotation_residual(&a, &b, -45.0, U_UNI);
    println!("C2a rotation residual Qr-Qa (U): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)");
    assert!(du <= ROT_LIMIT && dp <= ROT_LIMIT, "C2a {du:e} {dp:e}");
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): E_u 8.163e-3, E_p 2.454e-2 against 1e-6"]
fn c2b_aligned_quarter_wedge_uniform_flow_known_miss() {
    let (du, dp) = uniform_row("C2b", QA, Sides::Sym);
    assert!(du <= LIMIT && dp <= LIMIT, "C2b {du:e} {dp:e}");
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): E_u 8.135e-3, E_p 2.440e-2 against 1e-6"]
fn c2c_rotated_quarter_wedge_uniform_flow_known_miss() {
    let (du, dp) = uniform_row("C2c", QR, Sides::Sym);
    assert!(du <= LIMIT && dp <= LIMIT, "C2c {du:e} {dp:e}");
}

#[test]
#[ignore = "void record (ADR 1193 amendment 1): the maximum skips NaN and the Qr pipe flow diverged; corrected as A2-d"]
fn c2d_rotation_by_45_degrees_pipe_flow() {
    let (a, _) = run(QA, Flow::Pipe, Sides::Sym, |_| {});
    let (b, _) = run(QR, Flow::Pipe, Sides::Sym, |_| {});
    let (du, dp) = rotation_residual(&a, &b, -45.0, 2.0 * U_PIPE);
    println!("C2d rotation residual Qr-Qa (P): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)");
    assert!(du <= ROT_LIMIT && dp <= ROT_LIMIT, "C2d {du:e} {dp:e}");
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): D_p 6.785e-6 (P) against 1e-8"]
fn c2e_rotation_by_90_degrees_keeps_the_solution_known_miss() {
    let mut worst: f64 = 0.0;
    for (flow, scale) in [(Flow::Uniform, U_UNI), (Flow::Pipe, 2.0 * U_PIPE)] {
        let (a, _) = run(QA, flow, Sides::Sym, |_| {});
        let (b, _) = run(Q90, flow, Sides::Sym, |_| {});
        let (du, dp) = rotation_residual(&a, &b, 90.0, scale);
        println!(
            "C2e rotation residual Q90-Qa ({}): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)",
            if flow == Flow::Uniform { "U" } else { "P" }
        );
        worst = worst.max(du).max(dp);
    }
    assert!(worst <= ROT_LIMIT, "C2e {worst:e}");
}

#[test]
fn nc2_aligned_quarter_wedge_no_slip_sides_fails() {
    let (du, _) = uniform_row("NC2", QA, Sides::NoSlip);
    assert!(du > LIMIT, "NC2 {du:e} (must exceed 1e-6)");
}

// ---------------------------------------------------------------- K: the fixed-flux classification (reported)

fn not_fixed(s: &VofSolver, patch: &str) -> (usize, usize) {
    let g = &s.geom;
    let pbc = pressure_bc(g, &s.u, &s.p_rgh);
    let faces = g.mesh.patch(patch).unwrap().faces();
    let n = faces.len();
    (faces.filter(|&f| !pbc.fixed_u[f - g.n_internal]).count(), n)
}

#[test]
fn k_fixed_flux_faces_and_side_leak() {
    for (name, m) in [("W", W), ("Qa", QA), ("Qr", QR)] {
        let s = solver(&geometry(m), Flow::Uniform, Sides::Sym, |_| {});
        let (a, n) = not_fixed(&s, "zmin");
        let (b, _) = not_fixed(&s, "zmax");
        println!("K {name}: side-plane faces not fixed-flux {} of {}", a + b, 2 * n);
    }
    let v = venturi::solver(0.40);
    for p in ["ymin", "zmin", "zmax"] {
        let (a, n) = not_fixed(&v, p);
        println!("K venturi {p}: faces not fixed-flux {a} of {n}");
    }
    for (name, m, sides) in [
        ("W", W, Sides::Sym),
        ("Qa", QA, Sides::Sym),
        ("Qr", QR, Sides::Sym),
        ("Sa", W, Sides::Exact),
    ] {
        let (s, _) = run(m, Flow::Uniform, sides, |_| {});
        println!("K {name} (U): side leak L_s {:.4e}", side_leak(&s, U_UNI));
    }
}

// ---------------------------------------------------------------- C3: the pressure solver

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): E_u 1.128e-2, E_p 5.343e-2 against 1e-6"]
fn c3a_wedge_tightened_pressure_solver_known_miss() {
    let (s, infos) = run(W, Flow::Uniform, Sides::Sym, |s| {
        s.pressure_solver.tol_rel = 1e-14;
        s.pressure_solver.tol_abs = 1e-300;
        s.pressure_solver.max_iter = 50000;
    });
    print_steps("C3a", &infos);
    let (du, dp) = uniform_errors(&s);
    println!("C3a: E_u {du:.4e}, E_p {dp:.4e} (limit each <= 1e-6)");
    assert!(du <= LIMIT && dp <= LIMIT, "C3a {du:e} {dp:e}");
}

#[test]
fn c3b_wedge_pressure_iterations_below_the_cap() {
    let (_, infos) = run(W, Flow::Uniform, Sides::Sym, |_| {});
    print_steps("C3b", &infos);
    let most = infos.iter().map(|i| i.p_iters).max().unwrap();
    println!("C3b: largest p_iters of a step {most} (limit < {CAP})");
    assert!(most < CAP, "C3b {most}");
}

#[test]
fn nc3_box_capped_pressure_solver_fails() {
    let (s, infos) = run(Mesh::Box, Flow::Uniform, Sides::Sym, |s| s.pressure_solver.max_iter = 1);
    print_steps("NC3", &infos);
    let (du, dp) = uniform_errors(&s);
    println!("NC3: E_u {du:.4e}, E_p {dp:.4e} (must exceed 1e-6)");
    assert!(du.max(dp) > LIMIT, "NC3 {du:e} {dp:e}");
}

/// ADR 1192's registered venturi (6900 cells), unchanged, for C3c and K.
mod venturi {
    use super::*;

    const D_PIPE: f64 = 0.05;
    const D_THROAT: f64 = 0.0166;
    const X_IN: f64 = -0.075;
    const LX: f64 = 0.345;
    const NX: usize = 345;
    const NR: usize = 20;
    const THETA: f64 = 2.0 * PI / 180.0;
    const F_AXIS: f64 = 0.01;
    const U0: f64 = 14.0;
    const RHO_L: f64 = 1000.0;
    const RHO_V: f64 = 0.02;
    pub const P_SAT: f64 = 2339.0;
    pub const DT: f64 = 1e-5;

    fn radius(x: f64) -> f64 {
        let (rp, rt) = (D_PIPE / 2.0, D_THROAT / 2.0);
        let lc = (rp - rt) / (18.0f64.to_radians()).tan();
        let ld = (rp - rt) / (8.0f64.to_radians()).tan();
        if x <= -lc || x >= ld {
            rp
        } else if x <= 0.0 {
            rt + (rp - rt) * (-x / lc)
        } else {
            rt + (rp - rt) * (x / ld)
        }
    }

    pub fn solver(sigma: f64) -> VofSolver {
        let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
        let m = box_mesh([NX, NR, 1], [LX, 1.0, 1.0], g).unwrap();
        let m = warp(&m, |p| {
            let x = X_IN + p[0];
            let r = radius(x) * (F_AXIS + (1.0 - F_AXIS) * p[1]);
            let phi = (p[2] - 0.5) * THETA;
            [x, r * phi.cos(), r * phi.sin()]
        })
        .unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
        let p_out = P_SAT + sigma * 0.5 * RHO_L * U0 * U0;
        let u_in = U0 * (D_THROAT / D_PIPE).powi(2);
        let mut u = VectorField::from_fn("U", &geom, |_| [u_in, 0.0, 0.0]);
        u.set_bc(&geom, "xmin", Box::new(FixedValue(Profile::Uniform([u_in, 0.0, 0.0]))))
            .unwrap();
        u.set_bc(&geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        for p in ["ymin", "zmin", "zmax"] {
            u.set_bc(&geom, p, Box::new(Symmetry)).unwrap();
        }
        let mut p_rgh = ScalarField::uniform("p_rgh", &geom, p_out);
        p_rgh
            .set_bc(&geom, "xmax", Box::new(FixedValue::scalar(p_out)))
            .unwrap();
        let alpha = ScalarField::uniform("alpha", &geom, 1.0);
        let mut s = VofSettings::new([RHO_L, RHO_V], [1e-3, 1e-5]);
        s.n_correctors = 3;
        s.amg_pressure = true;
        s.cavitation = Some(Cavitation {
            liquid_phase: 1,
            p_sat: P_SAT,
            n0: 1e11,
            r_nucleus: 1e-5,
            f_vap: 1.0,
            f_cond: 1.0,
        });
        VofSolver::new(geom, u, p_rgh, alpha, s).unwrap()
    }
}

#[test]
#[ignore = "heavy record of ADR 1193 C3c: two steps of ADR 1192's venturi (about 2 min), run with RAYON_NUM_THREADS=4"]
fn c3c_venturi_cost_two_steps() {
    let mut s = venturi::solver(0.40);
    let mut capped = true;
    for _ in 0..2 {
        let t0 = Instant::now();
        let i = s.step(venturi::DT).unwrap();
        let wall = t0.elapsed().as_secs_f64();
        let mean = i.p_iters as f64 / s.cav_iters.max(1) as f64;
        capped &= i.p_iters == CAP * s.cav_iters;
        println!(
            "C3c step {}: wall {wall:.2} s, p_iters {}, cav_iters {}, mean iterations per pressure solve {mean:.1}, n_sub {}, alpha Courant {:.4e}, res_p {:.3e}, continuity {:.3e}, flow Courant {:.3}",
            i.step, i.p_iters, s.cav_iters, i.n_sub, i.alpha_courant, i.res_p, i.continuity, i.courant
        );
        assert!(s.p.iter().all(|p| p.is_finite()), "pressure not finite");
    }
    println!(
        "C3c threads {:?}: pressure solves capped at {CAP} at both steps: {capped}",
        std::env::var("RAYON_NUM_THREADS").ok()
    );
}

// ---------------------------------------------------------------- H: V2's phase-fraction Courant number

/// The host's Courant number `dt max_c (sum of outflow |phi_f|) / V_c` (vof.rs lines 170 to 191), with its argmax cell.
fn courant(g: &FvGeometry, phi: &[f64], dt: f64) -> (f64, usize) {
    let mesh = &g.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut out = vec![0.0; g.n_cells()];
    for f in 0..mesh.n_faces() {
        if g.empty[f] {
            continue;
        }
        if f < g.n_internal {
            if phi[f] >= 0.0 {
                out[own[f]] += phi[f];
            } else {
                out[nei[f]] -= phi[f];
            }
        } else if phi[f] > 0.0 {
            out[own[f]] += phi[f];
        }
    }
    let vol = mesh.cell_volumes();
    let (c, v) = (0..out.len())
        .map(|c| (c, out[c] / vol[c]))
        .fold((0, f64::NEG_INFINITY), |a, b| if b.1 > a.1 { b } else { a });
    (dt * v, c)
}

fn patch_of(g: &FvGeometry, f: usize) -> String {
    g.mesh
        .patches()
        .iter()
        .find(|p| p.faces().contains(&f))
        .map_or("internal".to_string(), |p| p.name.clone())
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): the largest outflow face is internal, Courant without the side planes 1.044 against 1"]
fn h_v2_courant_number_located_known_miss() {
    let g = geometry(W);
    let mut s = solver(&g, Flow::Pipe, Sides::Sym, |_| {});
    let dt = 0.01;
    let mut located: Option<(String, f64)> = None;
    for _ in 0..3 {
        let i = s.step(dt).unwrap();
        let (co, c) = courant(&g, &s.phi, dt);
        let host = s.transport.courant(&s.phi, dt);
        let rel = (co - host).abs() / host.abs().max(1e-300);
        println!(
            "H step {}: Courant of the new flux {co:.4e} (host {host:.4e}, relative {rel:.1e}, H0 limit 1e-12); alpha Courant of the step {:.4e}; p_iters {}, continuity {:.3e}",
            i.step, i.alpha_courant, i.p_iters, i.continuity
        );
        assert!(rel <= 1e-12, "H0 {rel:e}");
        if located.is_none() && co > 1.0 {
            let own = g.mesh.owner();
            let out = |f: usize| {
                if f < g.n_internal {
                    if own[f] == c {
                        s.phi[f].max(0.0)
                    } else {
                        (-s.phi[f]).max(0.0)
                    }
                } else {
                    s.phi[f].max(0.0)
                }
            };
            let f = *g
                .mesh
                .cell_faces(c)
                .iter()
                .max_by(|&&a, &&b| out(a).total_cmp(&out(b)))
                .unwrap();
            let mut phi = s.phi.clone();
            for f in side_faces(&g) {
                phi[f] = 0.0;
            }
            let (co_ns, _) = courant(&g, &phi, dt);
            let patch = patch_of(&g, f);
            let cc = g.mesh.cell_centres()[c];
            println!(
                "H1 step {}: cell {c} (x {:.4}, r {:.3e}), largest outflow face {f} on {patch} ({:.3e} m^3/s of the cell's outflow), Courant without the side planes {co_ns:.4e} (limit <= 1)",
                i.step,
                cc[0],
                r_axis(cc),
                out(f)
            );
            located = Some((patch, co_ns));
        }
    }
    let (patch, co_ns) = located.expect("H1: no step of W under P exceeds Courant 1");
    assert!(
        (patch == "zmin" || patch == "zmax") && co_ns <= 1.0,
        "H1 {patch} {co_ns}"
    );
}

#[test]
fn hn_aligned_quarter_wedge_pipe_flow_courant() {
    let g = geometry(QA);
    let mut s = solver(&g, Flow::Pipe, Sides::Sym, |_| {});
    let mut worst: f64 = 0.0;
    for _ in 0..3 {
        s.step(0.01).unwrap();
        let (co, _) = courant(&g, &s.phi, 0.01);
        println!("HN step: Courant {co:.4e} (limit <= 1)");
        worst = worst.max(co);
    }
    assert!(worst <= 1.0, "HN {worst}");
}

// ---------------------------------------------------------------- PE: pipe-flow errors (reported)

#[test]
fn pe_pipe_flow_errors() {
    for (name, m, sides) in [
        ("W", W, Sides::Sym),
        ("Qa", QA, Sides::Sym),
        ("Qr", QR, Sides::Sym),
        ("Sa", W, Sides::Exact),
    ] {
        let (s, infos) = run(m, Flow::Pipe, sides, |_| {});
        let co = infos.iter().map(|i| i.alpha_courant).fold(0.0, f64::max);
        let pit = infos.iter().map(|i| i.p_iters).max().unwrap();
        println!(
            "PE {name}: E(8) {:.4e}; largest alpha Courant {co:.4e}; largest p_iters {pit}; side leak L_s {:.4e}",
            pipe_error(&s),
            side_leak(&s, U_PIPE)
        );
    }
}

// ---------------------------------------------------------------- amendment 1: corrected rows (NaN-aware)

/// Largest value, infinite if any value is not finite.
fn nmax(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

fn uniform_errors_nan(s: &VofSolver) -> (f64, f64) {
    let du = nmax(s.u.values.iter().flat_map(|v| [v[0] - U_UNI, v[1], v[2]])) / U_UNI;
    let dp = nmax(s.p.iter().copied()) / (0.5 * RHO * U_UNI * U_UNI);
    (du, dp)
}

/// Pressure scale of the pipe flow, `8 mu U L / R^2` (amendment 1).
const DP_PIPE: f64 = 8.0 * MU_PIPE * U_PIPE * L / (R * R);

fn rotation_residual_nan(a: &VofSolver, b: &VofSolver, beta_deg: f64, u_scale: f64, p_scale: f64) -> (f64, f64) {
    let back = |v: [f64; 3]| rot(-beta_deg * PI / 180.0, v);
    let (ca, cb) = (a.geom.mesh.cell_centres(), b.geom.mesh.cell_centres());
    let dx = nmax((0..ca.len()).flat_map(|c| {
        let x = back(cb[c]);
        (0..3).map(move |k| x[k] - ca[c][k])
    }));
    assert!(dx <= 1e-12 * R, "cell centres do not correspond: {dx:e}");
    let du = nmax((0..ca.len()).flat_map(|c| {
        let v = back(b.u.values[c]);
        (0..3).map(move |k| v[k] - a.u.values[c][k])
    })) / u_scale;
    let dp = nmax(a.p.iter().zip(&b.p).map(|(x, y)| x - y)) / p_scale;
    (du, dp)
}

fn run_steps(
    m: Mesh,
    flow: Flow,
    sides: Sides,
    start_exact: bool,
    n: usize,
    tweak: impl FnOnce(&mut VofSettings),
) -> VofSolver {
    let mut s = solver_from(&geometry(m), flow, sides, start_exact, tweak);
    let dt = if flow == Flow::Uniform { 1e-3 } else { 0.01 };
    for _ in 0..n {
        s.step(dt).unwrap();
    }
    s
}

fn kept_row(row: &str, m: Mesh, sides: Sides, tweak: impl FnOnce(&mut VofSettings)) -> (f64, f64) {
    let s = run_steps(m, Flow::Uniform, sides, true, 20, tweak);
    let (du, dp) = uniform_errors_nan(&s);
    let met = du <= LIMIT && dp <= LIMIT;
    println!(
        "{row} (from the exact field, 20 steps): E_u {du:.4e}, E_p {dp:.4e} (limit each <= 1e-6): {}",
        if met { "met" } else { "MISSED" }
    );
    (du, dp)
}

#[test]
fn a0_box_and_wedge_long_from_rest() {
    let mut box_err = (f64::INFINITY, f64::INFINITY);
    for (name, m) in [("B", Mesh::Box), ("W", W)] {
        let mut s = solver(&geometry(m), Flow::Uniform, Sides::Sym, |_| {});
        for k in 1..=2000 {
            s.step(1e-3).unwrap();
            if k == 20 || k == 200 || k == 2000 {
                let (du, dp) = uniform_errors_nan(&s);
                println!("A0-{name} step {k}: E_u {du:.4e}, E_p {dp:.4e}");
                if name == "B" && k == 2000 {
                    box_err = (du, dp);
                }
            }
        }
    }
    println!("A0-B at step 2000: limit each <= 1e-6");
    assert!(box_err.0 <= LIMIT && box_err.1 <= LIMIT, "A0-B {box_err:?}");
}

#[test]
fn a1b_box_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-B", Mesh::Box, Sides::Sym, |_| {});
    assert!(du <= LIMIT && dp <= LIMIT, "A1-B {du:e} {dp:e}");
}

#[test]
fn a1sa_sliver_wedge_impermeable_sides_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-Sa", W, Sides::Exact, |_| {});
    assert!(du <= LIMIT && dp <= LIMIT, "A1-Sa {du:e} {dp:e}");
}

#[test]
fn a1sb_sliver_wedge_f_0_1_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-Sb", SB, Sides::Exact, |_| {});
    assert!(du <= LIMIT && dp <= LIMIT, "A1-Sb {du:e} {dp:e}");
}

#[test]
fn a1qa_aligned_quarter_wedge_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-Qa", QA, Sides::Sym, |_| {});
    assert!(du <= LIMIT && dp <= LIMIT, "A1-Qa {du:e} {dp:e}");
}

#[test]
fn a1qr_rotated_quarter_wedge_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-Qr", QR, Sides::Sym, |_| {});
    assert!(du <= LIMIT && dp <= LIMIT, "A1-Qr {du:e} {dp:e}");
}

#[test]
fn a1w_wedge_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-W", W, Sides::Sym, |_| {});
    assert!(du <= LIMIT && dp <= LIMIT, "A1-W {du:e} {dp:e}");
}

#[test]
fn a1wt_wedge_tightened_solver_keeps_uniform_flow() {
    let (du, dp) = kept_row("A1-Wt", W, Sides::Sym, |s| {
        s.pressure_solver.tol_rel = 1e-14;
        s.pressure_solver.tol_abs = 1e-300;
        s.pressure_solver.max_iter = 50000;
    });
    assert!(du <= LIMIT && dp <= LIMIT, "A1-Wt {du:e} {dp:e}");
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): D_u and D_p infinite (the Qr pipe flow is non-finite from step 65) against 1e-8"]
fn a2d_rotation_by_45_degrees_pipe_flow_known_miss() {
    let a = run_steps(QA, Flow::Pipe, Sides::Sym, true, 200, |_| {});
    let b = run_steps(QR, Flow::Pipe, Sides::Sym, true, 200, |_| {});
    let (du, dp) = rotation_residual_nan(&a, &b, -45.0, 2.0 * U_PIPE, DP_PIPE);
    println!("A2-d rotation residual Qr-Qa (P): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)");
    assert!(du <= ROT_LIMIT && dp <= ROT_LIMIT, "A2-d {du:e} {dp:e}");
}

#[test]
#[ignore = "known miss (ADR 1193 addendum 1): D_p 1.696e-8 (P) against 1e-8"]
fn a2e_rotation_by_90_degrees_keeps_the_solution_known_miss() {
    let mut worst: f64 = 0.0;
    for (flow, n, us, ps) in [
        (Flow::Uniform, 20, U_UNI, 0.5 * RHO * U_UNI * U_UNI),
        (Flow::Pipe, 200, 2.0 * U_PIPE, DP_PIPE),
    ] {
        let a = run_steps(QA, flow, Sides::Sym, false, n, |_| {});
        let b = run_steps(Q90, flow, Sides::Sym, false, n, |_| {});
        let (du, dp) = rotation_residual_nan(&a, &b, 90.0, us, ps);
        println!(
            "A2-e rotation residual Q90-Qa ({}): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)",
            if flow == Flow::Uniform { "U" } else { "P" }
        );
        worst = worst.max(du).max(dp);
    }
    assert!(worst <= ROT_LIMIT, "A2-e {worst:e}");
}

#[test]
fn a2pe_pipe_flow_errors_nan_aware() {
    for (name, m, sides) in [
        ("W", W, Sides::Sym),
        ("Qa", QA, Sides::Sym),
        ("Qr", QR, Sides::Sym),
        ("Sa", W, Sides::Exact),
    ] {
        let mut s = solver(&geometry(m), Flow::Pipe, sides, |_| {});
        let mut first_bad = None;
        for k in 1..=200 {
            s.step(0.01).unwrap();
            let finite =
                s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())) && s.p.iter().all(|p| p.is_finite());
            if first_bad.is_none() && !finite {
                first_bad = Some(k);
            }
        }
        let cc = s.geom.mesh.cell_centres();
        let e = nmax(
            (0..s.geom.n_cells())
                .filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07)
                .map(|c| (s.u.values[c][0] - prof(r_axis(cc[c]))) / (2.0 * U_PIPE)),
        );
        println!("A2-PE {name}: E(8) {e:.4e}; first non-finite step {first_bad:?}");
    }
}

#[test]
fn a3_v2_courant_growth() {
    for (name, sides) in [("W", Sides::Sym), ("Sa", Sides::Exact)] {
        let mut s = solver(&geometry(W), Flow::Pipe, sides, |_| {});
        let mut passed = None;
        let mut line = Vec::new();
        for k in 1..=10 {
            s.step(0.01).unwrap();
            let co = s.transport.courant(&s.phi, 0.01);
            line.push(format!("{co:.3e}"));
            if passed.is_none() && co >= 1541.0 {
                passed = Some(k);
            }
        }
        println!(
            "A3 {name}: Courant of the new flux, steps 1 to 10: {}; first step >= 1541: {passed:?}",
            line.join(", ")
        );
    }
}
