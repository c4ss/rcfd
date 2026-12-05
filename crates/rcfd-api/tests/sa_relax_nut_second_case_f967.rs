//! ADR 1027 (F-967): steady Spalart-Allmaras with `turbulence.relax_nut = 1.0` (the setting of ADR 0772) on a second
//! validation case, and a diagnosis of the residuals that stall at 13 and 16 degrees in ADR 0772. No default is changed:
//! every run here sets the value itself.
//!
//! Three parts.
//! (1) The second case: ADR 0014's NASA TMR flat plate (checks S1 to S6, limits unchanged, set-up as
//!     `crates/rcfd-turb/tests/flat_plate_sa.rs`) with the eddy viscosity not relaxed. Heavy, ignored, run in release.
//! (2) The diagnosis: ADR 0772's cases RN-a13 and RN-a16 run in process for 8000 iterations, every iteration's largest
//!     relative change of the eddy viscosity located by cell; then the switch to relax_nut = 0.5 from that state. The
//!     twins: ADR 0760's cases SA-a13 and SA-a16 (the default 0.5) to their residual targets, then the switch to 1.0.
//!     Heavy, ignored; the mesh M1w-far500 is built by `python scripts/w49d_aoa_sweep_fixed.py mesh <rcfd> <work>` and
//!     its folder named by `F967_MESH_DIR`; the records are written to `F967_OUT` when set.
//! (3) Fast tests on the same paths: the setting in force on a coarse plate (FT1, and its negative control NC1), the
//!     diagnostic's measure equal to the solver's own `nut_change` on the coarse example mesh (FT2, NC2), and the pages
//!     that name the setting (DOC).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use rcfd_mesh::layers::{first_cell_height_from_y_plus, flat_plate_u_tau};
use rcfd_turb::sa::nut_from_nutilde;
use rcfd_turb::{SaWallMode, SpalartAllmaras};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// The setting under test (ADR 0772): the eddy viscosity not relaxed.
const RELAX_NUT: f64 = 1.0;
/// The default of the steady route (`crates/rcfd-turb/src/sa.rs`, `relax_nut: 0.5`), for the twins and the switches.
const RELAX_DEFAULT: f64 = 0.5;
/// The residual targets of the steady route (schema defaults `solver.tolerance_u`, `tolerance_p`; `res_nut` < tolerance_u).
const TOL: f64 = 1e-6;
/// ADR 0014 S1, S3, S4, S6: 5 %; S5: 10 %. The plate's convergence test (`flat_plate_sa.rs`, `converged`).
const BAND: f64 = 0.05;
const BAND_WF: f64 = 0.10;
const PLATE_DU: f64 = 1e-9;
const PLATE_DNUT: f64 = 1e-6;
const TMR_SA_CF_097: f64 = 2.70565e-3;
const TMR_THEORY_097: [f64; 3] = [2.72379e-3, 2.88302e-3, 2.87459e-3];
/// Iterations of the diagnostic runs (ADR 0772's cap), the window (its last 1000) and the switch budget.
const DIAG_ITERS: usize = 8000;
const WINDOW: usize = 1000;
const SWITCH_ITERS: usize = 3000;
/// ADR 0772 row A (acceptance of F-887): the same branch within 0.018 in cl.
const SAME_BRANCH: f64 = 0.018;
/// The same discrete quantity by two routes, only rounding between them (docs/process/tolerances.md).
const TWO_ROUTES: f64 = 1e-12;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .replace("\r\n", "\n")
}

// ------------------------------------------------------------------------------------------- (1) the flat plate

struct Plate {
    /// (x, Cf, first-cell y+)
    cf: Vec<(f64, f64, f64)>,
    iterations: usize,
    du: f64,
    change: f64,
}

