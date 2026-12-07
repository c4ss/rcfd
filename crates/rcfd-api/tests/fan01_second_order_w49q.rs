//! Job 49Q (ADR 0180): a face-bounded second-order convection scheme for the FAN-01 bladed stall. From the stalled state at
//! iteration 1000 the momentum convection is switched to an existing TVD scheme (`tvd_minmod`, `tvd_van_albada`, or
//! `tvd_van_leer` as the control), with no relaxation, mask or selector, and run 2000 more iterations, on B3 and then on
//! B2 (held out). No solver change. Registered in ADR 0180 before any run. Mesh and case text as `fan01_auto_fallback_w49p.rs`.
//!
//! `W49Q_OUT=<dir> cargo test --release -p rcfd-api --test fan01_second_order_w49q <arm> -- --ignored --exact --nocapture`.

#![allow(clippy::neg_cmp_op_on_partial_ord)] // a NaN must fail the checks

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::time::Instant;

const R_HUB: f64 = 0.124;
const R_DUCT: f64 = 0.250;
const RHO: f64 = 1.2; // ASSUMED (ADR 0075), UNVERIFIED
const Q_DESIGN: f64 = 1.4032;
const N_BLADES: f64 = 9.0;

fn omega() -> f64 {
    1486.0 * 2.0 * PI / 60.0
}

fn annulus_area() -> f64 {
    PI * (R_DUCT * R_DUCT - R_HUB * R_HUB)
}

// ---------------------------------------------------------------- mesh and case (copied from fan01_auto_fallback_w49p.rs; the scheme lines are a parameter)

fn sections() -> Vec<Vec<f64>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation-data/reference/w34d_fan01_cad_sections.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let rows: Vec<Vec<f64>> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("r_mm"))
        .map(|l| {
            l.split(',')
                .take(8)
                .map(|v| v.trim().parse::<f64>().unwrap())
                .collect::<Vec<f64>>()
        })
        .filter(|r| r[0] != 247.0)
        .collect();
    assert_eq!(rows.len(), 16);
    rows
}

fn list(rows: &[Vec<f64>], f: impl Fn(&[f64]) -> f64) -> String {
    let v: Vec<String> = rows.iter().map(|s| format!("{:?}", f(s))).collect();
    format!("[{}]", v.join(", "))
}

type Counts = (usize, usize, usize, usize, usize, usize, usize);
const F3: Counts = (6, 12, 6, 8, 3, 10, 5);

fn mesh_toml(c: Counts, blade: bool) -> String {
    let rows = sections();
    let (x0, t0) = (rows[0][6], rows[0][7]);
    let ref_speed = (Q_DESIGN / annulus_area()).hypot(omega() * 0.186);
    let (n_up, n_chord, n_down, n_side, n_nose, n_span, n_gap) = c;
    format!(
        "[mesh]\ngenerator = \"axial_fan_sector\"\n[mesh.fan]\nn_blades = 9\nr_hub = 0.124\nr_tip = 0.2475\ntip_clearance = 0.0025\naxial_extent = 0.4\nz_le_root = 0.1\nfamily = \"naca4\"\n\
station_radius = {}\nstation_chord = {}\nstation_stagger = {}\nstation_camber = {}\nstation_camber_pos = {}\nstation_thickness = {}\nstation_sweep = {}\nstation_lean = {}\n\
topology = \"c_grid\"\nc_grid_construction = \"camber_seam_h\"\nn_up = {n_up}\nn_chord = {n_chord}\nn_down = {n_down}\nn_side = {n_side}\nn_nose = {n_nose}\nn_core = 1\nfront_gap = 0.3\nn_span = {n_span}\nn_gap = {n_gap}\nn_bl = 2\ngrowth = 1.2\n\
first_cell_height = 0.0\ny_plus = 30.0\nref_speed = {ref_speed:?}\nnu = 1.5e-5\n{}",
        list(&rows, |s| s[0] * 1e-3),
        list(&rows, |s| s[1] * 1e-3),
        list(&rows, |s| s[2]),
        list(&rows, |s| s[3]),
        list(&rows, |s| s[4]),
        list(&rows, |s| s[5]),
        list(&rows, |s| (s[6] - x0) * 1e-3),
        list(&rows, |s| s[0] * 1e-3 * (s[7] - t0).to_radians()),
        if blade { "" } else { "include_blade = false\n" },
    )
}

