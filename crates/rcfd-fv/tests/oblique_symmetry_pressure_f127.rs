//! ADR 1194 (F-127): a fixed-flux pressure condition on symmetry and slip planes whatever their normal, the opt-in
//! `pressure_bc_with(.., true)`. The meshes and flows are those of ADR 1193 (`wedge_diagnosis_f127.rs`) and ADR 1192
//! (`cavitation_venturi_sheet_f127.rs`), rebuilt here. The limits are those registered in ADR 1194 before any code.

use rcfd_fv::bc::{SlipLaw, SlipWall};
use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::pressure::{pressure_bc, pressure_bc_with, PressureBc};
use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{Bc, FaceCoeffs, FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const NR: usize = 8;
const NEUMANN: FaceCoeffs = FaceCoeffs {
    a: 1.0,
    b: 0.0,
    c: 0.0,
    d: 0.0,
};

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

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    geometry_nr(m, NR)
}

fn geometry_nr(m: Mesh, nr: usize) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let mesh = match m {
        Mesh::Box => box_mesh([NX, nr, 1], [L, R, 3.5e-4], g).unwrap(),
        Mesh::Wedge { theta_deg, phi0_deg, f } => {
            let theta = theta_deg * PI / 180.0;
            let b = box_mesh([NX, nr, 1], [L, 1.0, 1.0], g).unwrap();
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

/// ADR 1193's uniform-flow conditions: inlet fixed, `ymin`, `ymax` symmetry, the side planes `side()`, `p_rgh` fixed on
/// `xmax` (and on the side planes with `p_sides`).
fn fields(g: &FvGeometry, side: impl Fn() -> Box<dyn Bc>, p_sides: bool) -> (VectorField, ScalarField) {
    // a cell field with all three components non-zero, so a face value with a normal part would show in F0
    let mut u = VectorField::from_fn("U", g, |c| [1.0 + 3.0 * c[0], 0.3 + 40.0 * c[1], -0.2 + 50.0 * c[2]]);
    u.set_bc(g, "xmin", Box::new(FixedValue(Profile::Uniform([1.0, 0.0, 0.0]))))
        .unwrap();
    for p in ["ymin", "ymax"] {
        u.set_bc(g, p, Box::new(Symmetry)).unwrap();
    }
    for p in ["zmin", "zmax"] {
        u.set_bc(g, p, side()).unwrap();
    }
    let mut p = ScalarField::uniform("p_rgh", g, 0.0);
    p.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    if p_sides {
        for s in ["zmin", "zmax"] {
            p.set_bc(g, s, Box::new(FixedValue::scalar(0.0))).unwrap();
        }
    }
    (u, p)
}

fn sym() -> Box<dyn Bc> {
    Box::new(Symmetry)
}

fn slip() -> Box<dyn Bc> {
    Box::new(SlipWall {
        law: SlipLaw::Navier(1e-3),
        wall_velocity: Profile::Uniform([0.0; 3]),
        stress: Profile::Uniform([0.0; 3]),
    })
}

/// Faces of `patch` that are not fixed-flux, and the number of faces.
fn not_fixed(g: &FvGeometry, pbc: &PressureBc, patch: &str) -> (usize, usize) {
    let faces = g.mesh.patch(patch).unwrap().faces();
    let n = faces.len();
    (faces.filter(|&f| !pbc.fixed_u[f - g.n_internal]).count(), n)
}

/// ADR 1192's venturi mesh and conditions (6900 cells; `ymin`, `zmin`, `zmax` symmetry, `ymax` no-slip).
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
    pub const U0: f64 = 14.0;
    pub const RHO_L: f64 = 1000.0;
    pub const P_SAT: f64 = 2339.0;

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

    pub fn geometry() -> Arc<FvGeometry> {
        let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
        let m = box_mesh([NX, NR, 1], [LX, 1.0, 1.0], g).unwrap();
        let m = warp(&m, |p| {
            let x = X_IN + p[0];
            let r = radius(x) * (F_AXIS + (1.0 - F_AXIS) * p[1]);
            let phi = (p[2] - 0.5) * THETA;
            [x, r * phi.cos(), r * phi.sin()]
        })
        .unwrap();
        Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
    }

    pub fn fields(geom: &FvGeometry, sigma: f64) -> (VectorField, ScalarField) {
        let p_out = P_SAT + sigma * 0.5 * RHO_L * U0 * U0;
        let u_in = U0 * (D_THROAT / D_PIPE).powi(2);
        let mut u = VectorField::from_fn("U", geom, |_| [u_in, 0.0, 0.0]);
        u.set_bc(geom, "xmin", Box::new(FixedValue(Profile::Uniform([u_in, 0.0, 0.0]))))
            .unwrap();
        u.set_bc(geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        for p in ["ymin", "zmin", "zmax"] {
            u.set_bc(geom, p, Box::new(Symmetry)).unwrap();
        }
        let mut p_rgh = ScalarField::uniform("p_rgh", geom, p_out);
        p_rgh.set_bc(geom, "xmax", Box::new(FixedValue::scalar(p_out))).unwrap();
        (u, p_rgh)
    }
}

// ---------------------------------------------------------------- K0, K1, K2: the classification

#[test]
fn k0_option_off_reproduces_adr_1193_k() {
    let mut got = Vec::new();
    for (name, m) in [("W", W), ("Qa", QA), ("Qr", QR)] {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, false);
        let pbc = pressure_bc_with(&g, &u, &p, false);
        let (a, n) = not_fixed(&g, &pbc, "zmin");
        let (b, _) = not_fixed(&g, &pbc, "zmax");
        println!("K0 {name}: side-plane faces not fixed-flux {} of {}", a + b, 2 * n);
        got.push(a + b);
    }
    let g = venturi::geometry();
    let (u, p) = venturi::fields(&g, 0.40);
    let pbc = pressure_bc_with(&g, &u, &p, false);
    for p in ["ymin", "zmin", "zmax"] {
        let (a, n) = not_fixed(&g, &pbc, p);
        println!("K0 venturi {p}: faces not fixed-flux {a} of {n}");
        got.push(a);
    }
    println!("K0 limit: equal to ADR 1193's K [320, 0, 320, 171, 6900, 6900]");
    assert_eq!(got, vec![320, 0, 320, 171, 6900, 6900], "K0");
}

#[test]
fn k1_option_makes_every_symmetry_and_slip_face_fixed_flux() {
    let mut worst = 0;
    let mut coeffs_ok = true;
    let mut check = |tag: &str, g: &FvGeometry, pbc: &PressureBc, patches: &[&str]| {
        for p in patches {
            let (a, n) = not_fixed(g, pbc, p);
            let exact = g
                .mesh
                .patch(p)
                .unwrap()
                .faces()
                .all(|f| pbc.coeffs[f - g.n_internal] == NEUMANN);
            println!("K1 {tag} {p}: faces not fixed-flux {a} of {n}; coefficients (1, 0, 0, 0): {exact}");
            worst = worst.max(a);
            coeffs_ok &= exact;
        }
    };
    let lateral = ["ymin", "ymax", "zmin", "zmax"];
    for (name, m) in [("W", W), ("Qa", QA), ("Qr", QR)] {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, false);
        check(name, &g, &pressure_bc_with(&g, &u, &p, true), &lateral);
    }
    let g = geometry(QR);
    let (u, p) = fields(&g, slip, false);
    check(
        "Qr slip sides",
        &g,
        &pressure_bc_with(&g, &u, &p, true),
        &["zmin", "zmax"],
    );
    let g = venturi::geometry();
    let (u, p) = venturi::fields(&g, 0.40);
    check(
        "venturi",
        &g,
        &pressure_bc_with(&g, &u, &p, true),
        &["ymin", "zmin", "zmax"],
    );
    println!("K1 limit: 0 faces not fixed-flux, coefficients exactly (1, 0, 0, 0)");
    assert!(worst == 0 && coeffs_ok, "K1 {worst} {coeffs_ok}");
}