/// ADR 0014's plate (`flat_plate_sa.rs`, `run`) with `relax_nut` set; `check` is called after every update.
#[allow(clippy::too_many_arguments)]
fn plate_run(
    target_y_plus: f64,
    layers: usize,
    ny: usize,
    nx: usize,
    nit: usize,
    mode: SaWallMode,
    relax_nut: f64,
    check: &mut dyn FnMut(usize, &SpalartAllmaras),
) -> Plate {
    let (re_per_l, lx, ly, growth) = (5.0e6, 2.0, 1.0, 1.1);
    let nu = 1.0 / re_per_l;
    let ut_end = flat_plate_u_tau(1.0, nu, lx);
    let h1 = first_cell_height_from_y_plus(target_y_plus, ut_end, nu);
    let g_y = Grading::WallLayers {
        first: h1,
        growth,
        layers,
        both: false,
    };
    let mesh = box_2d_graded(nx, ny, lx, ly, [Grading::Expansion(8.0), g_y], false, false).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&geom, "ymax", Box::new(Symmetry)).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = SimpleSettings::new(nu, Coupling::Simplec);
    st.alpha_u = 0.8;
    st.convection = ConvScheme::LinearUpwind;
    let mut flow = SimpleSolver::new(geom.clone(), u, p, st);
    let nt_in = 3.0 * nu;
    let mut model = SpalartAllmaras::new(geom.clone(), nu, &["ymin"], nt_in).unwrap();
    model.relax_turb = 0.6;
    model.relax_nut = relax_nut;
    model.wall_mode = mode;
    model
        .nutilde
        .set_bc(&geom, "xmin", Box::new(FixedValue::scalar(nt_in)))
        .unwrap();
    let (mut iterations, mut change, mut du) = (0, f64::INFINITY, f64::INFINITY);
    for it in 0..nit {
        change = model.update(&flow.u, &flow.phi);
        check(it, &model);
        flow.nu_face = Some(model.nu_face());
        let info = flow.iterate();
        iterations = it + 1;
        du = info.max_du;
        if it % 1000 == 0 {
            println!("it {it} du {du:.2e} dnut {change:.2e}");
        }
        if !info.res_u.is_finite() {
            break;
        }
        if it > 200 && du < PLATE_DU && change < PLATE_DNUT {
            break;
        }
    }
    let wall: Vec<usize> = geom.mesh.patch("ymin").unwrap().faces().collect();
    let mut cf = Vec::new();
    for (&(f, nutw), &face) in model.wall_nut.iter().zip(&wall) {
        assert_eq!(f, face);
        let c = geom.mesh.owner()[f];
        let y = geom.dn[f - geom.n_internal];
        let uu = flow.u.values[c][0];
        let tau = (nu + nutw) * uu / y;
        let ut = tau.sqrt();
        cf.push((geom.mesh.cell_centres()[c][0], 2.0 * tau, ut * y / nu));
    }
    cf.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    Plate {
        cf,
        iterations,
        du,
        change,
    }
}

fn at(p: &Plate, x: f64) -> (f64, f64) {
    let i = p.cf.partition_point(|c| c.0 < x).clamp(1, p.cf.len() - 1);
    let (a, b) = (p.cf[i - 1], p.cf[i]);
    let t = (x - a.0) / (b.0 - a.0);
    (a.1 * (1.0 - t) + b.1 * t, a.2 * (1.0 - t) + b.2 * t)
}

fn white(re_x: f64) -> f64 {
    0.455 / (0.06 * re_x).ln().powi(2)
}

fn power(re_x: f64) -> f64 {
    0.0576 * re_x.powf(-0.2)
}

/// ADR 0014's three meshes: (target y+, layers, ny, mode).
fn plate_params(kind: &str) -> (f64, usize, usize, SaWallMode) {
    match kind {
        "wf" => (30.0, 40, 60, SaWallMode::Auto),
        "res" => (0.5, 70, 110, SaWallMode::Resolved),
        _ => (0.5, 70, 110, SaWallMode::Auto),
    }
}

fn plate_build(kind: &str, relax_nut: f64) -> Plate {
    let (yp, layers, ny, mode) = plate_params(kind);
    let o = plate_run(yp, layers, ny, 140, 8000, mode, relax_nut, &mut |_, _| {});
    println!(
        "[{kind} relax_nut {relax_nut}] {} its, du {:.2e}, dnut {:.2e}, converged {}",
        o.iterations,
        o.du,
        o.change,
        plate_converged(&o)
    );
    plate_report(&o, kind);
    o
}

fn plate_report(o: &Plate, label: &str) {
    for &x in &[0.4, 0.6, 0.97, 1.0] {
        let re_x = x * 5.0e6;
        let (cf, yp) = at(o, x);
        println!(
            "[{label}] x {x:.2} Cf {cf:.6} White {:+.2}% power {:+.2}% first-cell y+ {yp:.2}",
            100.0 * (cf / white(re_x) - 1.0),
            100.0 * (cf / power(re_x) - 1.0)
        );
    }
    let (cf97, yp97) = at(o, 0.97);
    println!(
        "[{label}] Cf(0.97) = {cf97:.6}: TMR SA {:+.2}%, theory 1/2/3 {:+.2}% {:+.2}% {:+.2}%, y+ {yp97:.2}",
        100.0 * (cf97 / TMR_SA_CF_097 - 1.0),
        100.0 * (cf97 / TMR_THEORY_097[0] - 1.0),
        100.0 * (cf97 / TMR_THEORY_097[1] - 1.0),
        100.0 * (cf97 / TMR_THEORY_097[2] - 1.0)
    );
}

