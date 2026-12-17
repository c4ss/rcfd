//! ADR 1196 (F-127): the opt-in per-component pressure coupling `VofSettings::per_component_rau` (`rAU_k = V/a_kk`, face
//! coefficient `sum_k n_k^2 interp(V/a_kk)`). Set-ups of ADR 1195 (the wedge pipe flow P), ADR 1194 (V2 and the venturi
//! probe) and ADR 0049 (the dam break), rebuilt here. The limits are those registered in ADR 1196 before any code.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::vof::{indicator_fraction, VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_2d, box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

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

/// Centred wedge of angle `theta_deg` with `nr` radial cells, ADR 1193's builder (`phi = (s_z - 1/2) theta`, `f = 0.01`).
fn wedge_mesh(theta_deg: f64, nr: usize) -> Mesh {
    let theta = theta_deg * PI / 180.0;
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let b = box_mesh([NX, nr, 1], [L, 1.0, 1.0], g).unwrap();
    warp(&b, |p| {
        let r = R * (F_AXIS + (1.0 - F_AXIS) * p[1]);
        let phi = (p[2] - 0.5) * theta;
        [p[0], r * phi.cos(), r * phi.sin()]
    })
    .unwrap()
}

fn geom(m: Mesh) -> Arc<FvGeometry> {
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

/// ADR 1195's set-up P (pipe flow, symmetry axis strip and side planes, `oblique_symmetry_flux = true`) with
/// `per_component_rau = on`; `inert` sets ADR 1193's `courant_max = infinity` (ADR 1194's V2 leaves the default).
fn vof(g: &Arc<FvGeometry>, on: bool, inert: bool) -> VofSolver {
    let mut u = VectorField::from_fn("U", g, |c| [prof(r_axis(c)), 0.0, 0.0]);
    u.set_bc(g, "xmin", Box::new(FixedValue(exact_on(g, "xmin")))).unwrap();
    u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    for p in ["ymin", "zmin", "zmax"] {
        u.set_bc(g, p, Box::new(Symmetry)).unwrap();
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", g, 0.0);
    p_rgh.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let alpha = ScalarField::uniform("alpha", g, 1.0);
    let mut s = VofSettings::new([RHO, RHO], [MU, MU]);
    s.n_correctors = 3;
    s.amg_pressure = false;
    s.cavitation = None;
    s.oblique_symmetry_flux = true;
    s.per_component_rau = on;
    let mut v = VofSolver::new(g.clone(), u, p_rgh, alpha, s).unwrap();
    if inert {
        // equal phase properties: alpha cannot change u or p, so one sub-step is a pure cost knob (ADR 1193)
        v.transport.courant_max = f64::INFINITY;
    }
    v
}

fn finite(s: &VofSolver) -> bool {
    s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())) && s.p.iter().all(|p| p.is_finite())
}

/// `n` steps of `DT`: the solver, the first non-finite step and the largest host Courant number of the new flux.
fn run(mut s: VofSolver, n: usize) -> (VofSolver, Option<usize>, f64) {
    let (mut bad, mut co): (Option<usize>, f64) = (None, 0.0);
    for k in 1..=n {
        s.step(DT).unwrap();
        let c = s.transport.courant(&s.phi, DT);
        co = if c.is_finite() { co.max(c) } else { f64::INFINITY };
        if bad.is_none() && !finite(&s) {
            bad = Some(k);
        }
    }
    (s, bad, co)
}

/// `E(nr)` of ADR 1192: `max |u_x - 2U (1 - r^2/R^2)| / (2U)` over `0.03 <= x <= 0.07`.
fn pipe_error(g: &FvGeometry, u: &[[f64; 3]]) -> f64 {
    let cc = g.mesh.cell_centres();
    nmax(
        (0..g.n_cells())
            .filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07)
            .map(|c| (u[c][0] - prof(r_axis(cc[c]))) / (2.0 * U_PIPE)),
    )
}

