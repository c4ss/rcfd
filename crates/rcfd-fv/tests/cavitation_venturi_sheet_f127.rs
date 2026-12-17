//! ADR 1192 (F-127 part B): sheet-cavity length against the cavitation number in an axisymmetric venturi, compared with
//! J18 = S. Jahangir, W. Hogendoorn, C. Poelma, Int. J. Multiphase Flow 106 (2018) 34-45 (Fig. 8). The model is a thin
//! wedge (one cell in the azimuth, symmetry planes on its sides) on the laminar VOF host with ADR 0056's Schnerr-Sauer
//! cavitation. The limits are those registered in ADR 1192 before any code; none is changed after a run.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

/// Wedge angle (2 degrees) and the inner radius of the axis strip as a fraction of the local radius.
const THETA: f64 = 2.0 * PI / 180.0;
const F_AXIS: f64 = 0.01;

// The venturi of J18 Fig. 1: D = 5 cm, d = 1.66 cm, half-angles 18 and 8 degrees.
const D_PIPE: f64 = 0.05;
const D_THROAT: f64 = 0.0166;
const X_IN: f64 = -0.075;
const LX: f64 = 0.345;
const NX: usize = 345;
const NR: usize = 20;
const U0: f64 = 14.0;
const RHO_L: f64 = 1000.0;
const RHO_V: f64 = 0.02;
const P_SAT: f64 = 2339.0;
const DT: f64 = 1e-5;
const N_STEPS: usize = 15000;
const SAMPLE_EVERY: usize = 10;
const T_SPIN: f64 = 0.03;
const THRESHOLD: f64 = 0.2;
const MIN_DETACHMENTS: usize = 5;

/// Wedge of `nx` x `nr` x 1 cells over `x_in <= x <= x_in + lx` with the wall radius `radius(x)`.
fn wedge(nx: usize, nr: usize, x_in: f64, lx: f64, radius: impl Fn(f64) -> f64) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let m = box_mesh([nx, nr, 1], [lx, 1.0, 1.0], g).unwrap();
    let m = warp(&m, |p| {
        let x = x_in + p[0];
        let r = radius(x) * (F_AXIS + (1.0 - F_AXIS) * p[1]);
        let phi = (p[2] - 0.5) * THETA;
        [x, r * phi.cos(), r * phi.sin()]
    })
    .unwrap();
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