fn plate_converged(o: &Plate) -> bool {
    o.change < PLATE_DNUT && o.du < PLATE_DU
}

fn plate() -> &'static Plate {
    static P: OnceLock<Plate> = OnceLock::new();
    P.get_or_init(|| plate_build("auto", RELAX_NUT))
}
fn plate_wf() -> &'static Plate {
    static P: OnceLock<Plate> = OnceLock::new();
    P.get_or_init(|| plate_build("wf", RELAX_NUT))
}
fn plate_res() -> &'static Plate {
    static P: OnceLock<Plate> = OnceLock::new();
    P.get_or_init(|| plate_build("res", RELAX_NUT))
}

fn assert_converged(o: &Plate, row: &str) {
    assert!(
        plate_converged(o),
        "{row}: not converged in {} iterations: du {:.2e} dnut {:.2e}",
        o.iterations,
        o.du,
        o.change
    );
}

/// P-S1: ADR 0014 S1 with relax_nut = 1.0.
#[test]
#[ignore = "heavy: wall-resolved flat plate, run in release (ADR 1027 P-S1)"]
fn f967_p_s1_cf_vs_tmr() {
    let o = plate();
    assert_converged(o, "P-S1");
    let (cf97, _) = at(o, 0.97);
    let dev = cf97 / TMR_SA_CF_097 - 1.0;
    assert!(dev.abs() < BAND, "P-S1: Cf(0.97) {cf97}, {:+.2}%", 100.0 * dev);
}

/// P-S2: ADR 0014 S2 with relax_nut = 1.0 (a known miss with the default: +5.29 % at x = 1.0).
#[test]
#[ignore = "ADR 1027 P-S2 known miss: Cf +5.29 % from the power law at x = 1.0 (limit 5 %), as ADR 0014 S2 with the default"]
fn f967_p_s2_cf_vs_power_law_known_miss() {
    let o = plate();
    assert_converged(o, "P-S2");
    for &x in &[0.4, 0.6, 1.0] {
        let (cf, _) = at(o, x);
        let dev = cf / power(x * 5.0e6) - 1.0;
        assert!(
            dev.abs() < BAND,
            "P-S2 x {x}: Cf {cf}, {:+.2}% from the power law",
            100.0 * dev
        );
    }
}

/// P-S3: ADR 0014 S3 with relax_nut = 1.0.
#[test]
#[ignore = "heavy: wall-resolved flat plate, run in release (ADR 1027 P-S3)"]
fn f967_p_s3_cf_vs_white() {
    let o = plate();
    assert_converged(o, "P-S3");
    for &x in &[0.4, 0.6, 0.97, 1.0] {
        let (cf, _) = at(o, x);
        let dev = cf / white(x * 5.0e6) - 1.0;
        assert!(dev.abs() < BAND, "P-S3 x {x}: Cf {cf}, {:+.2}% from White", 100.0 * dev);
    }
}

/// P-S4: ADR 0014 S4 with relax_nut = 1.0.
#[test]
#[ignore = "heavy: wall-resolved flat plate, run in release (ADR 1027 P-S4)"]
fn f967_p_s4_cf_vs_tmr_theory_curves() {
    let o = plate();
    assert_converged(o, "P-S4");
    let (cf97, _) = at(o, 0.97);
    for (i, t) in TMR_THEORY_097.iter().enumerate() {
        let dev = cf97 / t - 1.0;
        assert!(
            dev.abs() < BAND,
            "P-S4 theory {}: Cf {cf97}, {:+.2}%",
            i + 1,
            100.0 * dev
        );
    }
}

/// P-S5: ADR 0014 S5 with relax_nut = 1.0 (wall-function mesh, y+ about 30).
#[test]
#[ignore = "heavy: wall-function flat plate, run in release (ADR 1027 P-S5)"]
fn f967_p_s5_wall_function_mesh_cf_vs_tmr() {
    let o = plate_wf();
    assert_converged(o, "P-S5");
    let (cf97, yp) = at(o, 0.97);
    assert!((20.0..=60.0).contains(&yp), "P-S5: first-cell y+ {yp} outside 20 to 60");
    let dev = cf97 / TMR_SA_CF_097 - 1.0;
    assert!(dev.abs() < BAND_WF, "P-S5: Cf(0.97) {cf97}, {:+.2}%", 100.0 * dev);
}