fn case_toml(c: Counts, blade: bool, conv: Option<&str>) -> String {
    let outlet = "velocity = \"zero_gradient\"
pressure = \"fixed\"
";
    let w = omega();
    let u_in = Q_DESIGN / annulus_area();
    let k = 1.5 * (0.01 * u_in) * (0.01 * u_in);
    let om = k.sqrt() / (0.09f64.powf(0.25) * 0.0176);
    let wall_t = "turbulence = \"wall\"\n";
    let casing = format!(
        "velocity = \"moving_wall\"\nwall_rotation_rate = {:?}\nwall_velocity_projection = \"tangential\"\n{wall_t}",
        -w
    );
    let hub = if blade {
        "velocity = \"fixed\"\n".to_string()
    } else {
        casing.clone()
    };
    let blade_t = if blade {
        "[boundaries.blade]\nvelocity = \"fixed\"\n[reports.m_blade]\ntype = \"moment\"\npatch = \"blade\"\ndirection = [0.0, 0.0, 1.0]\n"
    } else {
        ""
    };
    let turb = "[turbulence]\nmodel = \"k_omega_sst\"\n".to_string();
    let inlet_t =
        format!("turbulence = \"inlet\"\nturbulence_spec = \"values\"\nk_value = {k:?}\nomega_value = {om:?}\n");
    let rel = format!("velocity_expression_x = \"{w:?} [1/s] * y\"\nvelocity_expression_y = \"-{w:?} [1/s] * x\"\n");
    let solver_extra = "";
    // None: the ADR 0086 scheme lines unchanged; Some(v): `convection = v` and no limiter line (sim.rs refuses the
    // limiter with a TVD scheme)
    let scheme = match conv {
        None => "convection = \"linear_upwind\"\nlinear_upwind_limiter = \"barth_jespersen\"".to_string(),
        Some(v) => format!("convection = \"{v}\""),
    };
    format!(
        r#"{}
[physics]
nu = 1.5e-5
rho = {RHO:?}
{turb}[initial]
velocity = [0.0, 0.0, {u_in:?}]
{rel}[boundaries.inlet]
velocity = "fixed"
velocity_value = [0.0, 0.0, {u_in:?}]
{rel}{inlet_t}[boundaries.outlet]
{outlet}[boundaries.hub]
{hub}[boundaries.shroud]
{casing}[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = {w:?}
centrifugal = true
{blade_t}[solver]
algorithm = "simplec"
{scheme}
max_iterations = 100000
tolerance_u = 1e-5
tolerance_p = 1e-5
{solver_extra}
[reports.m_in]
type = "mass_flow"
patch = "inlet"
[reports.m_out]
type = "mass_flow"
patch = "outlet"
[reports.p_in]
type = "area_average"
patch = "inlet"
field = "p"
[reports.p_out]
type = "area_average"
patch = "outlet"
field = "p"
[reports.m_hub]
type = "moment"
patch = "hub"
direction = [0.0, 0.0, 1.0]
[reports.m_shroud]
type = "moment"
patch = "shroud"
direction = [0.0, 0.0, 1.0]
"#,
        mesh_toml(c, blade)
    )
}

fn sim_for(c: Counts, conv: Option<&str>) -> Simulation {
    Simulation::new(&Case::parse_toml(&case_toml(c, true, conv)).unwrap()).unwrap()
}

/// Bladed (torque [N m], Delta p_ts [Pa]) as ADR 0086.
fn functionals(sim: &Simulation) -> (f64, f64) {
    let u_in = Q_DESIGN / annulus_area();
    let mon = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    (
        -N_BLADES * (mon("m_blade") + mon("m_hub")),
        RHO * (mon("p_out") - (mon("p_in") + 0.5 * u_in * u_in)),
    )
}

// ---------------------------------------------------------------- arms (ADR 0180, fixed before any run)

const N0: usize = 1000;
const N1: usize = 2000;
const FLOOR_T: f64 = 0.002;
const FLOOR_P: f64 = 0.005;

fn scheme_of(arm: &str) -> (ConvScheme, &'static str) {
    match arm {
        "T-MM" => (ConvScheme::Tvd(TvdLimiter::Minmod), "tvd_minmod"),
        "T-VA" => (ConvScheme::Tvd(TvdLimiter::VanAlbada), "tvd_van_albada"),
        "T-VL" => (ConvScheme::Tvd(TvdLimiter::VanLeer), "tvd_van_leer"),
        _ => panic!("unknown arm {arm}"),
    }
}

fn read(id: &str) -> Value {
    let dir = std::env::var("W49Q_OUT").expect("W49Q_OUT");
    let p = std::path::Path::new(&dir).join(format!("{id}.json"));
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
}

/// RN and RS of an arm from its B3 and B2 records (ADR 0180).
fn refinement(arm: &str) -> (bool, Option<bool>, Value) {
    let (b3, b2) = (read(&format!("{arm}-B3")), read(&format!("{arm}-B2")));
    let g = |r: &Value, k: &str| r[k].as_f64().unwrap_or(f64::NAN);
    let (t3, t2, p3, p2) = (
        g(&b3, "d_torque"),
        g(&b2, "d_torque"),
        g(&b3, "d_dpts"),
        g(&b2, "d_dpts"),
    );
    let rn = t2 <= t3.max(FLOOR_T) && p2 <= p3.max(FLOOR_P);
    // RS: NOT EVALUABLE (None) if a B3 difference is at or below its floor
    let rs = if t3 <= FLOOR_T || p3 <= FLOOR_P {
        None
    } else {
        Some(t2 < t3 && p2 < p3)
    };
    let r32: f64 = 1.4017;
    let rec = json!({"arm": arm, "D_T_B3": t3, "D_T_B2": t2, "D_P_B3": p3, "D_P_B2": p2,
        "ratio_T": t2 / t3, "ratio_P": p2 / p3, "order_T": (t3 / t2).ln() / r32.ln(), "order_P": (p3 / p2).ln() / r32.ln(),
        "RN": rn, "RS": rs});
    println!("W49Q refinement {rec}");
    if let Ok(dir) = std::env::var("W49Q_OUT") {
        let p = std::path::Path::new(&dir).join(format!("{arm}-refinement.json"));
        std::fs::write(p, serde_json::to_string_pretty(&rec).unwrap()).unwrap();
    }
    (rn, rs, rec)
}

/// Acceptance of an arm (C1-C3 on both meshes and RN), from the records.
fn accepted(arm: &str) -> bool {
    let ok = |id: String| {
        let r = read(&id);
        ["C1", "C2", "C3"].iter().all(|k| r["limits"][*k] == json!(true))
    };
    ok(format!("{arm}-B3")) && ok(format!("{arm}-B2")) && refinement(arm).0
}

// B3 arms (Q1, Q3 B3 part, Q4); budget 10 min each.

// B2 arms (held out: run only after the three B3 records are committed); budget 30 min each. Each also checks RN.

/// The choice rule: the least dissipative accepted arm, in the order T-VL, T-VA, T-MM.
fn recommended() -> Option<&'static str> {
    ["T-VL", "T-VA", "T-MM"].into_iter().find(|a| accepted(a))
}