fn venturi_radius(x: f64) -> f64 {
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

fn r_axis(c: [f64; 3]) -> f64 {
    c[1].hypot(c[2])
}

#[allow(clippy::too_many_arguments)]
fn solver(
    geom: &Arc<FvGeometry>,
    inlet: Profile,
    wall_slip: bool,
    p_out: f64,
    rho: [f64; 2],
    mu: [f64; 2],
    cav: Option<Cavitation>,
    u_init: impl Fn([f64; 3]) -> [f64; 3],
) -> VofSolver {
    let mut u = VectorField::from_fn("U", geom, u_init);
    u.set_bc(geom, "xmin", Box::new(FixedValue(inlet))).unwrap();
    if wall_slip {
        u.set_bc(geom, "ymax", Box::new(Symmetry)).unwrap();
    } else {
        u.set_bc(geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    for p in ["ymin", "zmin", "zmax"] {
        u.set_bc(geom, p, Box::new(Symmetry)).unwrap();
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", geom, p_out);
    p_rgh.set_bc(geom, "xmax", Box::new(FixedValue::scalar(p_out))).unwrap();
    let alpha = ScalarField::uniform("alpha", geom, 1.0);
    let mut s = VofSettings::new(rho, mu);
    s.n_correctors = 3;
    s.amg_pressure = cav.is_some();
    s.cavitation = cav;
    VofSolver::new(geom.clone(), u, p_rgh, alpha, s).unwrap()
}

/// ADR 0056's Schnerr-Sauer parameters, unchanged.
fn model() -> Cavitation {
    Cavitation {
        liquid_phase: 1,
        p_sat: P_SAT,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    }
}

// ---------------------------------------------------------------- the cavity length (ADR 1192 C)

/// Axial columns of the structured wedge: cell `c` lies in column `c % nx`.
struct Columns {
    nx: usize,
    /// First column whose centre lies downstream of the throat (`x > 0`).
    i_t: usize,
    /// `x` of the downstream face of each column.
    x_end: Vec<f64>,
}

fn columns(geom: &FvGeometry, nx: usize, x_in: f64, lx: f64) -> Columns {
    let cc = geom.mesh.cell_centres();
    let i_t = (0..nx).find(|&i| cc[i][0] > 0.0).unwrap();
    let x_end = (0..nx).map(|i| x_in + (i + 1) as f64 * lx / nx as f64).collect();
    Columns { nx, i_t, x_end }
}

/// Attached length from the throat (`None` if the throat column is not in the cavity).
fn attached_length(cols: &Columns, alpha_v: &[f64]) -> Option<f64> {
    let mut c = vec![0.0f64; cols.nx];
    for (cell, a) in alpha_v.iter().enumerate() {
        let i = cell % cols.nx;
        c[i] = c[i].max(*a);
    }
    if c[cols.i_t] < THRESHOLD {
        return None;
    }
    let mut last = cols.i_t;
    while last + 1 < cols.nx && c[last + 1] >= THRESHOLD {
        last += 1;
    }
    Some(cols.x_end[last])
}

/// Lengths at detachment: a sample after the spin-up that is not attached, after one that was.
fn detachments(samples: &[(f64, Option<f64>)], t_spin: f64) -> Vec<f64> {
    samples
        .windows(2)
        .filter(|w| w[1].0 > t_spin && w[0].1.is_some() && w[1].1.is_none())
        .map(|w| w[0].1.unwrap())
        .collect()
}

// ---------------------------------------------------------------- V0, V1, V2: the wedge

const R_PIPE: f64 = 0.01;
const L_PIPE: f64 = 0.1;

#[test]
fn v0_wedge_volume_closed_form() {
    let g = wedge(20, 8, 0.0, L_PIPE, |_| R_PIPE);
    let sum: f64 = g.mesh.cell_volumes().iter().sum();
    let exact = 0.5 * THETA.sin() * (1.0 - F_AXIS * F_AXIS) * R_PIPE * R_PIPE * L_PIPE;
    let rel = (sum - exact).abs() / exact;
    println!("V0 wedge volume {sum:.15e}, closed form {exact:.15e}, relative {rel:.3e} (limit 1e-9)");
    assert!(rel <= 1e-9, "V0 {rel:e}");
}

/// Registered V1 with its limit intact. Missed in its one run (ADR 1192 addendum 1): 1.128e-2 and 5.343e-2 against 1e-6.
#[test]
#[ignore = "known miss: uniform flow is not kept on the wedge, 1.128e-2 and 5.343e-2 against 1e-6 (ADR 1192 addendum 1)"]
fn v1_uniform_flow_on_the_wedge_known_miss() {
    let g = wedge(20, 8, 0.0, L_PIPE, |_| R_PIPE);
    let mut s = solver(
        &g,
        Profile::Uniform([1.0, 0.0, 0.0]),
        true,
        0.0,
        [1000.0, 1000.0],
        [1e-3, 1e-3],
        None,
        |_| [0.0; 3],
    );
    for _ in 0..20 {
        s.step(1e-3).unwrap();
    }
    let du =
        s.u.values
            .iter()
            .map(|v| (v[0] - 1.0).abs().max(v[1].abs()).max(v[2].abs()))
            .fold(0.0, f64::max);
    let dp = s.p.iter().map(|p| p.abs()).fold(0.0, f64::max) / (0.5 * 1000.0);
    println!("V1 max |u - U e_x|/U {du:.3e}, max |p - p_out|/(rho U^2/2) {dp:.3e} (limits 1e-6)");
    assert!(du <= 1e-6 && dp <= 1e-6, "V1 {du:e} {dp:e}");
}

/// `E(nr)` and the relative pressure-gradient error of laminar pipe Poiseuille flow on the wedge.
fn poiseuille(nr: usize) -> (f64, f64) {
    let (u_mean, mu) = (0.01, 1.0);
    let g = wedge(20, nr, 0.0, L_PIPE, |_| R_PIPE);
    let prof = |r: f64| 2.0 * u_mean * (1.0 - r * r / (R_PIPE * R_PIPE));
    let fc = g.mesh.face_centres();
    let inlet: Vec<[f64; 3]> = g
        .mesh
        .patch("xmin")
        .unwrap()
        .faces()
        .map(|f| [prof(r_axis(fc[f])), 0.0, 0.0])
        .collect();
    let mut s = solver(
        &g,
        Profile::PerFace(inlet),
        false,
        0.0,
        [1000.0, 1000.0],
        [mu, mu],
        None,
        |c| [prof(r_axis(c)), 0.0, 0.0],
    );
    for _ in 0..200 {
        s.step(0.01).unwrap();
    }
    let cc = g.mesh.cell_centres();
    let vol = g.mesh.cell_volumes();
    let e = (0..g.n_cells())
        .filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07)
        .map(|c| (s.u.values[c][0] - prof(r_axis(cc[c]))).abs() / (2.0 * u_mean))
        .fold(0.0, f64::max);
    // volume-weighted section means of the columns, interpolated to x = 0.03 and 0.07
    let nx = 20;
    let mean: Vec<(f64, f64)> = (0..nx)
        .map(|i| {
            let cells: Vec<usize> = (0..g.n_cells()).filter(|c| c % nx == i).collect();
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
    let exact = -8.0 * mu * u_mean / (R_PIPE * R_PIPE);
    (e, (grad - exact).abs() / exact.abs())
}

/// Registered V2 as written. Its one run was refused by the host before any measurement (ADR 1192 addendum 1): the
/// phase-fraction Courant number 1541 at dt = 0.01 s. Kept as the record; a corrected set-up needs an amendment.
#[test]
#[ignore = "set-up refused by the host (phase-fraction Courant 1541 at dt = 0.01 s), no measurement (ADR 1192 addendum 1)"]
fn v2_pipe_poiseuille_on_the_wedge() {
    let (e8, g8) = poiseuille(8);
    let (e16, g16) = poiseuille(16);
    let order = (e8 / e16).log2();
    println!(
        "V2 E(8) {e8:.4e}, E(16) {e16:.4e}, observed order {order:.3} (limit >= 1.5); pressure-gradient error nr 8 {g8:.4e}, nr 16 {g16:.4e} (reported)"
    );
    assert!(order >= 1.5, "V2a order {order}");
}

// ---------------------------------------------------------------- M1: the measure on known fields

#[test]
fn m1_cavity_length_measure_on_a_known_field() {
    let g = wedge(NX, NR, X_IN, LX, venturi_radius);
    let cols = columns(&g, NX, X_IN, LX);
    let floor = model().alpha_floor();
    let cc = g.mesh.cell_centres();
    let field: Vec<f64> = cc
        .iter()
        .map(|c| {
            let near_wall = r_axis(*c) > 0.6 * venturi_radius(c[0]);
            let sheet = c[0] > 0.0 && c[0] < 0.030;
            let cloud = c[0] > 0.045 && c[0] < 0.060;
            if near_wall && (sheet || cloud) {
                0.9
            } else {
                floor
            }
        })
        .collect();
    let l = attached_length(&cols, &field).expect("attached");
    println!(
        "M1 prescribed sheet: l = {l:.15} m (prescribed 0.030), throat column {}",
        cols.i_t
    );
    assert!((l - 0.030).abs() <= 1e-12, "M1 field {l}");
    assert!(
        attached_length(&cols, &vec![floor; g.n_cells()]).is_none(),
        "M1 empty field"
    );

    let mm = 1e-3;
    let seq = [
        (0.020, Some(3.0 * mm)),
        (0.021, None),
        (0.040, Some(3.0 * mm)),
        (0.041, Some(5.0 * mm)),
        (0.042, Some(7.0 * mm)),
        (0.043, None),
        (0.050, Some(3.0 * mm)),
        (0.051, Some(5.0 * mm)),
        (0.052, Some(7.0 * mm)),
        (0.053, None),
    ];
    let d = detachments(&seq, T_SPIN);
    println!("M1 synthetic sequence: detachment lengths {d:?} (prescribed [0.007, 0.007])");
    assert_eq!(d.len(), 2, "M1 sequence {d:?}");
    assert!(d.iter().all(|l| (l - 7.0 * mm).abs() <= 1e-12), "M1 sequence {d:?}");
}

// ---------------------------------------------------------------- the venturi runs

struct RunResult {
    steps: usize,
    wall_s: f64,
    alpha_v_min: f64,
    alpha_v_max: f64,
    finite: bool,
    courant_max: f64,
    lengths: Vec<f64>,
    mean_attached: f64,
    attached_samples: usize,
}

fn run(sigma: f64, n_steps: usize) -> RunResult {
    let g = wedge(NX, NR, X_IN, LX, venturi_radius);
    let cols = columns(&g, NX, X_IN, LX);
    let q = 0.5 * RHO_L * U0 * U0;
    let p_out = P_SAT + sigma * q;
    let u_in = U0 * (D_THROAT / D_PIPE).powi(2);
    let mut s = solver(
        &g,
        Profile::Uniform([u_in, 0.0, 0.0]),
        false,
        p_out,
        [RHO_L, RHO_V],
        [1e-3, 1e-5],
        Some(model()),
        |_| [u_in, 0.0, 0.0],
    );
    let floor = model().alpha_floor();
    let mut r = RunResult {
        steps: 0,
        wall_s: 0.0,
        alpha_v_min: f64::INFINITY,
        alpha_v_max: 0.0,
        finite: true,
        courant_max: 0.0,
        lengths: Vec::new(),
        mean_attached: 0.0,
        attached_samples: 0,
    };
    let mut samples: Vec<(f64, Option<f64>)> = Vec::new();
    let t0 = Instant::now();
    for k in 1..=n_steps {
        let info = s.step(DT).unwrap();
        r.steps = k;
        r.courant_max = r.courant_max.max(info.courant);
        let av: Vec<f64> = s.transport.alpha.values.iter().map(|a| 1.0 - a).collect();
        for a in &av {
            r.alpha_v_min = r.alpha_v_min.min(*a);
            r.alpha_v_max = r.alpha_v_max.max(*a);
        }
        if !s.p.iter().all(|p| p.is_finite()) {
            r.finite = false;
            break;
        }
        if k % SAMPLE_EVERY == 0 {
            samples.push((s.time, attached_length(&cols, &av)));
        }
        if k % 1000 == 0 {
            eprintln!(
                "sigma {sigma}: step {k}, t {:.4} s, wall {:.0} s, max Courant {:.3}, alpha_v max {:.4}",
                s.time,
                t0.elapsed().as_secs_f64(),
                r.courant_max,
                r.alpha_v_max
            );
        }
    }
    r.wall_s = t0.elapsed().as_secs_f64();
    r.lengths = detachments(&samples, T_SPIN);
    let att: Vec<f64> = samples.iter().filter(|s| s.0 > T_SPIN).filter_map(|s| s.1).collect();
    r.attached_samples = att.len();
    r.mean_attached = if att.is_empty() {
        0.0
    } else {
        att.iter().sum::<f64>() / att.len() as f64
    };
    let bounds_ok = r.alpha_v_min >= floor - 1e-9 && r.alpha_v_max <= 1.0 + 1e-9;
    println!(
        "sigma {sigma}: {} steps in {:.1} s ({:.4} s per step); alpha_v in [{:.6e}, {:.9}] (limits [{:.6e} - 1e-9, 1 + 1e-9]) {}; pressure finite {}; max flow Courant {:.3}",
        r.steps,
        r.wall_s,
        r.wall_s / r.steps as f64,
        r.alpha_v_min,
        r.alpha_v_max,
        floor,
        if bounds_ok { "met" } else { "MISSED" },
        r.finite,
        r.courant_max
    );
    r
}

/// Registered F1; met in its one run, which took 1223 s (61 s per step), so it is a heavy record (rule 7).
#[test]
#[ignore = "heavy: 1223 s in its one run (ADR 1192 addendum 1); met"]
fn f1_venturi_twenty_steps_bounds() {
    let r = run(0.40, 20);
    let floor = model().alpha_floor();
    assert!(r.finite, "F1 pressure not finite");
    assert!(
        r.alpha_v_min >= floor - 1e-9 && r.alpha_v_max <= 1.0 + 1e-9,
        "F1 bounds [{}, {}]",
        r.alpha_v_min,
        r.alpha_v_max
    );
}

/// The probe of ADR 1192 (not a check): 200 steps at the lowest sigma; run with `RAYON_NUM_THREADS=4`.
#[test]
#[ignore = "probe of ADR 1192: 200 steps of the registered run at sigma = 0.40, timed"]
fn p1_probe_200_steps_at_sigma_0_40() {
    let r = run(0.40, 200);
    let per = r.wall_s / r.steps as f64;
    println!(
        "P1 threads {:?}: {:.4} s per step; expected {:.0} s per run of {N_STEPS} steps, {:.0} s for the four runs",
        std::env::var("RAYON_NUM_THREADS").ok(),
        per,
        per * N_STEPS as f64,
        4.0 * per * N_STEPS as f64
    );
}

fn result_file(sigma: f64) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f127_sheet_sigma_{sigma:.2}.txt"))
}

/// One registered run: prints every measured number, writes `l/d mean`, its spread and the count to the result file,
/// then asserts R0 and R1.
fn registered_run(sigma: f64) {
    let r = run(sigma, N_STEPS);
    let floor = model().alpha_floor();
    let n = r.lengths.len();
    let ld: Vec<f64> = r.lengths.iter().map(|l| l / D_THROAT).collect();
    let mean = if n == 0 {
        f64::NAN
    } else {
        ld.iter().sum::<f64>() / n as f64
    };
    let spread = ld.iter().fold(0.0f64, |a, x| a.max((x - mean).abs()));
    let freq = n as f64 / (N_STEPS as f64 * DT - T_SPIN);
    println!(
        "R sigma {sigma}: detachments {n} (limit >= {MIN_DETACHMENTS}); l/d at detachment {ld:.3?}; mean {mean:.4}, largest deviation {spread:.4}; shedding frequency {freq:.1} Hz; attached samples {} with mean l/d {:.4}",
        r.attached_samples,
        r.mean_attached / D_THROAT
    );
    std::fs::write(result_file(sigma), format!("{mean} {spread} {n}\n")).unwrap();
    assert!(r.finite, "R0 pressure not finite");
    assert!(
        r.alpha_v_min >= floor - 1e-9 && r.alpha_v_max <= 1.0 + 1e-9,
        "R0 bounds"
    );
    assert!(r.courant_max <= 1.0, "R0 Courant {}", r.courant_max);
    assert!(n >= MIN_DETACHMENTS, "R1 {n} detachments");
}

#[test]
#[ignore = "registered run of ADR 1192 (heavy, scheduled by the lead)"]
fn r_sigma_0_40() {
    registered_run(0.40);
}

#[test]
#[ignore = "registered run of ADR 1192 (heavy, scheduled by the lead)"]
fn r_sigma_0_55() {
    registered_run(0.55);
}

#[test]
#[ignore = "registered run of ADR 1192 (heavy, scheduled by the lead)"]
fn r_sigma_0_70() {
    registered_run(0.70);
}

#[test]
#[ignore = "registered run of ADR 1192 (heavy, scheduled by the lead)"]
fn r_sigma_0_90() {
    registered_run(0.90);
}

/// T1 and G1 to G4 from the four result files (no run of its own).
#[test]
#[ignore = "reads the results of the four registered runs of ADR 1192"]
fn t_trend_and_magnitude() {
    let sig = [0.40, 0.55, 0.70, 0.90];
    let band = [(5.72, 7.82), (4.05, 4.68), (2.09, 3.01), (1.24, 1.78)];
    let res: Vec<(f64, f64)> = sig
        .iter()
        .map(|&s| {
            let t = std::fs::read_to_string(result_file(s)).expect("result file of a registered run");
            let v: Vec<f64> = t.split_whitespace().map(|x| x.parse().unwrap()).collect();
            (v[0], v[1])
        })
        .collect();
    let mut misses = Vec::new();
    for k in 0..3 {
        let (a, b) = (res[k], res[k + 1]);
        let met = a.0 > b.0;
        println!(
            "T1 l/d({}) = {:.4} > l/d({}) = {:.4}: {}; difference {:.4} against the larger spread {:.4} (reported)",
            sig[k],
            a.0,
            sig[k + 1],
            b.0,
            if met { "met" } else { "MISSED" },
            a.0 - b.0,
            a.1.max(b.1)
        );
        if !met {
            misses.push(format!("T1 pair {}", k + 1));
        }
    }
    for (k, (&(lo, hi), r)) in band.iter().zip(&res).enumerate() {
        let met = r.0 >= lo && r.0 <= hi;
        println!(
            "G{} sigma {}: l/d {:.4}, limit {lo} to {hi}: {}",
            k + 1,
            sig[k],
            r.0,
            if met { "met" } else { "MISSED" }
        );
        if !met {
            misses.push(format!("G{}", k + 1));
        }
    }
    assert!(misses.is_empty(), "misses: {misses:?}");
}