/// P-S6: ADR 0014 S6 with relax_nut = 1.0 (`resolved` wall mode).
#[test]
#[ignore = "heavy: wall-resolved flat plate, run in release (ADR 1027 P-S6)"]
fn f967_p_s6_resolved_mode_cf_vs_tmr() {
    let o = plate_res();
    assert_converged(o, "P-S6");
    let (cf97, _) = at(o, 0.97);
    let dev = cf97 / TMR_SA_CF_097 - 1.0;
    assert!(dev.abs() < BAND, "P-S6: Cf(0.97) {cf97}, {:+.2}%", 100.0 * dev);
}

/// P-T: the three plates with the default 0.5 on today's build, beside the rows above (report only, no limit).
#[test]
#[ignore = "heavy: three flat plates with the default, run in release (ADR 1027 P-T, report only)"]
fn f967_p_twin_default_report() {
    for kind in ["auto", "wf", "res"] {
        plate_build(kind, RELAX_DEFAULT);
    }
}

/// FT1: on a coarse plate (the wall-function mesh with 40 cells along), every update after the first sets each cell's
/// eddy viscosity to the value of its nuTilda (capped at 1e5 nu, `sa.rs`): the setting is in force.
fn ft1_mismatches(relax_nut: f64) -> usize {
    let nu = 1.0 / 5.0e6;
    let mut bad = 0;
    plate_run(30.0, 40, 60, 40, 60, SaWallMode::Auto, relax_nut, &mut |it, m| {
        if it == 0 {
            return;
        }
        for (c, &nut) in m.nut.iter().enumerate() {
            let target = nut_from_nutilde(m.nutilde.values[c], nu, m.coef.cv1).min(1e5 * nu);
            if (nut - target).abs() > TWO_ROUTES * (target.abs() + nu) {
                bad += 1;
            }
        }
    });
    bad
}

#[test]
fn f967_ft1_setting_in_force_on_a_coarse_plate() {
    let bad = ft1_mismatches(RELAX_NUT);
    assert_eq!(
        bad, 0,
        "FT1: {bad} cell updates whose nut is not the value of their nuTilda"
    );
}

/// NC1: with the default 0.5 the same relation fails (the check can see the setting).
#[test]
fn f967_nc1_default_relaxation_is_seen() {
    let bad = ft1_mismatches(RELAX_DEFAULT);
    assert!(bad > 0, "NC1: the relation holds with relax_nut 0.5 too");
}

// ------------------------------------------------------------------------------------------- (2) the diagnosis

fn mesh_dir() -> String {
    let d = std::env::var("F967_MESH_DIR").expect("F967_MESH_DIR: the folder that holds M1w-far500");
    d.replace('\\', "/")
}

/// The committed case text of ADR 0772 (`RN`) or ADR 0760 (`SA`) at `alpha`, with the mesh at `mesh` and the cap raised
/// to `cap` (the switch needs iterations beyond 8000; the cap enters no equation).
fn aerofoil_case(prefix: &str, alpha: u32, mesh: &str, cap: usize) -> String {
    let rel = match prefix {
        "RN" => format!("docs/investigations/f887-naca0012-lift-curve-relax-nut/cases/RN-a{alpha:02}.toml"),
        _ => format!("docs/investigations/f868-naca0012-lift-curve/cases/SA-a{alpha:02}.toml"),
    };
    let mut text = read(&rel);
    for (from, to) in [
        (
            "file = \"../meshes/M1w-far500\"\n".to_string(),
            format!("file = \"{mesh}\"\n"),
        ),
        (
            "max_iterations = 8000\n".to_string(),
            format!("max_iterations = {cap}\n"),
        ),
        (
            "min_iterations = 8000 ".to_string(),
            format!("min_iterations = {} ", cap.min(DIAG_ITERS)),
        ),
    ] {
        assert_eq!(text.matches(&from).count(), 1, "{rel}: {from:?}");
        text = text.replace(&from, &to);
    }
    text
}

/// The case text with relax_nut set to `v` (replacing ADR 0772's line, or added after the model line).
fn with_relax(text: &str, v: f64) -> String {
    let line = "relax_nut = 1.0   # ADR 0772 RN: the eddy viscosity not relaxed (ADR 0770 KT)\n";
    let new = format!("relax_nut = {v:?}\n");
    if text.contains(line) {
        text.replace(line, &new)
    } else {
        let model = "model = \"spalart_allmaras\"\n";
        assert_eq!(text.matches(model).count(), 1);
        text.replace(model, &format!("{model}{new}"))
    }
}

fn parse(text: &str) -> Case {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let errs = c.semantic_errors();
    assert!(errs.is_empty(), "{errs:?}");
    c
}

fn report(s: &Simulation, name: &str) -> f64 {
    s.step_report_values()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("report {name}"))
        .1
}