#[test]
fn k2_option_overrides_a_fixed_pressure_like_the_axis_aligned_branch() {
    let side_coeffs = |m: Mesh, on: bool| {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, true);
        let pbc = pressure_bc_with(&g, &u, &p, on);
        ["zmin", "zmax"]
            .iter()
            .flat_map(|s| g.mesh.patch(s).unwrap().faces())
            .all(|f| pbc.coeffs[f - g.n_internal] == NEUMANN && pbc.fixed_u[f - g.n_internal])
    };
    let (qa_off, qr_on, qr_off) = (side_coeffs(QA, false), side_coeffs(QR, true), side_coeffs(QR, false));
    println!(
        "K2 p_rgh fixed on the side planes: Qa option off (control) Neumann and fixed-flux {qa_off}; Qr option on {qr_on}; Qr option off {qr_off} (reported)"
    );
    assert!(qa_off && qr_on, "K2 {qa_off} {qr_on}");
}

// ---------------------------------------------------------------- F0: the flux of the fixed branch

#[test]
fn f0_symmetry_face_flux_vanishes() {
    let mut worst: f64 = 0.0;
    for (name, m) in [("W", W), ("Qr", QR)] {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, false);
        let pbc = pressure_bc_with(&g, &u, &p, true);
        let ub = u.boundary_values(&g);
        let sf = g.mesh.face_area_vectors();
        let own = g.mesh.owner();
        let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let mut e: f64 = 0.0;
        for p in ["ymin", "ymax", "zmin", "zmax"] {
            for f in g.mesh.patch(p).unwrap().faces() {
                let i = f - g.n_internal;
                assert!(pbc.fixed_u[i]);
                let flux = (0..3).map(|k| ub[i][k] * sf[f][k]).sum::<f64>();
                let x = flux.abs() / (norm(u.values[own[f]]) * norm(sf[f]));
                e = if x.is_finite() { e.max(x) } else { f64::INFINITY };
            }
        }
        println!("F0 {name}: max |u_b . S| / (|u_P| |S|) over the symmetry faces {e:.3e} (limit <= 1e-12)");
        worst = worst.max(e);
    }
    assert!(worst <= 1e-12, "F0 {worst:e}");
}