fn w_row(row: &str, theta: f64, on: bool) -> (Option<usize>, f64) {
    let g = geom(wedge_mesh(theta, NR));
    let (s, bad, co) = run(vof(&g, on, true), N_STEPS);
    let met = bad.is_none() && co <= 1.0;
    println!(
        "{row} (per_component_rau {}): first non-finite step {bad:?}; largest Courant number of the new flux {co:.4e}; E(8) {:.4e}; W limit (finite, Courant <= 1): {}",
        if on { "on" } else { "off" },
        pipe_error(&g, &s.u.values),
        if met { "met" } else { "MISSED" }
    );
    (bad, co)
}

/// `x` and `y` equal at 4 significant digits.
fn digits4(x: f64, y: f64) -> bool {
    format!("{x:.3e}") == format!("{y:.3e}")
}

// ---------------------------------------------------------------- D0-on: ADR 0049's dam break, option off and on

fn dam(on: bool) -> VofSolver {
    const A: f64 = 0.05715;
    let mesh = Arc::new(box_2d(120, 40, 12.0 * A, 4.0 * A, false, false).unwrap());
    let geom = Arc::new(FvGeometry::new(mesh).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for p in ["xmin", "xmax", "ymin", "ymax"] {
        u.set_bc(&geom, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let p_rgh = ScalarField::uniform("p_rgh", &geom, 0.0);
    let mut alpha = ScalarField::uniform("alpha", &geom, 0.0);
    alpha.values = indicator_fraction(&geom, 10, |x| x[0] <= A && x[1] <= 2.0 * A);
    let mut s = VofSettings::new([1000.0, 1.0], [1e-3, 1.8e-5]);
    s.gravity = [0.0, -9.81, 0.0];
    s.n_correctors = 3;
    s.per_component_rau = on;
    VofSolver::new(geom, u, p_rgh, alpha, s).unwrap()
}

#[test]
fn d0_dam_break_option_off_and_on_equal() {
    let (mut a, mut b) = (dam(false), dam(true));
    for _ in 0..50 {
        a.step(1.5e-3).unwrap();
        b.step(1.5e-3).unwrap();
    }
    let vals = |s: &VofSolver| -> Vec<f64> {
        let mut v: Vec<f64> = s.u.values.iter().flatten().copied().collect();
        v.extend(&s.p_rgh.values);
        v.extend(&s.p);
        v.extend(&s.phi);
        v.extend(&s.transport.alpha.values);
        v
    };
    let (va, vb) = (vals(&a), vals(&b));
    let equal = va.len() == vb.len() && va.iter().zip(&vb).all(|(x, y)| x == y);
    let bits = va.iter().zip(&vb).all(|(x, y)| x.to_bits() == y.to_bits());
    let diff = nmax(va.iter().zip(&vb).map(|(x, y)| x - y));
    println!(
        "D0-on dam break, 50 steps: u, p_rgh, p, phi, alpha equal (IEEE ==) {equal}; bits equal {bits}; largest difference {diff:e} ({} values)",
        va.len()
    );
    assert!(equal, "D0-on {diff:e}");
}

// ---------------------------------------------------------------- negative controls: the option off (ADR 1195 A2, A10)

#[test]
fn nc_w2_option_off_reproduces_adr_1195() {
    let (bad, co) = w_row("NC-W2", 2.0, false);
    println!("NC-W2 limit: step 16 and Courant 2.043e42 at 4 digits (ADR 1195 A2)");
    assert!(bad == Some(16) && digits4(co, 2.043e42), "NC-W2 {bad:?} {co:e}");
}

#[test]
fn nc_w10_option_off_reproduces_adr_1195() {
    let (bad, co) = w_row("NC-W10", 10.0, false);
    println!("NC-W10 limit: step 39 and Courant 2.157e36 at 4 digits (ADR 1195 A10)");
    assert!(bad == Some(39) && digits4(co, 2.157e36), "NC-W10 {bad:?} {co:e}");
}

// ---------------------------------------------------------------- W2, W10: the W limit with the option

#[test]
fn w2_two_degree_wedge_meets_the_w_limit_with_per_component_rau() {
    let (bad, co) = w_row("W2", 2.0, true);
    assert!(bad.is_none() && co <= 1.0, "W2 {bad:?} {co}");
}

#[test]
fn w10_ten_degree_wedge_meets_the_w_limit_with_per_component_rau() {
    let (bad, co) = w_row("W10", 10.0, true);
    assert!(bad.is_none() && co <= 1.0, "W10 {bad:?} {co}");
}

// ---------------------------------------------------------------- V2a, V2b: ADR 1194's poiseuille(nr) with the option

/// `E(nr)` and the relative pressure-gradient error against `-8 mu U/R^2`, as ADR 1194's `poiseuille`.
fn poiseuille(nr: usize) -> (f64, f64) {
    let g = geom(wedge_mesh(2.0, nr));
    let (s, bad, co) = run(vof(&g, true, false), N_STEPS);
    println!("V2 nr {nr}: first non-finite step {bad:?}; largest Courant number {co:.4e}");
    let e = pipe_error(&g, &s.u.values);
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
    let exact = -8.0 * MU * U_PIPE / (R * R);
    (e, (grad - exact).abs() / exact.abs())
}

#[test]
#[ignore = "known miss (ADR 1196 addendum 1): nr 8 finite (Courant 4.056e-2), nr 16 refused by the host (phase-fraction Courant 716.539, 2867 sub-steps, limit 2000) before any measurement; limit order >= 1.5"]
fn v2_pipe_poiseuille_order_with_per_component_rau_known_miss() {
    let (e8, g8) = poiseuille(8);
    let (e16, g16) = poiseuille(16);
    let order = (e8 / e16).log2();
    println!(
        "V2a E(8) {e8:.4e}, E(16) {e16:.4e}, observed order {order:.3} (limit >= 1.5); V2b pressure-gradient error nr 8 {g8:.4e}, nr 16 {g16:.4e} (reported)"
    );
    assert!(order >= 1.5, "V2a order {order}");
}

// ---------------------------------------------------------------- C: cyclic sides on the single-phase PISO solver

#[test]
fn c_cyclic_sides_single_phase_reported() {
    let mut m = wedge_mesh(2.0, NR);
    m.set_periodic_rotation("zmin", "zmax", [0.0; 3], [1.0, 0.0, 0.0], 2.0 * PI / 180.0)
        .unwrap();
    let g = geom(m);
    let mut u = VectorField::from_fn("U", &g, |c| [prof(r_axis(c)), 0.0, 0.0]);
    u.set_bc(&g, "xmin", Box::new(FixedValue(exact_on(&g, "xmin"))))
        .unwrap();
    u.set_bc(&g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&g, "ymin", Box::new(Symmetry)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSolver::new(g.clone(), u, p, PimpleSettings::piso(MU / RHO));
    let (mut bad, mut co, mut tripped): (Option<usize>, f64, Option<usize>) = (None, 0.0, None);
    for k in 1..=N_STEPS {
        let i = s.step(DT);
        co = if i.courant.is_finite() {
            co.max(i.courant)
        } else {
            f64::INFINITY
        };
        let fin =
            s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())) && s.p.values.iter().all(|x| x.is_finite());
        if bad.is_none() && !fin {
            bad = Some(k);
        }
        if tripped.is_none() && s.diverged.is_some() {
            tripped = Some(k);
        }
    }
    println!(
        "C cyclic sides (PISO, averaged diagonal): first non-finite step {bad:?}; divergence guard tripped at {tripped:?}; largest Courant number {co:.4e}; E(8) {:.4e} (reported)",
        pipe_error(&g, &s.u.values)
    );
}

// ---------------------------------------------------------------- P1: the probe (not a check)

mod venturi {
    use super::*;

    const D_PIPE: f64 = 0.05;
    const D_THROAT: f64 = 0.0166;
    const X_IN: f64 = -0.075;
    const LX: f64 = 0.345;
    const NX: usize = 345;
    const NR: usize = 20;
    const THETA: f64 = 2.0 * PI / 180.0;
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

#[test]
#[ignore = "probe of ADR 1196: ADR 1192's venturi at sigma 0.40 with both options, up to 200 steps, stops after a step above 1 s; RAYON_NUM_THREADS=4"]
fn p1_probe_venturi_with_per_component_rau() {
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
    s.per_component_rau = true;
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