/// Report-only run from the start through the case value of the recommended arm (only if reading rule 1 applies).
#[test]
#[ignore = "ADR 0180 report-only B3 run from the start with the recommended case value; NOT RUN: no arm was accepted, so reading rule 1 does not apply (about 2.5 min; budget 10 min)"]
fn from_start_b3() {
    let Some(arm) = recommended() else {
        panic!("not registered: no arm accepted (reading rule 1 does not apply)");
    };
    let (_, case_value) = scheme_of(arm);
    let t0 = Instant::now();
    let mut sim = sim_for(F3, Some(case_value));
    let mut reached = None;
    let mut stopped = None;
    for it in 1..=(N0 + N1) {
        let st = sim.step();
        if reached.is_none() && st.res_u < 1e-5 && st.res_p < 1e-5 {
            reached = Some(it);
        }
        if !(st.res_u.is_finite() && st.continuity.is_finite()) || sim.steady_divergence().is_some() {
            stopped = Some(it);
            break;
        }
        if t0.elapsed().as_secs_f64() > 600.0 {
            stopped = Some(it);
            println!("W49Q from-start BUDGET HIT at {it}");
            break;
        }
        if it % 250 == 0 {
            println!("W49Q from-start it {it}: res_u {:.3e} res_p {:.3e}", st.res_u, st.res_p);
        }
    }
    let f = functionals(&sim);
    let sw = read(&format!("{arm}-B3"));
    let rec = json!({"adr": "0180", "id": "from-start-B3", "arm": arm, "case_value": case_value,
        "reached": reached, "stopped": stopped, "is_converged_end": sim.is_converged(),
        "torque_end": f.0, "dpts_end": f.1,
        "torque_switch_arm_end": sw["torque_end"], "dpts_switch_arm_end": sw["dpts_end"],
        "seconds": t0.elapsed().as_secs_f64()});
    println!("W49Q from-start RESULT {rec}");
    if let Ok(dir) = std::env::var("W49Q_OUT") {
        let p = std::path::Path::new(&dir).join("from-start-B3.json");
        std::fs::write(p, serde_json::to_string_pretty(&rec).unwrap()).unwrap();
    }
}

/// The TVD case values build on B3 (fast smoke of the case text; no iteration).
#[test]
fn w49q_case_values_build() {
    for arm in ["T-MM", "T-VA", "T-VL"] {
        let (scheme, v) = scheme_of(arm);
        let sim = sim_for(F3, Some(v));
        assert_eq!(sim.simple_solver().unwrap().settings.convection, scheme);
    }
}