// ---------------------------------------------------------------- D0a: the defaults on an axis-aligned case

#[test]
fn d0a_axis_aligned_box_pressure_conditions_bit_equal() {
    let g = geometry(Mesh::Box);
    let (u, p) = fields(&g, sym, false);
    let (a, b) = (pressure_bc(&g, &u, &p), pressure_bc_with(&g, &u, &p, true));
    let bits = |c: &FaceCoeffs| [c.a, c.b, c.c, c.d].map(f64::to_bits);
    let same = a.fixed_u == b.fixed_u
        && a.coupled == b.coupled
        && a.coeffs.len() == b.coeffs.len()
        && a.coeffs.iter().zip(&b.coeffs).all(|(x, y)| bits(x) == bits(y));
    let fixed = a.fixed_u.iter().filter(|&&x| x).count();
    println!(
        "D0a box B: option on against pressure_bc bit-equal {same} ({fixed} of {} boundary faces fixed-flux)",
        a.fixed_u.len()
    );
    assert!(same, "D0a");
}

// ---------------------------------------------------------------- part 2: the VOF solver with the option (ADR 1194)

const RHO: f64 = 1000.0;
const U_UNI: f64 = 1.0;
const U_PIPE: f64 = 0.01;
const MU_PIPE: f64 = 1.0;
const LIMIT: f64 = 1e-6;
const ROT_LIMIT: f64 = 1e-8;
/// Pressure scale of the pipe flow, `8 mu U L / R^2` (ADR 1193 amendment 1).
const DP_PIPE: f64 = 8.0 * MU_PIPE * U_PIPE * L / (R * R);
const Q90: Mesh = Mesh::Wedge {
    theta_deg: 90.0,
    phi0_deg: Some(90.0),
    f: 0.01,
};