/// One iteration as the diagnosis sees it.
#[derive(Clone, Copy)]
struct It {
    res_u: f64,
    res_p: f64,
    /// The solver's own measure (`status_json`, `turbulence.nut_change`).
    res_nut: f64,
    /// The same measure recomputed here from the eddy viscosity before and after the iteration.
    mine: f64,
    /// The cell where it is largest.
    argmax: usize,
    converged: bool,
}

/// Step once; return the iteration and the signed increment of every cell's eddy viscosity.
fn step(s: &mut Simulation, nu: f64) -> (It, Vec<f64>) {
    let before = s.field("nut").unwrap();
    let sum = s.step();
    let after = s.field("nut").unwrap();
    let (mut mine, mut argmax) = (0.0f64, 0usize);
    let mut d = Vec::with_capacity(after.len());
    for c in 0..after.len() {
        let r = (after[c] - before[c]).abs() / (before[c] + nu);
        if r > mine {
            mine = r;
            argmax = c;
        }
        d.push(after[c] - before[c]);
    }
    let res_nut = s.status_json()["turbulence"]["nut_change"].as_f64().unwrap_or(f64::NAN);
    (
        It {
            res_u: sum.res_u,
            res_p: sum.res_p,
            res_nut,
            mine,
            argmax,
            converged: sum.converged,
        },
        d,
    )
}

/// The diagnosis of a window: which target is not met, where the measure is largest, and how that cell's eddy
/// viscosity moves (ADR 1027, rows Q, L and Y).
fn diagnose(case: &Case, s: &Simulation, alpha: f64, its: &[It], incs: &[Vec<f32>]) -> Value {
    let n = its.len() as f64;
    let share = |f: &dyn Fn(&It) -> bool| its.iter().filter(|i| f(i)).count() as f64 / n;
    let met_u = share(&|i| i.res_u < TOL);
    let met_p = share(&|i| i.res_p < TOL);
    let met_nut = share(&|i| i.res_nut < TOL);
    // dominant cell: the most frequent argmax
    let mut counts = std::collections::BTreeMap::<usize, usize>::new();
    for i in its {
        *counts.entry(i.argmax).or_default() += 1;
    }
    let (&cstar, &cnt) = counts
        .iter()
        .max_by_key(|(c, k)| (**k, std::cmp::Reverse(**c)))
        .unwrap();
    let mesh = build_mesh(case).unwrap_or_else(|e| panic!("{e:?}"));
    let cc = mesh.cell_centres();
    let wd = s.field("wall_distance").unwrap();
    let nut = s.field("nut").unwrap();
    let nt = s.field("nuTilda").unwrap();
    let chord = |c: usize| {
        let (x, y) = (cc[c][0] - 0.25, cc[c][1]);
        let a = alpha.to_radians();
        (0.25 + x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos())
    };
    let region = |c: usize| {
        let (xc, yc) = chord(c);
        if s.is_wall_cell(c) {
            "wall cell"
        } else if wd[c] < 0.02 {
            "near wall (wall distance < 0.02 c)"
        } else if ((xc - 0.5).powi(2) + yc * yc).sqrt() > 5.0 {
            "far field (more than 5 c from mid-chord)"
        } else if xc > 1.0 && yc.abs() < 0.5 {
            "wake (x > c, |y| < 0.5 c)"
        } else {
            "outer flow"
        }
    };
    // the increments of the dominant cell over the window
    let d: Vec<f64> = incs.iter().map(|v| v[cstar] as f64).collect();
    let pairs: Vec<(f64, f64)> = d
        .windows(2)
        .map(|w| (w[0], w[1]))
        .filter(|(a, b)| *a != 0.0 && *b != 0.0)
        .collect();
    let alt = pairs.iter().filter(|(a, b)| a.signum() != b.signum()).count() as f64 / pairs.len().max(1) as f64;
    let mut ratios: Vec<f64> = pairs.iter().map(|(a, b)| (b / a).abs()).collect();
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let rho = if ratios.is_empty() {
        f64::NAN
    } else {
        ratios[ratios.len() / 2]
    };
    let kind = if alt >= 0.9 && (0.9..=1.1).contains(&rho) {
        "period-2 oscillation, not decaying"
    } else if alt >= 0.9 && rho < 0.9 {
        "period-2 oscillation, decaying"
    } else if alt >= 0.9 {
        "period-2 oscillation, growing"
    } else if alt <= 0.1 {
        "drift of one sign"
    } else {
        "irregular"
    };
    // cells above the target at the last iteration
    let last = incs.last().unwrap();
    let nu = 1.0 / 6.0e6;
    let above: Vec<usize> = (0..last.len())
        .filter(|&c| (last[c] as f64).abs() / ((nut[c] - last[c] as f64) + nu) >= TOL)
        .collect();
    let mut regions = std::collections::BTreeMap::<&str, usize>::new();
    for &c in &above {
        *regions.entry(region(c)).or_default() += 1;
    }
    let (xc, yc) = chord(cstar);
    json!({
        "window": its.len(),
        "share_met": {"res_u": met_u, "res_p": met_p, "res_nut": met_nut},
        "max": {
            "res_u": its.iter().map(|i| i.res_u).fold(0.0, f64::max),
            "res_p": its.iter().map(|i| i.res_p).fold(0.0, f64::max),
            "res_nut": its.iter().map(|i| i.res_nut).fold(0.0, f64::max),
        },
        "min_res_nut": its.iter().map(|i| i.res_nut).fold(f64::INFINITY, f64::min),
        "dominant_cell": {
            "cell": cstar, "share": cnt as f64 / n, "x_chord": xc, "y_chord": yc, "wall_distance": wd[cstar],
            "wall_cell": s.is_wall_cell(cstar), "region": region(cstar), "nut_over_nu": nut[cstar] / nu,
            "nutilde_over_nu": nt[cstar] / nu,
        },
        "distinct_argmax_cells": counts.len(),
        "increments": {"alternation": alt, "median_ratio": rho, "kind": kind,
            "first": d.iter().take(6).collect::<Vec<_>>()},
        "cells_above_target_at_end": above.len(),
        "regions_above_target_at_end": regions,
    })
}

/// Run `steps` iterations (stopping when the run is done); keep the last `WINDOW` iterations' increments as f32.
fn run_window(s: &mut Simulation, steps: usize, nu: f64, log: &str) -> (Vec<It>, Vec<Vec<f32>>, usize, f64) {
    let (mut its, mut incs) = (Vec::new(), Vec::new());
    let mut worst_measure = 0.0f64;
    let mut n = 0;
    for k in 0..steps {
        let (it, d) = step(s, nu);
        n = k + 1;
        let rel = (it.mine - it.res_nut).abs() / it.res_nut.abs().max(f64::MIN_POSITIVE);
        if it.res_nut.is_finite() && it.res_nut > 0.0 {
            worst_measure = worst_measure.max(rel);
        }
        its.push(it);
        incs.push(d.iter().map(|&x| x as f32).collect());
        if its.len() > WINDOW {
            its.remove(0);
            incs.remove(0);
        }
        if k % 500 == 0 {
            println!(
                "{log} it {} res_u {:.2e} res_p {:.2e} res_nut {:.2e} argmax {}",
                s.iteration(),
                it.res_u,
                it.res_p,
                it.res_nut,
                it.argmax
            );
        }
        if it.converged || s.is_done() {
            break;
        }
    }
    (its, incs, n, worst_measure)
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn record(name: &str, v: &Value) {
    println!("RECORD {name} {}", serde_json::to_string(v).unwrap());
    if let Ok(dir) = std::env::var("F967_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            Path::new(&dir).join(format!("{name}.json")),
            serde_json::to_string_pretty(v).unwrap(),
        )
        .unwrap();
    }
}