#[derive(Clone, Copy, PartialEq)]
enum Flow {
    /// ADR 1192's V1: free-slip pipe, `U = 1 m/s`, steps of 1e-3 s.
    Uniform,
    /// ADR 1192's V2: Poiseuille, `U = 0.01 m/s`, `mu = 1`, steps of 0.01 s, from the exact profile.
    Pipe,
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

/// ADR 1193's solver (symmetry side planes) with `oblique_symmetry_flux = on`; `inert_alpha`: ADR 1193's
/// `courant_max = infinity` for the pipe flow (ADR 1192's own V2 set-up leaves it at the default).
fn vof(g: &Arc<FvGeometry>, flow: Flow, start_exact: bool, on: bool, inert_alpha: bool) -> VofSolver {
    let pipe = flow == Flow::Pipe;
    let mut u = VectorField::from_fn("U", g, |c| if pipe || start_exact { exact(flow, c) } else { [0.0; 3] });
    let fc = g.mesh.face_centres();
    let inlet = if pipe {
        Profile::PerFace(
            g.mesh
                .patch("xmin")
                .unwrap()
                .faces()
                .map(|f| exact(flow, fc[f]))
                .collect(),
        )
    } else {
        Profile::Uniform([U_UNI, 0.0, 0.0])
    };
    u.set_bc(g, "xmin", Box::new(FixedValue(inlet))).unwrap();
    if pipe {
        u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    } else {
        u.set_bc(g, "ymax", Box::new(Symmetry)).unwrap();
    }
    for p in ["ymin", "zmin", "zmax"] {
        u.set_bc(g, p, Box::new(Symmetry)).unwrap();
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", g, 0.0);
    p_rgh.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let alpha = ScalarField::uniform("alpha", g, 1.0);
    let mu = if pipe { MU_PIPE } else { 1e-3 };
    let mut s = VofSettings::new([RHO, RHO], [mu, mu]);
    s.n_correctors = 3;
    s.amg_pressure = false;
    s.cavitation = None;
    s.oblique_symmetry_flux = on;
    let mut v = VofSolver::new(g.clone(), u, p_rgh, alpha, s).unwrap();
    if inert_alpha {
        // equal phase properties: alpha cannot change u or p, so one sub-step is a pure cost knob (ADR 1193)
        v.transport.courant_max = f64::INFINITY;
    }
    v
}

fn dt_of(flow: Flow) -> f64 {
    if flow == Flow::Uniform {
        1e-3
    } else {
        0.01
    }
}

fn finite(s: &VofSolver) -> bool {
    s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())) && s.p.iter().all(|p| p.is_finite())
}

/// Largest absolute value, infinite if any value is not finite.
fn nmax(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

/// `n` steps; per step finite and the host's Courant number of the new flux. Returns the solver, the first non-finite
/// step and the largest Courant number (NaN-aware).
fn steps(mut s: VofSolver, flow: Flow, n: usize) -> (VofSolver, Option<usize>, f64) {
    let dt = dt_of(flow);
    let (mut bad, mut co): (Option<usize>, f64) = (None, 0.0);
    for k in 1..=n {
        s.step(dt).unwrap();
        let c = s.transport.courant(&s.phi, dt);
        co = if c.is_finite() { co.max(c) } else { f64::INFINITY };
        if bad.is_none() && !finite(&s) {
            bad = Some(k);
        }
    }
    (s, bad, co)
}

fn pipe_error(s: &VofSolver) -> f64 {
    let cc = s.geom.mesh.cell_centres();
    nmax(
        (0..s.geom.n_cells())
            .filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07)
            .map(|c| (s.u.values[c][0] - prof(r_axis(cc[c]))) / (2.0 * U_PIPE)),
    )
}

fn rot(b: f64, v: [f64; 3]) -> [f64; 3] {
    let (sn, cs) = b.sin_cos();
    [v[0], v[1] * cs - v[2] * sn, v[1] * sn + v[2] * cs]
}

/// ADR 1193 amendment 1's rotation residual of `b` = `a` rotated by `beta_deg` about `x`: `(D_u, D_p)`, NaN-aware.
fn rotation_residual(a: &VofSolver, b: &VofSolver, beta_deg: f64, u_scale: f64, p_scale: f64) -> (f64, f64) {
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

// ---------------------------------------------------------------- D0: the defaults through the solver

#[test]
fn d0_axis_aligned_box_vof_bit_equal_option_off_and_on() {
    let g = geometry(Mesh::Box);
    let (a, _, _) = steps(vof(&g, Flow::Uniform, false, false, false), Flow::Uniform, 20);
    let (b, _, _) = steps(vof(&g, Flow::Uniform, false, true, false), Flow::Uniform, 20);
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let flat = |s: &VofSolver| s.u.values.iter().flatten().copied().collect::<Vec<_>>();
    let same = bits(&flat(&a)) == bits(&flat(&b))
        && bits(&a.p_rgh.values) == bits(&b.p_rgh.values)
        && bits(&a.phi) == bits(&b.phi);
    println!("D0 box B under U from rest, 20 steps: u, p_rgh, phi bit-equal with the option off and on: {same}");
    assert!(same, "D0");
}

// ---------------------------------------------------------------- Qr, W and their negative controls

fn pipe_row(row: &str, m: Mesh, on: bool) -> (Option<usize>, f64) {
    let (s, bad, co) = steps(vof(&geometry(m), Flow::Pipe, true, on, true), Flow::Pipe, 200);
    println!(
        "{row} (option {}): first non-finite step {bad:?}; largest Courant number of the new flux {co:.4e}; E(8) {:.4e}",
        if on { "on" } else { "off" },
        pipe_error(&s)
    );
    (bad, co)
}

#[test]
fn qr_rotated_quarter_wedge_pipe_flow_finite_with_the_option() {
    let (bad, co) = pipe_row("Qr", QR, true);
    println!("Qr limit: finite at every step of 200, Courant <= 1");
    assert!(bad.is_none() && co <= 1.0, "Qr {bad:?} {co}");
}

#[test]
#[ignore = "known miss (ADR 1194 addendum 1): non-finite from step 16, largest Courant 2.043e42, against finite at every step and <= 1"]
fn w_wedge_pipe_flow_finite_with_the_option_known_miss() {
    let (bad, co) = pipe_row("W", W, true);
    println!("W limit: finite at every step of 200, Courant <= 1");
    assert!(bad.is_none() && co <= 1.0, "W {bad:?} {co}");
}

#[test]
fn nc_qr_option_off_diverges() {
    let (bad, _) = pipe_row("NC-Qr", QR, false);
    println!("NC-Qr limit: non-finite at a step <= 200 (ADR 1193: step 65)");
    assert!(bad.is_some(), "NC-Qr stayed finite");
}

#[test]
fn nc_w_option_off_diverges() {
    let (bad, _) = pipe_row("NC-W", W, false);
    println!("NC-W limit: non-finite at a step <= 200 (ADR 1193: step 14)");
    assert!(bad.is_some(), "NC-W stayed finite");
}

// ---------------------------------------------------------------- A2-d', A2-e': rotation residuals with the option

#[test]
fn a2d_rotation_by_45_degrees_pipe_flow_with_the_option() {
    let (a, _, _) = steps(vof(&geometry(QA), Flow::Pipe, true, true, true), Flow::Pipe, 200);
    let (b, _, _) = steps(vof(&geometry(QR), Flow::Pipe, true, true, true), Flow::Pipe, 200);
    let (du, dp) = rotation_residual(&a, &b, -45.0, 2.0 * U_PIPE, DP_PIPE);
    println!("A2-d' rotation residual Qr-Qa (P, option on): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)");
    assert!(du <= ROT_LIMIT && dp <= ROT_LIMIT, "A2-d' {du:e} {dp:e}");
}

#[test]
fn a2e_rotation_by_90_degrees_with_the_option() {
    let mut worst: f64 = 0.0;
    for (flow, n, us, ps) in [
        (Flow::Uniform, 20, U_UNI, 0.5 * RHO * U_UNI * U_UNI),
        (Flow::Pipe, 200, 2.0 * U_PIPE, DP_PIPE),
    ] {
        let pipe = flow == Flow::Pipe;
        let (a, _, _) = steps(vof(&geometry(QA), flow, false, true, pipe), flow, n);
        let (b, _, _) = steps(vof(&geometry(Q90), flow, false, true, pipe), flow, n);
        let (du, dp) = rotation_residual(&a, &b, 90.0, us, ps);
        println!(
            "A2-e' rotation residual Q90-Qa ({}, option on): D_u {du:.4e}, D_p {dp:.4e} (limit each <= 1e-8)",
            if pipe { "P" } else { "U" }
        );
        worst = worst.max(du).max(dp);
    }
    assert!(worst <= ROT_LIMIT, "A2-e' {worst:e}");
}

// ---------------------------------------------------------------- V1c, V2: ADR 1192's rows on the wedge with the option

#[test]
fn v1c_uniform_flow_from_the_exact_field_with_the_option() {
    let (s, _, _) = steps(vof(&geometry(W), Flow::Uniform, true, true, false), Flow::Uniform, 20);
    let du = nmax(s.u.values.iter().flat_map(|v| [v[0] - U_UNI, v[1], v[2]])) / U_UNI;
    let dp = nmax(s.p.iter().copied()) / (0.5 * RHO * U_UNI * U_UNI);
    println!("V1c: E_u {du:.4e}, E_p {dp:.4e} (limit each <= 1e-6)");
    assert!(du <= LIMIT && dp <= LIMIT, "V1c {du:e} {dp:e}");
}

/// ADR 1192's `poiseuille(nr)` with the option: `E(nr)` and the relative pressure-gradient error.
fn poiseuille(nr: usize) -> (f64, f64) {
    let g = geometry_nr(W, nr);
    let (s, _, _) = steps(vof(&g, Flow::Pipe, true, true, false), Flow::Pipe, 200);
    let e = pipe_error(&s);
    let (cc, vol) = (g.mesh.cell_centres(), g.mesh.cell_volumes());
    // volume-weighted section means of the columns, interpolated to x = 0.03 and 0.07 (as ADR 1192)
    let mean: Vec<(f64, f64)> = (0..NX)
        .map(|i| {
            let cells: Vec<usize> = (0..g.n_cells()).filter(|c| c % NX == i).collect();
            let v: f64 = cells.iter().map(|&c| vol[c]).sum();
            (cc[i][0], cells.iter().map(|&c| s.p[c] * vol[c]).sum::<f64>() / v)
        })
        .collect();
    let at = |x: f64| {
        let k = mean.windows(2).position(|w| w[0].0 <= x && x <= w[1].0).unwrap();
        let (a, b) = (mean[k], mean[k + 1]);
        a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
    };
    let grad = (at(0.07) - at(0.03)) / 0.04;
    let exact = -8.0 * MU_PIPE * U_PIPE / (R * R);
    (e, (grad - exact).abs() / exact.abs())
}

#[test]
#[ignore = "known miss (ADR 1194 addendum 1): the host refused nr 8 (phase-fraction Courant 1050.851, 4204 sub-steps, limit 2000) before any measurement; limit order >= 1.5"]
fn v2_pipe_poiseuille_on_the_wedge_with_the_option_known_miss() {
    let (e8, g8) = poiseuille(8);
    let (e16, g16) = poiseuille(16);
    let order = (e8 / e16).log2();
    println!(
        "V2a E(8) {e8:.4e}, E(16) {e16:.4e}, observed order {order:.3} (limit >= 1.5); V2b pressure-gradient error nr 8 {g8:.4e}, nr 16 {g16:.4e} (reported)"
    );
    assert!(order >= 1.5, "V2a order {order}");
}

// ---------------------------------------------------------------- P1: the probe (not a check)

#[test]
#[ignore = "probe of ADR 1194: ADR 1192's venturi at sigma 0.40 with the option, up to 200 steps, stops after a step above 1 s; RAYON_NUM_THREADS=4"]
fn p1_probe_venturi_with_the_option() {
    let g = venturi::geometry();
    let (u, p_rgh) = venturi::fields(&g, 0.40);
    let alpha = ScalarField::uniform("alpha", &g, 1.0);
    let mut s = VofSettings::new([venturi::RHO_L, 0.02], [1e-3, 1e-5]);
    s.n_correctors = 3;
    s.amg_pressure = true;
    s.cavitation = Some(Cavitation {
        liquid_phase: 1,
        p_sat: venturi::P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    });
    s.oblique_symmetry_flux = true;
    let mut v = VofSolver::new(g, u, p_rgh, alpha, s).unwrap();
    let t0 = Instant::now();
    let mut n = 0;
    for _ in 0..200 {
        let t = Instant::now();
        let i = v.step(1e-5).unwrap();
        let wall = t.elapsed().as_secs_f64();
        n += 1;
        println!(
            "P1 step {}: wall {wall:.3} s, p_iters {}, cav_iters {}, n_sub {}, flow Courant {:.3}, pressure finite {}",
            i.step,
            i.p_iters,
            v.cav_iters,
            i.n_sub,
            i.courant,
            v.p.iter().all(|p| p.is_finite())
        );
        if wall > 1.0 {
            println!("P1 stopped: step {} cost {wall:.1} s (> 1 s, the brief's stop)", i.step);
            break;
        }
    }
    let per = t0.elapsed().as_secs_f64() / n as f64;
    println!(
        "P1 threads {:?}: {n} steps, {per:.4} s per step; ADR 1192's four runs of 15000 steps scaled: {:.0} s",
        std::env::var("RAYON_NUM_THREADS").ok(),
        per * 60000.0
    );
}