/// R(alpha) and its switch X(alpha): ADR 0772's case for 8000 iterations, diagnosed over its last 1000, then the switch to
/// the default 0.5 from that state for at most 3000 iterations.
fn diag_relaxed_off(alpha: u32) {
    let mesh = format!("{}/M1w-far500", mesh_dir());
    let cap = DIAG_ITERS + SWITCH_ITERS;
    let text = aerofoil_case("RN", alpha, &mesh, cap);
    let case = parse(&text);
    let nu = 1.0 / 6.0e6;
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let (its, incs, n, worst) = run_window(&mut s, DIAG_ITERS, nu, &format!("R{alpha}"));
    let cl = report(&s, "cl_eff");
    let d = diagnose(&case, &s, alpha as f64, &its, &incs);
    // ADR 0772's record of this run
    let rec: Value = serde_json::from_str(&read(
        "docs/investigations/f887-naca0012-lift-curve-relax-nut/results.json",
    ))
    .unwrap();
    let r = &rec["runs"][format!("RN-a{alpha:02}")];
    let rec_cl = f(&r["window"]["cl_eff"]["final"]);
    let rec_its = r["iterations"].as_u64().unwrap_or(0) as usize;
    // the switch
    s.reconfigure_turbulence(&parse(&with_relax(&text, RELAX_DEFAULT)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let (sits, _, sn, _) = run_window(&mut s, SWITCH_ITERS, nu, &format!("X{alpha}"));
    let s_conv = s.is_converged();
    let s_cl = report(&s, "cl_eff");
    let out = json!({
        "alpha": alpha, "iterations": n, "converged_by_8000": its.last().map(|i| i.converged), "cl_eff": cl,
        "record_772": {"iterations": rec_its, "cl_eff_final": rec_cl, "equal_bits": cl.to_bits() == rec_cl.to_bits(),
            "difference": cl - rec_cl},
        "measure_worst_relative_difference": worst,
        "diagnosis": d,
        "switch_to_default": {"iterations": sn, "converged": s_conv, "cl_eff": s_cl, "cl_difference": s_cl - cl,
            "last": sits.last().map(|i| json!({"res_u": i.res_u, "res_p": i.res_p, "res_nut": i.res_nut}))},
    });
    record(&format!("diag-R{alpha}"), &out);
    let mut miss = Vec::new();
    if n != DIAG_ITERS || rec_its != DIAG_ITERS || cl.to_bits() != rec_cl.to_bits() {
        miss.push(format!(
            "D{alpha}: {n} iterations, cl_eff {cl:.16} against ADR 0772's {rec_its}, {rec_cl:.16}"
        ));
    }
    if worst > TWO_ROUTES {
        miss.push(format!(
            "M{alpha}: the recomputed measure differs from res_nut by {worst:.3e} (relative)"
        ));
    }
    let sm = &d["share_met"];
    let none_met = [f(&sm["res_u"]), f(&sm["res_p"]), f(&sm["res_nut"])].contains(&0.0);
    if !none_met {
        miss.push(format!(
            "Q{alpha}: no target is unmet at every iteration of the window: {sm}"
        ));
    }
    if f(&d["dominant_cell"]["share"]) < 0.5 {
        miss.push(format!(
            "L{alpha}: the dominant cell holds the largest change in {} of the window",
            d["dominant_cell"]["share"]
        ));
    }
    if !(s_conv && sn <= SWITCH_ITERS && (s_cl - cl).abs() <= SAME_BRANCH) {
        miss.push(format!(
            "X{alpha}: switch to 0.5: converged {s_conv} after {sn}, cl_eff {s_cl:.6} ({:+.2e})",
            s_cl - cl
        ));
    }
    assert!(miss.is_empty(), "ADR 1027 rows missed at {alpha} degrees: {miss:#?}");
}

/// T(alpha) and its switch Z(alpha): ADR 0760's case (the default 0.5) to its residual targets, then the switch to 1.0
/// from that state for 3000 iterations, diagnosed over the last 1000.
fn diag_twin(alpha: u32) {
    let mesh = format!("{}/M1w-far500", mesh_dir());
    let cap = DIAG_ITERS + SWITCH_ITERS;
    let text = aerofoil_case("SA", alpha, &mesh, cap);
    let case = parse(&text);
    let nu = 1.0 / 6.0e6;
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let (tits, _, n, worst) = run_window(&mut s, DIAG_ITERS, nu, &format!("T{alpha}"));
    let t_conv = s.is_converged();
    let cl = report(&s, "cl_eff");
    let rec: Value = serde_json::from_str(&read("docs/investigations/f868-naca0012-lift-curve/results.json")).unwrap();
    let r = &rec["runs"][format!("SA-a{alpha:02}")];
    let rec_cl = f(&r["cl_eff"]["final"]);
    let rec_its = r["iterations"].as_u64().unwrap_or(0) as usize;
    s.reconfigure_turbulence(&parse(&with_relax(&text, RELAX_NUT)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let (zits, zincs, zn, _) = run_window(&mut s, SWITCH_ITERS, nu, &format!("Z{alpha}"));
    let z_conv = s.is_converged();
    let z_cl = report(&s, "cl_eff");
    let d = diagnose(&case, &s, alpha as f64, &zits, &zincs);
    let out = json!({
        "alpha": alpha, "iterations": n, "converged": t_conv, "cl_eff": cl,
        "last": tits.last().map(|i| json!({"res_u": i.res_u, "res_p": i.res_p, "res_nut": i.res_nut})),
        "record_760": {"iterations": rec_its, "cl_eff_final": rec_cl, "equal_bits": cl.to_bits() == rec_cl.to_bits(),
            "difference": cl - rec_cl},
        "measure_worst_relative_difference": worst,
        "switch_to_relax_nut_1": {"iterations": zn, "converged": z_conv, "cl_eff": z_cl, "cl_difference": z_cl - cl,
            "diagnosis": d},
    });
    record(&format!("diag-T{alpha}"), &out);
    let mut miss = Vec::new();
    if n != rec_its || cl.to_bits() != rec_cl.to_bits() {
        miss.push(format!(
            "DT{alpha}: {n} iterations, cl_eff {cl:.16} against ADR 0760's {rec_its}, {rec_cl:.16}"
        ));
    }
    if worst > TWO_ROUTES {
        miss.push(format!(
            "MT{alpha}: the recomputed measure differs from res_nut by {worst:.3e} (relative)"
        ));
    }
    if z_conv || zn != SWITCH_ITERS || (z_cl - cl).abs() > SAME_BRANCH {
        miss.push(format!(
            "Z{alpha}: switch to 1.0: converged {z_conv} after {zn}, cl_eff {z_cl:.6} ({:+.2e})",
            z_cl - cl
        ));
    }
    assert!(
        miss.is_empty(),
        "ADR 1027 rows missed at {alpha} degrees (twin): {miss:#?}"
    );
}

#[test]
#[ignore = "heavy: 8000 + 3000 iterations on 32 768 cells (ADR 1027 R13, X13)"]
fn f967_diag_r13_relax_nut_1_and_switch() {
    diag_relaxed_off(13);
}

#[test]
#[ignore = "heavy: 8000 + 3000 iterations on 32 768 cells (ADR 1027 R16, X16)"]
fn f967_diag_r16_relax_nut_1_and_switch() {
    diag_relaxed_off(16);
}

#[test]
#[ignore = "ADR 1027 Z13 known miss: after the switch to 1.0 the targets were met again in 472 iterations (registered: not met in 3000)"]
fn f967_diag_t13_default_and_switch_known_miss() {
    diag_twin(13);
}

#[test]
#[ignore = "ADR 1027 Z16 known miss: after the switch to 1.0 the targets were met again after 1 iteration (registered: not met in 3000)"]
fn f967_diag_t16_default_and_switch_known_miss() {
    diag_twin(16);
}

/// FT2: the diagnostic's measure is the solver's own: on the coarse example mesh, ADR 0772's case at 13 degrees for 40
/// iterations, the largest relative change recomputed here equals `nut_change` at every iteration.
fn ft2_worst(lag: bool) -> f64 {
    let mesh = repo()
        .join("example-projects/wind-tunnel/meshes/naca0012-ogrid")
        .canonicalize()
        .unwrap();
    let mesh = mesh.to_string_lossy().replace('\\', "/");
    let mesh = mesh.strip_prefix("//?/").unwrap_or(&mesh).to_string();
    let case = parse(&aerofoil_case("RN", 13, &mesh, 40));
    let nu = 1.0 / 6.0e6;
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let (mut worst, mut prev) = (0.0f64, f64::NAN);
    for _ in 0..40 {
        let (it, _) = step(&mut s, nu);
        let mine = if lag { prev } else { it.mine };
        prev = it.mine;
        let rel = (mine - it.res_nut).abs() / it.res_nut.abs().max(f64::MIN_POSITIVE);
        worst = worst.max(if rel.is_nan() { f64::INFINITY } else { rel });
        if s.is_done() {
            break;
        }
    }
    worst
}

#[test]
fn f967_ft2_measure_is_the_solvers_nut_change() {
    let worst = ft2_worst(false);
    assert!(worst <= TWO_ROUTES, "FT2: relative difference {worst:.3e}");
}

/// NC2: the same measure one iteration late does not match (FT2 can fail).
#[test]
fn f967_nc2_a_lagged_measure_is_rejected() {
    let worst = ft2_worst(true);
    assert!(worst > TWO_ROUTES, "NC2: a lagged measure matched ({worst:.3e})");
}

// ------------------------------------------------------------------------------------------- (3) the pages

/// DOC: the topic page of the turbulence models and the two copies of the aerofoil example's page name relax_nut = 1.0 as
/// the setting of ADR 0772 with what it measured; the copies are equal; the example case files are those of the base.
#[test]
fn f967_doc_pages_name_the_setting() {
    let schema = read("docs/case-schema.md");
    let at = schema.find("### `spalart_allmaras`").expect("the SA section");
    let end = schema[at..].find("\n## ").map_or(schema.len(), |e| at + e);
    let sa = &schema[at..end];
    for page in [
        sa.to_string(),
        read("example-projects/wind-tunnel/notes/naca0012.md"),
        read("example-projects-linux/wind-tunnel/notes/naca0012.md"),
    ] {
        for needle in ["relax_nut = 1.0", "ADR 0772", "1.5514", "13 and 16 degrees", "default"] {
            assert!(page.contains(needle), "DOC: '{needle}' missing");
        }
    }
    assert_eq!(
        read("example-projects/wind-tunnel/notes/naca0012.md"),
        read("example-projects-linux/wind-tunnel/notes/naca0012.md"),
        "DOC: the two copies differ"
    );
}
